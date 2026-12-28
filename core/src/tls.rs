//! Accepts browsers, with or without encryption.

use std::{
    collections::HashMap,
    io,
    net::{IpAddr, SocketAddr},
    pin::Pin,
    sync::{Arc, Mutex},
    task::{Context, Poll},
    time::{Duration, SystemTime},
};

use anyhow::Result;
use axum::{extract::connect_info::Connected, serve::{IncomingStream, Listener}};
use tokio::{
    io::{AsyncRead, AsyncWrite, ReadBuf},
    net::TcpListener,
    sync::mpsc,
    time::{Instant, Sleep},
};
use tokio_rustls::TlsAcceptor;
use tokio_util::sync::{CancellationToken, WaitForCancellationFutureOwned};

/// Browsers open about six connections at a time.
const MAX_PER_VISITOR: usize = 16;
const MAX_CONNECTIONS: usize = 64;
/// Connections on which nothing moves for this long are closed. Browsers continue
/// an interrupted download by themselves, and the upload page tries again.
const IDLE: Duration = Duration::from_secs(if cfg!(test) { 3 } else { 120 });

/// How many connections each visitor has open.
type Guests = Arc<Mutex<HashMap<IpAddr, usize>>>;

/// One of the places for connections. Dropping it makes room for another.
struct Place(Guests, IpAddr);

impl Place {
    fn take(guests: &Guests, visitor: IpAddr) -> Option<Self> {
        let mut open = guests.lock().unwrap();
        let own = open.get(&visitor).copied().unwrap_or_default();
        if own >= MAX_PER_VISITOR || open.values().sum::<usize>() >= MAX_CONNECTIONS {
            return None;
        }
        open.insert(visitor, own + 1);
        Some(Self(guests.clone(), visitor))
    }
}

impl Drop for Place {
    fn drop(&mut self) {
        let mut open = self.0.lock().unwrap();
        if let Some(own) = open.get_mut(&self.1) {
            *own -= 1;
            if *own == 0 {
                open.remove(&self.1);
            }
        }
    }
}

type Visit = (Box<dyn Stream>, SocketAddr, Place);

pub(crate) trait Stream: AsyncRead + AsyncWrite + Send + Unpin {}
impl<T: AsyncRead + AsyncWrite + Send + Unpin> Stream for T {}

/// Where a visitor comes from.
#[derive(Clone, Copy)]
pub(crate) struct Caller(pub SocketAddr);

pub(crate) struct Door {
    address: SocketAddr,
    ready: mpsc::Receiver<Visit>,
    task: tokio::task::JoinHandle<()>,
    closed: CancellationToken,
}

/// Ends a connection once the link is closed, even in the middle of a file, or
/// once nothing moves any more.
pub(crate) struct Cut {
    stream: Box<dyn Stream>,
    idle: Pin<Box<Sleep>>,
    _place: Place,
    closed: Pin<Box<WaitForCancellationFutureOwned>>,
}

impl Cut {
    fn check(&mut self, cx: &mut Context<'_>) -> io::Result<()> {
        match self.closed.as_mut().poll(cx) {
            Poll::Ready(()) => Err(io::ErrorKind::ConnectionAborted.into()),
            Poll::Pending => Ok(()),
        }
    }

    /// Call with every result, to notice when there are none.
    fn watch<T>(&mut self, cx: &mut Context<'_>, result: Poll<io::Result<T>>) -> Poll<io::Result<T>> {
        if result.is_ready() {
            self.idle.as_mut().reset(Instant::now() + IDLE);
        } else if self.idle.as_mut().poll(cx).is_ready() {
            return Poll::Ready(Err(io::ErrorKind::TimedOut.into()));
        }
        result
    }
}

impl AsyncRead for Cut {
    fn poll_read(mut self: Pin<&mut Self>, cx: &mut Context<'_>, to: &mut ReadBuf<'_>) -> Poll<io::Result<()>> {
        self.check(cx)?;
        let result = Pin::new(&mut self.stream).poll_read(cx, to);
        self.watch(cx, result)
    }
}

