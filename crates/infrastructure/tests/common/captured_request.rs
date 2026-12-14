#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CapturedRequest {
    path: String,
    user_agent: Option<String>,
}

impl CapturedRequest {
    pub fn new(path: String, user_agent: Option<String>) -> Self {
        Self { path, user_agent }
    }

    pub fn path(&self) -> &str {
        &self.path
    }

    pub fn subreddit_segment(&self) -> Option<String> {
        let path = self
            .path
            .split_once('?')
            .map_or(self.path.as_str(), |(path, _)| path);
        let mut segments = path.split('/');
        while let Some(segment) = segments.next() {
            if segment == "r" {
                return segments.next().and_then(decode_percent_encoding);
            }
        }
        None
    }

    pub fn user_agent(&self) -> Option<&str> {
        self.user_agent.as_deref()
    }
}

fn decode_percent_encoding(value: &str) -> Option<String> {
    let mut decoded = Vec::with_capacity(value.len());
    let mut bytes = value.bytes();

    while let Some(byte) = bytes.next() {
        if byte != b'%' {
            decoded.push(byte);
            continue;
        }

        let high = bytes.next().and_then(hex_value)?;
        let low = bytes.next().and_then(hex_value)?;
        decoded.push((high << 4) | low);
    }

    String::from_utf8(decoded).ok()
}

fn hex_value(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}
