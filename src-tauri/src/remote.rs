//! Remote control: a web page for a phone or tablet on the church's Wi-Fi.
//!
//! When the operator turns it on in Settings, the app answers on
//! `http://<this computer's address>:<port>/` (port 8484 unless changed).
//! The page asks for a PIN, then shows a large preview of what is on the
//! screen and of what comes next, Next and Previous, Background only, and
//! the order of service to jump to any part of it.
//!
//! It is off until turned on, and every request but the page itself and its
//! script needs the PIN: a correct PIN gets a random token in a cookie. Five
//! wrong PINs from one address lock that address out for a minute. Library
//! files (backgrounds, pictures, fonts) are only served from inside the
//! open library folder. Nothing here can change the library: the remote can
//! only move through what the operator set up.

use std::collections::HashMap;
use std::fs::File;
use std::io::{Read, Seek, SeekFrom, Write};
use std::net::{IpAddr, SocketAddr, TcpListener, TcpStream, UdpSocket};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager, State};

use crate::live::{self, LiveView};
use crate::state::AppState;

pub const DEFAULT_PORT: u16 = 8484;
/// Wrong PINs allowed from one address before it has to wait.
const MAX_TRIES: u32 = 5;
/// The most requests answered at once.
const MAX_ACTIVE: usize = 32;
/// Requests being answered now.
static ACTIVE: AtomicUsize = AtomicUsize::new(0);
const LOCKOUT: Duration = Duration::from_secs(60);
/// A phone that hasn't asked anything for this long must enter the PIN again.
const SESSION_IDLE: Duration = Duration::from_secs(12 * 60 * 60);
const COOKIE: &str = "remnant_remote";

/// The remote control settings, kept with this computer's settings (not in
/// the shared library): only the church computer needs it on.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct RemoteSettings {
    pub on: bool,
    /// Six digits, made when the remote is first turned on.
    pub pin: String,
    pub port: u16,
}

impl Default for RemoteSettings {
    fn default() -> Self {
        RemoteSettings {
            on: false,
            pin: String::new(),
            port: DEFAULT_PORT,
        }
    }
}

/// A new random six-digit PIN.
pub fn new_pin() -> String {
    let mut bytes = [0u8; 4];
    random(&mut bytes);
    format!("{:06}", u32::from_le_bytes(bytes) % 1_000_000)
}

fn random(buf: &mut [u8]) {
    if getrandom::fill(buf).is_err() {
        // No system randomness (never expected): fall back to the clock,
        // which is still unknown to anyone on the network.
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        for (i, b) in buf.iter_mut().enumerate() {
            *b = (nanos >> ((i % 16) * 8)) as u8 ^ (i as u8).wrapping_mul(151);
        }
    }
}

