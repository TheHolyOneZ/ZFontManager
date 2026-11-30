use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use zsync_font_bridge::{
    check_path, manager_reveal_link, manager_test_link, parse_deep_link, parse_manager_link, peers, send, studio_link, BridgeError,
    Endpoint, Message, PathProblem, Presence, Refusal, Server, PROTOCOL_VERSION,
};

static NEXT: AtomicUsize = AtomicUsize::new(0);

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("zsb-{}-{}-{name}", std::process::id(), NEXT.fetch_add(1, Ordering::SeqCst)));
    let _ = fs::remove_dir_all(&dir);
    dir
}

#[test]
fn messages_travel_as_tagged_json() {
    let open = Message::OpenFont {
        paths: vec!["/fonts/A.ufo".into()],
    };
    assert_eq!(
        serde_json::to_string(&open).unwrap(),
        r#"{"type":"open-font","paths":["/fonts/A.ufo"]}"#
    );
    let refused = Message::Refused { reason: Refusal::BadToken };
    assert_eq!(
        serde_json::to_string(&refused).unwrap(),
        r#"{"type":"refused","reason":"bad-token"}"#
    );
    let back: Message = serde_json::from_str(r#"{"type":"test-install","path":"/a.otf","family":"A"}"#).unwrap();
    assert_eq!(
        back,
        Message::TestInstall {
            path: "/a.otf".into(),
            family: "A".into()
        }
    );
    assert!(serde_json::from_str::<Message>(r#"{"type":"format-disk"}"#).is_err());
}

#[test]
fn a_running_app_answers_with_its_handler_and_cleans_up_after_itself() {
    let dir = scratch("roundtrip");
    let seen = Arc::new(Mutex::new(Vec::new()));
    let log = seen.clone();
    let server = Server::start_in(&dir, "zfontstudio", "0.1.0", move |m: Message| {
        log.lock().unwrap().push(m.clone());
        match m {
            Message::Hello { .. } => Message::Capabilities {
                app: "zfontstudio".into(),
                version: "0.1.0".into(),
                capabilities: vec!["open-font".into()],
            },
            Message::OpenFont { .. } => Message::Ack,
            _ => Message::Refused {
                reason: Refusal::Unsupported,
            },
        }
    })
    .unwrap();
    let found = peers(&dir);
    assert_eq!(found.len(), 1);
    let peer = &found[0];
    assert_eq!(
        (peer.app.as_str(), peer.protocol, peer.token.len()),
        ("zfontstudio", PROTOCOL_VERSION, 64)
    );
    assert_eq!(peer, server.presence());
    let hello = send(
        peer,
        Message::Hello {
            app: "zfontmanager".into(),
            version: "0.19.0".into(),
            capabilities: vec![],
        },
    )
    .unwrap();
    assert!(matches!(hello, Message::Capabilities { .. }));
    assert_eq!(
        send(
            peer,
            Message::OpenFont {
                paths: vec!["/fonts/A.ufo".into()]
            }
        )
        .unwrap(),
        Message::Ack
    );
    assert_eq!(
        send(peer, Message::EndTest { family: "A".into() }).unwrap(),
        Message::Refused {
            reason: Refusal::Unsupported
        }
    );
    assert_eq!(seen.lock().unwrap().len(), 3);
    assert!(matches!(
        Server::start_in(&dir, "zfontstudio", "0.1.0", |_m: Message| Message::Ack),
        Err(BridgeError::AlreadyRunning { .. })
    ));
    drop(server);
    assert!(peers(&dir).is_empty());
    assert!(!dir.join("zfontstudio.json").exists());
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn probes_that_connect_and_leave_at_once_never_stall_the_server() {
    let (done, finished) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let dir = scratch("probes");
        let server = Server::start_in(&dir, "zfontstudio", "0.1.0", |_m: Message| Message::Ack).unwrap();
        let me = server.presence().clone();
        for _ in 0..20 {
            assert!(zsync_font_bridge::is_alive(&me));
        }
        for _ in 0..5 {
            assert_eq!(send(&me, Message::EndTest { family: "A".into() }).unwrap(), Message::Ack);
            assert!(zsync_font_bridge::is_alive(&me));
        }
        drop(server);
        assert!(peers(&dir).is_empty());
        let _ = fs::remove_dir_all(&dir);
        let _ = done.send(());
    });
    finished
        .recv_timeout(std::time::Duration::from_secs(30))
        .expect("the server stopped answering, or a check in it failed");
}

#[test]
fn requests_without_the_token_or_with_another_protocol_are_refused() {
    let dir = scratch("refuse");
    let calls = Arc::new(AtomicUsize::new(0));
    let count = calls.clone();
    let server = Server::start_in(&dir, "zfontstudio", "0.1.0", move |_m: Message| {
        count.fetch_add(1, Ordering::SeqCst);
        Message::Ack
    })
    .unwrap();
    let mut forged = server.presence().clone();
    forged.token = "0".repeat(64);
    assert_eq!(
        send(&forged, Message::EndTest { family: "A".into() }).unwrap(),
        Message::Refused { reason: Refusal::BadToken }
    );
    forged.token = String::new();
    assert_eq!(
        send(&forged, Message::EndTest { family: "A".into() }).unwrap(),
        Message::Refused { reason: Refusal::BadToken }
    );

    use interprocess::local_socket::{prelude::*, GenericFilePath, GenericNamespaced, Stream};
    use std::io::{BufRead, BufReader, Write};
    let connect = |endpoint: &Endpoint| match endpoint {
        Endpoint::Socket { path } => Stream::connect(path.as_path().to_fs_name::<GenericFilePath>().unwrap()).unwrap(),
        Endpoint::Pipe { name } => Stream::connect(name.as_str().to_ns_name::<GenericNamespaced>().unwrap()).unwrap(),
    };
    let raw = |line: Vec<u8>| {
        let mut reader = BufReader::new(connect(&server.presence().endpoint));
        let _ = reader.get_mut().write_all(&line);
        let mut answer = String::new();
        reader.read_line(&mut answer).unwrap();
        serde_json::from_str::<serde_json::Value>(&answer).unwrap()["message"]["reason"]
            .as_str()
            .map(str::to_string)
    };
    let token = server.presence().token.clone();
    assert_eq!(
        raw(format!("{{\"protocol\":2,\"token\":\"{token}\",\"message\":{{\"type\":\"ack\"}}}}\n").into_bytes()).as_deref(),
        Some("bad-protocol")
    );
    assert_eq!(raw(b"not json\n".to_vec()).as_deref(), Some("malformed"));
    let mut huge = vec![b'x'; zsync_font_bridge::MAX_LINE + 10];
    huge.push(b'\n');
    assert_eq!(raw(huge).as_deref(), Some("too-long"));
    assert_eq!(calls.load(Ordering::SeqCst), 0);
    drop(server);
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn presence_files_left_by_a_crash_are_removed() {
    let dir = scratch("stale");
    fs::create_dir_all(&dir).unwrap();
    let ghost = Presence {
        app: "zfontmanager".into(),
        version: "0.19.0".into(),
        protocol: PROTOCOL_VERSION,
        pid: 1,
        endpoint: if cfg!(windows) {
            Endpoint::Pipe {
                name: "zsync-bridge-ghost-0000".into(),
            }
        } else {
            Endpoint::Socket {
                path: dir.join("zfontmanager.sock"),
            }
        },
        token: "f".repeat(64),
    };
    fs::write(dir.join("zfontmanager.json"), serde_json::to_vec(&ghost).unwrap()).unwrap();
    fs::write(dir.join("notes.json"), b"{}").unwrap();
    assert!(peers(&dir).is_empty());
    assert!(!dir.join("zfontmanager.json").exists());
    assert!(dir.join("notes.json").exists(), "files that are not presence records stay");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn deep_links_carry_paths_and_nothing_else() {
    assert_eq!(
        parse_deep_link("zfontstudio://open?path=%2Fhome%2Fme%2FMy%20Font.ufo&path=/b.otf"),
        Some(Message::OpenFont {
            paths: vec!["/home/me/My Font.ufo".into(), "/b.otf".into()]
        })
    );
    assert_eq!(
        parse_deep_link("zfontstudio://open/?path=C%3A%5CFonts%5CA.ttf"),
        Some(Message::OpenFont {
            paths: vec!["C:\\Fonts\\A.ttf".into()]
        })
    );
    assert_eq!(parse_deep_link("zfontstudio://delete?path=/a.otf"), None);
    assert_eq!(parse_deep_link("zfontmanager://open?path=/a.otf"), None);
    assert_eq!(parse_deep_link("zfontstudio://open?path=%zz"), None);
    assert_eq!(parse_deep_link("zfontstudio://open"), None);
}

#[test]
fn only_real_fonts_and_sources_pass_the_path_check() {
    let dir = scratch("paths");
    fs::create_dir_all(dir.join("Light.ufo")).unwrap();
    fs::write(dir.join("A.otf"), b"x").unwrap();
    fs::write(dir.join("notes.txt"), b"x").unwrap();
    let s = |p: PathBuf| p.to_string_lossy().into_owned();
    assert!(check_path(&s(dir.join("Light.ufo"))).is_ok());
    assert!(check_path(&s(dir.join("A.otf"))).is_ok());
    assert_eq!(check_path(&s(dir.join("notes.txt"))), Err(PathProblem::NotAFont));
    assert_eq!(check_path(&s(dir.join("gone.otf"))), Err(PathProblem::Missing));
    assert_eq!(check_path("fonts/A.otf"), Err(PathProblem::NotAbsolute));
    let _ = fs::remove_dir_all(&dir);
}

#[cfg(unix)]
#[test]
fn the_bridge_folder_and_presence_file_are_private() {
    use std::os::unix::fs::PermissionsExt;
    let dir = scratch("private");
    let server = Server::start_in(&dir, "zfontstudio", "0.1.0", |_m: Message| Message::Ack).unwrap();
    assert_eq!(fs::metadata(&dir).unwrap().permissions().mode() & 0o777, 0o700);
    assert_eq!(
        fs::metadata(dir.join("zfontstudio.json")).unwrap().permissions().mode() & 0o777,
        0o600
    );
    drop(server);
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn links_built_by_one_app_parse_back_in_the_other() {
    let odd = "/home/me/Fonts & Co/Grot+esk 100%.ufo";
    assert_eq!(
        parse_deep_link(&studio_link(&[odd, "/b.otf"])),
        Some(Message::OpenFont {
            paths: vec![odd.into(), "/b.otf".into()]
        })
    );
    assert_eq!(
        parse_manager_link(&manager_test_link("C:\\Temp\\My Sans.otf", "My Sans")),
        Some(Message::TestInstall {
            path: "C:\\Temp\\My Sans.otf".into(),
            family: "My Sans".into()
        })
    );
    assert_eq!(
        parse_manager_link(&manager_reveal_link("Grotesk & Co")),
        Some(Message::RevealInLibrary {
            family: "Grotesk & Co".into()
        })
    );
    assert_eq!(parse_manager_link("zfontmanager://test?path=/a.otf"), None);
    assert_eq!(parse_manager_link("zfontmanager://remove?family=A"), None);
    assert_eq!(parse_manager_link("zfontstudio://reveal?family=A"), None);
}

#[test]
fn messages_name_themselves_like_the_capabilities_list() {
    assert_eq!(Message::OpenFont { paths: vec![] }.name(), "open-font");
    assert_eq!(Message::RevealInLibrary { family: "A".into() }.name(), "reveal-in-library");
    assert!(zsync_font_bridge::STUDIO_CAPABILITIES.contains(&Message::FontChanged { path: "/a".into() }.name()));
    assert!(zsync_font_bridge::MANAGER_CAPABILITIES.contains(
        &Message::TestInstall {
            path: "/a".into(),
            family: "A".into()
        }
        .name()
    ));
}

#[cfg(unix)]
#[test]
fn a_bridge_folder_with_a_very_long_path_still_works() {
    let dir = scratch(&"long".repeat(30));
    let server = Server::start_in(&dir, "zfontstudio", "0.1.0", |_m: Message| Message::Ack).unwrap();
    let Endpoint::Socket { path } = &server.presence().endpoint else {
        panic!("unix uses sockets")
    };
    assert!(path.as_os_str().len() < 104);
    let found = peers(&dir);
    assert_eq!(found.len(), 1);
    assert_eq!(
        send(&found[0], Message::FontChanged { path: "/a.otf".into() }).unwrap(),
        Message::Ack
    );
    let socket = path.clone();
    drop(server);
    assert!(!socket.exists());
    let _ = fs::remove_dir_all(&dir);
}

#[cfg(unix)]
#[test]
fn a_peer_that_hangs_cannot_hold_the_sender_past_its_timeout() {
    let dir = scratch("hang");
    let server = Server::start_in(&dir, "zfontmanager", "0.19.1", |_m: Message| {
        std::thread::sleep(std::time::Duration::from_secs(3));
        Message::Ack
    })
    .unwrap();
    let started = std::time::Instant::now();
    let result = zsync_font_bridge::send_within(
        server.presence(),
        Message::EndTest { family: "A".into() },
        std::time::Duration::from_millis(300),
    );
    assert!(result.is_err());
    assert!(started.elapsed() < std::time::Duration::from_secs(2));
    drop(server);
    let _ = fs::remove_dir_all(&dir);
}
