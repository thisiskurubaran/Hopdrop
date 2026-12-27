//! Pages for devices without the app, to download from or to upload to. Reachable
//! on this network only, by those who have the link. Browsers cannot check our
//! key: plain HTTP is readable on the network, and HTTPS makes them warn first.

use std::{
    net::IpAddr,
    path::Path as FilePath,
    sync::Arc,
};

use anyhow::{Context, Result, ensure};
use axum::{
    Router,
    body::{Body, Bytes},
    extract::{ConnectInfo, DefaultBodyLimit, Path, State},
    http::{HeaderMap, StatusCode, header},
    response::{Html, IntoResponse, Response},
    routing::{get, post, put},
};
use n0_future::StreamExt;
use tokio::io::AsyncWriteExt;
use tokio_util::sync::CancellationToken;

use crate::{
    Arrived, CHUNK, Incoming, LARGE_FRAME, LinkOptions, Listed, Node, Offered, Visitor,
    gate::{Entry, Gate, describe},
    hello::PORTS,
    inbox::Inbox,
    new_secret,
    source::{MAX_TEXT, read_at},
    tls::{Caller, Door},
    words::Language,
};

pub struct WebLink {
    pub url: String,
    shared: Arc<Shared>,
    task: tokio::task::JoinHandle<()>,
    closed: CancellationToken,
}

enum Content {
    Offered(Offered),
    Inbox(Inbox),
}

struct Shared {
    content: Content,
    gate: Gate,
    base: String,
    https: bool,
}

type App = State<Arc<Shared>>;
type From = ConnectInfo<Caller>;

impl Drop for WebLink {
    fn drop(&mut self) {
        self.task.abort();
        // Connections run on by themselves.
        self.closed.cancel();
    }
}

impl WebLink {
    /// Offer files to browsers until the returned value is dropped.
    pub async fn share(ip: IpAddr, offered: Offered, options: LinkOptions) -> Result<Self> {
        Self::start(ip, Content::Offered(offered), options).await
    }

    /// Let browsers send files and text to us. The progress lists what is saved.
    pub async fn receive(
        ip: IpAddr,
        node: Arc<Node>,
        folder: &FilePath,
        progress: crate::Shared,
        options: LinkOptions,
    ) -> Result<Self> {
        Self::start(ip, Content::Inbox(Inbox::new(node, folder, progress)), options).await
    }

    fn inbox(&self) -> Option<&Inbox> {
        match &self.shared.content {
            Content::Inbox(inbox) => Some(inbox),
            Content::Offered(_) => None,
        }
    }

    /// What browsers sent, newest first, or `None` for a link that offers something.
    pub fn arrived(&self) -> Option<Vec<Arrived>> {
        self.inbox().map(Inbox::arrived)
    }

    pub fn incoming(&self) -> Option<Incoming> {
        self.inbox()?.incoming()
    }

    /// The PIN that visitors need, if any.
    pub fn pin(&self) -> Option<&str> {
        self.shared.gate.pin.as_deref()
    }

    /// Visitors who are waiting for approval.
    pub fn visitors(&self) -> Vec<Visitor> {
        self.shared.gate.waiting()
    }

    pub fn answer_visitor(&self, id: u64, allow: bool) {
        self.shared.gate.answer(id, allow);
    }