fn new_token() -> String {
    let mut bytes = [0u8; 32];
    random(&mut bytes);
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// A random id of 32 hex digits (API.Bible's usage reports, the speaker
/// page's key).
pub fn random_hex() -> String {
    let mut bytes = [0u8; 16];
    random(&mut bytes);
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

// ---------- the server's life ----------

/// Bumped to stop the running server; each server runs while this matches
/// the number it started with.
static GENERATION: AtomicU64 = AtomicU64::new(0);
static STATUS: Mutex<Status> = Mutex::new(Status {
    port: None,
    error: None,
});
static SESSIONS: Mutex<Option<HashMap<String, Instant>>> = Mutex::new(None);
static TRIES: Mutex<Option<HashMap<IpAddr, (u32, Instant)>>> = Mutex::new(None);

struct Status {
    /// The port the server is answering on, if it is running.
    port: Option<u16>,
    /// Why it couldn't start, in words.
    error: Option<String>,
}

/// What Settings shows about the remote.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RemoteInfo {
    pub on: bool,
    pub pin: String,
    pub port: u16,
    pub running: bool,
    /// The address to type on the phone, e.g. `http://192.168.1.20:8484`.
    pub address: Option<String>,
    pub error: Option<String>,
}

/// Whether the remote control's own pages answer (the server may also be
/// running for words on phones or the speaker's tablet).
static REMOTE_ON: AtomicBool = AtomicBool::new(false);
/// Whether the words on phones page answers.
static WORDS_ON: AtomicBool = AtomicBool::new(false);

/// Starts, restarts or stops the server to match this computer's settings:
/// it runs while the remote, words on phones or the speaker's tablet page
/// is on, all on the remote's port.
pub fn refresh_server(app: &AppHandle) {
    let (remote, words, speaker) = {
        let state = app.state::<AppState>();
        let inner = state.lock();
        (
            inner.computer.remote.clone(),
            inner.computer.words_on_phones,
            inner.computer.speaker.tablet_on,
        )
    };
    let remote_on = remote.on && remote.pin.len() >= 4;
    REMOTE_ON.store(remote_on, Ordering::SeqCst);
    WORDS_ON.store(words, Ordering::SeqCst);
    let settings = RemoteSettings {
        on: remote_on || words || speaker,
        ..remote
    };
    apply(app, &settings);
}

/// Starts, restarts or stops the server: on while `settings.on`.
fn apply(app: &AppHandle, settings: &RemoteSettings) {
    let running = STATUS.lock().unwrap_or_else(|e| e.into_inner()).port;
    let wanted = settings.on;
    if wanted && running == Some(settings.port) {
        return;
    }
    let generation = GENERATION.fetch_add(1, Ordering::SeqCst) + 1;
    {
        let mut status = STATUS.lock().unwrap_or_else(|e| e.into_inner());
        status.port = None;
        status.error = None;
    }
    // The running server waits for a phone to connect; connecting to it
    // from here wakes it, so it sees it should stop and lets go of its port.
    if let Some(port) = running {
        let _ = TcpStream::connect_timeout(
            &SocketAddr::from(([127, 0, 0, 1], port)),
            Duration::from_millis(500),
        );
    }
    if !wanted {
        forget_sessions();
        return;
    }
    let port = settings.port;
    let app = app.clone();
    let _ = std::thread::Builder::new()
        .name("remote-control".into())
        .spawn(move || serve(app, port, generation));
}

/// Logs every phone out (after the PIN changes or the remote is turned off).
pub fn forget_sessions() {
    *SESSIONS.lock().unwrap_or_else(|e| e.into_inner()) = None;
}

/// Where the server answers, for the words on phones and speaker pages.
pub fn server_info(settings: &RemoteSettings) -> RemoteInfo {
    info(&RemoteSettings {
        on: true,
        ..settings.clone()
    })
}

pub fn info(settings: &RemoteSettings) -> RemoteInfo {
    // Give a server that is just starting a moment to report.
    let mut status = (None, None);
    for _ in 0..20 {
        let s = STATUS.lock().unwrap_or_else(|e| e.into_inner());
        status = (s.port, s.error.clone());
        if !settings.on || s.port.is_some() || s.error.is_some() {
            break;
        }
        drop(s);
        std::thread::sleep(Duration::from_millis(50));
    }
    let (port, error) = status;
    // The server may be running for other pages with the remote itself off.
    let port = port.filter(|_| settings.on);
    RemoteInfo {
        on: settings.on,
        pin: settings.pin.clone(),
        port: settings.port,
        running: port.is_some(),
        address: port.and_then(|p| local_address().map(|ip| format!("http://{ip}:{p}"))),
        error,
    }
}

/// This computer's address on the local network: the one it would use to
/// reach the internet. Connecting a UDP socket sends nothing.
fn local_address() -> Option<IpAddr> {
    let socket = UdpSocket::bind(("0.0.0.0", 0)).ok()?;
    socket.connect(("192.0.2.1", 9)).ok()?;
    let ip = socket.local_addr().ok()?.ip();
    (!ip.is_unspecified()).then_some(ip)
}

fn serve(app: AppHandle, port: u16, generation: u64) {
    // A server just stopped may still hold the port for a moment.
    let mut listener = None;
    let mut last_error = String::new();
    for _ in 0..20 {
        match TcpListener::bind(("0.0.0.0", port)) {
            Ok(l) => {
                listener = Some(l);
                break;
            }
            Err(e) => last_error = e.to_string(),
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    let Some(listener) = listener else {
        crate::log::warn(&format!(
            "remote control could not start on port {port}: {last_error}"
        ));
        let mut status = STATUS.lock().unwrap_or_else(|e| e.into_inner());
        if GENERATION.load(Ordering::SeqCst) == generation {
            status.error = Some(format!(
                "The remote couldn't start on port {port}. Another program may be using it; try another port."
            ));
        }
        return;
    };
    {
        let mut status = STATUS.lock().unwrap_or_else(|e| e.into_inner());
        if GENERATION.load(Ordering::SeqCst) != generation {
            return;
        }
        status.port = Some(port);
    }
    crate::log::info(&format!("remote control is on, port {port}"));
    // Waits for each connection without waking in between; turning the
    // remote off or changing its port wakes it (see `apply`).
    while GENERATION.load(Ordering::SeqCst) == generation {
        match listener.accept() {
            Ok(_) if GENERATION.load(Ordering::SeqCst) != generation => break,
            Ok((stream, peer)) => {
                // A phone or two make a few requests at a time; more than
                // this at once is something else on the network, so the
                // extra connections are closed rather than given threads.
                if ACTIVE.fetch_add(1, Ordering::SeqCst) >= MAX_ACTIVE {
                    ACTIVE.fetch_sub(1, Ordering::SeqCst);
                    continue;
                }
                let app = app.clone();
                let spawned = std::thread::Builder::new()
                    .name("remote-request".into())
                    .spawn(move || {
                        answer(&app, stream, peer, generation);
                        ACTIVE.fetch_sub(1, Ordering::SeqCst);
                    });
                if spawned.is_err() {
                    ACTIVE.fetch_sub(1, Ordering::SeqCst);
                }
            }
            Err(_) => std::thread::sleep(Duration::from_millis(100)),
        }
    }
    crate::log::info("remote control is off");
}

// ---------- requests ----------

struct Request {
    method: String,
    path: String,
    query: String,
    headers: Vec<(String, String)>,
    body: Vec<u8>,
    peer: IpAddr,
}

impl Request {
    fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(n, _)| n.eq_ignore_ascii_case(name))
            .map(|(_, v)| v.as_str())
    }

    fn cookie(&self, name: &str) -> Option<&str> {
        self.header("cookie")?.split(';').find_map(|part| {
            let (k, v) = part.trim().split_once('=')?;
            (k == name).then_some(v)
        })
    }

    fn query_value(&self, name: &str) -> Option<String> {
        self.query.split('&').find_map(|pair| {
            let (k, v) = pair.split_once('=')?;
            (k == name).then(|| percent_decode(v))
        })
    }
}

fn read_request(stream: &mut TcpStream, peer: IpAddr) -> Option<Request> {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
    let mut data = Vec::new();
    let mut buf = [0u8; 4096];
    let head_end = loop {
        if let Some(i) = data.windows(4).position(|w| w == b"\r\n\r\n") {
            break i;
        }
        if data.len() > 16 * 1024 {
            return None;
        }
        match stream.read(&mut buf) {
            Ok(0) | Err(_) => return None,
            Ok(n) => data.extend_from_slice(&buf[..n]),
        }
    };
    let head = String::from_utf8_lossy(&data[..head_end]).into_owned();
    let mut lines = head.split("\r\n");
    let mut first = lines.next()?.split(' ');
    let method = first.next()?.to_string();
    let target = first.next()?.to_string();
    let headers: Vec<(String, String)> = lines
        .filter_map(|l| {
            let (k, v) = l.split_once(':')?;
            Some((k.trim().to_string(), v.trim().to_string()))
        })
        .collect();
    let length: usize = headers
        .iter()
        .find(|(k, _)| k.eq_ignore_ascii_case("content-length"))
        .and_then(|(_, v)| v.parse().ok())
        .unwrap_or(0);
    if length > 4096 {
        return None;
    }
    let mut body = data[head_end + 4..].to_vec();
    while body.len() < length {
        match stream.read(&mut buf) {
            Ok(0) | Err(_) => return None,
            Ok(n) => body.extend_from_slice(&buf[..n]),
        }
    }
    body.truncate(length);
    let (path, query) = match target.split_once('?') {
        Some((p, q)) => (p.to_string(), q.to_string()),
        None => (target, String::new()),
    };
    Some(Request {
        method,
        path,
        query,
        headers,
        body,
        peer,
    })
}

fn percent_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let hex = |b: u8| (b as char).to_digit(16);
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let (Some(h), Some(l)) = (hex(bytes[i + 1]), hex(bytes[i + 2])) {
                out.push((h * 16 + l) as u8);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

struct Response {
    status: &'static str,
    content_type: String,
    body: Vec<u8>,
    headers: Vec<String>,
}

impl Response {
    fn new(status: &'static str, content_type: &str, body: impl Into<Vec<u8>>) -> Response {
        Response {
            status,
            content_type: content_type.to_string(),
            body: body.into(),
            headers: Vec::new(),
        }
    }

    fn json<T: Serialize>(value: &T) -> Response {
        Response::new(
            "200 OK",
            "application/json",
            serde_json::to_vec(value).unwrap_or_default(),
        )
    }

    fn problem(status: &'static str, message: &str) -> Response {
        Response::json(&serde_json::json!({ "error": message })).with_status(status)
    }

    fn with_status(mut self, status: &'static str) -> Response {
        self.status = status;
        self
    }

    fn header(mut self, line: String) -> Response {
        self.headers.push(line);
        self
    }
}

fn write_head(
    stream: &mut TcpStream,
    status: &str,
    content_type: &str,
    length: u64,
    extra: &[String],
) {
    let mut head = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {content_type}\r\nContent-Length: {length}\r\nConnection: close\r\nX-Content-Type-Options: nosniff\r\nReferrer-Policy: no-referrer\r\nX-Frame-Options: DENY\r\n"
    );
    for line in extra {
        head.push_str(line);
        head.push_str("\r\n");
    }
    head.push_str("\r\n");
    let _ = stream.write_all(head.as_bytes());
}

fn send(stream: &mut TcpStream, response: Response) {
    let _ = stream.set_write_timeout(Some(Duration::from_secs(30)));
    write_head(
        stream,
        response.status,
        &response.content_type,
        response.body.len() as u64,
        &response.headers,
    );
    let _ = stream.write_all(&response.body);
}

fn answer(app: &AppHandle, mut stream: TcpStream, peer: SocketAddr, generation: u64) {
    let Some(request) = read_request(&mut stream, peer.ip()) else {
        return;
    };
    if GENERATION.load(Ordering::SeqCst) != generation {
        return;
    }
    if request.method == "GET" && request.path == "/file" {
        if signed_in(&request) || speaker_key_ok(app, &request) {
            send_file(app, &mut stream, &request);
        } else {
            send(
                &mut stream,
                Response::problem("401 Unauthorized", "Enter the PIN."),
            );
        }
        return;
    }
    let response = route(app, &request);
    send(&mut stream, response);
}

/// True when the request carries the speaker tablet page's key.
fn speaker_key_ok(app: &AppHandle, request: &Request) -> bool {
    let Some(key) = request.query_value("k") else {
        return false;
    };
    let state = app.state::<AppState>();
    let inner = state.lock();
    crate::speaker::tablet_key_ok(&inner, &key)
}

fn route(app: &AppHandle, request: &Request) -> Response {
    let remote_on = REMOTE_ON.load(Ordering::SeqCst);
    let words_on = WORDS_ON.load(Ordering::SeqCst);
    match (request.method.as_str(), request.path.as_str()) {
        // Words on phones: read-only, no PIN.
        ("GET", "/words") if words_on => page(app, "words.html"),
        ("GET", "/api/words") if words_on => words(app, request),
        // The speaker's tablet: read-only, with the key from its address.
        ("GET", "/speaker") => page(app, "speaker.html"),
        ("GET", "/api/speaker") => {
            if speaker_key_ok(app, request) {
                speaker(app, request)
            } else {
                Response::problem(
                    "401 Unauthorized",
                    "This speaker page's key isn't right. Scan the QR code in Settings → Speaker view again.",
                )
            }
        }
        ("GET", "/") | ("GET", "/remote") if !remote_on && words_on => page(app, "words.html"),
        ("GET", "/") | ("GET", "/remote") if !remote_on => Response::new(
            "404 Not Found",
            "text/plain; charset=utf-8",
            "The remote control is off. Turn it on in RemnantScreens, Settings → Remote control.\n",
        ),
        (_, p) if p.starts_with("/api/") && !remote_on => {
            Response::problem("404 Not Found", "The remote control is off.")
        }
        ("GET", "/") | ("GET", "/remote") => page(app, "remote.html"),
        ("GET", p) if p.starts_with("/assets/") => page(app, &p[1..]),
        ("GET", "/favicon.ico") => Response::new("404 Not Found", "text/plain", "Not found\n"),
        ("POST", _) if !same_origin(request) => Response::problem(
            "403 Forbidden",
            "This page can only be used from its own address.",
        ),
        ("POST", "/api/login") => login(request),
        (_, p) if p.starts_with("/api/") && !signed_in(request) => {
            Response::problem("401 Unauthorized", "Enter the PIN.")
        }
        ("GET", "/api/state") => state(app, request),
        ("POST", "/api/next") => control(app, |app, s| block(live::step(app, s, true))),
        ("POST", "/api/previous") => control(app, |app, s| block(live::step(app, s, false))),
        ("POST", "/api/background") => control(app, |app, s| {
            block(live::live_control(
                app,
                s,
                live::LiveControl::DefaultBackground,
            ))
        }),
        ("POST", "/api/default") => control(app, |app, s| {
            block(live::go_live(
                app,
                s,
                remnant_core::items::ItemRef::DefaultSlide,
                0,
                None,
            ))
        }),
        ("POST", "/api/entry") => {
            #[derive(Deserialize)]
            struct Entry {
                id: String,
            }
            match serde_json::from_slice::<Entry>(&request.body) {
                Ok(e) => control(app, |app, s| live::go_to_schedule_entry(app, s, &e.id)),
                Err(_) => Response::problem("400 Bad Request", "Which part?"),
            }
        }
        ("POST", "/api/logout") => {
            if let Some(token) = request.cookie(COOKIE) {
                if let Some(map) = SESSIONS.lock().unwrap_or_else(|e| e.into_inner()).as_mut() {
                    map.remove(token);
                }
            }
            Response::json(&serde_json::json!({})).header(format!(
                "Set-Cookie: {COOKIE}=; Path=/; HttpOnly; SameSite=Strict; Max-Age=0"
            ))
        }
        _ => Response::new("404 Not Found", "text/plain", "Not found\n"),
    }
}

fn block<F: std::future::Future>(f: F) -> F::Output {
    tauri::async_runtime::block_on(f)
}

fn control(
    app: &AppHandle,
    act: impl FnOnce(AppHandle, State<'_, AppState>) -> Result<LiveView, String>,
) -> Response {
    match act(app.clone(), app.state::<AppState>()) {
        Ok(_) => Response::json(&serde_json::json!({})).header("Cache-Control: no-store".into()),
        Err(e) => Response::problem("409 Conflict", &e),
    }
}

/// A POST must come from the remote page itself, not another site.
fn same_origin(request: &Request) -> bool {
    match (request.header("origin"), request.header("host")) {
        (None, _) => true,
        (Some(origin), Some(host)) => origin == format!("http://{host}"),
        (Some(_), None) => false,
    }
}

fn signed_in(request: &Request) -> bool {
    let Some(token) = request.cookie(COOKIE) else {
        return false;
    };
    let mut sessions = SESSIONS.lock().unwrap_or_else(|e| e.into_inner());
    let Some(map) = sessions.as_mut() else {
        return false;
    };
    match map.get_mut(token) {
        Some(seen) if seen.elapsed() < SESSION_IDLE => {
            *seen = Instant::now();
            true
        }
        Some(_) => {
            map.remove(token);
            false
        }
        None => false,
    }
}

/// Compares without stopping at the first wrong digit.
fn same_pin(a: &str, b: &str) -> bool {
    a.len() == b.len() && a.bytes().zip(b.bytes()).fold(0u8, |d, (x, y)| d | (x ^ y)) == 0
}

fn login(request: &Request) -> Response {
    #[derive(Deserialize)]
    struct Login {
        pin: String,
    }
    {
        let mut tries = TRIES.lock().unwrap_or_else(|e| e.into_inner());
        let map = tries.get_or_insert_with(HashMap::new);
        if let Some((n, since)) = map.get(&request.peer) {
            if *n >= MAX_TRIES {
                if since.elapsed() < LOCKOUT {
                    let wait = (LOCKOUT - since.elapsed()).as_secs() + 1;
                    return Response::problem(
                        "429 Too Many Requests",
                        &format!("Too many wrong PINs. Try again in {wait} seconds."),
                    );
                }
                map.remove(&request.peer);
            }
        }
    }
    let Ok(Login { pin }) = serde_json::from_slice::<Login>(&request.body) else {
        return Response::problem("400 Bad Request", "Enter the PIN.");
    };
    let wanted = REMOTE_PIN.lock().unwrap_or_else(|e| e.into_inner()).clone();
    if wanted.len() < 4 || !same_pin(pin.trim(), &wanted) {
        let mut tries = TRIES.lock().unwrap_or_else(|e| e.into_inner());
        let entry = tries
            .get_or_insert_with(HashMap::new)
            .entry(request.peer)
            .or_insert((0, Instant::now()));
        entry.0 += 1;
        entry.1 = Instant::now();
        crate::log::info(&format!("remote control: wrong PIN from {}", request.peer));
        return Response::problem("401 Unauthorized", "That PIN isn't right.");
    }
    if let Some(map) = TRIES.lock().unwrap_or_else(|e| e.into_inner()).as_mut() {
        map.remove(&request.peer);
    }
    let token = new_token();
    {
        let mut sessions = SESSIONS.lock().unwrap_or_else(|e| e.into_inner());
        let map = sessions.get_or_insert_with(HashMap::new);
        map.retain(|_, seen| seen.elapsed() < SESSION_IDLE);
        map.insert(token.clone(), Instant::now());
    }
    crate::log::info(&format!("remote control: signed in from {}", request.peer));
    Response::json(&serde_json::json!({})).header(format!(
        "Set-Cookie: {COOKIE}={token}; Path=/; HttpOnly; SameSite=Strict; Max-Age=43200"
    ))
}

/// The PIN the server checks, kept apart from the app state so a request
/// never waits on it. Set by [`set_pin`].
static REMOTE_PIN: Mutex<String> = Mutex::new(String::new());

/// Tells the server which PIN to accept. A new PIN logs every phone out.
pub fn set_pin(pin: &str) {
    let mut current = REMOTE_PIN.lock().unwrap_or_else(|e| e.into_inner());
    if *current != pin {
        *current = pin.to_string();
        drop(current);
        forget_sessions();
    }
}

/// One part of the order of service, for the remote's list.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct RemoteEntry {
    id: String,
    label: String,
    /// False for a heading or a part with nothing to show.
    can_show: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct RemoteState {
    /// Changes whenever anything the page shows changes.
    version: u64,
    live: LiveView,
    schedule: Vec<RemoteEntry>,
    schedule_title: Option<String>,
}

fn state(app: &AppHandle, request: &Request) -> Response {
    let version = live::version();
    // The page asks with the version it has; the same one means no change.
    if request.query_value("since").and_then(|v| v.parse().ok()) == Some(version) {
        return Response::new("204 No Content", "text/plain", Vec::new())
            .header("Cache-Control: no-store".into());
    }
    let app_state = app.state::<AppState>();
    let inner = app_state.lock();
    // The entries are worked out once, for both the list and what is next.
    let entries = live::schedule_entries(&inner);
    let live = live::live_view_with(&inner, &entries);
    let schedule = entries
        .into_iter()
        .map(|e| RemoteEntry {
            can_show: e.item.is_some(),
            id: e.id,
            label: e.label,
        })
        .collect();
    let body = RemoteState {
        version,
        live,
        schedule,
        schedule_title: inner.schedule.as_ref().map(|s| s.schedule.title.clone()),
    };
    drop(inner);
    Response::json(&body).header("Cache-Control: no-store".into())
}

/// The words on the sanctuary screen now, for words on phones: each line
/// as plain text, with no verse numbers' superscript or red letter marks.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct WordsState {
    version: u64,
    /// What is showing, e.g. "John 3:16–18 (KJV)", when it has words.
    title: Option<String>,
    lines: Vec<String>,
}

fn words(app: &AppHandle, request: &Request) -> Response {
    let version = live::version();
    if request.query_value("since").and_then(|v| v.parse().ok()) == Some(version) {
        return Response::new("204 No Content", "text/plain", Vec::new())
            .header("Cache-Control: no-store".into());
    }
    let app_state = app.state::<AppState>();
    let inner = app_state.lock();
    let content = inner.sanctuary_content();
    let lines = words_of(&content);
    let title = (!lines.is_empty() && !inner.rehearsal)
        .then(|| {
            inner
                .live
                .item
                .as_ref()
                .map(|l| l.presentation.title.clone())
        })
        .flatten()
        .or_else(|| match &content {
            remnant_core::output::OutputContent::Text {
                footer: Some(f), ..
            } => Some(f.clone()),
            _ => None,
        });
    drop(inner);
    Response::json(&WordsState {
        version,
        title,
        lines,
    })
    .header("Cache-Control: no-store".into())
}

/// The plain words of a slide: a text slide's lines, or a freeform page's
/// text boxes.
fn words_of(content: &remnant_core::output::OutputContent) -> Vec<String> {
    use remnant_core::output::OutputContent;
    let plain = |t: &str| -> String {
        t.chars()
            .filter(|&c| c != remnant_core::output::RED_MARK)
            .collect::<String>()
            .replace("**", "")
            .replace("__", "")
    };
    match content {
        OutputContent::Text { lines, .. } => lines
            .iter()
            .map(|l| match &l.verse {
                Some(v) => format!("{v} {}", plain(&l.text)),
                None => plain(&l.text),
            })
            .collect(),
        OutputContent::Freeform { page, .. } => page
            .layers
            .iter()
            .filter_map(|l| match &l.content {
                remnant_core::freeform::LayerContent::Text { text, .. } => Some(plain(text)),
                _ => None,
            })
            .flat_map(|t| t.lines().map(str::to_string).collect::<Vec<_>>())
            .collect(),
        _ => Vec::new(),
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SpeakerState {
    version: u64,
    #[serde(flatten)]
    view: crate::speaker::SpeakerView,
}

fn speaker(app: &AppHandle, request: &Request) -> Response {
    let version = live::version();
    if request.query_value("since").and_then(|v| v.parse().ok()) == Some(version) {
        return Response::new("204 No Content", "text/plain", Vec::new())
            .header("Cache-Control: no-store".into());
    }
    let app_state = app.state::<AppState>();
    let inner = app_state.lock();
    let view = crate::speaker::speaker_view(&inner);
    drop(inner);
    Response::json(&SpeakerState { version, view }).header("Cache-Control: no-store".into())
}

// ---------- the page and library files ----------

fn page(app: &AppHandle, path: &str) -> Response {
    let safe = path
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.' | '/'))
        && !path.contains("..");
    let wanted_type = match path.rsplit('.').next() {
        Some("html") => "text/html",
        Some("js") => "text/javascript",
        Some("css") => "text/css",
        _ => "",
    };
    // The app's own pages are never served here: only the remote, words
    // and speaker pages and the scripts and styles under assets/.
    let served_page = matches!(path, "remote.html" | "words.html" | "speaker.html");
    if !safe || wanted_type.is_empty() || (wanted_type == "text/html" && !served_page) {
        return Response::new("404 Not Found", "text/plain", "Not found\n");
    }
    match app.asset_resolver().get(path.to_string()) {
        // A missing file comes back as the studio page; refuse that.
        Some(asset) if asset.mime_type.starts_with(wanted_type) => {
            let mut r = Response::new(
                "200 OK",
                &format!("{wanted_type}; charset=utf-8"),
                asset.bytes,
            );
            if wanted_type == "text/html" {
                r = r
                    .header("Cache-Control: no-store".into())
                    .header(format!("Content-Security-Policy: {CSP}"));
            }
            r
        }
        _ => Response::new(
            "404 Not Found",
            "text/plain",
            "The remote page isn't in this build of RemnantScreens.\n",
        ),
    }
}

const CSP: &str = "default-src 'none'; script-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' data: blob:; media-src 'self'; font-src 'self' data:; connect-src 'self'; base-uri 'none'; form-action 'none'; frame-ancestors 'none'";

/// The kind of a library file the remote may load, by its extension.
fn file_type(path: &Path) -> Option<&'static str> {
    let ext = path.extension()?.to_string_lossy().to_ascii_lowercase();
    Some(match ext.as_str() {
        "jpg" | "jpeg" => "image/jpeg",
        "png" => "image/png",
        "webp" => "image/webp",
        "gif" => "image/gif",
        "mp4" | "m4v" => "video/mp4",
        "mov" => "video/quicktime",
        "webm" => "video/webm",
        "ttf" => "font/ttf",
        "otf" => "font/otf",
        "woff" => "font/woff",
        "woff2" => "font/woff2",
        _ => return None,
    })
}

/// A picture, video or font from inside the open library, with byte ranges
/// so a phone can show a video's first picture without loading all of it.
fn send_file(app: &AppHandle, stream: &mut TcpStream, request: &Request) {
    let not_found = |stream: &mut TcpStream| {
        send(
            stream,
            Response::new("404 Not Found", "text/plain", "Not found\n"),
        )
    };
    let Some(wanted) = request.query_value("p") else {
        return not_found(stream);
    };
    // The library's files, and an open pack's.
    let roots: Vec<PathBuf> = {
        let state = app.state::<AppState>();
        let inner = state.lock();
        inner
            .library
            .iter()
            .chain(inner.pack.as_ref().map(|p| &p.work))
            .map(|l| l.root().to_path_buf())
            .collect()
    };
    let Some(path) = roots
        .iter()
        .find_map(|root| inside_library(root, Path::new(&wanted)))
    else {
        return not_found(stream);
    };
    let Some(content_type) = file_type(&path) else {
        return not_found(stream);
    };
    let Ok(mut file) = File::open(&path) else {
        return not_found(stream);
    };
    let Ok(size) = file.metadata().map(|m| m.len()) else {
        return not_found(stream);
    };
    let _ = stream.set_write_timeout(Some(Duration::from_secs(30)));
    let cache = "Cache-Control: private, max-age=300".to_string();
    match request.header("range").and_then(|r| byte_range(r, size)) {
        Some((start, end)) => {
            if file.seek(SeekFrom::Start(start)).is_err() {
                return not_found(stream);
            }
            let length = end - start + 1;
            write_head(
                stream,
                "206 Partial Content",
                content_type,
                length,
                &[
                    format!("Content-Range: bytes {start}-{end}/{size}"),
                    "Accept-Ranges: bytes".into(),
                    cache,
                ],
            );
            let _ = std::io::copy(&mut file.take(length), stream);
        }
        None => {
            write_head(
                stream,
                "200 OK",
                content_type,
                size,
                &["Accept-Ranges: bytes".into(), cache],
            );
            let _ = std::io::copy(&mut file, stream);
        }
    }
}

/// `path` if it is a file inside the library folder (after following
/// links), else None.
fn inside_library(root: &Path, path: &Path) -> Option<PathBuf> {
    let root = root.canonicalize().ok()?;
    let full = if path.is_absolute() {
        path.to_path_buf()
    } else {
        root.join(path)
    };
    let full = full.canonicalize().ok()?;
    (full.starts_with(&root) && full.is_file()).then_some(full)
}

/// The first and last byte of a `Range: bytes=…` header, within `size`.
fn byte_range(header: &str, size: u64) -> Option<(u64, u64)> {
    let spec = header.trim().strip_prefix("bytes=")?;
    if spec.contains(',') || size == 0 {
        return None;
    }
    let (a, b) = spec.split_once('-')?;
    let (start, end) = match (a.trim(), b.trim()) {
        ("", n) => {
            let n: u64 = n.parse().ok()?;
            (size.saturating_sub(n), size - 1)
        }
        (s, "") => (s.parse().ok()?, size - 1),
        (s, e) => (s.parse().ok()?, e.parse::<u64>().ok()?.min(size - 1)),
    };
    (start <= end && start < size).then_some((start, end))
}

// ---------- commands for Settings ----------

/// The remote's settings and whether it is running.
#[tauri::command]
pub async fn get_remote(state: State<'_, AppState>) -> Result<RemoteInfo, String> {
    let settings = state.lock().computer.remote.clone();
    Ok(info(&settings))
}

/// Turns the remote on or off, or moves it to another port. Turning it on
/// the first time makes a PIN.
#[tauri::command]
pub async fn set_remote(
    app: AppHandle,
    state: State<'_, AppState>,
    on: bool,
    port: u16,
) -> Result<RemoteInfo, String> {
    if port < 1024 {
        return Err("Choose a port from 1024 to 65535.".into());
    }
    let settings = {
        let mut inner = state.lock();
        let remote = &mut inner.computer.remote;
        remote.on = on;
        remote.port = port;
        if remote.pin.len() < 4 {
            remote.pin = new_pin();
        }
        let settings = remote.clone();
        state.save_computer_settings(&inner)?;
        settings
    };
    set_pin(&settings.pin);
    refresh_server(&app);
    Ok(info(&settings))
}

/// Makes a new PIN; every phone has to enter it again.
#[tauri::command]
pub async fn new_remote_pin(state: State<'_, AppState>) -> Result<RemoteInfo, String> {
    let settings = {
        let mut inner = state.lock();
        inner.computer.remote.pin = new_pin();
        let settings = inner.computer.remote.clone();
        state.save_computer_settings(&inner)?;
        settings
    };
    set_pin(&settings.pin);
    Ok(info(&settings))
}

// ---------- the QR code ----------

/// Light squares kept around a QR code, so a camera can find its edges.
const QR_MARGIN: usize = 4;
/// Pixels per square in the saved picture.
const QR_SCALE: usize = 12;

/// The address a phone opens from the QR code: the remote page with the
/// PIN after a `#`. The phone's browser reads the part after the `#` itself
/// and never sends it to this computer, and the page takes it out of the
/// address once it has signed in.
fn remote_link(settings: &RemoteSettings) -> Result<String, String> {
    let address = info(settings)
        .address
        .ok_or("Turn on the remote control first. The QR code needs its address.")?;
    Ok(qr_link(&address, &settings.pin))
}

fn qr_link(address: &str, pin: &str) -> String {
    format!("{address}/#pin={pin}")
}

/// The QR code for `text`: its width in squares, and which squares are dark,
/// row by row, with the margin around it.
fn qr_squares(text: &str) -> Result<(usize, Vec<bool>), String> {
    let code = qrcode::QrCode::new(text.as_bytes())
        .map_err(|e| format!("The QR code could not be made ({e})."))?;
    let inner = code.width();
    let colors = code.to_colors();
    let width = inner + 2 * QR_MARGIN;
    let mut dark = vec![false; width * width];
    for y in 0..inner {
        for x in 0..inner {
            dark[(y + QR_MARGIN) * width + x + QR_MARGIN] =
                colors[y * inner + x] == qrcode::Color::Dark;
        }
    }
    Ok((width, dark))
}

/// The QR code as an SVG picture, black on white.
fn qr_svg(width: usize, dark: &[bool]) -> String {
    let mut path = String::new();
    for (i, _) in dark.iter().enumerate().filter(|(_, d)| **d) {
        path.push_str(&format!("M{},{}h1v1h-1z", i % width, i / width));
    }
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {width} {width}\" \
         shape-rendering=\"crispEdges\"><rect width=\"{width}\" height=\"{width}\" \
         fill=\"#fff\"/><path d=\"{path}\" fill=\"#000\"/></svg>"
    )
}

/// The QR code as a PNG picture, black on white.
fn qr_png(width: usize, dark: &[bool]) -> Result<Vec<u8>, String> {
    let side = width * QR_SCALE;
    let mut pixels = Vec::with_capacity(side * side);
    for y in 0..side {
        for x in 0..side {
            let on = dark[(y / QR_SCALE) * width + x / QR_SCALE];
            pixels.push(if on { 0 } else { 255 });
        }
    }
    let mut out = Vec::new();
    let mut encoder = png::Encoder::new(&mut out, side as u32, side as u32);
    encoder.set_color(png::ColorType::Grayscale);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header().map_err(|e| e.to_string())?;
    writer
        .write_image_data(&pixels)
        .map_err(|e| e.to_string())?;
    writer.finish().map_err(|e| e.to_string())?;
    Ok(out)
}

/// The QR code that opens the remote page with the PIN filled in, as an SVG
/// picture for Settings.
#[tauri::command]
pub async fn remote_qr(state: State<'_, AppState>) -> Result<String, String> {
    let settings = state.lock().computer.remote.clone();
    let (width, dark) = qr_squares(&remote_link(&settings)?)?;
    Ok(qr_svg(width, &dark))
}

/// Saves the QR code as a PNG picture at `path`, to print or send.
#[tauri::command]
pub async fn save_remote_qr(state: State<'_, AppState>, path: PathBuf) -> Result<(), String> {
    let is_png = path
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("png"));
    if !is_png {
        return Err("The QR code can only be saved as a .png picture.".into());
    }
    let settings = state.lock().computer.remote.clone();
    let (width, dark) = qr_squares(&remote_link(&settings)?)?;
    remnant_core::library::write_atomic(&path, &qr_png(width, &dark)?).map_err(|e| e.to_string())
}

