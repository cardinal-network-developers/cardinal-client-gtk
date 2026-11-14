//! The Cardinal service, as this client reaches it: one JSON request per
//! line over a socket (`apps.md#the-local-interface`). Nothing else of
//! Cardinal is linked in here.

use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::time::Duration;

use gtk::gio;
use serde_json::{json, Value};

/// The interface this client was written for.
pub const API: u64 = 1;
/// How long a reply may take. Accepting an invitation is the slowest.
const ANSWER_WITHIN: Duration = Duration::from_secs(30);
/// How often to look for a service that went away.
const LOOK_AGAIN: Duration = Duration::from_secs(2);

/// Where the service listens, as `cardinal` itself works it out.
pub fn socket() -> PathBuf {
    if let Some(s) = std::env::var_os("CARDINAL_SOCKET").filter(|s| !s.is_empty()) {
        return s.into();
    }
    if let Some(d) = std::env::var_os("XDG_RUNTIME_DIR").filter(|s| !s.is_empty()) {
        return PathBuf::from(d).join("cardinal.sock");
    }
    let home = std::env::var_os("HOME").unwrap_or_default();
    PathBuf::from(home).join(".local/share/cardinal/control.sock")
}

/// Whether anything is listening there at all, whatever it then answers.
pub fn running() -> bool {
    UnixStream::connect(socket()).is_ok()
}

/// How long the `cardinal` command may take to say why nothing answers.
const SAYS_WITHIN: Duration = Duration::from_secs(10);

/// What the `cardinal` command says when no service answers: that none is
/// running, or that it will not start on the data it finds. A socket says
/// nothing of why nothing listens on it, and on a desktop the command is
/// there to ask. `CARDINAL_BIN` names it, for a test; otherwise it is the
/// one a person would run. Nothing, if it cannot be asked.
pub fn why_gone() -> Option<String> {
    // The command works out its socket and its data as this window does
    // only when both are named, or neither: asked with one of them, it
    // would speak of some other Cardinal's data.
    let named = |v: &str| std::env::var_os(v).is_some_and(|s| !s.is_empty());
    if named("CARDINAL_SOCKET") != named("CARDINAL_HOME") {
        return None;
    }
    let program = std::env::var_os("CARDINAL_BIN").filter(|s| !s.is_empty());
    let mut child = std::process::Command::new(program.unwrap_or_else(|| "cardinal".into()))
        .arg("status")
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .ok()?;
    let asked = std::time::Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) if asked.elapsed() < SAYS_WITHIN => {
                std::thread::sleep(Duration::from_millis(20));
            }
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                return None;
            }
        }
    }
    let out = child.wait_with_output().ok()?;
    if out.status.success() {
        return None;
    }
    Some(String::from_utf8_lossy(&out.stderr).into_owned())
}

fn call(req: &Value) -> Result<Value, String> {
    let gone = |e: std::io::Error| e.to_string();
    let mut s = UnixStream::connect(socket()).map_err(gone)?;
    s.set_read_timeout(Some(ANSWER_WITHIN)).map_err(gone)?;
    writeln!(s, "{req}").map_err(gone)?;
    let mut line = String::new();
    BufReader::new(s).read_line(&mut line).map_err(gone)?;
    let reply: Value = serde_json::from_str(&line).map_err(|e| e.to_string())?;
    match reply["ok"].as_bool() {
        Some(true) => Ok(reply),
        _ => Err(reply["error"].as_str().unwrap_or("no answer").to_owned()),
    }
}

/// Asks the service something, without holding up the window.
pub async fn ask(req: Value) -> Result<Value, String> {
    match gio::spawn_blocking(move || call(&req)).await {
        Ok(reply) => reply,
        Err(_) => Err("the request failed".to_owned()),
    }
}

/// News from the service.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum News {
    /// Something changed, or the service has just been found.
    Changed,
    /// The service went away.
    Gone,
}

/// Listens for news until the window is gone.
pub fn listen() -> async_channel::Receiver<News> {
    let (tx, rx) = async_channel::unbounded();
    std::thread::spawn(move || loop {
        if let Ok(mut s) = UnixStream::connect(socket()) {
            if writeln!(s, "{}", json!({"cmd": "watch"})).is_ok() {
                for line in BufReader::new(s).lines() {
                    if line.is_err() || tx.send_blocking(News::Changed).is_err() {
                        break;
                    }
                }
            }
        }
        if tx.send_blocking(News::Gone).is_err() {
            return;
        }
        std::thread::sleep(LOOK_AGAIN);
    });
    rx
}