    async fn start(ip: IpAddr, content: Content, options: LinkOptions) -> Result<Self> {
        let token = data_encoding::HEXLOWER.encode(&new_secret());
        let port = options.port.unwrap_or(0);
        ensure!(!PORTS.contains(&port), "Port {port} is taken by Hopdrop itself.");
        let listener = tokio::net::TcpListener::bind((ip, port)).await;
        let listener = listener.with_context(|| format!("Could not open port {port}"))?;
        let scheme = if options.https { "https" } else { "http" };
        let url = format!("{scheme}://{}/{token}/", listener.local_addr()?);
        let base = format!("/{token}/");
        let own = match &content {
            Content::Offered(_) => Router::new().route(&format!("/{token}/{{index}}"), get(download)),
            Content::Inbox(_) => Router::new()
                .route(
                    &format!("/{token}/new"),
                    post(announce).layer(DefaultBodyLimit::max(LARGE_FRAME)),
                )
                .route(
                    &format!("/{token}/text"),
                    post(take_text).layer(DefaultBodyLimit::max(MAX_TEXT)),
                )
                .route(
                    &format!("/{token}/{{batch}}/{{index}}"),
                    // Its size is checked against what was announced.
                    put(upload).layer(DefaultBodyLimit::disable()),
                ),
        };
        let https = options.https;
        let shared = Arc::new(Shared { content, gate: Gate::new(&options)?, base, https });
        let first = get(page).post(enter_pin).layer(DefaultBodyLimit::max(1024));
        let app = own.route(&shared.base, first).with_state(shared.clone());
        let closed = CancellationToken::new();
        let door = Door::open(listener, https, closed.clone())?;
        let task = tokio::spawn(async move {
            let _ = axum::serve(door, app.into_make_service_with_connect_info::<Caller>()).await;
        });
        Ok(Self { url, shared, task, closed })
    }
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

async fn enter_pin(
    State(shared): App,
    ConnectInfo(Caller(from)): From,
    headers: HeaderMap,
    body: String,
) -> Response {
    let given = percent_decode(body.strip_prefix("pin=").unwrap_or_default());
    refuse(&shared, shared.gate.try_pin(&given, &headers, from.ip()), language(&headers))
}

/// What the visitor's browser prefers.
fn language(headers: &HeaderMap) -> &'static Language {
    let wanted = headers.get(header::ACCEPT_LANGUAGE).and_then(|l| l.to_str().ok());
    Language::of_browser(wanted.unwrap_or_default())
}

/// The page for a visitor who may not see the files, at least for now.
fn refuse(shared: &Shared, entry: Entry, language: &'static Language) -> Response {
    let say = |english: &str| escape(&language.say(english));
    let sharing = matches!(shared.content, Content::Offered(_));
    let hint = say(if sharing {
        "The sender can see it next to the link."
    } else {
        "The receiver can see it next to the link."
    });
    let digits = shared.gate.pin.as_ref().is_some_and(|p| p.bytes().all(|b| b.is_ascii_digit()));
    let keys = if digits { "numeric" } else { "text" };
    let form = format!(
        "<form method=post><input name=pin aria-label=\"{}\" inputmode={keys} autocomplete=off \
         autocapitalize=off autofocus required><button>{}</button></form>",
        say("PIN"),
        say("Open"),
    );
    let (status, title, body, key) = match entry {
        Entry::NeedsPin => (StatusCode::OK, "Enter the PIN", format!("<p>{hint}</p>{form}"), None),
        Entry::WrongPin => {
            let body = format!("<p>{}</p>{form}", say("That is not the right PIN."));
            (StatusCode::FORBIDDEN, "Enter the PIN", body, None)
        }
        Entry::Waiting(key) => {
            let wait = say(if sharing {
                "The sender has to allow this. The page opens by itself."
            } else {
                "The receiver has to allow this. The page opens by itself."
            });
            let body = format!("<p>{wait}</p><meta http-equiv=refresh content=2>");
            (StatusCode::OK, "Waiting for approval", body, key)
        }
        Entry::Denied => (StatusCode::FORBIDDEN, "You were not let in", String::new(), None),
        Entry::Blocked => {
            let body = format!("<p>{}</p>", say("Ask for a new link."));
            (StatusCode::TOO_MANY_REQUESTS, "Too many tries", body, None)
        }
        Entry::Welcome(key) => (StatusCode::SEE_OTHER, "Welcome", String::new(), Some(key)),
        Entry::Allowed => (StatusCode::SEE_OTHER, "Welcome", String::new(), None),
    };
    let mut response = (status, html(language, &say(title), &body, None)).into_response();
    let headers = response.headers_mut();
    if status == StatusCode::SEE_OTHER {
        headers.insert(header::LOCATION, shared.base.parse().expect("the path is plain"));
    }
    if let Some(key) = key {
        let secure = if shared.https { "; Secure" } else { "" };
        let cookie = format!("hopdrop={key}; Path={}; HttpOnly; SameSite=Lax{secure}", shared.base);
        headers.insert(header::SET_COOKIE, cookie.parse().expect("the cookie is plain"));
    }
    response
}

