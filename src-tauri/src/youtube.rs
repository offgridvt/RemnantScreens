//! The YouTube player page, served on this computer's loopback address.
//!
//! YouTube refuses to play an embedded video whose request carries no
//! `Referer` (its "Error 153"). On macOS and Linux the app's pages come from
//! `tauri://localhost`, and the web view sends no `Referer` from there. So a
//! YouTube layer on the sanctuary screen loads a tiny page from
//! `http://127.0.0.1:<port>/youtube?v=…`, served here, and that page embeds
//! the video with a normal web origin.
//!
//! The server listens on 127.0.0.1 only, on a port the system picks, starts
//! the first time a YouTube layer is shown, and answers nothing but the
//! player page for a valid video id (no files, no other paths).

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::OnceLock;
use std::time::Duration;

use remnant_core::freeform;

static ORIGIN: OnceLock<Option<String>> = OnceLock::new();

/// The address of the player page for a video, such as
/// `http://127.0.0.1:52100/youtube?v=dQw4w9WgXcQ&start=30`, or `None` if
/// the server couldn't start (the screen then embeds YouTube directly).
pub fn player_url(video_id: &str, start: u32) -> Option<String> {
    let origin = ORIGIN.get_or_init(start_server).as_ref()?;
    Some(format!(
        "{origin}{}",
        freeform::player_path(video_id, start)
    ))
}

fn start_server() -> Option<String> {
    let listener = match TcpListener::bind(("127.0.0.1", 0)) {
        Ok(listener) => listener,
        Err(e) => {
            crate::log::warn(&format!("The YouTube player page could not start: {e}"));
            return None;
        }
    };
    let port = listener.local_addr().ok()?.port();
    let origin = format!("http://127.0.0.1:{port}");
    let served = origin.clone();
    std::thread::Builder::new()
        .name("youtube-player".into())
        .spawn(move || {
            for stream in listener.incoming().flatten() {
                let origin = served.clone();
                let _ = std::thread::Builder::new()
                    .name("youtube-player-request".into())
                    .spawn(move || answer(stream, &origin));
            }
        })
        .ok()?;
    Some(origin)
}

fn answer(mut stream: TcpStream, origin: &str) {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
    let _ = stream.set_write_timeout(Some(Duration::from_secs(5)));
    let mut request = Vec::new();
    let mut buf = [0u8; 2048];
    while !request.windows(4).any(|w| w == b"\r\n\r\n") && request.len() < 8192 {
        match stream.read(&mut buf) {
            Ok(0) | Err(_) => break,
            Ok(n) => request.extend_from_slice(&buf[..n]),
        }
    }
    let request = String::from_utf8_lossy(&request);
    let response = match respond(&request, origin) {
        Some(Answer::Page(page)) => http(
            "200 OK",
            "text/html",
            &page,
            "Content-Security-Policy: default-src 'none'; style-src 'unsafe-inline'; script-src 'self'; frame-src https://www.youtube-nocookie.com\r\n",
        ),
        Some(Answer::Script) => http("200 OK", "text/javascript", PLAYER_SCRIPT, ""),
        None => http("404 Not Found", "text/html", "Not found\n", ""),
    };
    let _ = stream.write_all(response.as_bytes());
}

/// The player page's script: passes the studio's video controls to YouTube
/// and sends back how far the video has got.
const PLAYER_SCRIPT: &str = include_str!("youtube-player.js");

#[derive(Debug, PartialEq, Eq)]
enum Answer {
    Page(String),
    Script,
}

/// The answer to a request, if it is a GET for a valid video's page or for
/// the page's script, addressed to this server by its own address (a page
/// on another name, such as a rebound DNS name, gets nothing).
fn respond(request: &str, origin: &str) -> Option<Answer> {
    let mut lines = request.split("\r\n");
    let mut first = lines.next()?.split(' ');
    if first.next()? != "GET" {
        return None;
    }
    let target = first.next()?;
    let host = origin.strip_prefix("http://")?;
    let host_ok = lines
        .take_while(|l| !l.is_empty())
        .filter_map(|l| l.split_once(':'))
        .any(|(name, value)| name.eq_ignore_ascii_case("host") && value.trim() == host);
    if !host_ok {
        return None;
    }
    if target == "/youtube.js" {
        return Some(Answer::Script);
    }
    let (id, start) = freeform::parse_player_path(target)?;
    let muted = freeform::player_muted(target);
    Some(Answer::Page(freeform::player_page(
        &id, start, origin, muted,
    )))
}

fn http(status: &str, kind: &str, body: &str, extra: &str) -> String {
    format!(
        "HTTP/1.1 {status}\r\nContent-Type: {kind}; charset=utf-8\r\nContent-Length: {}\r\n\
         Referrer-Policy: strict-origin-when-cross-origin\r\nCache-Control: no-store\r\n\
         X-Content-Type-Options: nosniff\r\n{extra}Connection: close\r\n\r\n{body}",
        body.len()
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_get_for_a_video_on_its_own_address_is_answered() {
        let origin = "http://127.0.0.1:52100";
        let ok = "GET /youtube?v=dQw4w9WgXcQ&start=30 HTTP/1.1\r\nHost: 127.0.0.1:52100\r\n\r\n";
        let Some(Answer::Page(page)) = respond(ok, origin) else {
            panic!("a page");
        };
        assert!(page.contains("embed/dQw4w9WgXcQ?"));
        assert!(page.contains("enablejsapi=1"));
        let script = "GET /youtube.js HTTP/1.1\r\nHost: 127.0.0.1:52100\r\n\r\n";
        assert_eq!(respond(script, origin), Some(Answer::Script));
        for bad in [
            "POST /youtube?v=dQw4w9WgXcQ HTTP/1.1\r\nHost: 127.0.0.1:52100\r\n\r\n",
            "GET /youtube?v=dQw4w9WgXcQ HTTP/1.1\r\nHost: evil.example:52100\r\n\r\n",
            "GET /youtube?v=dQw4w9WgXcQ HTTP/1.1\r\n\r\n",
            "GET /etc/passwd HTTP/1.1\r\nHost: 127.0.0.1:52100\r\n\r\n",
        ] {
            assert_eq!(respond(bad, origin), None, "{bad}");
        }
    }

    #[test]
    fn the_server_serves_the_page_over_http() {
        let url = player_url("dQw4w9WgXcQ", 5).expect("the server starts");
        let rest = url.strip_prefix("http://").unwrap();
        let (host, path) = rest.split_once('/').unwrap();
        let mut stream = TcpStream::connect(host).unwrap();
        write!(stream, "GET /{path} HTTP/1.1\r\nHost: {host}\r\n\r\n").unwrap();
        let mut reply = String::new();
        stream.read_to_string(&mut reply).unwrap();
        assert!(reply.starts_with("HTTP/1.1 200 OK"));
        assert!(reply.contains("Referrer-Policy: strict-origin-when-cross-origin"));
        assert!(reply.contains("start=5"));
    }
}
