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

/// How long the service's program may take to say what data is there.
const SAYS_WITHIN: Duration = Duration::from_secs(20);

/// The `cardinal` command: `CARDINAL_BIN` names it for a test, and it is
/// otherwise the one a person would run. Every Linux install has it; the
/// service's own program, `cardinald`, is not shipped beside it.
fn program() -> Option<PathBuf> {
    let named = std::env::var_os("CARDINAL_BIN").filter(|s| !s.is_empty());
    named.map(PathBuf::from).or_else(|| {
        let path = std::env::var_os("PATH")?;
        let mut found = std::env::split_paths(&path).map(|dir| dir.join("cardinal"));
        found.find(|c| c.is_file())
    })
}

/// What `cardinal store` says of the data the service would start on, as
/// one line of JSON, asked when no service answers: a socket says nothing
/// of why nothing listens on it. It starts nothing and changes nothing.
/// Nothing, if it cannot be asked.
pub fn why_gone() -> Option<String> {
    let (ok, said, _) = run("store")?;
    ok.then_some(said)
}

/// What `cardinal status` says when no service answers: that one is
/// starting on the data, or why the data cannot be held, or that none is
/// running. It answers at once, and starts and changes nothing. Nothing,
/// if it cannot be asked, or if a service answered it after all.
pub fn why_not_answering() -> Option<String> {
    let (ok, _, err) = run("status")?;
    (!ok).then_some(err)
}

/// Runs the `cardinal` command with one argument: whether it succeeded,
/// and what it wrote to each stream. Nothing, if it cannot be asked about
/// the same Cardinal as the window, or takes too long.
fn run(what: &str) -> Option<(bool, String, String)> {
    // The program works out its socket and its data as this window does
    // only when both are named, or neither: asked with one of them, it
    // would speak of some other Cardinal's data.
    let named = |v: &str| std::env::var_os(v).is_some_and(|s| !s.is_empty());
    if named("CARDINAL_SOCKET") != named("CARDINAL_HOME") {
        return None;
    }
    let mut child = std::process::Command::new(program()?)
        .arg(what)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::piped())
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
    let text = |b: &[u8]| String::from_utf8_lossy(b).into_owned();
    Some((out.status.success(), text(&out.stdout), text(&out.stderr)))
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
        _ => Err(said(reply["error"].as_str().unwrap_or("no answer"))),
    }
}

/// What the service said, for a person: a request the service does not know
/// means the service is older than this window, which a person can fix.
fn said(error: &str) -> String {
    if error.starts_with("unknown command") {
        "The Cardinal service on this computer is older than this window. Update it \
         (cardinal update) to do this."
            .to_owned()
    } else {
        error.to_owned()
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_request_an_older_service_does_not_know_is_said_plainly() {
        assert!(super::said("unknown command \"clip-copy\"")
            .starts_with("The Cardinal service on this computer is older"));
        assert_eq!(super::said("Ana is not listed"), "Ana is not listed");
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
