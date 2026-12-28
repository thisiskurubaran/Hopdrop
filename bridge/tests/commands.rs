//! Drives the bridge the way an app does. One test, because the bridge holds
//! one app per process.

use std::{os::fd::IntoRawFd, path::Path, time::Duration};

use hopdrop_core::{Audience, Input, Network, Node, Offered, Shared, Ticket, new_secret};
use serde_json::{Value, json};

fn call(command: Value) -> Result<Value, String> {
    let mut reply: Value = serde_json::from_str(&hopdrop::call(&command.to_string())).unwrap();
    match reply["error"].as_str() {
        Some(error) => Err(error.into()),
        None => Ok(reply["ok"].take()),
    }
}

async fn until(what: &str, ready: impl Fn(&Value) -> bool) -> Value {
    for _ in 0..300 {
        let status = tokio::task::spawn_blocking(|| call(json!({"do": "status"}))).await;
        let status = status.unwrap().unwrap();
        if ready(&status) {
            return status;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    panic!("timed out waiting for {what}");
}

/// Commands may block, like they do on an app's worker thread.
async fn run(command: Value) -> Result<Value, String> {
    tokio::task::spawn_blocking(move || call(command)).await.unwrap()
}

fn open(path: &Path) -> i32 {
    std::fs::File::open(path).unwrap().into_raw_fd()
}

#[tokio::test(flavor = "multi_thread")]
async fn an_app_can_do_everything() {
    let dir = tempfile::tempdir().unwrap();
    let at = |name: &str| dir.path().join(name);
    let done = |s: &Value| s["progress"]["state"] == "done";
    let content: Vec<u8> = (0..5_000_000u32).map(|n| (n % 251) as u8).collect();
    std::fs::write(at("big.bin"), &content).unwrap();

    assert!(run(json!({"do": "status"})).await.is_err(), "not started yet");
    assert!(run(json!({"do": "nonsense"})).await.is_err());
    // Start in local-only mode, so that the test needs no internet.
    hopdrop_core::Store::open(&at("app")).unwrap().set_local_only(true).unwrap();
    let start = json!({"do": "start", "data": at("app"), "folder": at("in"), "device": "App"});
    run(start.clone()).await.unwrap();
    run(start).await.unwrap();
    assert_eq!(until("status", |_| true).await["local_only"], true);
    let damaged = run(json!({"do": "receive", "code": "nonsense"})).await.unwrap_err();

    // Everything the app gets to show changes its language.
    let german = run(json!({"do": "words", "prefer": ["xx", "de-AT"]})).await.unwrap();
    assert_eq!((german["code"].as_str(), german["right_to_left"].as_bool()), (Some("de"), Some(false)));
    assert_eq!(german["words"]["cancel"], "Abbrechen");
    assert!(german["languages"].as_array().unwrap().len() > 30);
    let own = run(json!({"do": "receive", "code": "nonsense"})).await.unwrap_err();
    assert_ne!(own, damaged);
    let help = run(json!({"do": "help"})).await.unwrap().to_string();
    assert!(help.contains("Datenschutz") && !help.contains("Troubleshooting"), "{help}");
    run(json!({"do": "words", "prefer": ["en-GB"]})).await.unwrap();
    assert_eq!(run(json!({"do": "receive", "code": "nonsense"})).await.unwrap_err(), damaged);

    let other = Node::start(&at("other"), "Other", Network::LocalOnly, true).await.unwrap();

    // Receive by code, which pairs.
    let offered = Offered::prepare(vec![Input::Path(at("big.bin"))]).await.unwrap();
    let ticket = Ticket { addr: other.address().await, secret: new_secret() };
    let (node, to) = (other.clone(), Audience::Paired(ticket.secret));
    let sending = tokio::spawn(async move { node.serve(offered, to, Shared::default()).await });
    run(json!({"do": "receive", "code": ticket.encode()})).await.unwrap();
    until("receiving", done).await;
    sending.await.unwrap().unwrap();
    assert_eq!(std::fs::read(at("in/big.bin")).unwrap(), content);

    // Send an open file and a path to a nearby device.
    let id = other.endpoint.id().to_string();
    until("the other device nearby", |s| s["nearby"].to_string().contains(&id)).await;
    let files = json!([{"path": "Trip/a.bin", "fd": open(&at("big.bin"))}, {"path": at("big.bin")}]);
    run(json!({"do": "send", "target": id, "files": files, "text": ""})).await.unwrap();
    let invite = loop {
        if let Some(invite) = other.pending_invite() {
            break invite;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    };
    assert_eq!((invite.peer.as_str(), invite.paired), ("App", true));
    let (from, accepted) = other.answer_invite(invite.id, true).unwrap();
    other.receive_chosen(from, None, Some(accepted), &at("out"), Shared::default()).await.unwrap();
    until("sending", done).await;
    assert_eq!(std::fs::read(at("out/Trip/a.bin")).unwrap(), content);
    assert_eq!(std::fs::read(at("out/big.bin")).unwrap(), content);

    // Send files and text to several devices at once.
    let third = Node::start(&at("third"), "Third", Network::LocalOnly, true).await.unwrap();
    let third_id = third.endpoint.id().to_string();
    until("the third device nearby", |s| s["nearby"].to_string().contains(&third_id)).await;
    let files = json!([{"path": at("big.bin")}]);
    let to = json!([id, third_id]);
    run(json!({"do": "send", "targets": to, "files": files, "text": "a note"})).await.unwrap();
    for (node, folder) in [(&other, "all1"), (&third, "all2")] {
        let invite = loop {
            if let Some(invite) = node.pending_invite() {
                break invite;
            }
            tokio::time::sleep(Duration::from_millis(50)).await;
        };
        let (from, accepted) = node.answer_invite(invite.id, true).unwrap();
        node.receive_chosen(from, None, Some(accepted), &at(folder), Shared::default()).await.unwrap();
        assert_eq!(std::fs::read(at(folder).join("big.bin")).unwrap(), content);
        assert_eq!(std::fs::read(at(folder).join("Message.txt")).unwrap(), b"a note");
    }
    let sent = until("sending to both", done).await;
    assert_eq!(sent["progress"]["recipients"][1]["name"], "Third");
    assert!(!at("app").join("message.tmp").exists());

    // Keep a favorite under another name, and search again.
    run(json!({"do": "favorite", "id": id, "on": true, "name": "Mine"})).await.unwrap();
    let favorites = until("a favorite", |_| true).await["favorites"].clone();
    assert_eq!((&favorites[0]["id"], &favorites[0]["name"]), (&json!(id), &json!("Mine")));
    assert!(favorites[0]["kind"].is_string() && favorites[1].is_null());
    run(json!({"do": "favorite", "id": id, "on": false})).await.unwrap();
    assert_eq!(until("none", |_| true).await["favorites"], json!([]));
    run(json!({"do": "rescan"})).await.unwrap();
    until("the search to end", |s| s["scanning"] == false).await;
    assert!(run(json!({"do": "find", "address": "not a place"})).await.is_err());

    // Share a link that asks for a PIN.
    let share = json!({"do": "send", "target": "link", "files": [], "text": "x", "pin": true});
    run(share).await.unwrap();
    let shared = until("a link", |s| s["code"].as_str().unwrap().starts_with("http://")).await;
    assert_eq!(shared["link"]["pin"].as_str().unwrap().len(), 6);
    assert_eq!(shared["link"]["visitors"], json!([]));
    run(json!({"do": "cancel"})).await.unwrap();
    assert!(until("no link", |_| true).await["link"].is_null());

    // Choose the PIN, and encrypt.
    let share = json!({"do": "send", "target": "link", "files": [], "text": "x", "pin": "12", "https": true});
    run(share).await.unwrap();
    until("a refused PIN", |s| s["progress"]["state"] == "failed").await;
    let share = json!({"do": "send", "target": "link", "files": [], "text": "x", "pin": "abcd", "https": true});
    run(share).await.unwrap();
    let shared = until("a link", |s| s["code"].as_str().unwrap().starts_with("https://")).await;
    assert_eq!((&shared["link"]["pin"], &shared["link"]["secure"]), (&json!("abcd"), &json!(true)));
    assert!(shared["link"]["arrived"].is_null());

    // Receive through a link.
    run(json!({"do": "inbox"})).await.unwrap();
    let shared = until("a page", |s| s["code"].as_str().unwrap().starts_with("http://")).await;
    assert_eq!(shared["link"]["arrived"], json!([]));
    assert_eq!(shared["progress"]["state"], "waiting");
    run(json!({"do": "cancel"})).await.unwrap();

    // Be invited, and accept.
    let app = other.find_device("App").unwrap();
    let (node, text) = (other.clone(), Offered::text("hi".into()).unwrap());
    let sending = tokio::spawn(async move { node.send_to(app, text, Shared::default()).await });
    let status = until("an invitation", |s| !s["invite"].is_null()).await;
    run(json!({"do": "answer", "id": status["invite"]["id"], "accept": true})).await.unwrap();
    assert_eq!(until("text", done).await["progress"]["text"], "hi");
    sending.await.unwrap().unwrap();

    // Accept only one of two files, under another name, into another folder.
    std::fs::create_dir(at("chosen")).unwrap();
    assert!(run(json!({"do": "folder", "path": at("missing")})).await.is_err());
    run(json!({"do": "folder", "path": at("chosen")})).await.unwrap();
    std::fs::write(at("small.txt"), "small").unwrap();
    let both = async || {
        let inputs = [at("small.txt"), at("big.bin")].map(Input::Path);
        Offered::prepare(inputs.into()).await.unwrap()
    };
    let app = other.find_device("App").unwrap();
    let (node, offered, to) = (other.clone(), both().await, app.clone());
    let sending = tokio::spawn(async move { node.send_to(to, offered, Shared::default()).await });
    let status = until("an invitation", |s| !s["invite"].is_null()).await;
    assert_eq!(status["invite"]["files"][1]["path"], "big.bin");
    let picks = json!([{"index": 1, "name": "large.bin"}]);
    let answer = json!({"do": "answer", "id": status["invite"]["id"], "accept": true, "picks": picks});
    run(answer).await.unwrap();
    sending.await.unwrap().unwrap();
    until("one file", |s| done(s) && s["progress"]["files"] == 1).await;
    assert_eq!(std::fs::read(at("chosen/large.bin")).unwrap(), content);
    assert!(!at("chosen/small.txt").exists());

    // The history has it, and follows when the app moves the file.
    let from = at("chosen/large.bin");
    run(json!({"do": "moved", "from": from, "to": "photos"})).await.unwrap();
    let history = run(json!({"do": "history"})).await.unwrap();
    assert_eq!(history[0]["saved"], json!(["photos"]));
    assert_eq!(until("moved", |_| true).await["progress"]["saved"], json!(["photos"]));
    let texts = history.as_array().unwrap().iter().filter(|e| e["text"] == "hi").count();
    assert_eq!(texts, 1);

    // A known device needs no answer, if the user says so.
    run(json!({"do": "auto_accept", "on": true})).await.unwrap();
    other.send_to(app.clone(), both().await, Shared::default()).await.unwrap();
    until("both files", |s| done(s) && s["progress"]["files"] == 2).await;
    assert!(at("chosen/small.txt").exists());
    // A stranger still does.
    run(json!({"do": "folder", "path": null})).await.unwrap();
    let (node, text) = (third.clone(), Offered::text("psst".into()).unwrap());
    let to = third.find_device("App").unwrap();
    let sending = tokio::spawn(async move { node.send_to(to, text, Shared::default()).await });
    let status = until("a stranger", |s| !s["invite"].is_null()).await;
    assert_eq!(status["invite"]["peer"], "Third");
    run(json!({"do": "answer", "id": status["invite"]["id"], "accept": false})).await.unwrap();
    assert!(sending.await.unwrap().is_err());
    run(json!({"do": "auto_accept", "on": false})).await.unwrap();
    run(json!({"do": "forget_history", "id": null})).await.unwrap();
    assert_eq!(run(json!({"do": "history"})).await.unwrap(), json!([]));

    // Unless everyone may send.
    let set = async |key: &str, value: Value| run(json!({"do": "set", "key": key, "value": value})).await;
    set("accept_all", json!(true)).await.unwrap();
    let to = third.find_device("App").unwrap();
    let text = Offered::text("from anyone".into()).unwrap();
    third.send_to(to.clone(), text, Shared::default()).await.unwrap();
    until("a text", |s| s["progress"]["text"] == "from anyone").await;
    set("accept_all", json!(false)).await.unwrap();

    // A device asks us for its PIN.
    third.store.change_settings(|s| s.pin = Some("2468".into())).unwrap();
    run(json!({"do": "send", "target": third_id, "files": [], "text": "x"})).await.unwrap();
    let asked = until("a question", |s| !s["pin_question"].is_null()).await;
    assert_eq!(asked["pin_question"]["peer"], "Third");
    assert_eq!(asked["pin_question"]["wrong"], false);
    run(json!({"do": "pin", "pin": null})).await.unwrap();
    until("giving up", |s| s["progress"]["state"] == "failed").await;

    // Settings: checked, shown, and told to others.
    assert!(set("port", json!(80)).await.is_err() && set("port", json!(53418)).await.is_err());
    assert!(set("pin", json!("12")).await.is_err() && set("nonsense", json!(1)).await.is_err());
    set("pin", json!("")).await.unwrap();
    assert_eq!(until("a PIN", |_| true).await["pin"].as_str().unwrap().len(), 6);
    set("pin", Value::Null).await.unwrap();
    let port = std::net::UdpSocket::bind("0.0.0.0:0").unwrap().local_addr().unwrap().port();
    set("port", json!(port)).await.unwrap();
    assert_eq!(until("a port", |_| true).await["port"], json!(port));
    set("port", Value::Null).await.unwrap();
    set("kind", json!("laptop")).await.unwrap();
    set("name", json!("Renamed")).await.unwrap();
    let renamed = until("the new name", |_| true).await;
    assert_eq!((&renamed["device"], &renamed["kind"]), (&json!("Renamed"), &json!("laptop")));
    for _ in 0..200 {
        if other.find_device("Renamed").is_ok() {
            break;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    assert!(other.nearby_devices().iter().any(|d| d.name == "Renamed" && d.kind == "laptop"));
    set("hidden", json!(true)).await.unwrap();
    for _ in 0..200 {
        if other.find_device("Renamed").is_err() {
            break;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    assert!(other.find_device("Renamed").is_err(), "hidden devices are not offered");
    set("hidden", json!(false)).await.unwrap();
    assert!(run(json!({"do": "networks"})).await.unwrap().is_array());
    assert_eq!(run(json!({"do": "help"})).await.unwrap()[3]["id"], "changes");
    run(json!({"do": "restart"})).await.unwrap();

    // Share a code, then stop.
    let share = json!({"do": "send", "target": "code", "files": [], "text": "x"});
    run(share).await.unwrap();
    until("a code", |s| s["code"].as_str().unwrap().starts_with("HOPDROP:")).await;
    run(json!({"do": "cancel"})).await.unwrap();
    assert_eq!(until("idle", |_| true).await["progress"]["state"], "idle");

    run(json!({"do": "forget", "id": id})).await.unwrap();
    assert_eq!(until("no pairs", |_| true).await["paired"], json!([]));

    // Changing the setting reopens the network and is remembered.
    run(json!({"do": "local_only", "on": false})).await.unwrap();
    run(json!({"do": "local_only", "on": true})).await.unwrap();
    until("the other device again", |s| s["nearby"].to_string().contains(&id)).await;
    assert!(hopdrop_core::Store::open(&at("app")).unwrap().local_only());
}
