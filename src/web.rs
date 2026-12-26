//! The page in the browser: a small server on 127.0.0.1 that needs a key and ends by itself half an hour after the last question.
use crate::{ask::{self, Memory}, bases::Bases, lang, system};
use anyhow::{Context, Result, bail};
use serde_json::{Value, json};
use std::{fs, io::{Read, Write}, net::TcpStream, path::PathBuf, sync::{Arc, Mutex, atomic::{AtomicBool, Ordering}}, thread, time::{Duration, Instant}};
use tiny_http::{Header, Method, Request, Response, Server};

const IDLE: Duration = Duration::from_secs(30 * 60);
const FILES: [(&str, &str, &str); 6] = [
    ("/", "text/html; charset=utf-8", include_str!("../web/index.html")),
    ("/app.js", "text/javascript; charset=utf-8", include_str!("../web/app.js")),
    ("/graph.js", "text/javascript; charset=utf-8", include_str!("../web/graph.js")),
    ("/model.js", "text/javascript; charset=utf-8", include_str!("../herdr/wiki-kit/model.js")),
    ("/style.css", "text/css; charset=utf-8", include_str!("../web/style.css")),
    ("/icon.svg", "image/svg+xml", include_str!("../web/icon.svg")),
];

fn file() -> PathBuf { system::cache_dir().join("server.json") }
fn running() -> Option<(u16, String)> {
    let v: Value = serde_json::from_str(&fs::read_to_string(file()).ok()?).ok()?;
    let (port, key) = (v["port"].as_u64()? as u16, v["key"].as_str()?.to_owned());
    // Another version answers with another page.
    (v["version"] == env!("CARGO_PKG_VERSION") && post(port, &key, "/ping")?.contains(" 200 ")).then_some((port, key))
}
fn post(port: u16, key: &str, path: &str) -> Option<String> {
    let mut s = TcpStream::connect_timeout(&([127, 0, 0, 1], port).into(), Duration::from_millis(500)).ok()?;
    s.set_read_timeout(Some(Duration::from_secs(3))).ok()?;
    write!(s, "POST {path} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nCookie: wiki-kit-{port}={key}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n").ok()?;
    let mut out = String::new();
    s.read_to_string(&mut out).ok()?;
    Some(out)
}

/// The address of the page; the server is started when none runs.
pub fn address(page: Option<&str>) -> Result<String> {
    let (port, key) = match running() {
        Some(r) => r,
        None => {
            stop();
            system::detached(&std::env::current_exe()?, &["serve"])?;
            let from = Instant::now();
            loop {
                if let Some(r) = running() { break r }
                if from.elapsed() > Duration::from_secs(10) { bail!(l!("The page did not start. See what it says: wiki-kit serve", "Страница не запустилась. Посмотреть причину: wiki-kit serve")) }
                thread::sleep(Duration::from_millis(40));
            }
        }
    };
    let hash = page.map(|p| format!("#/page/{}", percent_encoding::utf8_percent_encode(p, percent_encoding::NON_ALPHANUMERIC))).unwrap_or_default();
    Ok(format!("http://127.0.0.1:{port}/?key={key}{hash}"))
}
/// Ends the server, whichever version it is.
pub fn stop() -> bool {
    let read = || -> Option<(u16, String)> { let v: Value = serde_json::from_str(&fs::read_to_string(file()).ok()?).ok()?; Some((v["port"].as_u64()? as u16, v["key"].as_str()?.to_owned())) };
    let done = read().and_then(|(port, key)| post(port, &key, "/stop")).is_some();
    let _ = fs::remove_file(file());
    done
}

pub fn serve(port: Option<u16>) -> Result<()> {
    let server = Arc::new(Server::http(("127.0.0.1", port.unwrap_or(0))).map_err(|e| anyhow::anyhow!("{e}"))?);
    let port = server.server_addr().to_ip().context("address")?.port();
    let mut raw = [0u8; 24];
    getrandom::fill(&mut raw).map_err(|e| anyhow::anyhow!("{e}"))?;
    let key: String = raw.iter().map(|b| format!("{b:02x}")).collect();
    let _ = fs::remove_file(file());
    fs::create_dir_all(system::cache_dir())?;
    let mut options = fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)] { use std::os::unix::fs::OpenOptionsExt; options.mode(0o600); }
    options.open(file())?.write_all(json!({ "port": port, "key": key, "version": env!("CARGO_PKG_VERSION") }).to_string().as_bytes())?;
    println!("http://127.0.0.1:{port}/?key={key}");
    let site = Arc::new(Site { port, key: key.clone(), memory: Memory::default(), last: Mutex::new(Instant::now()), over: AtomicBool::new(false) });
    let hands: Vec<_> = (0..4).map(|_| { let (server, site) = (server.clone(), site.clone()); thread::spawn(move || while !site.over.load(Ordering::Relaxed) {
        match server.recv_timeout(Duration::from_secs(5)) { Ok(Some(r)) => site.take(r), Ok(None) => {} Err(_) => break }
        if site.last.lock().unwrap().elapsed() > IDLE { site.over.store(true, Ordering::Relaxed); }
    }) }).collect();
    for h in hands { let _ = h.join(); }
    // Another server may have written its own since.
    if fs::read_to_string(file()).is_ok_and(|s| s.contains(&key)) { let _ = fs::remove_file(file()); }
    Ok(())
}

