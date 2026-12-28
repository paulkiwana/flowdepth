use std::{
    io::{Read, Write},
    net::{TcpListener, TcpStream},
    thread,
};

const INDEX_HTML: &str = include_str!("../static/index.html");
const APP_CSS: &str = include_str!("../static/app.css");
const APP_JS: &str = include_str!("../static/app.js");

fn response(status: &str, content_type: &str, body: &str) -> String {
    format!(
        "HTTP/1.1 {status}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nCache-Control: no-cache\r\nConnection: close\r\n\r\n{body}",
        body.len()
    )
}

fn route(path: &str) -> Option<String> {
    match path {
        "/" | "/index.html" => Some(response("200 OK", "text/html; charset=utf-8", INDEX_HTML)),
        "/assets/app.css" => Some(response("200 OK", "text/css; charset=utf-8", APP_CSS)),
        "/assets/app.js" => Some(response(
            "200 OK",
            "application/javascript; charset=utf-8",
            APP_JS,
        )),
        "/healthz" => Some(response(
            "200 OK",
            "application/json; charset=utf-8",
            r#"{"status":"ok","service":"flowdepth-web"}"#,
        )),
        "/api/status" => Some(response(
            "200 OK",
            "application/json; charset=utf-8",
            r#"{"status":"operational","mode":"web-preview","desktop_app":"independent"}"#,
        )),
        _ => Some(response(
            "404 Not Found",
            "text/plain; charset=utf-8",
            "Not found",
        )),
    }
}

fn handle_client(mut stream: TcpStream) {
    let mut request = [0_u8; 8192];
    let bytes_read = match stream.read(&mut request) {
        Ok(bytes) => bytes,
        Err(_) => return,
    };
    if bytes_read == 0 {
        return;
    }

    let request = String::from_utf8_lossy(&request[..bytes_read]);
    let path = request
        .lines()
        .next()
        .and_then(|line| line.split_whitespace().nth(1))
        .unwrap_or("/");

    let path = path.split(['?', '#']).next().unwrap_or("/");
    if let Some(response) = route(path) {
        let _ = stream.write_all(response.as_bytes());
        let _ = stream.flush();
    }
}

fn main() {
    let port = std::env::var("PORT")
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(10000);
    let listener = TcpListener::bind(("0.0.0.0", port)).unwrap_or_else(|error| {
        panic!("failed to bind 0.0.0.0:{port}: {error}");
    });

    println!("Flowdepth web preview listening on 0.0.0.0:{port}");

    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                thread::spawn(|| handle_client(stream));
            }
            Err(error) => eprintln!("connection failed: {error}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serves_health_endpoint() {
        let response = route("/healthz").expect("health route");
        assert!(response.starts_with("HTTP/1.1 200 OK"));
        assert!(response.contains(r#"{"status":"ok""#));
    }

    #[test]
    fn unknown_routes_return_not_found() {
        let response = route("/missing").expect("not-found route");
        assert!(response.starts_with("HTTP/1.1 404 Not Found"));
    }

    #[test]
    fn serves_static_assets() {
        assert!(route("/assets/app.css").is_some());
        assert!(route("/assets/app.js").is_some());
    }
}