impl AsyncWrite for Cut {
    fn poll_write(mut self: Pin<&mut Self>, cx: &mut Context<'_>, from: &[u8]) -> Poll<io::Result<usize>> {
        self.check(cx)?;
        let result = Pin::new(&mut self.stream).poll_write(cx, from);
        self.watch(cx, result)
    }

    fn poll_flush(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        self.check(cx)?;
        Pin::new(&mut self.stream).poll_flush(cx)
    }

    fn poll_shutdown(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        Pin::new(&mut self.stream).poll_shutdown(cx)
    }
}

impl Drop for Door {
    fn drop(&mut self) {
        self.task.abort();
    }
}

impl Door {
    pub fn open(listener: TcpListener, https: bool, closed: CancellationToken) -> Result<Self> {
        let address = listener.local_addr()?;
        let tls = if https { Some(acceptor(address)?) } else { None };
        let (sender, ready) = mpsc::channel::<Visit>(16);
        let guests = Guests::default();
        let task = tokio::spawn(async move {
            loop {
                let Ok((stream, from)) = listener.accept().await else {
                    tokio::time::sleep(Duration::from_millis(100)).await;
                    continue;
                };
                let Some(place) = Place::take(&guests, from.ip()) else { continue };
                let Some(tls) = &tls else {
                    let _ = sender.send((Box::new(stream), from, place)).await;
                    continue;
                };
                // Apart, so that a slow visitor does not hold up the others.
                let (tls, sender) = (tls.clone(), sender.clone());
                tokio::spawn(async move {
                    let hello = tokio::time::timeout(Duration::from_secs(10), tls.accept(stream));
                    if let Ok(Ok(stream)) = hello.await {
                        let _ = sender.send((Box::new(stream), from, place)).await;
                    }
                });
            }
        });
        Ok(Self { address, ready, task, closed })
    }
}

impl Listener for Door {
    type Io = Cut;
    type Addr = SocketAddr;

    async fn accept(&mut self) -> (Self::Io, Self::Addr) {
        match self.ready.recv().await {
            Some((stream, from, place)) => {
                let closed = Box::pin(self.closed.clone().cancelled_owned());
                (Cut { stream, idle: Box::pin(tokio::time::sleep(IDLE)), _place: place, closed }, from)
            }
            None => std::future::pending().await,
        }
    }

    fn local_addr(&self) -> io::Result<SocketAddr> {
        Ok(self.address)
    }
}

impl Connected<IncomingStream<'_, Door>> for Caller {
    fn connect_info(stream: IncomingStream<'_, Door>) -> Self {
        Self(*stream.remote_addr())
    }
}

/// With a new certificate, which no browser knows.
fn acceptor(address: SocketAddr) -> Result<TlsAcceptor> {
    let day = Duration::from_secs(24 * 60 * 60);
    let mut params = rcgen::CertificateParams::new(vec![address.ip().to_string()])?;
    params.distinguished_name = rcgen::DistinguishedName::new();
    params.distinguished_name.push(rcgen::DnType::CommonName, "Hopdrop");
    // Apple's browsers refuse certificates that last for years.
    params.not_before = (SystemTime::now() - day).into();
    params.not_after = (SystemTime::now() + day * 30).into();
    let key = rcgen::KeyPair::generate()?;
    let certificate = params.self_signed(&key)?;
    // The same one that iroh uses, so that the apps carry only one.
    #[allow(deprecated)]
    let provider = Arc::new(rustls::crypto::ring::default_provider());
    let mut config = rustls::ServerConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()?
        .with_no_client_auth()
        .with_single_cert(
            vec![certificate.der().clone()],
            rustls::pki_types::PrivatePkcs8KeyDer::from(key.serialize_der()).into(),
        )?;
    config.alpn_protocols = vec![b"http/1.1".to_vec()];
    Ok(TlsAcceptor::from(Arc::new(config)))
}
