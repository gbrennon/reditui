use std::{
    io::{Read, Write},
    net::TcpListener,
    sync::{Arc, Mutex},
    thread::{self, JoinHandle},
};

use super::CapturedRequest;

pub struct TestServer {
    base_url: String,
    request: Arc<Mutex<Option<CapturedRequest>>>,
    handle: Option<JoinHandle<()>>,
}

impl TestServer {
    pub fn start(status: u16, body: &'static str) -> Self {
        let listener = TcpListener::bind(("127.0.0.1", 0)).expect("bind fixture server");
        let address = listener.local_addr().expect("read fixture server address");
        let request = Arc::new(Mutex::new(None));
        let captured_request = Arc::clone(&request);
        let handle = thread::spawn(move || {
            let (mut stream, _) = listener.accept().expect("accept fixture request");
            let request_text = Self::read_request(&mut stream);
            let request = Self::parse_request(&request_text);
            *captured_request.lock().expect("lock captured request") = Some(request);
            Self::write_response(&mut stream, status, body);
        });

        Self {
            base_url: format!("http://{address}"),
            request,
            handle: Some(handle),
        }
    }

    pub fn base_url(&self) -> &str {
        &self.base_url
    }

    pub fn finish(mut self) -> CapturedRequest {
        self.handle
            .take()
            .expect("fixture server handle")
            .join()
            .expect("fixture server thread");
        self.request
            .lock()
            .expect("lock captured request")
            .take()
            .expect("captured fixture request")
    }

    fn read_request(stream: &mut std::net::TcpStream) -> String {
        let mut bytes = Vec::new();
        let mut byte = [0_u8; 1];
        while !bytes.ends_with(b"\r\n\r\n") {
            stream.read_exact(&mut byte).expect("read fixture request");
            bytes.push(byte[0]);
        }
        String::from_utf8(bytes).expect("fixture request is UTF-8")
    }

    fn parse_request(request: &str) -> CapturedRequest {
        let path = request
            .lines()
            .next()
            .and_then(|line| line.split_whitespace().nth(1))
            .unwrap_or_default()
            .to_owned();
        let user_agent = request.lines().find_map(|line| {
            let (name, value) = line.split_once(':')?;
            name.eq_ignore_ascii_case("user-agent")
                .then(|| value.trim().to_owned())
        });

        CapturedRequest::new(path, user_agent)
    }

    fn write_response(stream: &mut std::net::TcpStream, status: u16, body: &str) {
        let reason = match status {
            200 => "OK",
            503 => "Service Unavailable",
            _ => "Fixture Response",
        };
        let response = format!(
            "HTTP/1.1 {status} {reason}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        );
        stream
            .write_all(response.as_bytes())
            .expect("write fixture response");
    }
}
