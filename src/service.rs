//! The Cardinal service, as this client reaches it: one JSON request per
//! line over a socket (`apps.md#the-local-interface`). Nothing else of
//! Cardinal is linked in here.

use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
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

    /// The watch says `"window": true` while the window is shown, and
    /// watches again at once when it is shown or hidden, with no news that
    /// the service went away.
    #[test]
    fn the_watch_says_whether_the_window_is_shown() {
        use std::io::{BufRead, BufReader, Write};
        use std::os::unix::net::UnixListener;
        let dir = std::env::temp_dir().join(format!("cardinal-gtk-watch-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("s");
        let _ = std::fs::remove_file(&path);
        let listener = UnixListener::bind(&path).unwrap();
        let w = super::Watching::default();
        let (tx, rx) = async_channel::unbounded();
        let (w2, p2) = (w.clone(), path.clone());
        std::thread::spawn(move || super::watch_at(&p2, &w2, &tx));
        let next = || {
            let (s, _) = listener.accept().unwrap();
            s.set_read_timeout(Some(std::time::Duration::from_secs(5)))
                .unwrap();
            let mut line = String::new();
            BufReader::new(&s).read_line(&mut line).unwrap();
            (s, serde_json::from_str::<serde_json::Value>(&line).unwrap())
        };
        let (mut first, asked) = next();
        assert_eq!(asked, serde_json::json!({"cmd": "watch"}));
        writeln!(first, "{{}}").unwrap();
        assert_eq!(rx.recv_blocking().unwrap(), super::News::Changed);
        w.set_shown(true);
        let (_second, asked) = next();
        assert_eq!(asked, serde_json::json!({"cmd": "watch", "window": true}));
        // The same again changes nothing.
        w.set_shown(true);
        w.set_shown(false);
        let (_third, asked) = next();
        assert_eq!(asked, serde_json::json!({"cmd": "watch"}));
        assert!(
            rx.try_recv().is_err(),
            "nothing said of the service going away"
        );
        let _ = std::fs::remove_dir_all(&dir);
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

/// Says on the watch connection whether the window is shown: the service
/// keeps Bluetooth on "while Cardinal is open" (`open`, D74) while a
/// watch says `"window": true`. A change watches again at once, as the
/// other kind, with no news that the service went away.
#[derive(Clone, Default)]
pub struct Watching {
    shown: Arc<AtomicBool>,
    stream: Arc<Mutex<Option<UnixStream>>>,
}

impl Watching {
    pub fn set_shown(&self, shown: bool) {
        if self.shown.swap(shown, Ordering::SeqCst) == shown {
            return;
        }
        let held = self.stream.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(s) = held.as_ref() {
            let _ = s.shutdown(std::net::Shutdown::Both);
        }
    }
}

/// What the watch connection asks: with `"window": true` while the window is shown.
fn watch_request(window: bool) -> Value {
    if window {
        json!({"cmd": "watch", "window": true})
    } else {
        json!({"cmd": "watch"})
    }
}

/// Listens for news until the window is gone, saying whether it is shown.
pub fn listen(shown: bool) -> (async_channel::Receiver<News>, Watching) {
    let watching = Watching::default();
    watching.shown.store(shown, Ordering::SeqCst);
    let (tx, rx) = async_channel::unbounded();
    let w = watching.clone();
    std::thread::spawn(move || watch_at(&socket(), &w, &tx));
    (rx, watching)
}

fn watch_at(path: &std::path::Path, w: &Watching, tx: &async_channel::Sender<News>) {
    loop {
        let window = w.shown.load(Ordering::SeqCst);
        if let Ok(mut s) = UnixStream::connect(path) {
            *w.stream.lock().unwrap_or_else(|e| e.into_inner()) = s.try_clone().ok();
            // Shown or hidden while connecting: what is asked would be stale.
            if w.shown.load(Ordering::SeqCst) == window
                && writeln!(s, "{}", watch_request(window)).is_ok()
            {
                for line in BufReader::new(&s).lines() {
                    if line.is_err() || tx.send_blocking(News::Changed).is_err() {
                        break;
                    }
                }
            }
            w.stream.lock().unwrap_or_else(|e| e.into_inner()).take();
            if w.shown.load(Ordering::SeqCst) != window {
                continue;
            }
        }
        if tx.send_blocking(News::Gone).is_err() {
            return;
        }
        std::thread::sleep(LOOK_AGAIN);
    }
}
