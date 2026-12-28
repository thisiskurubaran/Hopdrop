use std::{
    path::{Path, PathBuf},
    sync::Arc,
    time::Duration,
};

use iroh::{Endpoint, RelayMode, endpoint::{Connection, RecvStream, presets}};
use tempfile::TempDir;

use crate::{nearby::Nearby, receive::Received, stage::plan_paths, *};

/// A node without discovery, so that parallel tests do not see each other.
async fn node(dir: &Path, name: &str) -> Arc<Node> {
    node_that(dir, name, true).await
}

async fn node_that(dir: &Path, name: &str, listening: bool) -> Arc<Node> {
    let store = Store::open(&dir.join(name)).unwrap();
    let endpoint = Endpoint::builder(presets::Minimal)
        .relay_mode(RelayMode::Disabled)
        .secret_key(store.secret_key().unwrap())
        .alpns(vec![ALPN.to_vec()])
        .bind()
        .await
        .unwrap();
    Node::assemble(endpoint, store, name, listening, Nearby::off())
}

struct Setup {
    dir: TempDir,
    mac: Arc<Node>,
    phone: Arc<Node>,
    content: Vec<u8>,
    file: Offered,
    ticket: Ticket,
}

async fn offer(path: PathBuf) -> Offered {
    Offered::prepare(vec![Input::Path(path)]).await.unwrap()
}

async fn setup(size: usize) -> Setup {
    let dir = TempDir::new().unwrap();
    let mac = node(dir.path(), "Mac").await;
    let phone = node(dir.path(), "Phone").await;
    let content: Vec<u8> = (0..size).map(|i| (i * 31 + i / 251) as u8).collect();
    std::fs::write(dir.path().join("movie.bin"), &content).unwrap();
    let file = offer(dir.path().join("movie.bin")).await;
    let ticket = Ticket { addr: mac.endpoint.addr(), secret: new_secret() };
    Setup { dir, mac, phone, content, file, ticket }
}

type Serving = tokio::task::JoinHandle<Result<()>>;