async fn page(
    State(shared): App,
    ConnectInfo(Caller(from)): From,
    headers: HeaderMap,
) -> Response {
    let entry = shared.gate.enter(&headers, from.ip());
    let language = language(&headers);
    let shared_title = escape(&language.say("Shared with you"));
    if entry != Entry::Allowed {
        return refuse(&shared, entry, language);
    }
    let offered = match &shared.content {
        Content::Offered(offered) => offered,
        Content::Inbox(inbox) => {
            let title = escape(&language.fill("Send to {0}", &inbox.name()));
            let nonce = data_encoding::HEXLOWER.encode(&new_secret());
            let body = upload_page(language).replace("{nonce}", &nonce);
            return html(language, &title, &body, Some(&nonce)).into_response();
        }
    };
    if let Some(text) = &offered.text {
        return html(language, &shared_title, &format!("<pre>{}</pre>", escape(text)), None).into_response();
    }
    let mut list = String::new();
    for (index, item) in offered.items.iter().enumerate() {
        let size = match item.size as f64 {
            size if size >= 1e9 => format!("{:.2} GB", size / 1e9),
            size if size >= 1e6 => format!("{:.1} MB", size / 1e6),
            size => format!("{:.0} kB", (size / 1e3).ceil()),
        };
        let name = escape(&item.path);
        list += &format!("<li><a href=\"{index}\"><span>{name}</span><small>{size}</small></a></li>");
    }
    html(language, &shared_title, &format!("<ul>{list}</ul>"), None).into_response()
}

/// Texts are marked in it: [[in the page]] and, for the script, say('...').
fn upload_page(language: &Language) -> String {
    let page = include_str!("upload.html");
    let words: serde_json::Map<_, _> = page
        .split("say('")
        .skip(1)
        .filter_map(|rest| rest.split_once("')"))
        .map(|(english, _)| (english.to_owned(), language.say(english).into()))
        .collect();
    // A script ends at the first "</", wherever that is.
    let words = serde_json::Value::from(words).to_string().replace('<', "\\u003c");
    let mut filled = String::new();
    for (place, part) in page.split("[[").enumerate() {
        match part.split_once("]]") {
            Some((english, rest)) if place > 0 => {
                filled += &escape(&language.say(english));
                filled += rest;
            }
            _ => filled += part,
        }
    }
    filled.replace("{words}", &words)
}

/// Scripts run only if they carry the nonce.
fn html(language: &Language, title: &str, body: &str, nonce: Option<&str>) -> impl IntoResponse {
    // The body goes in last, so that nothing inside it is taken for a placeholder.
    let page = include_str!("page.html")
        .replace("{language}", language.code)
        .replace("{direction}", if language.right_to_left() { "rtl" } else { "ltr" })
        .replace("{title}", title)
        .replace("{body}", body);
    let mut policy = "default-src 'none'; style-src 'unsafe-inline'".to_owned();
    if let Some(nonce) = nonce {
        policy += &format!("; script-src 'nonce-{nonce}'; connect-src 'self'");
    }
    let headers = [
        (header::CONTENT_SECURITY_POLICY, policy),
        (header::REFERRER_POLICY, "no-referrer".into()),
        (header::CACHE_CONTROL, "no-store".into()),
    ];
    (headers, Html(page))
}