struct Site { port: u16, key: String, memory: Memory, last: Mutex<Instant>, over: AtomicBool }
fn header(name: &str, value: &str) -> Header { Header::from_bytes(name, value).expect("header") }
impl Site {
    fn take(&self, mut r: Request) {
        let get = |name: &'static str| r.headers().iter().find(|h| h.field.equiv(name)).map(|h| h.value.as_str().to_owned());
        let host = get("Host").unwrap_or_default();
        let names = [format!("127.0.0.1:{}", self.port), format!("localhost:{}", self.port)];
        // Another site must neither ask by our address nor come under a name of its own.
        let ours = names.contains(&host) && get("Origin").is_none_or(|o| names.iter().any(|n| o == format!("http://{n}")));
        let cookie = format!("wiki-kit-{}={}", self.port, self.key);
        let known = get("Cookie").is_some_and(|c| c.split(';').any(|c| same(c.trim(), &cookie)));
        let url = r.url().to_owned();
        let (path, query) = url.split_once('?').unwrap_or((&url, ""));
        let param = |name: &str| query.split('&').find_map(|p| p.strip_prefix(name)?.strip_prefix('=')).map(|v| percent_encoding::percent_decode_str(v).decode_utf8_lossy().into_owned());
        if !ours { let _ = r.respond(text(403, "Forbidden")); return }
        if *r.method() == Method::Get && path == "/" && param("key").is_some_and(|k| same(&k, &self.key)) {
            // The key leaves the address, the browser keeps it.
            let _ = r.respond(text(303, "").with_header(header("Location", "/")).with_header(header("Set-Cookie", &format!("{cookie}; HttpOnly; SameSite=Strict; Path=/"))));
            return
        }
        if !known { let _ = r.respond(text(403, &l!("Open this page with the command: wiki-kit open", "Открой эту страницу командой: wiki-kit open"))); return }
        *self.last.lock().unwrap() = Instant::now();
        match (r.method().clone(), path) {
            (Method::Post, "/ping") => { let _ = r.respond(text(200, "")); }
            (Method::Post, "/stop") => { self.over.store(true, Ordering::Relaxed); let _ = r.respond(text(200, "")); }
            (Method::Post, "/ask") => {
                let mut body = String::new();
                let read = r.as_reader().take(1 << 20).read_to_string(&mut body);
                let a = read.map_err(anyhow::Error::from).and_then(|_| Ok(serde_json::from_str(&body)?)).and_then(|q| ask::answer(&self.memory, &q)).unwrap_or_else(|e| json!({ "error": format!("{e:#}") }));
                let _ = r.respond(text(200, &a.to_string()).with_header(header("Content-Type", "application/json")));
            }
            (Method::Get, "/file") => {
                let base = Bases::read().and_then(|b| b.find(param("base").as_deref())).ok();
                let path = param("path").unwrap_or_default();
                match base.and_then(|b| ask::file(&b, &path)) {
                    Some((b, kind, shown)) => {
                        let name = percent_encoding::utf8_percent_encode(path.rsplit(['/', '\\']).next().unwrap_or(""), percent_encoding::NON_ALPHANUMERIC).to_string();
                        let a = Response::from_data(b).with_header(header("Content-Type", kind)).with_header(header("X-Content-Type-Options", "nosniff")).with_header(header("Cache-Control", "no-store"))
                            .with_header(header("Content-Disposition", &format!("{}; filename*=UTF-8''{name}", if shown { "inline" } else { "attachment" })));
                        // A drawing may hold a program. The viewer of PDF is a program of the browser, and a sandbox would keep it out.
                        let _ = r.respond(if kind == "application/pdf" { a } else { a.with_header(header("Content-Security-Policy", "default-src 'none'; style-src 'unsafe-inline'; sandbox")) });
                    }
                    None => { let _ = r.respond(text(404, "")); }
                }
            }
            (Method::Get, path) => match FILES.iter().find(|f| f.0 == path) {
                Some((name, kind, body)) => { let _ = r.respond(text(200, &if *name == "/" { body.replacen("lang=\"en\"", &format!("lang=\"{}\"", lang::code()), 1) } else { (*body).to_owned() }).with_header(header("Content-Type", kind)).with_header(header("Content-Security-Policy", "default-src 'none'; script-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self'; connect-src 'self'; base-uri 'none'; form-action 'none'; frame-ancestors 'none'"))); }
                None => { let _ = r.respond(text(404, "")); }
            },
            _ => { let _ = r.respond(text(405, "")); }
        }
    }
}
fn text(code: u16, body: &str) -> Response<std::io::Cursor<Vec<u8>>> {
    Response::from_data(body.as_bytes().to_vec()).with_status_code(code).with_header(header("Cache-Control", "no-store")).with_header(header("Referrer-Policy", "no-referrer")).with_header(header("X-Content-Type-Options", "nosniff"))
}
/// The time it takes says nothing about where the first difference is.
fn same(a: &str, b: &str) -> bool { a.len() == b.len() && a.bytes().zip(b.bytes()).fold(0, |d, (x, y)| d | (x ^ y)) == 0 }
