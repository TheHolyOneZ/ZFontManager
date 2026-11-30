pub mod link;
pub mod presence;
pub mod protocol;

use std::io::{self, BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread::JoinHandle;
use std::time::Duration;

use interprocess::local_socket::{prelude::*, ListenerNonblockingMode, ListenerOptions, Stream};

pub use link::{
    check_path, manager_reveal_link, manager_test_link, parse_deep_link, parse_manager_link, studio_link, PathProblem, MANAGER_SCHEME,
    STUDIO_SCHEME,
};
pub use presence::{bridge_dir, is_alive, peers, Endpoint, Presence};
pub use protocol::{
    Message, Refusal, Request, Response, MANAGER_APP, MANAGER_CAPABILITIES, MAX_LINE, PROTOCOL_VERSION, STUDIO_APP, STUDIO_CAPABILITIES,
};

#[derive(Debug, thiserror::Error)]
pub enum BridgeError {
    #[error("no folder for the bridge on this system")]
    NoFolder,
    #[error("{app} is already running with a bridge")]
    AlreadyRunning { app: String },
    #[error("the bridge could not reach {app}: {source}")]
    Unreachable { app: String, source: io::Error },
    #[error("the bridge got an answer it could not read from {app}")]
    BadAnswer { app: String },
    #[error("bridge input or output failed: {0}")]
    Io(#[from] io::Error),
}

pub const TIMEOUT: Duration = Duration::from_secs(10);
const ACCEPT_POLL: Duration = Duration::from_millis(40);

pub trait Handler: Send + Sync + 'static {
    fn handle(&self, message: Message) -> Message;
}

impl<F: Fn(Message) -> Message + Send + Sync + 'static> Handler for F {
    fn handle(&self, message: Message) -> Message {
        self(message)
    }
}

pub struct Server {
    presence: Presence,
    dir: PathBuf,
    file: PathBuf,
    stop: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

fn new_token() -> io::Result<String> {
    let mut bytes = [0u8; 32];
    getrandom::fill(&mut bytes).map_err(|e| io::Error::other(e.to_string()))?;
    Ok(bytes.iter().map(|b| format!("{b:02x}")).collect())
}

fn read_line(reader: &mut impl BufRead, line: &mut Vec<u8>) -> io::Result<Option<bool>> {
    line.clear();
    let n = reader.take(MAX_LINE as u64 + 1).read_until(b'\n', line)?;
    if n == 0 {
        return Ok(None);
    }
    Ok(Some(line.len() <= MAX_LINE && line.ends_with(b"\n")))
}

fn answer(token: &str, handler: &dyn Handler, line: &[u8]) -> Message {
    let Ok(request) = serde_json::from_slice::<Request>(line) else {
        return Message::Refused {
            reason: Refusal::Malformed,
        };
    };
    if !protocol::tokens_match(token, &request.token) {
        return Message::Refused { reason: Refusal::BadToken };
    }
    if request.protocol != PROTOCOL_VERSION {
        return Message::Refused {
            reason: Refusal::BadProtocol,
        };
    }
    handler.handle(request.message)
}

fn limit(stream: &Stream, timeout: Duration) {
    let _ = stream.set_recv_timeout(Some(timeout));
    let _ = stream.set_send_timeout(Some(timeout));
}

fn serve(stream: Stream, token: &str, handler: &dyn Handler) {
    limit(&stream, TIMEOUT);
    let mut reader = BufReader::new(stream);
    let mut line = Vec::new();
    while let Ok(Some(complete)) = read_line(&mut reader, &mut line) {
        let message = if complete {
            answer(token, handler, &line)
        } else {
            Message::Refused { reason: Refusal::TooLong }
        };
        let reply = protocol::encode(&Response {
            protocol: PROTOCOL_VERSION,
            message,
        });
        if reader.get_mut().write_all(&reply).is_err() || !complete {
            break;
        }
    }
}

impl Server {
    pub fn start(app: &str, version: &str, handler: impl Handler) -> Result<Server, BridgeError> {
        let dir = bridge_dir().ok_or(BridgeError::NoFolder)?;
        Server::start_in(&dir, app, version, handler)
    }

    pub fn start_in(dir: &Path, app: &str, version: &str, handler: impl Handler) -> Result<Server, BridgeError> {
        if peers(dir).iter().any(|p| p.app == app) {
            return Err(BridgeError::AlreadyRunning { app: app.to_string() });
        }
        presence::private_dir(dir)?;
        let token = new_token()?;
        let endpoint = presence::new_endpoint(dir, app, &token);
        let listener = ListenerOptions::new()
            .name(presence::endpoint_name(&endpoint)?)
            .try_overwrite(true)
            .nonblocking(ListenerNonblockingMode::Accept)
            .create_sync()?;
        let presence = Presence {
            app: app.to_string(),
            version: version.to_string(),
            protocol: PROTOCOL_VERSION,
            pid: std::process::id(),
            endpoint,
            token: token.clone(),
        };
        let file = presence::write_presence(dir, &presence)?;
        let stop = Arc::new(AtomicBool::new(false));
        let handler: Arc<dyn Handler> = Arc::new(handler);
        let flag = stop.clone();
        let thread = std::thread::Builder::new().name(format!("{app}-bridge")).spawn(move || {
            while !flag.load(Ordering::SeqCst) {
                let Ok(stream) = listener.accept() else {
                    std::thread::sleep(ACCEPT_POLL);
                    continue;
                };
                if stream.set_nonblocking(false).is_err() {
                    continue;
                }
                let token = token.clone();
                let handler = handler.clone();
                let _ = std::thread::Builder::new().spawn(move || serve(stream, &token, handler.as_ref()));
            }
        })?;
        Ok(Server {
            presence,
            dir: dir.to_path_buf(),
            file,
            stop,
            thread: Some(thread),
        })
    }

    pub fn presence(&self) -> &Presence {
        &self.presence
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
        if presence::read_presence(&self.file).is_some_and(|p| p.token == self.presence.token) {
            let _ = std::fs::remove_file(&self.file);
        }
        presence::remove_endpoint(&self.dir, &self.presence.endpoint);
    }
}

pub fn send(peer: &Presence, message: Message) -> Result<Message, BridgeError> {
    send_within(peer, message, TIMEOUT)
}

pub fn send_within(peer: &Presence, message: Message, timeout: Duration) -> Result<Message, BridgeError> {
    let unreachable = |source: io::Error| BridgeError::Unreachable {
        app: peer.app.clone(),
        source,
    };
    let name = presence::endpoint_name(&peer.endpoint).map_err(unreachable)?;
    let stream = Stream::connect(name).map_err(unreachable)?;
    limit(&stream, timeout);
    let mut reader = BufReader::new(stream);
    let request = Request {
        protocol: PROTOCOL_VERSION,
        token: peer.token.clone(),
        message,
    };
    reader.get_mut().write_all(&protocol::encode(&request))?;
    let mut line = Vec::new();
    match read_line(&mut reader, &mut line)? {
        Some(true) => serde_json::from_slice::<Response>(&line)
            .map(|r| r.message)
            .map_err(|_| BridgeError::BadAnswer { app: peer.app.clone() }),
        _ => Err(BridgeError::BadAnswer { app: peer.app.clone() }),
    }
}