/// For what the upload page's script asks. The text is shown to the visitor.
fn answer(result: Result<String>, headers: &HeaderMap) -> Response {
    match result {
        Ok(text) => text.into_response(),
        Err(error) => {
            (StatusCode::BAD_REQUEST, language(headers).explain(&format!("{error:#}"))).into_response()
        }
    }
}

/// The inbox, if this visitor may use it.
fn admitted<'a>(shared: &'a Shared, headers: &HeaderMap, from: IpAddr) -> Option<&'a Inbox> {
    let Content::Inbox(inbox) = &shared.content else { return None };
    (shared.gate.enter(headers, from) == Entry::Allowed).then_some(inbox)
}

/// A short refusal in the visitor's language.
fn no(status: StatusCode, english: &str, headers: &HeaderMap) -> Response {
    (status, language(headers).say(english)).into_response()
}

fn not_admitted(headers: &HeaderMap) -> Response {
    no(StatusCode::FORBIDDEN, "Reload this page first.", headers)
}

/// The files that will follow, as JSON. Answers with a key for them.
async fn announce(
    State(shared): App,
    ConnectInfo(Caller(from)): From,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    let Some(inbox) = admitted(&shared, &headers, from.ip()) else {
        return not_admitted(&headers);
    };
    let files = serde_json::from_slice::<Vec<Listed>>(&body).context("that is not a list of files");
    answer(files.and_then(|files| inbox.begin(files, describe(&headers, from.ip()))), &headers)
}

async fn take_text(
    State(shared): App,
    ConnectInfo(Caller(from)): From,
    headers: HeaderMap,
    text: String,
) -> Response {
    let Some(inbox) = admitted(&shared, &headers, from.ip()) else {
        return not_admitted(&headers);
    };
    answer(inbox.take_text(text, describe(&headers, from.ip())).map(|()| String::new()), &headers)
}

async fn upload(
    State(shared): App,
    ConnectInfo(Caller(from)): From,
    Path((batch, index)): Path<(String, usize)>,
    headers: HeaderMap,
    body: Body,
) -> Response {
    let Some(inbox) = admitted(&shared, &headers, from.ip()) else {
        return not_admitted(&headers);
    };
    let Some(writing) = inbox.write(&batch, index) else {
        return no(StatusCode::NOT_FOUND, "That file is not expected.", &headers);
    };
    let write = async {
        if let Some(parent) = writing.path.parent() {
            tokio::fs::create_dir_all(parent).await?;
        }
        let mut file = tokio::fs::File::create(&writing.path).await.context("cannot save the file")?;
        let mut body = body.into_data_stream();
        let mut written = 0;
        while let Some(chunk) = body.next().await {
            let chunk = chunk.context("the connection was cut")?;
            written += chunk.len() as u64;
            ensure!(written <= writing.size, "the file grew while sending");
            file.write_all(&chunk).await.context("cannot save the file")?;
            writing.wrote(written);
        }
        ensure!(written == writing.size, "the file changed while sending");
        file.sync_all().await.context("cannot save the file")?;
        drop(file);
        writing.finish()
    };
    answer(write.await.map(|()| String::new()), &headers)
}

