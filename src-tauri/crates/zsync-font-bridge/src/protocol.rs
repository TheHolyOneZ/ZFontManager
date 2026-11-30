use serde::{Deserialize, Serialize};

pub const PROTOCOL_VERSION: u32 = 1;
pub const MAX_LINE: usize = 1 << 20;
pub const STUDIO_APP: &str = "zfontstudio";
pub const MANAGER_APP: &str = "zfontmanager";
pub const STUDIO_CAPABILITIES: &[&str] = &["open-font", "font-changed"];
pub const MANAGER_CAPABILITIES: &[&str] = &["test-install", "end-test", "font-changed", "reveal-in-library"];

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "kebab-case")]
pub enum Message {
    Hello {
        app: String,
        version: String,
        capabilities: Vec<String>,
    },
    Capabilities {
        app: String,
        version: String,
        capabilities: Vec<String>,
    },
    OpenFont {
        paths: Vec<String>,
    },
    TestInstall {
        path: String,
        family: String,
    },
    EndTest {
        family: String,
    },
    FontChanged {
        path: String,
    },
    RevealInLibrary {
        family: String,
    },
    Ack,
    Refused {
        reason: Refusal,
    },
}

impl Message {
    pub fn name(&self) -> &'static str {
        match self {
            Message::Hello { .. } => "hello",
            Message::Capabilities { .. } => "capabilities",
            Message::OpenFont { .. } => "open-font",
            Message::TestInstall { .. } => "test-install",
            Message::EndTest { .. } => "end-test",
            Message::FontChanged { .. } => "font-changed",
            Message::RevealInLibrary { .. } => "reveal-in-library",
            Message::Ack => "ack",
            Message::Refused { .. } => "refused",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Refusal {
    BadToken,
    BadProtocol,
    Malformed,
    TooLong,
    Unsupported,
    BadPath,
    Busy,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Request {
    pub protocol: u32,
    pub token: String,
    pub message: Message,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Response {
    pub protocol: u32,
    pub message: Message,
}

pub fn encode<T: Serialize>(value: &T) -> Vec<u8> {
    let mut line = serde_json::to_vec(value).unwrap_or_default();
    line.push(b'\n');
    line
}

pub fn tokens_match(expected: &str, given: &str) -> bool {
    let (a, b) = (expected.as_bytes(), given.as_bytes());
    if a.len() != b.len() {
        return false;
    }
    a.iter().zip(b).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}
