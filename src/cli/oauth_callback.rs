use std::{
    io::{self, Read, Write},
    net::{TcpListener, TcpStream},
};

pub struct OAuthCallback {
    code: String,
    state: String,
}

impl OAuthCallback {
    pub fn wait_for_redirect(redirect_uri: &str) -> io::Result<Self> {
        let (authority, path) = parse_redirect_uri(redirect_uri)?;
        let listener = TcpListener::bind(&authority)?;
        let (mut stream, _) = listener.accept()?;
        let target = read_request_target(&mut stream)?;
        let callback = parse_callback_target(&target, &path)?;
        write_success_response(&mut stream)?;
        Ok(callback)
    }

    pub fn code(&self) -> &str {
        &self.code
    }

    pub fn state(&self) -> &str {
        &self.state
    }
}

fn parse_redirect_uri(redirect_uri: &str) -> io::Result<(String, String)> {
    let rest = redirect_uri.strip_prefix("http://").ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            "OAuth redirect URI must use http:// on loopback",
        )
    })?;
    let separator = rest.find('/').ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            "OAuth redirect URI must include a callback path",
        )
    })?;
    let authority = rest[..separator].to_owned();
    let path = rest[separator..].to_owned();
    if !(authority.starts_with("127.0.0.1:") || authority.starts_with("localhost:")) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "OAuth callback must bind to localhost",
        ));
    }
    if path.contains('?') || path.contains('#') {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "OAuth redirect URI path cannot contain a query or fragment",
        ));
    }
    Ok((authority, path))
}

fn read_request_target(stream: &mut TcpStream) -> io::Result<String> {
    let mut buffer = [0_u8; 8192];
    let bytes_read = stream.read(&mut buffer)?;
    let request = String::from_utf8_lossy(&buffer[..bytes_read]);
    let mut fields = request
        .lines()
        .next()
        .unwrap_or_default()
        .split_whitespace();
    if fields.next() != Some("GET") {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "OAuth callback must use an HTTP GET request",
        ));
    }
    fields
        .next()
        .map(str::to_owned)
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "OAuth callback path is missing"))
}

fn write_success_response(stream: &mut TcpStream) -> io::Result<()> {
    stream.write_all(
        b"HTTP/1.1 200 OK\r\nContent-Type: text/plain; charset=utf-8\r\nConnection: close\r\n\r\nAuthentication complete. Return to reditui.",
    )?;
    stream.flush()
}

fn parse_callback_target(target: &str, path: &str) -> io::Result<OAuthCallback> {
    let query = target
        .strip_prefix(path)
        .and_then(|value| value.strip_prefix('?'))
        .ok_or_else(|| {
            io::Error::new(io::ErrorKind::InvalidData, "OAuth callback path mismatch")
        })?;
    let code = query_parameter(query, "code")?;
    let state = query_parameter(query, "state")?;
    if code.is_empty() || state.is_empty() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "OAuth callback code and state cannot be empty",
        ));
    }
    Ok(OAuthCallback { code, state })
}

fn query_parameter(query: &str, name: &str) -> io::Result<String> {
    query
        .split('&')
        .filter_map(|pair| pair.split_once('='))
        .find(|(key, _)| *key == name)
        .map(|(_, value)| decode_component(value))
        .unwrap_or_else(|| {
            Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!("OAuth callback parameter {name} is missing"),
            ))
        })
}

fn decode_component(value: &str) -> io::Result<String> {
    let mut bytes = Vec::with_capacity(value.len());
    let mut characters = value.bytes();
    while let Some(byte) = characters.next() {
        match byte {
            b'+' => bytes.push(b' '),
            b'%' => {
                let high = characters.next().and_then(hex_value);
                let low = characters.next().and_then(hex_value);
                let (Some(high), Some(low)) = (high, low) else {
                    return Err(io::Error::new(
                        io::ErrorKind::InvalidData,
                        "OAuth callback contains invalid percent encoding",
                    ));
                };
                bytes.push((high << 4) | low);
            }
            other => bytes.push(other),
        }
    }
    String::from_utf8(bytes)
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "OAuth callback is not UTF-8"))
}

fn hex_value(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::parse_callback_target;

    #[test]
    fn decodes_callback_code_and_state() {
        let callback = parse_callback_target(
            "/callback?code=auth%2Dcode&state=state%2Bvalue",
            "/callback",
        )
        .expect("callback query should parse");

        assert_eq!(callback.code(), "auth-code");
        assert_eq!(callback.state(), "state+value");
    }

    #[test]
    fn rejects_callback_without_state() {
        let error = parse_callback_target("/callback?code=auth-code", "/callback")
            .err()
            .expect("missing state should fail");

        assert!(error.to_string().contains("state"));
    }
}