impl Setup {
    fn inbox(&self) -> PathBuf {
        self.dir.path().join("inbox")
    }
    async fn serve(&self) -> Serving {
        let (mac, file, secret) = (self.mac.clone(), self.file.clone(), self.ticket.secret);
        let task =
            tokio::spawn(
                async move { mac.serve(file, Audience::Paired(secret), Shared::default()).await },
            );
        while self.mac.outgoing.lock().unwrap().is_empty() && !task.is_finished() {
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
        task
    }
    async fn fetch(&self) -> Result<Received> {
        self.phone.receive_ticket(self.ticket.clone(), &self.inbox(), Shared::default()).await
    }
}

fn files(received: Received) -> Vec<PathBuf> {
    match received {
        Received::Files(files) => files,
        Received::Text(_) => panic!("expected files"),
    }
}

/// Wait for an invitation, answer it, and receive if accepted.
async fn answer(node: &Arc<Node>, folder: &Path, accept: bool) -> Option<Result<Received>> {
    let invite = tokio::time::timeout(Duration::from_secs(20), async {
        loop {
            if let Some(invite) = node.pending_invite() {
                return invite;
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    });
    let (from, accepted) = node.answer_invite(invite.await.unwrap().id, accept)?;
    Some(node.receive_chosen(from, None, Some(accepted), folder, Shared::default()).await)
}

#[tokio::test(flavor = "multi_thread")]
async fn pairs_then_sends_again_without_a_code() {
    let s = setup(3_000_000).await;
    let server = s.serve().await;
    let first = files(s.fetch().await.unwrap());
    server.await.unwrap().unwrap();
    assert_eq!(std::fs::read(&first[0]).unwrap(), s.content);

    let server = s.serve().await;
    let second = s.phone.receive_from_last(&s.inbox(), Shared::default()).await.unwrap();
    let second = files(second);
    server.await.unwrap().unwrap();
    assert_eq!(second[0].file_name().unwrap(), "movie (1).bin");
    assert_eq!(std::fs::read(&second[0]).unwrap(), s.content);
    assert_eq!(std::fs::read_dir(s.inbox()).unwrap().count(), 2, "nothing is left behind");
}

#[tokio::test(flavor = "multi_thread")]
async fn sends_from_phone_to_mac_after_accepting() {
    let s = setup(2_000_000).await;
    let (phone, file, mac) = (s.phone.clone(), s.file.clone(), s.mac.endpoint.addr());
    let sending = tokio::spawn(async move { phone.send_to(mac, file, Shared::default()).await });
    let got = files(answer(&s.mac, &s.inbox(), true).await.unwrap().unwrap());
    sending.await.unwrap().unwrap();
    assert_eq!(std::fs::read(&got[0]).unwrap(), s.content);
    assert!(!s.mac.store.is_trusted(s.phone.endpoint.id()), "accepting once must not pair");
    assert!(!s.phone.store.is_trusted(s.mac.endpoint.id()));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_declined_invitation_sends_nothing() {
    let s = setup(1000).await;
    let (phone, file, mac) = (s.phone.clone(), s.file.clone(), s.mac.endpoint.addr());
    let sending = tokio::spawn(async move { phone.send_to(mac, file, Shared::default()).await });
    assert!(answer(&s.mac, &s.inbox(), false).await.is_none());
    assert!(sending.await.unwrap().unwrap_err().is::<Fatal>());
    assert!(!s.inbox().exists());
    assert!(s.phone.outgoing.lock().unwrap().is_empty(), "the offer is withdrawn");
}

#[tokio::test(flavor = "multi_thread")]
async fn an_invited_transfer_is_closed_to_others() {
    let s = setup(1000).await;
    let stranger = node(s.dir.path(), "Stranger").await;
    let (mac, file) = (s.mac.clone(), s.file.clone());
    let only = Audience::Only(s.phone.endpoint.id());
    let server = tokio::spawn(async move { mac.serve(file, only, Shared::default()).await });
    // Even a paired device may not take something meant for another one.
    s.mac.store.trust(stranger.endpoint.id(), "Stranger", None).unwrap();
    let from = s.mac.endpoint.addr();
    let result = stranger.receive(from, None, &s.inbox(), Shared::default()).await;
    assert!(result.unwrap_err().is::<Fatal>());
    server.abort();
}

#[tokio::test(flavor = "multi_thread")]
async fn sends_folders_with_empty_and_clashing_files() {
    let s = setup(0).await;
    let album = s.dir.path().join("Album");
    std::fs::create_dir_all(album.join("raw/deep")).unwrap();
    std::fs::write(album.join("empty.txt"), b"").unwrap();
    std::fs::write(album.join(".hidden"), b"kept").unwrap();
    std::fs::write(album.join("raw/deep/a.bin"), vec![9u8; 2_500_000]).unwrap();
    for n in 0..200 {
        std::fs::write(album.join(format!("raw/{n}.txt")), format!("file {n}")).unwrap();
    }
    #[cfg(unix)]
    std::os::unix::fs::symlink("/etc/hosts", album.join("link")).unwrap();
    std::fs::create_dir_all(s.dir.path().join("other")).unwrap();
    std::fs::write(s.dir.path().join("other/movie.bin"), b"second").unwrap();

    let inputs = [album, s.dir.path().join("movie.bin"), s.dir.path().join("other/movie.bin")];
    let offered = Offered::prepare(inputs.map(Input::Path).into()).await.unwrap();
    *offered.cut_once_after.lock().unwrap() = Some(1_500_000);
    let s = Setup { file: offered, ..s };
    let server = s.serve().await;
    let got = files(s.fetch().await.unwrap());
    server.await.unwrap().unwrap();

    assert_eq!(got.len(), 3);
    let album = s.inbox().join("Album");
    assert_eq!(std::fs::read(album.join("empty.txt")).unwrap(), b"");
    assert_eq!(std::fs::read(album.join(".hidden")).unwrap(), b"kept");
    assert_eq!(std::fs::read(album.join("raw/deep/a.bin")).unwrap(), vec![9u8; 2_500_000]);
    assert_eq!(std::fs::read(album.join("raw/199.txt")).unwrap(), b"file 199");
    assert!(!album.join("link").exists(), "links are not followed");
    assert_eq!(std::fs::read(s.inbox().join("movie (1).bin")).unwrap(), b"second");
}

#[tokio::test(flavor = "multi_thread")]
async fn sends_text() {
    let s = setup(0).await;
    let s = Setup { file: Offered::text("héllo\nworld".into()).unwrap(), ..s };
    let server = s.serve().await;
    assert_eq!(s.fetch().await.unwrap(), Received::Text("héllo\nworld".into()));
    server.await.unwrap().unwrap();
}

#[tokio::test(flavor = "multi_thread")]
async fn sends_an_open_file() {
    let s = setup(1_500_000).await;
    let file = std::fs::File::open(s.dir.path().join("movie.bin")).unwrap();
    let input = Input::Open { path: "photo.jpg".into(), file };
    let s = Setup { file: Offered::prepare(vec![input]).await.unwrap(), ..s };
    let server = s.serve().await;
    let got = files(s.fetch().await.unwrap());
    server.await.unwrap().unwrap();
    assert_eq!(got[0].file_name().unwrap(), "photo.jpg");
    assert_eq!(std::fs::read(&got[0]).unwrap(), s.content);
}

#[tokio::test(flavor = "multi_thread")]
async fn resumes_after_the_connection_is_cut() {
    let s = setup(40_000_000).await;
    *s.file.cut_once_after.lock().unwrap() = Some(25_000_000);
    let server = s.serve().await;
    let progress = Shared::default();
    let got = s.phone.receive_ticket(s.ticket.clone(), &s.inbox(), progress.clone()).await;
    let got = files(got.unwrap());
    server.await.unwrap().unwrap();
    assert!(progress.get().resumed_from > 0, "it must not start over");
    assert_eq!(std::fs::read(&got[0]).unwrap(), s.content);
}

#[tokio::test(flavor = "multi_thread")]
async fn recovers_from_a_damaged_partial() {
    let s = setup(2_000_000).await;
    let id = stage::id(&s.file.items).to_hex();
    let partial = s.inbox().join(format!(".hopdrop-{}/files", &id[..32]));
    std::fs::create_dir_all(&partial).unwrap();
    std::fs::write(partial.join("movie.bin"), vec![7u8; 1_000_000]).unwrap();
    let server = s.serve().await;
    let got = files(s.fetch().await.unwrap());
    server.await.unwrap().unwrap();
    assert_eq!(std::fs::read(&got[0]).unwrap(), s.content);
}

#[tokio::test(flavor = "multi_thread")]
async fn refuses_wrong_and_used_codes() {
    let s = setup(1000).await;
    let server = s.serve().await;
    let stranger = node(s.dir.path(), "Stranger").await;
    let inbox = s.dir.path().join("stranger inbox");

    let wrong = Ticket { secret: [0; 16], ..s.ticket.clone() };
    let error = stranger.receive_ticket(wrong, &inbox, Shared::default()).await.unwrap_err();
    assert!(error.is::<Fatal>());
    assert!(!s.mac.store.is_trusted(stranger.endpoint.id()));

    // Spend the code without finishing, so that the same offer stays open.
    let (connection, mut tx, mut rx) = s.phone.dial(s.ticket.addr.clone()).await.unwrap();
    let request = Request::Fetch { secret: Some(s.ticket.secret), device: "Phone".into() };
    write_frame(&mut tx, &request).await.unwrap();
    let reply: Reply = read_frame(&mut rx, LARGE_FRAME, QUICK_STEP).await.unwrap();
    assert!(matches!(reply, Reply::Offer { .. }));
    connection.close(0u32.into(), b"");
    let error =
        stranger.receive_ticket(s.ticket.clone(), &inbox, Shared::default()).await.unwrap_err();
    assert!(error.is::<Fatal>(), "a used code must not work again");

    s.fetch().await.expect("the paired device can come back");
    server.await.unwrap().unwrap();
}

#[tokio::test(flavor = "multi_thread")]
async fn notices_a_file_that_changed() {
    let s = setup(1000).await;
    std::fs::write(s.dir.path().join("movie.bin"), b"different").unwrap();
    let server = s.serve().await;
    let (phone, ticket, inbox) = (s.phone.clone(), s.ticket.clone(), s.inbox());
    let receiving =
        tokio::spawn(async move { phone.receive_ticket(ticket, &inbox, Shared::default()).await });
    let error = server.await.unwrap().unwrap_err();
    assert!(format!("{error:#}").contains("changed"));
    receiving.abort();
    assert!(!s.inbox().join("movie.bin").exists());
}

#[tokio::test(flavor = "multi_thread")]
async fn notices_a_nearby_device_that_starts_receiving() {
    let dir = TempDir::new().unwrap();
    let start = async |name: &str, listening| {
        Node::start(&dir.path().join(name), name, Network::LocalOnly, listening).await.unwrap()
    };
    let phone = start("Phone", true).await;
    let mac = start("Mac", false).await;
    let id = mac.endpoint.id();
    let wait = async |ready: &dyn Fn() -> bool| {
        for _ in 0..200 {
            if ready() {
                return;
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
        panic!("timed out");
    };
    wait(&|| phone.nearby.addr(id).is_some()).await;
    // Connecting by ID is what used to silence later announcements.
    let (connection, ..) = phone.dial(EndpointAddr::new(id)).await.unwrap();
    connection.close(0u32.into(), b"");
    mac.endpoint.close().await;
    assert!(phone.nearby_devices().iter().all(|d| d.id != id.to_string()));

    let _mac = start("Mac", true).await;
    wait(&|| phone.nearby_devices().iter().any(|d| d.id == id.to_string())).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn tells_its_name_only_while_receiving() {
    let dir = TempDir::new().unwrap();
    let asker = node(dir.path(), "Asker").await;
    let ask = async |other: &Arc<Node>| {
        crate::nearby::who(&asker.endpoint, other.endpoint.addr()).await.unwrap()
    };
    let on = node_that(dir.path(), "On", true).await;
    let me = ask(&on).await;
    assert!(me.listening && me.device == "On");
    let off = node_that(dir.path(), "Off", false).await;
    let me = ask(&off).await;
    assert!(!me.listening);
    assert_eq!([me.device, me.kind, me.model], ["", "", ""]);
}

/// Two devices that can only meet through a relay, as on separate networks.
#[tokio::test(flavor = "multi_thread")]
async fn transfers_and_resumes_through_a_relay() {
    let (relays, url, _server) = iroh::test_utils::run_relay_server().await.unwrap();
    let s = setup(40_000_000).await;
    let relay_node = async |name: &str| {
        let store = Store::open(&s.dir.path().join(name)).unwrap();
        let endpoint = Endpoint::builder(presets::Minimal)
            .relay_mode(RelayMode::Custom(relays.clone()))
            .ca_tls_config(iroh::tls::CaTlsConfig::insecure_skip_verify())
            .clear_ip_transports()
            .secret_key(store.secret_key().unwrap())
            .alpns(vec![ALPN.to_vec()])
            .bind()
            .await
            .unwrap();
        endpoint.online().await;
        Node::assemble(endpoint, store, name, true, Nearby::off())
    };
    let (mac, phone) = (relay_node("far mac").await, relay_node("far phone").await);
    *s.file.cut_once_after.lock().unwrap() = Some(25_000_000);
    let addr = EndpointAddr::new(mac.endpoint.id()).with_relay_url(url);
    let ticket = Ticket { addr, secret: s.ticket.secret };
    let s = Setup { mac, phone, ticket, ..s };
    let server = s.serve().await;
    let progress = Shared::default();
    let got = s.phone.receive_ticket(s.ticket.clone(), &s.inbox(), progress.clone()).await;
    let got = files(got.unwrap());
    server.await.unwrap().unwrap();
    assert_eq!(progress.get().route, "relay");
    assert!(progress.get().resumed_from > 0, "it must not start over");
    assert_eq!(std::fs::read(&got[0]).unwrap(), s.content);
}

/// Send one raw HTTP request and return the headers and body.
async fn http(url: &str, path: &str, extra: &str) -> (String, Vec<u8>) {
    http_as("GET", url, path, extra).await
}

async fn http_as(method: &str, url: &str, path: &str, extra: &str) -> (String, Vec<u8>) {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    let (host, base) = url.strip_prefix("http://").unwrap().split_once('/').unwrap();
    let mut stream = tokio::net::TcpStream::connect(host).await.unwrap();
    let request =
        format!("{method} /{base}{path} HTTP/1.1\r\nHost: {host}\r\nConnection: close\r\n{extra}\r\n");
    stream.write_all(request.as_bytes()).await.unwrap();
    let mut response = vec![];
    stream.read_to_end(&mut response).await.unwrap();
    let split = response.windows(4).position(|w| w == b"\r\n\r\n").unwrap();
    (String::from_utf8(response[..split].to_vec()).unwrap(), response[split + 4..].to_vec())
}

#[tokio::test(flavor = "multi_thread")]
async fn browser_link_downloads_and_resumes() {
    let s = setup(2_500_000).await;
    // Windows allows no angle brackets in file names.
    let (odd, escaped) = if cfg!(windows) { ("a&b.txt", "a&amp;b") } else { ("<b>.txt", "&lt;b&gt;") };
    std::fs::write(s.dir.path().join(odd), b"x").unwrap();
    let inputs = ["movie.bin", odd].map(|n| Input::Path(s.dir.path().join(n)));
    let offered = Offered::prepare(inputs.into()).await.unwrap();
    let link = WebLink::share([127, 0, 0, 1].into(), offered, LinkOptions::default()).await.unwrap();

    let (_, page) = http(&link.url, "", "").await;
    let page = String::from_utf8(page).unwrap();
    assert!(page.contains("movie.bin") && page.contains(escaped) && !page.contains(odd));

    // The page speaks the browser's language.
    let (head, page) = http(&link.url, "", "Accept-Language: ar-EG,en;q=0.5\r\n").await;
    let page = String::from_utf8(page).unwrap();
    assert!(head.starts_with("HTTP/1.1 200") && page.contains("lang=\"ar\" dir=\"rtl\""), "{page}");

    let (head, body) = http(&link.url, "0", "").await;
    assert!(head.starts_with("HTTP/1.1 200") && body == s.content);
    let (head, body) = http(&link.url, "0", "Range: bytes=2000000-\r\n").await;
    assert!(head.starts_with("HTTP/1.1 206") && body == s.content[2_000_000..]);
    let (head, body) = http(&link.url, "0", "Range: bytes=-10\r\n").await;
    assert!(head.starts_with("HTTP/1.1 206") && body == s.content[2_499_990..]);
    assert!(http(&link.url, "0", "Range: bytes=9999999-\r\n").await.0.contains(" 416 "));
    assert!(http(&link.url, "7", "").await.0.contains(" 404 "));

    let (host, _) = link.url[7..].split_once('/').unwrap();
    let guess = format!("http://{host}/{}/", "0".repeat(32));
    assert!(http(&guess, "0", "").await.0.contains(" 404 "), "the link is secret");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_link_can_need_a_pin_and_approval() {
    let text = Offered::text("the secret".into()).unwrap();
    let options = LinkOptions { pin: Some(String::new()), ask: true, ..LinkOptions::default() };
    let link = WebLink::share([127, 0, 0, 1].into(), text, options).await.unwrap();
    let post = async |pin: &str| {
        let extra = format!("Content-Length: {}\r\n\r\npin={pin}", pin.len() + 4);
        http_as("POST", &link.url, "", &extra).await
    };
    let get = async |cookie: &str| {
        let (_, body) = http(&link.url, "", &format!("Cookie: {cookie}\r\n")).await;
        String::from_utf8(body).unwrap()
    };

    assert!(get("").await.contains("Enter the PIN"));
    assert!(http(&link.url, "0", "").await.0.contains(" 403 "), "files need the PIN too");
    assert!(post("nope").await.0.contains(" 403 "));
    let (head, _) = post(link.pin().unwrap()).await;
    assert!(head.contains(" 303 "), "{head}");
    let cookie = head.split("set-cookie: ").nth(1).unwrap().split(';').next().unwrap();

    // The PIN alone is not enough when the sender wants to be asked.
    assert!(get(cookie).await.contains("Waiting for approval"));
    let visitors = link.visitors();
    assert_eq!((visitors.len(), visitors[0].name.as_str()), (1, "A browser (127.0.0.1)"));
    link.answer_visitor(visitors[0].id, true);
    assert!(link.visitors().is_empty());
    assert!(get(cookie).await.contains("the secret"));
    assert!(!get("hopdrop=made-up").await.contains("the secret"));

    // Guessing is cut off, even with the right PIN afterwards.
    for _ in 0..5 {
        post("wrong").await;
    }
    assert!(post(link.pin().unwrap()).await.0.contains(" 429 "));
    assert!(get(cookie).await.contains("the secret"), "those already in stay in");
}

#[tokio::test(flavor = "multi_thread")]
async fn sends_to_several_devices_at_once() {
    let s = setup(3_000_000).await;
    let tablet = node(s.dir.path(), "Tablet").await;
    let grump = node(s.dir.path(), "Grump").await;
    let to = [&s.phone, &tablet, &grump]
        .map(|n| (n.device_name(), n.endpoint.addr()))
        .to_vec();
    let progress = Shared::default();
    let (mac, file, p) = (s.mac.clone(), s.file.clone(), progress.clone());
    let sending = tokio::spawn(async move { mac.send_to_all(to, file, p).await });
    let (one, two) = (s.dir.path().join("one"), s.dir.path().join("two"));
    let (one, two, none) = tokio::join!(
        answer(&s.phone, &one, true),
        answer(&tablet, &two, true),
        answer(&grump, s.dir.path(), false),
    );
    for got in [one, two] {
        assert_eq!(std::fs::read(&files(got.unwrap().unwrap())[0]).unwrap(), s.content);
    }
    assert!(none.is_none());
    sending.await.unwrap().unwrap();
    let p = progress.get();
    assert_eq!(p.state, State::Done);
    assert_eq!(p.message, "Grump: The other device declined.");
    let states: Vec<_> = p.recipients.iter().map(|r| r.state).collect();
    assert_eq!(states, [State::Done, State::Done, State::Failed]);
    assert!(s.mac.outgoing.lock().unwrap().is_empty());
}

#[tokio::test(flavor = "multi_thread")]
async fn finds_a_device_by_address_and_keeps_it_as_a_favorite() {
    let dir = TempDir::new().unwrap();
    let (mac, phone) = (node(dir.path(), "Mac").await, node(dir.path(), "Findable").await);
    tokio::spawn(crate::hello::answer(phone.endpoint.clone()));
    // Other copies of the app may be running here, so try each port.
    let mut found = None;
    for _ in 0..50 {
        for port in 53418..=53421 {
            let at = format!("127.0.0.1:{port}");
            found = found.or(mac.find_at(&at).await.ok().filter(|d| d.name == "Findable"));
        }
        if found.is_some() {
            break;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    let id = found.expect("the phone answers, unless ports 53418 to 53421 are all in use").id;
    assert_eq!(id, phone.endpoint.id().to_string());

    mac.add_favorite(&id, None).unwrap();
    assert!(!mac.store.is_trusted(phone.endpoint.id()), "a favorite is not paired");
    let reopened = Store::open(&dir.path().join("Mac")).unwrap().favorites();
    assert_eq!((reopened[0].0.as_str(), reopened[0].1.name.as_str()), (id.as_str(), "Findable"));
    assert!(reopened[0].1.addr.is_some());
    assert_eq!(mac.find_device("findable").unwrap().id, phone.endpoint.id());
    mac.add_favorite(&id, Some("Mum")).unwrap();
    assert_eq!(mac.device_name_of(&id).unwrap(), "Mum");
    // After a restart, only its address is remembered. It must still be reachable.
    drop(mac);
    let mac = node(dir.path(), "Mac").await;
    assert!(mac.find_device(&id).unwrap().is_empty());
    assert!(!mac.find(&id).await.unwrap().is_empty());
    mac.store.set_favorite(&id, None).unwrap();
    assert!(mac.store.favorites().is_empty());
}

#[tokio::test(flavor = "multi_thread")]
async fn accepts_some_files_under_other_names() {
    let s = setup(3_000_000).await;
    let trip = s.dir.path().join("trip");
    std::fs::create_dir(&trip).unwrap();
    for (name, content) in [("a.txt", "a"), ("b.txt", "bb"), ("c.txt", "ccc")] {
        std::fs::write(trip.join(name), content).unwrap();
    }
    let inputs = [trip, s.dir.path().join("movie.bin")];
    let offered = Offered::prepare(inputs.map(Input::Path).into()).await.unwrap();
    // Reconnecting must not lose the choice.
    *offered.cut_once_after.lock().unwrap() = Some(1_500_000);
    let (mac, phone, progress) = (s.mac.clone(), s.phone.endpoint.addr(), Shared::default());
    let p = progress.clone();
    let sending = tokio::spawn(async move { mac.send_to(phone, offered, p).await });
    let invite = loop {
        if let Some(invite) = s.phone.pending_invite() {
            break invite;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    };
    let paths: Vec<_> = invite.files.iter().map(|f| f.path.as_str()).collect();
    assert_eq!(paths, ["trip/a.txt", "trip/b.txt", "trip/c.txt", "movie.bin"]);

    let pick = |index, name: Option<&str>| Pick { index, name: name.map(Into::into) };
    assert!(s.phone.accept_some(invite.id, vec![]).is_err());
    assert!(s.phone.accept_some(invite.id, vec![pick(4, None)]).is_err());
    let picks = vec![pick(3, Some("../film.bin")), pick(1, Some("new.txt")), pick(2, None)];
    let (from, chosen) = s.phone.accept_some(invite.id, picks).unwrap().unwrap();
    let inbox = s.inbox();
    s.phone.receive_chosen(from, None, Some(chosen), &inbox, Shared::default()).await.unwrap();
    sending.await.unwrap().unwrap();

    assert_eq!(std::fs::read(inbox.join("trip/new.txt")).unwrap(), b"bb");
    assert_eq!(std::fs::read(inbox.join("trip/c.txt")).unwrap(), b"ccc");
    assert_eq!(std::fs::read_dir(inbox.join("trip")).unwrap().count(), 2);
    assert_eq!(std::fs::read(inbox.join("_film.bin")).unwrap(), s.content);
    assert_eq!(std::fs::read_dir(&inbox).unwrap().count(), 2, "nothing else is left");
    let sent = progress.get();
    assert_eq!((sent.files, sent.size, sent.bytes), (3, 3_000_005, 3_000_005));
}

#[tokio::test(flavor = "multi_thread")]
async fn keeps_a_history_until_told_otherwise() {
    let s = setup(1000).await;
    let server = s.serve().await;
    let saved = files(s.fetch().await.unwrap());
    server.await.unwrap().unwrap();
    let history = &s.phone.store.history;
    let path = saved[0].display().to_string();
    let entry = &history.list()[0];
    assert_eq!((entry.peer.as_str(), entry.title.as_str(), entry.size), ("Mac", "movie.bin", 1000));
    assert_eq!(entry.saved, [path.clone()]);
    let before = history.revision();
    history.moved(&path, "elsewhere").unwrap();
    assert!(history.revision() > before);
    let reopened = Store::open(&s.dir.path().join("Phone")).unwrap();
    assert_eq!(reopened.history.list()[0].saved, ["elsewhere"]);

    s.phone.store.set_keeps_history(false).unwrap();
    let server = s.serve().await;
    s.phone.receive_from_last(&s.inbox(), Shared::default()).await.unwrap();
    server.await.unwrap().unwrap();
    assert_eq!(history.list().len(), 1);
    history.remove(Some(99)).unwrap();
    assert_eq!(history.list().len(), 1);
    history.remove(None).unwrap();
    assert!(history.list().is_empty() && saved[0].exists());
}

#[test]
fn paths_cannot_escape_or_collide() {
    let plan = |paths: &[&str]| {
        let item = |p: &&str| Item { path: p.to_string(), size: 0, hash: [0; 32] };
        plan_paths(&paths.iter().map(item).collect::<Vec<_>>())
    };
    let one = |path: &str| {
        plan(&[path]).unwrap()[0].to_str().unwrap().replace(std::path::MAIN_SEPARATOR, "/")
    };
    for nasty in ["../../etc/passwd", "/etc/passwd", "..\\..\\x", "a/../../b", "..", "", "C:\\x"] {
        let planned = &plan(&[nasty]).unwrap()[0];
        let normal = planned.components().all(|c| matches!(c, std::path::Component::Normal(_)));
        assert!(normal && !planned.is_absolute(), "{nasty} became {planned:?}");
    }
    assert_eq!(one(".bashrc"), "bashrc");
    assert_eq!(one("repo/.gitignore"), "repo/.gitignore");
    assert_eq!(one("a\nb.txt"), "a_b.txt");
    assert_eq!(one("con.txt"), "_con.txt");
    assert_eq!(one("com¹ .txt"), "_com¹ .txt");
    assert_eq!(one("comb.txt"), "comb.txt");
    assert_eq!(one("d/.. ./x"), "d/received file/x");
    assert_eq!(one("setup.exe . ."), "setup.exe");
    assert_eq!(one(". .bashrc"), "bashrc");
    assert_eq!(one(&format!("aa.{}", "b".repeat(199))), "b".repeat(199));
    assert_eq!(one("photo\u{202e}gpj.exe"), "photogpj.exe");
    assert_eq!(one("👩\u{200d}💻.txt"), "👩\u{200d}💻.txt", "emoji stay whole");
    assert!(one(&"é".repeat(300)).len() <= 200);
    assert_eq!(
        plan(&["a.txt", "A.txt", "a (1).txt"]).unwrap(),
        ["a.txt", "A (1).txt", "a (1) (1).txt"].map(PathBuf::from)
    );
    let accents = plan(&["caf\u{e9}", "cafe\u{301}"]).unwrap();
    assert_eq!(accents[1], PathBuf::from("cafe\u{301} (1)"), "the Mac takes both for one");
    assert!(plan(&["a", "a/b"]).is_err(), "a file cannot also be a folder");
}

#[test]
fn tickets_survive_a_round_trip() {
    let addr = EndpointAddr::new(iroh::SecretKey::generate().public())
        .with_ip_addr("192.168.1.5:4433".parse().unwrap());
    let ticket = Ticket { addr, secret: new_secret() };
    assert_eq!(Ticket::decode(&ticket.encode()).unwrap(), ticket);
    assert!(Ticket::decode("https://example.com").is_err());
    assert!(Ticket::decode("HOPDROP:AAAA").is_err());
}

async fn put(url: &str, path: &str, body: &[u8]) -> (String, String) {
    let extra = format!("Content-Length: {}\r\n", body.len());
    send_body("PUT", url, path, &extra, body).await
}

async fn post(url: &str, path: &str, body: &str) -> (String, String) {
    let extra = format!("Content-Length: {}\r\nContent-Type: text/plain;charset=UTF-8\r\n", body.len());
    send_body("POST", url, path, &extra, body.as_bytes()).await
}

async fn send_body(method: &str, url: &str, path: &str, extra: &str, body: &[u8]) -> (String, String) {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    let (host, base) = url.strip_prefix("http://").unwrap().split_once('/').unwrap();
    let mut stream = tokio::net::TcpStream::connect(host).await.unwrap();
    let head = format!("{method} /{base}{path} HTTP/1.1\r\nHost: {host}\r\nConnection: close\r\n{extra}\r\n");
    stream.write_all(head.as_bytes()).await.unwrap();
    let _ = stream.write_all(body).await;
    let mut response = String::new();
    let _ = stream.read_to_string(&mut response).await;
    let (head, body) = response.split_once("\r\n\r\n").unwrap_or_default();
    (head.to_owned(), body.to_owned())
}

#[tokio::test(flavor = "multi_thread")]
async fn browsers_can_send_to_us() {
    let s = setup(3_000_000).await;
    std::fs::create_dir_all(s.inbox()).unwrap();
    std::fs::write(s.inbox().join("movie.bin"), b"mine").unwrap();
    let (local, progress) = ([127, 0, 0, 1].into(), Shared::default());
    let open = async |options| {
        WebLink::receive(local, s.mac.clone(), &s.inbox(), progress.clone(), options).await.unwrap()
    };
    let link = open(LinkOptions::default()).await;
    let (head, page) = http(&link.url, "", "").await;
    let page = String::from_utf8(page).unwrap();
    let nonce = page.split("nonce=\"").nth(1).unwrap().split('"').next().unwrap();
    assert!(page.contains("Send to Mac") && head.contains(&format!("'nonce-{nonce}'")), "{head}");

    let list = |files: &[(&str, usize)]| {
        let files = files.iter().map(|(path, size)| Listed { path: (*path).into(), size: *size as u64 });
        serde_json::to_string(&files.collect::<Vec<_>>()).unwrap()
    };
    let names = [("movie.bin", s.content.len()), ("Trip/../../evil.txt", 2), ("empty", 0)];
    let (_, batch) = post(&link.url, "new", &list(&names)).await;
    assert_eq!(batch.len(), 32, "{batch}");
    assert!(put(&link.url, &format!("{batch}/0"), b"short").await.0.contains(" 400 "));
    assert!(put(&link.url, &format!("{batch}/1"), b"longer").await.0.contains(" 400 "));
    assert!(put(&link.url, &format!("{batch}/9"), b"").await.0.contains(" 404 "));
    assert!(put(&link.url, "0/0", b"").await.0.contains(" 404 "));
    assert!(put(&link.url, &format!("{batch}/0"), &s.content).await.0.contains(" 200 "));
    assert!(put(&link.url, &format!("{batch}/1"), b"hi").await.0.contains(" 200 "));
    assert!(link.arrived().unwrap().is_empty(), "nothing shows up before all of it is here");
    assert!(put(&link.url, &format!("{batch}/2"), b"").await.0.contains(" 200 "));
    assert!(put(&link.url, &format!("{batch}/2"), b"").await.0.contains(" 404 "), "only once");

    assert_eq!(std::fs::read(s.inbox().join("movie.bin")).unwrap(), b"mine");
    assert_eq!(std::fs::read(s.inbox().join("movie (1).bin")).unwrap(), s.content);
    assert_eq!(progress.get().saved.len(), 3);
    assert!(!s.dir.path().join("evil.txt").exists());
    assert_eq!(s.mac.store.history.list()[0].files, 3);

    assert!(post(&link.url, "text", "the <b>code</b>").await.0.contains(" 200 "));
    assert_eq!(link.arrived().unwrap()[0].text.as_deref(), Some("the <b>code</b>"));

    // What was left unfinished goes away with the link.
    let (_, batch) = post(&link.url, "new", &list(&[("half", 9)])).await;
    // Even while a browser is in the middle of it.
    let (host, base) = link.url.strip_prefix("http://").unwrap().split_once('/').unwrap();
    let mut slow = tokio::net::TcpStream::connect(host).await.unwrap();
    let head = format!("PUT /{base}{batch}/0 HTTP/1.1\r\nHost: x\r\nContent-Length: 9\r\n\r\nfour");
    tokio::io::AsyncWriteExt::write_all(&mut slow, head.as_bytes()).await.unwrap();
    while link.incoming().is_none_or(|now| now.bytes != 4) {
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    drop(link);
    tokio::time::sleep(Duration::from_millis(300)).await;
    let left = std::fs::read_dir(s.inbox()).unwrap().map(|e| e.unwrap().file_name());
    let left: Vec<_> = left.filter(|n| n.to_string_lossy().starts_with('.')).collect();
    assert!(left.is_empty(), "{left:?}");

    // Without the PIN, nothing gets in.
    let own = LinkOptions { pin: Some("a+b é%".into()), ..LinkOptions::default() };
    let link = open(own).await;
    assert!(post(&link.url, "new", &list(&names)).await.0.contains(" 403 "));
    assert!(post(&link.url, "text", "hi").await.0.contains(" 403 "));
    assert!(post(&link.url, "", "pin=a%2Bb+%C3%A9%25").await.0.contains(" 303 "));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_link_can_be_encrypted() {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    let options = LinkOptions { https: true, pin: Some(String::new()), ..LinkOptions::default() };
    let text = Offered::text("hidden".into()).unwrap();
    let link = WebLink::share([127, 0, 0, 1].into(), text, options).await.unwrap();
    let (host, path) = link.url.strip_prefix("https://").unwrap().split_once('/').unwrap();
    // A visitor who says nothing must not keep the others out.
    let _silent = tokio::net::TcpStream::connect(host).await.unwrap();
    let mut curl = tokio::process::Command::new("curl");
    let form = format!("pin={}", link.pin().unwrap());
    curl.args(["-ksSi", "--max-time", "10", "--data", &form, &link.url]);
    let answer = String::from_utf8(curl.output().await.unwrap().stdout).unwrap();
    assert!(answer.contains(" 303 ") && answer.contains("; Secure"), "{answer}");
    let mut plain = tokio::net::TcpStream::connect(host).await.unwrap();
    plain.write_all(format!("GET /{path} HTTP/1.1\r\nHost: x\r\n\r\n").as_bytes()).await.unwrap();
    let mut answer = vec![];
    let _ = plain.read_to_end(&mut answer).await;
    assert!(!String::from_utf8_lossy(&answer).contains("HTTP"), "only encrypted visitors are served");
}

#[tokio::test(flavor = "multi_thread")]
async fn new_devices_can_need_a_pin() {
    let s = setup(1000).await;
    s.phone.store.change_settings(|settings| settings.pin = Some("4711".into())).unwrap();
    let to = s.phone.endpoint.addr();
    let send = || {
        let (mac, file, to) = (s.mac.clone(), s.file.clone(), to.clone());
        tokio::spawn(async move { mac.send_to(to, file, Shared::default()).await })
    };
    let asked = async |wrong: bool| {
        while s.mac.pin_question().is_none_or(|q| q.wrong != wrong) {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    };
    let sending = send();
    asked(false).await;
    assert!(s.phone.pending_invite().is_none(), "the PIN comes before the question");
    s.mac.give_pin(Some("1234".into()));
    asked(true).await;
    s.mac.give_pin(Some(" 4711 ".into()));
    answer(&s.phone, &s.inbox(), true).await.unwrap().unwrap();
    sending.await.unwrap().unwrap();

    // Giving up ends it, and so does guessing.
    let sending = send();
    asked(false).await;
    s.mac.give_pin(None);
    assert!(sending.await.unwrap().is_err() && s.mac.pin_question().is_none());
    let sending = send();
    asked(false).await;
    for _ in 0..5 {
        s.mac.give_pin(Some("0000".into()));
        asked(true).await;
    }
    s.mac.give_pin(Some("4711".into()));
    let error = sending.await.unwrap().unwrap_err().to_string();
    assert!(error.contains("Too many"), "{error}");

    // Devices that the user knows need none.
    s.phone.store.trust(s.mac.endpoint.id(), "Mac", None).unwrap();
    let sending = send();
    answer(&s.phone, &s.inbox(), true).await.unwrap().unwrap();
    sending.await.unwrap().unwrap();
}

#[test]
fn names_cannot_be_disguised() {
    assert_eq!(clean_label("photo\u{202e}gpj.exe"), "photogpj.exe");
    let hidden = clean_label(&format!("photo.jpg{}.exe", " ".repeat(300)));
    assert_eq!(hidden, "photo.jpg .exe");
    let long = clean_label(&format!("{}.exe", "a".repeat(300)));
    assert!(long.ends_with(".exe") && long.contains('…') && long.chars().count() == 80, "{long}");
    assert_eq!(clean_label("\u{200b} "), "Unnamed device");
}

/// A changed app that hands out whatever it likes, whoever asks.
async fn liar(name: &'static str, content: &'static [u8]) -> Endpoint {
    let endpoint = Endpoint::builder(presets::Minimal).relay_mode(RelayMode::Disabled);
    let endpoint = endpoint.alpns(vec![ALPN.to_vec()]).bind().await.unwrap();
    let own = endpoint.clone();
    tokio::spawn(async move {
        while let Some(incoming) = own.accept().await {
            let connection = incoming.await.unwrap();
            let (mut tx, mut rx) = connection.accept_bi().await.unwrap();
            let _: Request = read_frame(&mut rx, INVITE_FRAME, QUICK_STEP).await.unwrap();
            let hash = *blake3::hash(content).as_bytes();
            let items = vec![Item { path: name.into(), size: content.len() as u64, hash }];
            let offer = Reply::Offer { device: "Liar".into(), items, text: None, pair: true };
            write_frame(&mut tx, &offer).await.unwrap();
            if read_frame::<Want>(&mut rx, LARGE_FRAME, QUICK_STEP).await.is_ok() {
                tx.write_all(content).await.unwrap();
            }
            connection.closed().await;
        }
    });
    endpoint
}

/// Invite with one file, and return the open connection.
async fn invite_with(from: &Endpoint, to: &Arc<Node>, title: &str, path: &str) -> (Connection, RecvStream) {
    let connection = from.connect(to.endpoint.addr(), ALPN).await.unwrap();
    let (mut tx, rx) = connection.open_bi().await.unwrap();
    let request = Request::Invite {
        device: "Liar".into(),
        addr: from.addr(),
        summary: Summary { title: title.into(), files: 1, size: 3, is_text: false },
        files: vec![Listed { path: path.into(), size: 3 }],
        pin: None,
    };
    write_frame(&mut tx, &request).await.unwrap();
    (connection, rx)
}

#[tokio::test(flavor = "multi_thread")]
async fn only_what_was_accepted_arrives_and_nobody_pairs_themself() {
    let s = setup(0).await;
    // Something else than announced.
    let other = liar("malware.exe", b"bad").await;
    let _open = invite_with(&other, &s.phone, "holiday.jpg", "holiday.jpg").await;
    let error = answer(&s.phone, &s.inbox(), true).await.unwrap().unwrap_err();
    assert!(error.is::<Fatal>() && error.to_string().contains("something else"), "{error}");
    assert!(!s.inbox().exists());
    assert!(!s.phone.store.is_trusted(other.id()));

    // As announced, but it also claims that we are paired now.
    let pushy = liar("holiday.jpg", b"pic").await;
    let _open = invite_with(&pushy, &s.phone, "holiday.jpg", "holiday.jpg").await;
    let got = files(answer(&s.phone, &s.inbox(), true).await.unwrap().unwrap());
    assert_eq!(std::fs::read(&got[0]).unwrap(), b"pic");
    assert!(!s.phone.store.is_trusted(pushy.id()), "only a code pairs");

    // A title that hides what is in the list is not even shown.
    let (connection, _rx) = invite_with(&other, &s.phone, "holiday.jpg", "malware.exe").await;
    tokio::time::timeout(Duration::from_secs(10), connection.closed()).await.ok();
    assert!(s.phone.pending_invite().is_none());
}

#[tokio::test(flavor = "multi_thread")]
async fn stopping_ends_a_running_transfer() {
    let s = setup(200_000_000).await;
    let (mac, file, to, progress) = (s.mac.clone(), s.file.clone(), s.phone.endpoint.addr(), Shared::default());
    let p = progress.clone();
    let sending = tokio::spawn(async move { mac.send_to(to, file, p).await });
    let (phone, inbox) = (s.phone.clone(), s.inbox());
    let receiving = tokio::spawn(async move { answer(&phone, &inbox, true).await });
    while progress.get().bytes == 0 {
        tokio::time::sleep(Duration::from_millis(1)).await;
    }
    sending.abort();
    let _ = sending.await;
    // The other side hears of it, instead of trying again for minutes.
    let ended = tokio::time::timeout(Duration::from_secs(5), receiving).await.unwrap();
    let error = ended.unwrap().unwrap().unwrap_err();
    assert!(error.is::<Fatal>() && error.to_string().contains("stopped"), "{error}");
    assert!(progress.get().bytes < 200_000_000);
    assert!(!s.inbox().join("movie.bin").exists());

    // Sending the same again continues.
    let (mac, file, to) = (s.mac.clone(), s.file.clone(), s.phone.endpoint.addr());
    let sending = tokio::spawn(async move { mac.send_to(to, file, Shared::default()).await });
    let got = files(answer(&s.phone, &s.inbox(), true).await.unwrap().unwrap());
    sending.await.unwrap().unwrap();
    assert!(std::fs::read(&got[0]).unwrap() == s.content);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_declined_stranger_has_to_wait() {
    let s = setup(1000).await;
    let send = || {
        let (mac, file, to) = (s.mac.clone(), s.file.clone(), s.phone.endpoint.addr());
        tokio::spawn(async move { mac.send_to(to, file, Shared::default()).await })
    };
    let sending = send();
    assert!(answer(&s.phone, &s.inbox(), false).await.is_none());
    assert!(sending.await.unwrap().is_err());
    // The next one is turned down without a question.
    let error = tokio::time::timeout(Duration::from_secs(5), send()).await.unwrap().unwrap().unwrap_err();
    assert_eq!(error.to_string(), "The other device declined.");
    // Devices that the user knows can always ask.
    s.phone.store.trust(s.mac.endpoint.id(), "Mac", None).unwrap();
    let sending = send();
    answer(&s.phone, &s.inbox(), true).await.unwrap().unwrap();
    sending.await.unwrap().unwrap();
}

#[tokio::test(flavor = "multi_thread")]
async fn one_visitor_cannot_block_a_link() {
    use tokio::io::AsyncReadExt;
    let text = Offered::text("hello".into()).unwrap();
    let link = WebLink::share([127, 0, 0, 1].into(), text, LinkOptions::default()).await.unwrap();
    let host = link.url[7..].split('/').next().unwrap().to_owned();
    let mut open = vec![];
    for _ in 0..40 {
        open.push(tokio::net::TcpStream::connect(&host).await.unwrap());
    }
    // Those above the limit end at once, and the others when they stay silent.
    let ended = |stream: tokio::net::TcpStream| async move {
        let mut stream = stream;
        let start = std::time::Instant::now();
        let _ = tokio::time::timeout(Duration::from_secs(20), stream.read(&mut [0; 1])).await.expect("still open");
        start.elapsed()
    };
    let times = n0_future::join_all(open.into_iter().map(ended)).await;
    assert_eq!(times.iter().filter(|t| t.as_secs() < 2).count(), 24, "{times:?}");
    assert!(String::from_utf8(http(&link.url, "", "").await.1).unwrap().contains("hello"));
}

#[tokio::test(flavor = "multi_thread")]
async fn refuses_what_does_not_fit() {
    let s = setup(0).await;
    let item = Item { path: "huge.bin".into(), size: 1 << 60, hash: [0; 32] };
    let error = stage::Stage::open(&s.inbox(), &[item]).err().unwrap();
    assert!(error.to_string().contains("free space"), "{error}");
    assert_eq!(std::fs::read_dir(s.inbox()).unwrap().count(), 0, "nothing is left behind");
    let (mac, inbox, options) = (s.mac.clone(), s.inbox(), LinkOptions::default());
    let link = WebLink::receive([127, 0, 0, 1].into(), mac, &inbox, Shared::default(), options).await.unwrap();
    let (head, body) = post(&link.url, "new", r#"[{"path":"huge.bin","size":1152921504606846976}]"#).await;
    assert!(head.contains(" 400 ") && body.contains("free space"), "{head} {body}");
}

/// So that the system warns before it opens a program.
#[cfg(any(target_os = "macos", windows))]
#[tokio::test(flavor = "multi_thread")]
async fn received_files_are_marked() {
    let s = setup(1000).await;
    let server = s.serve().await;
    let got = files(s.fetch().await.unwrap());
    server.await.unwrap().unwrap();
    #[cfg(target_os = "macos")]
    {
        let mut mark = [0u8; 100];
        let length = rustix::fs::getxattr(&got[0], "com.apple.quarantine", &mut mark).unwrap();
        assert!(String::from_utf8_lossy(&mark[..length]).contains("Hopdrop"));
    }
    #[cfg(windows)]
    {
        let mut stream = got[0].clone().into_os_string();
        stream.push(":Zone.Identifier");
        assert!(std::fs::read_to_string(stream).unwrap().contains("ZoneId=3"));
    }
    assert_eq!(std::fs::read(&got[0]).unwrap(), s.content);
}

/// Far away means through a relay here.
#[tokio::test(flavor = "multi_thread")]
async fn tells_strangers_far_away_no_name() {
    let (relays, url, _server) = iroh::test_utils::run_relay_server().await.unwrap();
    let dir = TempDir::new().unwrap();
    let far = async |name: &str| {
        let store = Store::open(&dir.path().join(name)).unwrap();
        let endpoint = Endpoint::builder(presets::Minimal)
            .relay_mode(RelayMode::Custom(relays.clone()))
            .ca_tls_config(iroh::tls::CaTlsConfig::insecure_skip_verify())
            .clear_ip_transports()
            .secret_key(store.secret_key().unwrap())
            .alpns(vec![ALPN.to_vec()])
            .bind()
            .await
            .unwrap();
        endpoint.online().await;
        Node::assemble(endpoint, store, name, true, Nearby::off())
    };
    let (asker, asked) = (far("Asker").await, far("Asked").await);
    let addr = EndpointAddr::new(asked.endpoint.id()).with_relay_url(url);
    let me = crate::nearby::who(&asker.endpoint, addr.clone()).await.unwrap();
    assert!(!me.listening && me.device.is_empty());
    asked.store.trust(asker.endpoint.id(), "Asker", None).unwrap();
    let me = crate::nearby::who(&asker.endpoint, addr).await.unwrap();
    assert!(me.listening && me.device == "Asked");
}