/// Starts the server when the app opens, if the remote, words on phones or
/// the speaker's tablet page was left on.
pub fn start(app: &AppHandle, settings: &RemoteSettings) {
    set_pin(&settings.pin);
    refresh_server(app);
}

/// The QR code for any address, as an SVG picture.
pub fn qr_svg_for(address: &str) -> Result<String, String> {
    let (width, dark) = qr_squares(address)?;
    Ok(qr_svg(width, &dark))
}

/// Turns words on phones on or off (this computer only).
#[tauri::command]
pub async fn set_words_on_phones(
    app: AppHandle,
    state: State<'_, AppState>,
    on: bool,
) -> Result<Option<String>, String> {
    let remote = {
        let mut inner = state.lock();
        inner.computer.words_on_phones = on;
        state.save_computer_settings(&inner)?;
        inner.computer.remote.clone()
    };
    refresh_server(&app);
    Ok(words_address(&remote, on))
}

fn words_address(remote: &RemoteSettings, on: bool) -> Option<String> {
    on.then(|| server_info(remote).address.map(|a| format!("{a}/words")))
        .flatten()
}

/// Words on phones: whether it is on and its address.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WordsInfo {
    pub on: bool,
    pub address: Option<String>,
    pub error: Option<String>,
}

#[tauri::command]
pub async fn get_words_on_phones(state: State<'_, AppState>) -> Result<WordsInfo, String> {
    let (on, remote) = {
        let inner = state.lock();
        (
            inner.computer.words_on_phones,
            inner.computer.remote.clone(),
        )
    };
    Ok(WordsInfo {
        on,
        address: words_address(&remote, on),
        error: on.then(|| server_info(&remote).error).flatten(),
    })
}

