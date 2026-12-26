//! Accepts browsers, with or without encryption.

use std::{
    io,
    net::SocketAddr,
    pin::Pin,
    sync::Arc,
    task::{Context, Poll},
    time::{Duration, SystemTime},
};

use anyhow::Result;
use axum::{extract::connect_info::Connected, serve::{IncomingStream, Listener}};
use tokio::{
    io::{AsyncRead, AsyncWrite, ReadBuf},
    net::TcpListener,
    sync::{Semaphore, mpsc},
};
use tokio_rustls::TlsAcceptor;
use tokio_util::sync::{CancellationToken, WaitForCancellationFutureOwned};

pub(crate) trait Stream: AsyncRead + AsyncWrite + Send + Unpin {}
impl<T: AsyncRead + AsyncWrite + Send + Unpin> Stream for T {}

/// Where a visitor comes from.
#[derive(Clone, Copy)]
pub(crate) struct Caller(pub SocketAddr);

pub(crate) struct Door {
    address: SocketAddr,
    ready: mpsc::Receiver<(Box<dyn Stream>, SocketAddr)>,
    task: tokio::task::JoinHandle<()>,
    closed: CancellationToken,
}

/// Ends a connection once the link is closed, even in the middle of a file.
pub(crate) struct Cut {
    stream: Box<dyn Stream>,
    closed: Pin<Box<WaitForCancellationFutureOwned>>,
}

impl Cut {
    fn check(&mut self, cx: &mut Context<'_>) -> io::Result<()> {
        match self.closed.as_mut().poll(cx) {
            Poll::Ready(()) => Err(io::ErrorKind::ConnectionAborted.into()),
            Poll::Pending => Ok(()),
        }
    }
}

impl AsyncRead for Cut {
    fn poll_read(mut self: Pin<&mut Self>, cx: &mut Context<'_>, to: &mut ReadBuf<'_>) -> Poll<io::Result<()>> {
        self.check(cx)?;
        Pin::new(&mut self.stream).poll_read(cx, to)
    }
}

impl AsyncWrite for Cut {
    fn poll_write(mut self: Pin<&mut Self>, cx: &mut Context<'_>, from: &[u8]) -> Poll<io::Result<usize>> {
        self.check(cx)?;
        Pin::new(&mut self.stream).poll_write(cx, from)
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
        let (sender, ready) = mpsc::channel::<(Box<dyn Stream>, SocketAddr)>(16);
        let limit = Arc::new(Semaphore::new(64));
        let task = tokio::spawn(async move {
            loop {
                let Ok((stream, from)) = listener.accept().await else {
                    tokio::time::sleep(Duration::from_millis(100)).await;
                    continue;
                };
                let Some(tls) = &tls else {
                    let _ = sender.send((Box::new(stream), from)).await;
                    continue;
                };
                // Apart, so that a slow visitor does not hold up the others.
                let Ok(permit) = limit.clone().try_acquire_owned() else { continue };
                let (tls, sender) = (tls.clone(), sender.clone());
                tokio::spawn(async move {
                    let hello = tokio::time::timeout(Duration::from_secs(10), tls.accept(stream));
                    if let Ok(Ok(stream)) = hello.await {
                        let _ = sender.send((Box::new(stream), from)).await;
                    }
                    drop(permit);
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
            Some((stream, from)) => {
                let closed = Box::pin(self.closed.clone().cancelled_owned());
                (Cut { stream, closed }, from)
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