async fn download(
    State(shared): App,
    ConnectInfo(Caller(from)): From,
    Path(index): Path<usize>,
    headers: HeaderMap,
) -> Response {
    if shared.gate.enter(&headers, from.ip()) != Entry::Allowed {
        return no(StatusCode::FORBIDDEN, "Open the page of the link first.", &headers);
    }
    let Content::Offered(offered) = &shared.content else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let offered = offered.clone();
    let Some(item) = offered.items.get(index) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let size = item.size;
    let source = {
        let offered = offered.clone();
        tokio::task::spawn_blocking(move || offered.sources[index].open(size)).await
    };
    let Ok(Ok(file)) = source else {
        return no(StatusCode::GONE, "This file changed. Ask for a new link.", &headers);
    };

    let range = headers.get(header::RANGE).and_then(|r| r.to_str().ok());
    let (status, start, end) = match range.map(|r| parse_range(r, size)) {
        None | Some(None) => (StatusCode::OK, 0, size),
        Some(Some(Ok((start, end)))) => (StatusCode::PARTIAL_CONTENT, start, end),
        Some(Some(Err(()))) => {
            let range = [(header::CONTENT_RANGE, format!("bytes */{size}"))];
            return (StatusCode::RANGE_NOT_SATISFIABLE, range).into_response();
        }
    };
    let stream = n0_future::stream::unfold(Some(start), move |position| {
        let file = file.clone();
        async move {
            let position = position.filter(|p| *p < end)?;
            let read = tokio::task::spawn_blocking(move || {
                let mut buffer = vec![0u8; CHUNK.min((end - position) as usize)];
                let read = read_at(&file, &mut buffer, position)?;
                if read == 0 {
                    return Err(std::io::ErrorKind::UnexpectedEof.into());
                }
                buffer.truncate(read);
                Ok(Bytes::from(buffer))
            });
            let result = read.await.unwrap_or_else(|e| Err(std::io::Error::other(e)));
            // An error ends the body early, so the browser reports a failure.
            let next = result.as_ref().ok().map(|b| position + b.len() as u64);
            Some((result, next))
        }
    });

    let name = item.path.rsplit('/').next().unwrap_or("file");
    let mut response = Response::builder()
        .status(status)
        .header(header::CONTENT_TYPE, "application/octet-stream")
        .header(header::X_CONTENT_TYPE_OPTIONS, "nosniff")
        .header(header::ACCEPT_RANGES, "bytes")
        .header(header::ETAG, format!("\"{}\"", blake3::Hash::from_bytes(item.hash).to_hex()))
        .header(header::CONTENT_LENGTH, end - start)
        .header(
            header::CONTENT_DISPOSITION,
            format!("attachment; filename*=UTF-8''{}", percent_encode(name)),
        );
    if status == StatusCode::PARTIAL_CONTENT {
        response =
            response.header(header::CONTENT_RANGE, format!("bytes {start}-{}/{size}", end - 1));
    }
    response.body(Body::from_stream(stream)).expect("the headers are valid")
}

/// `None` for forms we ignore, which means sending the whole file.
fn parse_range(range: &str, size: u64) -> Option<Result<(u64, u64), ()>> {
    let (start, end) = range.strip_prefix("bytes=")?.split_once('-')?;
    let (start, end) = if start.is_empty() {
        (size.saturating_sub(end.parse().ok()?), size)
    } else {
        let end = if end.is_empty() { size } else { end.parse::<u64>().ok()?.saturating_add(1) };
        (start.parse().ok()?, end.min(size))
    };
    Some(if start < end { Ok((start, end)) } else { Err(()) })
}

fn percent_encode(name: &str) -> String {
    name.bytes()
        .map(|b| match b {
            b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'.' | b'-' | b'_' => char::from(b).into(),
            _ => format!("%{b:02X}"),
        })
        .collect()
}

/// Undo what a form does to a value. Broken input just fails to match.
fn percent_decode(value: &str) -> String {
    let raw = value.replace('+', " ").into_bytes();
    let mut plain = vec![];
    let mut rest = &raw[..];
    while let Some((&first, tail)) = rest.split_first() {
        let hex = tail.get(..2).and_then(|h| std::str::from_utf8(h).ok());
        match hex.and_then(|h| u8::from_str_radix(h, 16).ok()).filter(|_| first == b'%') {
            Some(byte) => (plain.push(byte), rest = &tail[2..]).1,
            None => (plain.push(first), rest = tail).1,
        }
    }
    String::from_utf8_lossy(&plain).into_owned()
}