/// The QR code that opens the words page, as an SVG picture.
#[tauri::command]
pub async fn words_qr(state: State<'_, AppState>) -> Result<String, String> {
    let (on, remote) = {
        let inner = state.lock();
        (
            inner.computer.words_on_phones,
            inner.computer.remote.clone(),
        )
    };
    let address = words_address(&remote, on).ok_or("Turn on words on phones first.")?;
    qr_svg_for(&address)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_qr_code_holds_the_address_and_pin() {
        let link = qr_link("http://192.168.1.20:8484", "123456");
        assert_eq!(link, "http://192.168.1.20:8484/#pin=123456");
        let (width, dark) = qr_squares(&link).unwrap();
        assert_eq!(dark.len(), width * width);
        // The margin is light and the corner finder squares are dark.
        assert!(!dark[0] && !dark[QR_MARGIN - 1]);
        assert!(dark[QR_MARGIN * width + QR_MARGIN]);
        let svg = qr_svg(width, &dark);
        assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"));
        let png = qr_png(width, &dark).unwrap();
        assert_eq!(&png[1..4], b"PNG");
    }

    #[test]
    fn pins_are_six_digits() {
        for _ in 0..50 {
            let pin = new_pin();
            assert_eq!(pin.len(), 6);
            assert!(pin.chars().all(|c| c.is_ascii_digit()));
        }
        assert_ne!(new_token(), new_token());
        assert!(same_pin("123456", "123456"));
        assert!(!same_pin("123456", "123457"));
        assert!(!same_pin("12345", "123456"));
    }

    #[test]
    fn ranges_stay_inside_the_file() {
        assert_eq!(byte_range("bytes=0-1", 100), Some((0, 1)));
        assert_eq!(byte_range("bytes=10-", 100), Some((10, 99)));
        assert_eq!(byte_range("bytes=-10", 100), Some((90, 99)));
        assert_eq!(byte_range("bytes=50-500", 100), Some((50, 99)));
        assert_eq!(byte_range("bytes=200-300", 100), None);
        assert_eq!(byte_range("bytes=0-1,5-6", 100), None);
        assert_eq!(byte_range("items=0-1", 100), None);
    }

    #[test]
    fn only_library_files_are_served() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().join("lib");
        std::fs::create_dir_all(root.join("backgrounds")).unwrap();
        std::fs::write(root.join("backgrounds/a.png"), b"x").unwrap();
        std::fs::write(tmp.path().join("secret.png"), b"x").unwrap();
        assert!(inside_library(&root, &root.join("backgrounds/a.png")).is_some());
        assert!(inside_library(&root, Path::new("backgrounds/a.png")).is_some());
        assert!(inside_library(&root, &root.join("../secret.png")).is_none());
        assert!(inside_library(&root, &tmp.path().join("secret.png")).is_none());
        assert!(inside_library(&root, &root.join("backgrounds")).is_none());
        assert_eq!(file_type(Path::new("a.PNG")), Some("image/png"));
        assert_eq!(file_type(Path::new("look.json")), None);
    }

    #[test]
    fn requests_are_read_with_their_cookie_and_query() {
        assert_eq!(percent_decode("%2Ftmp%2Fa%20b.png"), "/tmp/a b.png");
        assert_eq!(percent_decode("100%"), "100%");
        let r = Request {
            method: "GET".into(),
            path: "/file".into(),
            query: "p=%2Fx.png&since=4".into(),
            headers: vec![
                ("Cookie".into(), "a=1; remnant_remote=abc".into()),
                ("Host".into(), "10.0.0.2:8484".into()),
                ("Origin".into(), "http://10.0.0.2:8484".into()),
            ],
            body: Vec::new(),
            peer: "10.0.0.9".parse().unwrap(),
        };
        assert_eq!(r.cookie(COOKIE), Some("abc"));
        assert_eq!(r.query_value("p").as_deref(), Some("/x.png"));
        assert_eq!(r.query_value("since").as_deref(), Some("4"));
        assert!(same_origin(&r));
        let mut other = r;
        other.headers[2].1 = "http://evil.example".into();
        assert!(!same_origin(&other));
    }
}
