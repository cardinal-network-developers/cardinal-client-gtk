//! The Cardinal service, as this client reaches it: one record in the base
//! encoding per message, over a socket that keeps messages apart
//! (`apps.md#the-local-interface`). Nothing else of Cardinal is linked in
//! here but the encoding.

use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;

use socket2::{Domain, SockAddr, Socket, Type};

use cardinal_interface::client::{self, Pages, Paging, Transport};
use cardinal_interface::typed::{Ask, Failed, Unencodable, Unreadable};
use cardinal_interface::{Event, MessagesArgs, MessagesReply};

use crate::api;
#[cfg(test)]
use crate::api::Value;
#[cfg(test)]
use crate::named;

/// The line this window belongs to (`cardinal_update::LINE` in the node):
/// its service's command, socket and environment are named by it, so that
/// it runs beside a 0.1.x window and service, whose are `cardinal`.
pub const LINE: &str = "cardinal2";

/// The interface this window speaks: the 2 line's, from its fresh start
/// (D194). Every service of the line says 5; none says less.
pub const API: u64 = 5;

/// Whether this window speaks the interface a service says (`hello`'s
/// `api`): 5, and only 5.
pub fn fits(api: Option<u64>) -> bool {
    api == Some(API)
}

/// What the window says, in place of everything, to a service it cannot
/// read: one whose `hello` says an interface other than this window's, or
/// a version before the line's first ([`new_enough`]). It says what it
/// knows, and nothing of what to do (D132).
pub const NOT_READ: &str =
    "Cardinal Contact's service on this computer speaks something this window \
     doesn't.";

/// The first version of the 2 line: a service that says less is not of it.
pub const FIRST: [u64; 3] = [0, 2, 0];

/// Whether this window can read what a service says, by `hello`'s
/// `version`: a version as the interface crate reads one, strictly
/// (`cardinal_interface::new_enough`), and [`FIRST`] or later, a pre-release
/// coming before its release.
pub fn new_enough(version: &str) -> bool {
    if !cardinal_interface::new_enough(version) {
        return false;
    }
    let (numbers, pre) = match version.split_once('-') {
        Some((n, pre)) => (n, Some(pre)),
        None => (version, None),
    };
    let have: Vec<u64> = numbers.split('.').filter_map(|n| n.parse().ok()).collect();
    match have.as_slice().cmp(&FIRST[..]) {
        std::cmp::Ordering::Greater => true,
        std::cmp::Ordering::Equal => pre.is_none(),
        std::cmp::Ordering::Less => false,
    }
}

/// How long a reply is waited for before the person is told that it is (the
/// Windows window's too). It is waited for all the same, as long as it takes:
/// only the connection closing, or who asked leaving, ends it.
pub const ANSWER_WITHIN: Duration = Duration::from_secs(30);
/// What is said while a reply is later than that.
pub const NO_ANSWER_YET: &str =
    "Cardinal Contact has not answered yet. It may still be doing this.";
/// How often to look for a service that went away.
const LOOK_AGAIN: Duration = Duration::from_secs(2);

/// Where the service listens, as `cardinal2` itself works it out for its
/// default data: `CARDINAL2_SOCKET`, else `cardinal2.sock` in the runtime
/// directory, else `control.sock` in `~/.local/share/cardinal2`.
pub fn socket() -> PathBuf {
    if let Some(s) = std::env::var_os("CARDINAL2_SOCKET").filter(|s| !s.is_empty()) {
        return s.into();
    }
    if let Some(d) = std::env::var_os("XDG_RUNTIME_DIR").filter(|s| !s.is_empty()) {
        return PathBuf::from(d).join(format!("{LINE}.sock"));
    }
    let home = std::env::var_os("HOME").unwrap_or_default();
    PathBuf::from(home)
        .join(".local/share")
        .join(LINE)
        .join("control.sock")
}

/// Whether anything is listening there at all, whatever it then answers:
/// a service before this interface listens on a socket of a stream, which
/// a socket of messages cannot reach.
pub fn running() -> bool {
    let path = socket();
    connect(&path).is_ok() || std::os::unix::net::UnixStream::connect(&path).is_ok()
}

/// A connection to the service: a socket of messages, room in it for the
/// largest one.
pub fn connect(path: &Path) -> io::Result<Socket> {
    let s = Socket::new(Domain::UNIX, Type::SEQPACKET, None)?;
    let _ = s.set_send_buffer_size(2 * api::MAX_MESSAGE);
    s.connect(&SockAddr::unix(path)?)?;
    Ok(s)
}

/// Sends one message.
pub fn send(s: &Socket, msg: &[u8]) -> io::Result<()> {
    if msg.len() > api::MAX_MESSAGE {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "a message is at most 256 KiB",
        ));
    }
    s.send(msg).map(|_| ())
}

/// The next message: `None` once the other side has gone.
pub fn recv(s: &Socket) -> io::Result<Option<Vec<u8>>> {
    let mut buf: Vec<u8> = Vec::with_capacity(api::MAX_MESSAGE + 1);
    let n = s.recv(buf.spare_capacity_mut())?;
    if n == 0 {
        return Ok(None);
    }
    if n > api::MAX_MESSAGE {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "the service sent a message larger than 256 KiB",
        ));
    }
    // SAFETY: `recv` wrote the first `n` bytes.
    unsafe { buf.set_len(n) };
    Ok(Some(buf))
}

/// What is said of a request the service does not know.
pub const UNKNOWN_HERE: &str =
    "Cardinal Contact's service on this computer doesn't know how to do \
     this: it speaks something this window doesn't.";

/// How long the service's program may take to say what data is there.
const SAYS_WITHIN: Duration = Duration::from_secs(20);

/// The `cardinal2` command: `CARDINAL2_BIN` names it for a test, and it is
/// otherwise the one a person would run. Every Linux install has it; the
/// service's own program, `cardinald2`, is not shipped beside it.
fn program() -> Option<PathBuf> {
    let named = std::env::var_os("CARDINAL2_BIN").filter(|s| !s.is_empty());
    named.map(PathBuf::from).or_else(|| {
        let path = std::env::var_os("PATH")?;
        let mut found = std::env::split_paths(&path).map(|dir| dir.join(LINE));
        found.find(|c| c.is_file())
    })
}

/// What `cardinal2 store` says of the data the service would start on, as
/// the record `cardinald --store` writes (`apps.md`, What the program
/// says), asked when no service answers: a socket says nothing of why
/// nothing listens on it. It starts nothing and changes nothing. Nothing,
/// if it cannot be asked, or what it wrote is not that record.
pub fn why_gone() -> Option<cardinal_interface::StoreReply> {
    let (ok, said, _) = run("store")?;
    ok.then(|| store_said(&said))?
}

/// What the program wrote when asked `--store`, read typed as its record,
/// numbered as a reply is: nothing where it is not that record, or says it
/// failed.
pub(crate) fn store_said(msg: &[u8]) -> Option<cardinal_interface::StoreReply> {
    use cardinal_interface::typed::{reply_done, reply_fields, At, Walk};
    let mut c = cardinal_encoding::Cursor::new(msg);
    let mut w = Walk::open(&mut c);
    let mut failed = None;
    reply_done(&mut w, msg, &mut failed).ok()?.then_some(())?;
    reply_fields(&mut w, msg, &At::Top("--store")).ok()
}

/// What `cardinal2 status` says when no service answers: that one is
/// starting on the data, or why the data cannot be held, or that none is
/// running. It answers at once, and starts and changes nothing. Nothing,
/// if it cannot be asked, or if a service answered it after all.
pub fn why_not_answering() -> Option<String> {
    let (ok, _, err) = run("status")?;
    (!ok).then_some(err)
}

/// Runs the `cardinal2` command with one argument: whether it succeeded,
/// what it wrote to its standard output as it is, and to its standard
/// error as text. Nothing, if it cannot be asked about
/// the same Cardinal as the window, or takes too long.
fn run(what: &str) -> Option<(bool, Vec<u8>, String)> {
    // The program works out its socket and its data as this window does
    // only when both are named, or neither: asked with one of them, it
    // would speak of some other Cardinal's data.
    let named = |v: &str| std::env::var_os(v).is_some_and(|s| !s.is_empty());
    if named("CARDINAL2_SOCKET") != named("CARDINAL2_HOME") {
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
    let err = String::from_utf8_lossy(&out.stderr).into_owned();
    Some((out.status.success(), out.stdout, err))
}

// ---- The old way by name, kept for the tests that show the typed way
// ---- asks and joins as it did (TYPED.md, the proofs) ----

/// Sends a request on a connection and reads its reply.
#[cfg(test)]
fn exchange(s: &Socket, req: &Value) -> Result<Value, api::Refused> {
    let gone = |e: io::Error| api::Refused::new(api::MALFORMED, e.to_string());
    let (spec, msg) = api::encode_request(req)?;
    send(s, &msg).map_err(gone)?;
    let reply = recv(s)
        .map_err(gone)?
        .ok_or_else(|| api::Refused::new(api::MALFORMED, "the service closed the connection"))?;
    api::decode_reply(spec, &reply)
}

/// Where to ask from to go on past an item too large for a message on its
/// own, which error 4 names (`apps.md`, Pages): `after` one more than its
/// place, or `before` its id. Nothing, where the error does not say.
#[cfg(test)]
fn past(r: &api::Refused, before: bool) -> Option<Value> {
    if r.status != api::TOO_LARGE {
        return None;
    }
    match before {
        false => r.at.map(|at| Value::Uint(at + 1)),
        true => r.id.as_deref().map(|id| api::id(&hex::encode(id))),
    }
}

/// A request's whole answer on a connection, page by page where it comes
/// in pages. An item too large for a message on its own is left out, and
/// the rest is shown.
#[cfg(test)]
pub(crate) fn pages(s: &Socket, req: &Value) -> Result<Value, api::Refused> {
    let paged = api::request(req["cmd"].as_str().unwrap_or(""))
        .filter(|spec| spec.page != api::Page::Whole && req.get("limit").is_none());
    let Some(spec) = paged else {
        return exchange(s, req);
    };
    let lists = api::paged_lists(spec);
    let before = matches!(spec.page, api::Page::Before { .. });
    let cursor = if before { "before" } else { "after" };
    let mut whole: Option<Value> = None;
    let mut asked = req.clone();
    let mut left_out = 0;
    for _ in 0..MOST_PAGES {
        let page = match exchange(s, &asked) {
            Ok(page) => page,
            Err(r) => {
                asked[cursor] = past(&r, before).ok_or(r)?;
                left_out += 1;
                continue;
            }
        };
        let next = page["next"].clone();
        let more = page["more"] == true && !next.is_null();
        match whole.as_mut() {
            None => whole = Some(page),
            Some(w) => {
                for list in &lists {
                    let Some(items) = page[*list].as_array() else {
                        continue;
                    };
                    let had = match std::mem::take(&mut w[*list]) {
                        Value::List(v) => v,
                        _ => Vec::new(),
                    };
                    // A page back from the newest is older than the last.
                    w[*list] = Value::List(if before {
                        items.iter().cloned().chain(had).collect()
                    } else {
                        had.into_iter().chain(items.iter().cloned()).collect()
                    });
                }
            }
        }
        if !more {
            break;
        }
        asked[cursor] = next;
    }
    if left_out > 0 {
        let cmd = req["cmd"].as_str().unwrap_or("");
        eprintln!("cardinal2-gtk: {left_out} of {cmd}'s items too large for a message left out");
    }
    let mut whole = whole.unwrap_or_default();
    if let Some(m) = whole.as_object_mut() {
        m.remove("more");
        m.remove("next");
    }
    Ok(whole)
}

/// The most pages one answer is asked in, against a cursor that never ends.
#[cfg(test)]
const MOST_PAGES: usize = 10_000;

/// What the service said, for a person: of a request the service does not
/// know, what is known, and nothing of what to do (D132).
fn said(r: &api::Refused) -> String {
    if r.status == api::UNKNOWN_REQUEST {
        UNKNOWN_HERE.to_owned()
    } else {
        // Wherever the 24 words are typed, a slip in them is said alike.
        crate::storing::words_refused(&r.why)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cardinal_encoding::Record;

    /// Only a service of the 2 line is read: one that says interface 5 and
    /// is 0.2.0 or later. Earlier versions, a pre-release of 0.2.0, one
    /// whose version cannot be read, and every other interface, the 1
    /// line's 2 to 4 among them, are said in the same words, with nothing
    /// of updating (D132).
    #[test]
    fn only_a_service_of_the_2_line_is_read() {
        for old in [
            "0.1.31",
            "0.1.27",
            "0.2.0-rc1",
            "0.0.99",
            "v0.2.0",
            "stand-in",
            "",
            "0.2",
        ] {
            assert!(!new_enough(old), "{old}");
        }
        for new in ["0.2.0", "0.2.1", "0.3.0", "1.0.0", "0.2.1-rc1"] {
            assert!(new_enough(new), "{new}");
        }
        for api in [None, Some(2), Some(3), Some(4), Some(6)] {
            assert!(!fits(api), "{api:?}");
        }
        assert!(fits(Some(5)));
        for words in [NOT_READ, UNKNOWN_HERE] {
            let l = words.to_lowercase();
            for never in ["update", "older", "newer", "cardinal update"] {
                assert!(!l.contains(never), "{words}");
            }
        }
    }

    #[test]
    fn a_request_the_service_does_not_know_is_said_plainly() {
        let unknown = api::Refused::new(api::UNKNOWN_REQUEST, "this service has no request 105");
        assert_eq!(said(&unknown), UNKNOWN_HERE);
        let failed = api::Refused::new(1, "Ana is not listed");
        assert_eq!(said(&failed), "Ana is not listed");
    }

    /// The service is looked for where `cardinal2` puts it, never where
    /// the 0.1.x service is: `CARDINAL2_SOCKET`, else `cardinal2.sock` in
    /// the runtime directory. `CARDINAL_SOCKET` is the other line's.
    #[test]
    fn the_service_is_looked_for_where_cardinal2_listens() {
        // No other test asks where the service is but the one of streams,
        // which sets CARDINAL2_SOCKET; this one runs in a child, alone.
        let out = std::process::Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "service::tests::where_the_service_is",
                "--nocapture",
            ])
            .env_remove("CARDINAL2_SOCKET")
            .env("CARDINAL_SOCKET", "/nowhere/cardinal.sock")
            .env("XDG_RUNTIME_DIR", "/run/user/1000")
            .env("CARDINAL_GTK_WHERE", "1")
            .output()
            .unwrap();
        let said = String::from_utf8_lossy(&out.stdout);
        assert!(
            said.contains("AT /run/user/1000/cardinal2.sock\n"),
            "{said}"
        );
    }

    /// For the test above, in its own process.
    #[test]
    fn where_the_service_is() {
        if std::env::var_os("CARDINAL_GTK_WHERE").is_some() {
            println!("AT {}", socket().display());
        }
    }

    /// A service older than this interface, on a socket of a stream, is
    /// still a service running: one of another version.
    #[test]
    fn a_service_of_streams_is_running_all_the_same() {
        let dir = std::env::temp_dir().join(format!("cardinal-gtk-old-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("s");
        let _ = std::fs::remove_file(&path);
        let _old = std::os::unix::net::UnixListener::bind(&path).unwrap();
        assert!(
            connect(&path).is_err(),
            "a socket of messages reaches no stream"
        );
        // No other test asks where the service is.
        std::env::set_var("CARDINAL2_SOCKET", &path);
        assert!(running());
        let _ = std::fs::remove_dir_all(&dir);
        assert!(!running());
    }

    /// A service of messages at a path of its own, for a test.
    fn listening(name: &str) -> (PathBuf, Socket) {
        let dir = std::env::temp_dir().join(format!("cardinal-gtk-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("s");
        let _ = std::fs::remove_file(&path);
        let l = Socket::new(Domain::UNIX, Type::SEQPACKET, None).unwrap();
        l.bind(&SockAddr::unix(&path).unwrap()).unwrap();
        l.listen(4).unwrap();
        (path, l)
    }

    /// The watch says `window` while the window is shown, and watches
    /// again at once when it is shown or hidden, with no news that the
    /// service went away. Its reply comes first, then the events. What an
    /// invitation did is told only while shown: hidden, the service keeps
    /// it for the next watch with `window`, which hears it after the reply.
    #[test]
    fn the_watch_says_whether_the_window_is_shown() {
        let (path, listener) = listening("watch");
        let w = Watching::default();
        let (tx, rx) = async_channel::unbounded();
        let (w2, p2) = (w.clone(), path.clone());
        std::thread::spawn(move || watch_at(&p2, &w2, &tx));
        let next = || {
            let (s, _) = listener.accept().unwrap();
            s.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
            let asked = Record::decode(&recv(&s).unwrap().unwrap()).unwrap();
            (s, asked.to_string())
        };
        let (first, asked) = next();
        assert_eq!(asked, "{0: 3}");
        send(&first, &Record::new().with(0, 0u64).encode()).unwrap();
        send(&first, &Record::new().with(0, 1u64).with(1, 1u64).encode()).unwrap();
        assert_eq!(rx.recv_blocking().unwrap(), News::Changed);
        // Hidden, what an invitation did is not told: it waits for the
        // window to be shown.
        send(
            &first,
            &Record::new()
                .with(0, 2u64)
                .with(1, [5u8; 8])
                .with(2, "Cy")
                .encode(),
        )
        .unwrap();
        send(&first, &Record::new().with(0, 1u64).with(1, 2u64).encode()).unwrap();
        assert_eq!(rx.recv_blocking().unwrap(), News::Changed);
        w.set_shown(true);
        let (shown, asked) = next();
        assert_eq!(asked, "{0: 3, 1: 1}");
        send(&shown, &Record::new().with(0, 0u64).encode()).unwrap();
        // What an invitation did is told as it comes (D109, D110), or as it
        // was kept, after the reply; and an event this window does not
        // know says nothing. Each names the contact by the start of their
        // identity, the 8 bytes `contacts` gives; the whole of it is not
        // theirs to read.
        send(
            &shown,
            &Record::new()
                .with(0, 2u64)
                .with(1, [6u8; 32])
                .with(2, "Ana")
                .encode(),
        )
        .unwrap();
        send(
            &shown,
            &Record::new()
                .with(0, 2u64)
                .with(1, [7u8; 8])
                .with(2, "Ana")
                .encode(),
        )
        .unwrap();
        assert_eq!(
            rx.recv_blocking().unwrap(),
            News::Reached {
                identity: [7; 8],
                name: "Ana".into(),
                same: Vec::new()
            }
        );
        send(&shown, &Record::new().with(0, 9u64).with(1, 1u64).encode()).unwrap();
        let made = Record::new()
            .with(0, 3u64)
            .with(1, [8u8; 8])
            .with(2, "Bob")
            .with(3, "Thunder")
            .with(4, "Bob");
        send(&shown, &made.encode()).unwrap();
        assert_eq!(
            rx.recv_blocking().unwrap(),
            News::NewContact {
                identity: [8; 8],
                name: "Bob".into(),
                suggested: Some("Thunder".into()),
                meant_for: Some("Bob".into()),
                same: Vec::new(),
            }
        );
        // Events 4 to 7, as the interface's table gives them: a contact
        // renamed, an invitation refused, a key refused (MUST tell), and
        // two moves at once (MUST tell).
        // Events 2 to 4 carry the same-name warning (interface.md, "Same
        // names").
        let other = Record::new()
            .with(2, [14u8; 8])
            .with(4, "robert")
            .with(5, "self-given");
        let renamed = Record::new()
            .with(0, 4u64)
            .with(1, [9u8; 8])
            .with(2, "Robert")
            .with(3, vec![cardinal_encoding::Value::Record(other)]);
        send(&shown, &renamed.encode()).unwrap();
        assert_eq!(
            rx.recv_blocking().unwrap(),
            News::Renamed {
                identity: [9; 8],
                name: "Robert".into(),
                same: vec![cardinal_interface::new!(cardinal_interface::SameName {
                    identity: [14; 8],
                    name: "robert".into(),
                    source: "self-given".into()
                })]
            }
        );
        let refused = Record::new()
            .with(0, 5u64)
            .with(1, [10u8; 8])
            .with(2, "“Eve” used your invitation; nothing was made");
        send(&shown, &refused.encode()).unwrap();
        assert_eq!(
            rx.recv_blocking().unwrap(),
            News::InvitationRefused {
                identity: [10; 8],
                text: "“Eve” used your invitation; nothing was made".into()
            }
        );
        let key = Record::new()
            .with(0, 6u64)
            .with(1, [11u8; 8])
            .with(2, "Ana")
            .with(3, [12u8; 32])
            .with(4, 2u64);
        send(&shown, &key.encode()).unwrap();
        assert_eq!(
            rx.recv_blocking().unwrap(),
            News::SpaceKeyRefused {
                identity: [11; 8],
                name: "Ana".into(),
                suite: 2
            }
        );
        let moved = Record::new().with(0, 7u64).with(1, [13u8; 8]).with(2, "Bo");
        send(&shown, &moved.encode()).unwrap();
        assert_eq!(
            rx.recv_blocking().unwrap(),
            News::MovedAtOnce {
                identity: [13; 8],
                name: "Bo".into()
            }
        );
        let invited = Record::new()
            .with(0, 8u64)
            .with(1, [15u8; 8])
            .with(2, "Bo")
            .with(3, [16u8; 32])
            .with(4, "Club")
            .with(5, [17u8; 16]);
        send(&shown, &invited.encode()).unwrap();
        assert_eq!(
            rx.recv_blocking().unwrap(),
            News::Invited(crate::invited::Told {
                identity: [15; 8],
                name: "Bo".into(),
                space_name: "Club".into(),
                id: [17; 16]
            })
        );
        // The same again changes nothing.
        w.set_shown(true);
        w.set_shown(false);
        let (_third, asked) = next();
        assert_eq!(asked, "{0: 3}");
        assert!(
            rx.try_recv().is_err(),
            "nothing said of the service going away"
        );
        let _ = std::fs::remove_dir_all(path.parent().unwrap());
    }

    /// An answer in pages is asked for page by page on one connection,
    /// from where the last ended, and given whole.
    #[test]
    fn pages_are_asked_for_until_there_are_no_more() {
        let (path, listener) = listening("pages");
        let serve = std::thread::spawn(move || {
            let (s, _) = listener.accept().unwrap();
            s.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
            let mut asked = Vec::new();
            for page in 0..3u64 {
                let r = Record::decode(&recv(&s).unwrap().unwrap()).unwrap();
                asked.push(r.to_string());
                let item = |n: &str| cardinal_encoding::Value::Record(Record::new().with(5, n));
                let mut reply = Record::new()
                    .with(0, 0u64)
                    .with(2, vec![item(&format!("Sam {page}"))])
                    .with(3, page < 2);
                if page < 2 {
                    reply.insert(4, page + 1);
                }
                send(&s, &reply.encode()).unwrap();
            }
            asked
        });
        let s = connect(&path).unwrap();
        s.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
        let whole = pages(&s, &named!({"cmd": "conversations"})).unwrap();
        let names: Vec<&str> = whole["conversations"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|c| c["name"].as_str())
            .collect();
        assert_eq!(names, ["Sam 0", "Sam 1", "Sam 2"]);
        assert!(whole.get("more").is_none() && whole.get("next").is_none());
        assert_eq!(
            serve.join().unwrap(),
            ["{0: 33}", "{0: 33, 1: 1}", "{0: 33, 1: 2}"]
        );
        let _ = std::fs::remove_dir_all(path.parent().unwrap());
    }

    /// An item too large for a message on its own is left out, and the
    /// rest of the answer is asked for past it: after one more than its
    /// place, or before its id.
    #[test]
    fn an_item_too_large_is_left_out_and_the_rest_shown() {
        let (path, listener) = listening("large");
        let serve = std::thread::spawn(move || {
            let (s, _) = listener.accept().unwrap();
            s.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
            let member = |name: &str| {
                cardinal_encoding::Value::Record(Record::new().with(5, name.to_owned()))
            };
            let mut asked = Vec::new();
            let mut answer = |reply: Record| {
                let r = Record::decode(&recv(&s).unwrap().unwrap()).unwrap();
                asked.push(r.to_string());
                send(&s, &reply.encode()).unwrap();
            };
            answer(
                Record::new()
                    .with(0, 0u64)
                    .with(3, vec![member("Bo"), member("Cy")])
                    .with(5, true)
                    .with(6, 2u64),
            );
            answer(
                Record::new()
                    .with(0, api::TOO_LARGE)
                    .with(1, "that member is too large to send")
                    .with(2, 2u64),
            );
            answer(
                Record::new()
                    .with(0, 0u64)
                    .with(3, vec![member("Eve")])
                    .with(5, false),
            );
            // Back from the newest: before the one too large.
            answer(
                Record::new()
                    .with(0, api::TOO_LARGE)
                    .with(1, "that message is too large to send")
                    .with(2, 9u64)
                    .with(3, vec![9u8; 16]),
            );
            answer(
                Record::new()
                    .with(0, 0u64)
                    .with(
                        3,
                        vec![cardinal_encoding::Value::Record(
                            Record::new().with(4, vec![8u8; 16]).with(11, "m8"),
                        )],
                    )
                    .with(5, false),
            );
            asked
        });
        let s = connect(&path).unwrap();
        s.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
        let group = "ab".repeat(32);
        let req = named!({"cmd": "group-members", "group": api::id(&group)});
        let v = pages(&s, &req).unwrap();
        let names: Vec<&str> = v["members"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|m| m["name"].as_str())
            .collect();
        assert_eq!(names, ["Bo", "Cy", "Eve"]);
        let req = named!({"cmd": "messages", "who": api::id("ab".repeat(8).as_str())});
        let (v, older) = back_from_newest(&s, &req, 20, &|_| false).unwrap();
        assert_eq!(v["messages"][0]["text"], "m8");
        assert!(!older);
        let g = format!("h'{group}'");
        assert_eq!(
            serve.join().unwrap(),
            [
                format!("{{0: 78, 1: {g}}}"),
                format!("{{0: 78, 1: {g}, 2: 2}}"),
                format!("{{0: 78, 1: {g}, 2: 3}}"),
                "{0: 34, 1: h'abababababababab', 4: 20}".to_owned(),
                format!(
                    "{{0: 34, 1: h'abababababababab', 3: h'{}', 4: 20}}",
                    "09".repeat(16)
                ),
            ]
        );
        let _ = std::fs::remove_dir_all(path.parent().unwrap());
    }

    /// A conversation is asked for back from the newest, a page at a time
    /// before the oldest had, until there are enough.
    #[test]
    fn messages_are_asked_for_back_from_the_newest_until_enough() {
        let (path, listener) = listening("back");
        let serve = std::thread::spawn(move || {
            let (s, _) = listener.accept().unwrap();
            s.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
            let mut asked = Vec::new();
            // Six messages, ids 1 to 6: pages of two, back from the newest.
            for page in 0..2u64 {
                let r = Record::decode(&recv(&s).unwrap().unwrap()).unwrap();
                asked.push(r.to_string());
                let top = 6 - 2 * page;
                let m = |id: u64| {
                    cardinal_encoding::Value::Record(
                        Record::new()
                            .with(4, vec![id as u8; 16])
                            .with(11, format!("m{id}")),
                    )
                };
                let reply = Record::new()
                    .with(0, 0u64)
                    .with(3, vec![m(top - 1), m(top)])
                    .with(5, true)
                    .with(6, vec![(top - 1) as u8; 16]);
                send(&s, &reply.encode()).unwrap();
            }
            asked
        });
        let s = connect(&path).unwrap();
        s.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
        let req = named!({"cmd": "messages", "who": api::id("ab".repeat(8).as_str())});
        let (v, older) = back_from_newest(&s, &req, 2, &|m| m.len() >= 3).unwrap();
        let texts: Vec<&str> = v["messages"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|m| m["text"].as_str())
            .collect();
        assert_eq!(texts, ["m3", "m4", "m5", "m6"]);
        assert!(older, "two are older still");
        assert_eq!(
            serve.join().unwrap(),
            [
                "{0: 34, 1: h'abababababababab', 4: 2}".to_owned(),
                format!(
                    "{{0: 34, 1: h'abababababababab', 3: h'{}', 4: 2}}",
                    "05".repeat(16)
                )
            ]
        );
        let _ = std::fs::remove_dir_all(path.parent().unwrap());
    }

    // ---- The typed pager: the crate's client over the window's socket ----

    use cardinal_interface::typed::reply_message;
    use cardinal_interface::{self as iface, new};

    /// A service of the test's own on a socket of messages, answering each
    /// request with the next of `replies`, in order: a connection to it,
    /// and, once that is dropped, what was asked of it, as the text
    /// rendering shows a record, and "more" for a request asked after the
    /// last reply.
    fn scripted(
        name: &str,
        replies: Vec<Vec<u8>>,
    ) -> (Socket, std::thread::JoinHandle<Vec<String>>) {
        let (path, listener) = listening(name);
        let s = connect(&path).unwrap();
        s.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
        let served = std::thread::spawn(move || {
            let (s, _) = listener.accept().unwrap();
            s.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
            let mut asked = Vec::new();
            let mut replies = replies.into_iter();
            while let Ok(Some(msg)) = recv(&s) {
                asked.push(Record::decode(&msg).unwrap().to_string());
                match replies.next() {
                    Some(reply) => send(&s, &reply).unwrap(),
                    None => {
                        asked.push("more".into());
                        break;
                    }
                }
            }
            let _ = std::fs::remove_dir_all(path.parent().unwrap());
            asked
        });
        (s, served)
    }

    /// What was asked of a scripted service, once the window is done.
    fn asked(s: Socket, served: std::thread::JoinHandle<Vec<String>>) -> Vec<String> {
        drop(s);
        served.join().unwrap()
    }

    fn conversation(name: &str) -> iface::Conversation {
        let reach = new!(iface::ContactReach {
            named: Vec::new(),
            said_no: false,
            shared: false,
            waiting: false
        });
        new!(iface::Conversation {
            connected: false,
            id: [1; 8],
            introductions: false,
            name: name.into(),
            nearby: false,
            own: false,
            reach,
            relayed: false,
            trusted: true,
            unread: 0
        })
    }

    /// A page of conversations, as the service cuts one.
    fn conversations(names: &[&str], next: Option<u64>) -> Vec<u8> {
        let reply = iface::ConversationsReply {
            next,
            ..new!(iface::ConversationsReply {
                conversations: names.iter().map(|n| conversation(n)).collect(),
                more: next.is_some()
            })
        };
        reply_message("conversations", &reply)
    }

    fn file(name: &str) -> iface::File {
        new!(iface::File {
            folder: false,
            name: name.into()
        })
    }

    /// A page of a folder.
    fn files(names: &[&str], next: Option<u64>) -> Vec<u8> {
        let place = new!(iface::Place {
            kind: "mine".into()
        });
        let reply = iface::FilesReply {
            next,
            ..new!(iface::FilesReply {
                files: names.iter().map(|n| file(n)).collect(),
                path: "Trip".into(),
                place,
                more: next.is_some()
            })
        };
        reply_message("files", &reply)
    }

    fn message(id: u8) -> iface::Message {
        new!(iface::Message {
            attachments: Vec::new(),
            edited: false,
            id: [id; 16],
            mine: false,
            reactions: Vec::new(),
            text: format!("m{id}")
        })
    }

    /// A page of a conversation, back from the newest: `ids` oldest first,
    /// and, if more are older, the message the next page ends before.
    fn messages(ids: &[u8], next: Option<u8>) -> Vec<u8> {
        let reply = iface::MessagesReply {
            next: next.map(|n| [n; 16]),
            ..new!(iface::MessagesReply {
                messages: ids.iter().map(|i| message(*i)).collect(),
                more: next.is_some()
            })
        };
        reply_message("messages", &reply)
    }

    /// Error 4: the item at `at` (with its id) too large for a message.
    fn too_large(at: u64, id: Option<[u8; 16]>) -> Vec<u8> {
        iface::typed::too_large_message(
            "that item is too large to send",
            at,
            id.as_ref().map(|i| &i[..]),
        )
    }

    fn folder(path: &str) -> iface::FilesArgs {
        iface::FilesArgs {
            path: Some(path.into()),
            ..iface::FilesArgs::new()
        }
    }

    fn texts(m: &iface::MessagesReply) -> Vec<String> {
        m.messages.iter().map(|m| m.text.clone()).collect()
    }

    /// A list in pages, asked typed: every page, from where the last
    /// ended, joined in order, with no `more` or `next` left; the same
    /// requests as the way by name asked, and the same list.
    #[test]
    fn typed_pages_are_asked_and_joined_as_by_name() {
        let script = || {
            vec![
                conversations(&["Sam 0"], Some(1)),
                conversations(&["Sam 1"], Some(2)),
                conversations(&["Sam 2"], None),
            ]
        };
        let (s, served) = scripted("pages-old", script());
        let old = pages(&s, &named!({"cmd": "conversations"})).unwrap();
        let old_names: Vec<&str> = old["conversations"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|c| c["name"].as_str())
            .collect();
        let by_name = asked(s, served);
        let (s, served) = scripted("pages-typed", script());
        let new = whole_on(&s, &iface::ConversationsArgs::new()).unwrap();
        let names: Vec<&str> = new.conversations.iter().map(|c| c.name.as_str()).collect();
        assert_eq!(names, ["Sam 0", "Sam 1", "Sam 2"]);
        assert_eq!(names, old_names);
        assert_eq!((new.more, new.next), (false, None));
        let typed = asked(s, served);
        assert_eq!(typed, ["{0: 33}", "{0: 33, 1: 1}", "{0: 33, 1: 2}"]);
        assert_eq!(typed, by_name);
    }

    /// A conversation back from the newest, typed: a page of two at a
    /// time, before the oldest had, until there are enough; whether older
    /// ones are left. As the way by name asked and read it.
    #[test]
    fn typed_messages_are_asked_back_from_the_newest_as_by_name() {
        let script = || vec![messages(&[5, 6], Some(5)), messages(&[3, 4], Some(3))];
        let who = [0xab; 8];
        let (s, served) = scripted("back-old", script());
        let req = named!({"cmd": "messages", "who": api::id(&hex::encode(who))});
        let (old, old_more) = back_from_newest(&s, &req, 2, &|m| m.len() >= 3).unwrap();
        let old_texts: Vec<&str> = old["messages"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|m| m["text"].as_str())
            .collect();
        let by_name = asked(s, served);
        let (s, served) = scripted("back-typed", script());
        let args = MessagesArgs {
            who: Some(cardinal_interface::typed::Reference::Id(who.to_vec())),
            ..MessagesArgs::new()
        };
        let (new, more) = back_from_newest_on(&s, &args, 2, &|m| m.len() >= 3).unwrap();
        assert_eq!(texts(&new), ["m3", "m4", "m5", "m6"]);
        assert_eq!(texts(&new), old_texts);
        assert!(more && old_more, "two are older still");
        assert_eq!((new.more, new.next), (false, None));
        let typed = asked(s, served);
        assert_eq!(
            typed,
            [
                "{0: 34, 1: h'abababababababab', 4: 2}".to_owned(),
                format!(
                    "{{0: 34, 1: h'abababababababab', 3: h'{}', 4: 2}}",
                    "05".repeat(16)
                ),
            ]
        );
        assert_eq!(typed, by_name);
    }

    /// An item too large for a message on its own is left out and the rest
    /// asked for past it, typed as by name: after one more than its place,
    /// or before its id.
    #[test]
    fn typed_pages_go_past_an_item_too_large_as_by_name() {
        let script = || {
            vec![
                files(&["a", "b"], Some(2)),
                too_large(2, None),
                files(&["d"], None),
            ]
        };
        let (s, served) = scripted("large-old", script());
        let old = pages(&s, &named!({"cmd": "files", "path": "Trip"})).unwrap();
        let old_names: Vec<&str> = old["files"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|f| f["name"].as_str())
            .collect();
        let by_name = asked(s, served);
        let (s, served) = scripted("large-typed", script());
        let new = whole_on(&s, &folder("Trip")).unwrap();
        let names: Vec<&str> = new.files.iter().map(|f| f.name.as_str()).collect();
        assert_eq!(names, ["a", "b", "d"]);
        assert_eq!(names, old_names);
        let typed = asked(s, served);
        assert_eq!(
            typed,
            [
                "{0: 120, 1: \"Trip\"}",
                "{0: 120, 1: \"Trip\", 2: 2}",
                "{0: 120, 1: \"Trip\", 2: 3}"
            ]
        );
        assert_eq!(typed, by_name);

        // Back from the newest: before the one too large.
        let script = || vec![too_large(9, Some([9; 16])), messages(&[8], None)];
        let who = [0xab; 8];
        let (s, served) = scripted("large-back-old", script());
        let req = named!({"cmd": "messages", "who": api::id(&hex::encode(who))});
        let (old, old_more) = back_from_newest(&s, &req, 20, &|_| false).unwrap();
        assert_eq!(old["messages"][0]["text"], "m8");
        let by_name = asked(s, served);
        let (s, served) = scripted("large-back-typed", script());
        let args = MessagesArgs {
            who: Some(cardinal_interface::typed::Reference::Id(who.to_vec())),
            ..MessagesArgs::new()
        };
        let (new, more) = back_from_newest_on(&s, &args, 20, &|_| false).unwrap();
        assert_eq!(texts(&new), ["m8"]);
        assert!(!more && !old_more);
        let typed = asked(s, served);
        assert_eq!(
            typed,
            [
                "{0: 34, 1: h'abababababababab', 4: 20}".to_owned(),
                format!(
                    "{{0: 34, 1: h'abababababababab', 3: h'{}', 4: 20}}",
                    "09".repeat(16)
                ),
            ]
        );
        assert_eq!(typed, by_name);
    }

    /// A folder whose every entry is too large for a message: each is left
    /// out, and the answer is the empty folder the service gives after the
    /// last, as the crate answers it (and as the way by name did).
    #[test]
    fn every_item_too_large_is_an_empty_answer() {
        let script = || {
            vec![
                too_large(0, None),
                too_large(1, None),
                too_large(2, None),
                files(&[], None),
            ]
        };
        let (s, served) = scripted("all-large-old", script());
        let old = pages(&s, &named!({"cmd": "files", "path": "Trip"})).unwrap();
        assert_eq!(old["files"].as_array().map(Vec::len), Some(0));
        let by_name = asked(s, served);
        let (s, served) = scripted("all-large-typed", script());
        let new = whole_on(&s, &folder("Trip")).unwrap();
        assert!(new.files.is_empty());
        assert_eq!(new.path, "Trip");
        let typed = asked(s, served);
        assert_eq!(typed.len(), 4, "{typed:?}");
        assert_eq!(typed.last().unwrap(), "{0: 120, 1: \"Trip\", 2: 3}");
        assert_eq!(typed, by_name);
    }

    /// A page that adds nothing ends the asking, whatever it says of more:
    /// the answer is what came before it.
    #[test]
    fn a_page_that_adds_nothing_ends_the_asking() {
        let script = vec![
            conversations(&["Sam 0"], Some(1)),
            conversations(&[], Some(2)),
        ];
        let (s, served) = scripted("nothing-added", script);
        let new = whole_on(&s, &iface::ConversationsArgs::new()).unwrap();
        let names: Vec<&str> = new.conversations.iter().map(|c| c.name.as_str()).collect();
        assert_eq!(names, ["Sam 0"]);
        assert_eq!(asked(s, served), ["{0: 33}", "{0: 33, 1: 1}"]);
        // Back from the newest, the same.
        let script = vec![messages(&[5, 6], Some(5)), messages(&[], Some(4))];
        let (s, served) = scripted("nothing-older", script);
        let args = MessagesArgs {
            who: Some(cardinal_interface::typed::Reference::Id(vec![0xab; 8])),
            ..MessagesArgs::new()
        };
        let (new, _) = back_from_newest_on(&s, &args, 2, &|_| false).unwrap();
        assert_eq!(texts(&new), ["m5", "m6"]);
        assert_eq!(asked(s, served).len(), 2);
    }

    /// Paging moves forward: an error 4 naming an item before where the
    /// page began, or the very message it asked before, ends the asking
    /// with that error, which the window says.
    #[test]
    fn an_item_too_large_behind_the_page_ends_the_asking() {
        let script = vec![files(&["a", "b"], Some(2)), too_large(0, None)];
        let (s, served) = scripted("behind", script);
        let e = whole_on(&s, &folder("Trip")).unwrap_err();
        assert_eq!((e.status, e.at), (api::TOO_LARGE, Some(0)));
        assert_eq!(e.why, "that item is too large to send");
        assert_eq!(asked(s, served).len(), 2);
        let script = vec![messages(&[5, 6], Some(5)), too_large(4, Some([5; 16]))];
        let (s, served) = scripted("behind-back", script);
        let args = MessagesArgs {
            who: Some(cardinal_interface::typed::Reference::Id(vec![0xab; 8])),
            ..MessagesArgs::new()
        };
        let e = back_from_newest_on(&s, &args, 2, &|_| false).unwrap_err();
        assert_eq!(e.status, api::TOO_LARGE);
        assert_eq!(asked(s, served).len(), 2);
    }

    /// A request whose reply comes whole is carried by the window's one
    /// worker (`job`, `answer`) as the crate's pages carry and read it
    /// (`whole_on`): the same reply, and every refusal said the same, a
    /// request the service does not know among them.
    #[test]
    fn a_whole_reply_is_asked_and_read_as_the_pages_would() {
        let me = iface::MeArgs {
            name: Some("Ana".into()),
        };
        let unknown = Record::new()
            .with(0, 3u64)
            .with(1, "no such request")
            .encode();
        let odd = Record::new().with(0, 0u64).with(2, 5u64).encode();
        let script = || {
            vec![
                reply_message(
                    "me",
                    &iface::MeReply {
                        name: "Ana".into(),
                        set: true,
                    },
                ),
                cardinal_interface::error_reply(1, "that name is taken"),
                cardinal_interface::error_reply(7, ""),
                unknown.clone(),
                odd.clone(),
            ]
        };
        let (s, served) = scripted("whole-job", script());
        let by_job: Vec<Result<iface::MeReply, api::Refused>> = (0..5)
            .map(|_| job(me.clone())(&s, &|| false).map(reply_of::<iface::MeArgs>))
            .collect();
        let asked_job = asked(s, served);
        let (s, served) = scripted("whole-pages", script());
        let by_pages: Vec<Result<iface::MeReply, api::Refused>> = (0..5)
            .map(|_| {
                client::ask_past(&mut Link(&s, &|| false), &me)
                    .and_then(|w| w.map(|w| w.reply).map_err(|f| refusal("me", f)))
                    .map_err(|r| api::Refused { why: said(&r), ..r })
            })
            .collect();
        assert_eq!(by_job, by_pages);
        assert_eq!(asked_job, asked(s, served));
        assert_eq!(by_job[0].as_ref().unwrap().name, "Ana");
        assert_eq!(
            by_job[2].as_ref().unwrap_err().why,
            "the service refused me (7)"
        );
        assert_eq!(by_job[3].as_ref().unwrap_err().why, UNKNOWN_HERE);
        assert_eq!(by_job[4].as_ref().unwrap_err().status, api::MALFORMED);
    }

    /// A reply is waited for as long as it takes, and counted as late until
    /// it came; whoever leaves ends their own wait, and the service closing
    /// the connection ends it.
    #[test]
    fn a_reply_is_waited_for_as_long_as_it_takes() {
        LATE_AFTER.set(Duration::from_millis(100));
        let pair = || {
            let (ours, theirs) = Socket::pair(Domain::UNIX, Type::SEQPACKET, None).unwrap();
            ours.set_read_timeout(Some(Duration::from_millis(20)))
                .unwrap();
            (ours, theirs)
        };
        let was = late();
        let (ours, theirs) = pair();
        let served = std::thread::spawn(move || {
            recv(&theirs).unwrap().unwrap();
            std::thread::sleep(Duration::from_millis(400));
            let seen = late();
            let name = "late".to_owned();
            send(
                &theirs,
                &reply_message("me", &iface::MeReply { name, set: true }),
            )
            .unwrap();
            seen
        });
        assert_eq!(whole_on(&ours, &iface::MeArgs::new()).unwrap().name, "late");
        assert_eq!(served.join().unwrap(), was + 1, "said to be late");
        assert_eq!(late(), was);
        // left
        let (ours, theirs) = pair();
        let began = std::time::Instant::now();
        let left = || began.elapsed() > Duration::from_millis(200);
        assert!(whole_while(&ours, &iface::MeArgs::new(), &left).is_err());
        assert_eq!(late(), was);
        drop(theirs);
        // the connection closing
        let (ours, theirs) = pair();
        let closing = std::thread::spawn(move || {
            recv(&theirs).unwrap().unwrap();
            std::thread::sleep(Duration::from_millis(300));
            drop(theirs);
        });
        let e = whole_on(&ours, &iface::MeArgs::new()).unwrap_err();
        assert_eq!(e.why, "the service closed the connection");
        assert_eq!(late(), was);
        closing.join().unwrap();
    }

    /// A future dropped leaves what it asked: its thread ends, and others
    /// asked meanwhile were not held up by it.
    #[test]
    fn who_goes_leaves_their_own() {
        let (tx, ended) = std::sync::mpsc::channel();
        use std::future::Future;
        let ctx = gtk::glib::MainContext::new();
        ctx.block_on(async move {
            let waiting = off_thread(move |left| {
                while !left() {
                    std::thread::sleep(Duration::from_millis(10));
                }
                tx.send(()).unwrap();
            });
            let waiting = Box::pin(waiting);
            let mut others = 0;
            let quick = async {
                for _ in 0..40 {
                    others += off_thread(|_| 1).await.unwrap();
                }
            };
            let quick = Box::pin(quick);
            // the first is begun, and dropped once the others are done
            let mut waiting = waiting;
            let mut quick = quick;
            std::future::poll_fn(|cx| {
                let _ = waiting.as_mut().poll(cx);
                quick.as_mut().poll(cx)
            })
            .await;
            drop(quick);
            assert_eq!(others, 40);
        });
        ended
            .recv_timeout(Duration::from_secs(5))
            .expect("it ended");
    }

    /// At the real 30 s: a say answered after 33 s is sent once, and taken
    /// (CARDINAL_SLOW=1).
    #[test]
    fn a_send_answered_after_more_than_thirty_seconds_is_sent_once() {
        if std::env::var_os("CARDINAL_SLOW").is_none() {
            return;
        }
        let (ours, theirs) = Socket::pair(Domain::UNIX, Type::SEQPACKET, None).unwrap();
        ours.set_read_timeout(Some(TICK)).unwrap();
        let served = std::thread::spawn(move || {
            recv(&theirs).unwrap().unwrap();
            std::thread::sleep(Duration::from_millis(29_000));
            let before = late();
            std::thread::sleep(Duration::from_millis(4_000));
            let after = late();
            let done = Record::new().with(0, 0u64).with(2, true);
            send(&theirs, &done.encode()).unwrap();
            (before, after, recv(&theirs).unwrap().is_none())
        });
        let said = crate::ui::say_args(
            crate::records::ChatId::Person([1; 8]),
            "the film",
            None,
            Vec::new(),
        );
        assert_eq!(whole_on(&ours, &said).unwrap().reachable, Some(true));
        drop(ours);
        assert_eq!(served.join().unwrap(), (0, 1, true), "late, and asked once");
        assert_eq!(late(), 0);
    }

    /// A refusal is said as the service said it; one that says nothing, in
    /// the window's own words with its number; one the window cannot read
    /// is said so, and not as the service's refusal.
    #[test]
    fn a_typed_refusal_is_said_in_the_windows_words() {
        let (s, served) = scripted(
            "refused",
            vec![cardinal_interface::error_reply(1, "no such folder")],
        );
        let e = whole_on(&s, &folder("Trip")).unwrap_err();
        assert_eq!((e.status, e.why.as_str()), (1, "no such folder"));
        asked(s, served);
        let (s, served) = scripted("refused-mute", vec![cardinal_interface::error_reply(7, "")]);
        let e = whole_on(&s, &folder("Trip")).unwrap_err();
        assert_eq!(
            (e.status, e.why.as_str()),
            (7, "the service refused files (7)")
        );
        asked(s, served);
        // An error whose why is not text is not read leniently.
        let odd = Record::new().with(0, 1u64).with(1, 5u64).encode();
        let (s, served) = scripted("refused-odd", vec![odd]);
        let e = whole_on(&s, &folder("Trip")).unwrap_err();
        assert_eq!(e.status, api::MALFORMED);
        assert!(e.why.contains("error.why should be text"), "{}", e.why);
        asked(s, served);
    }

    /// The service's own sentences, shown as it says them: a pairing code
    /// from Cardinal 0.1 typed here (D313), and a key from the recovery
    /// sheet with a slip in it, which the service checks (D312). The
    /// window neither checks the key itself nor says either in its words.
    #[test]
    fn the_services_sentences_of_0_1_and_of_a_slip_are_shown_as_said() {
        const FROM_0_1: &str = "That is from Cardinal 0.1. Both devices need Cardinal Contact.";
        let (s, served) = scripted(
            "from-0-1",
            vec![cardinal_interface::error_reply(1, FROM_0_1)],
        );
        let e = whole_on(&s, &crate::ui::pair_type("4-amber-harbor-quiet", "", false)).unwrap_err();
        assert_eq!((e.status, e.why.as_str()), (1, FROM_0_1));
        assert_eq!(asked(s, served), [r#"{0: 16, 1: "4-amber-harbor-quiet"}"#]);
        const SLIP: &str =
            "that key has a slip in it. Check it against your recovery sheet; nothing was changed.";
        let (s, served) = scripted("slip", vec![cardinal_interface::error_reply(1, SLIP)]);
        let typed = "AB12 CD34 EF56";
        let e = whole_on(&s, &crate::ui::restore_from_host("w", "x:1", typed)).unwrap_err();
        assert_eq!((e.status, e.why.as_str()), (1, SLIP));
        assert_eq!(
            asked(s, served),
            [r#"{0: 172, 1: "w", 2: "x:1", 3: "AB12 CD34 EF56"}"#]
        );
    }

    /// A pairing code typed with the other device's address, from under
    /// Advanced: the address goes in field 2 (`at`) as typed. Without one,
    /// where the service does not look on the local network, its refusal,
    /// which names the command line, is shown as said.
    /// Leaving the page with a code on show asks `pair-stop`, request 19 with
    /// nothing in it (D315): stopped, or a service that does not know it,
    /// the page goes; refused while the device is being added, the
    /// refusal is said and the page stays.
    #[test]
    fn leaving_a_code_asks_pair_stop_and_a_service_without_it_is_left_all_the_same() {
        let stop = cardinal_interface::PairStopArgs::new();
        let leaves = |r: Result<_, api::Refused>| {
            crate::model::pair_stop_stays(r.err().as_ref().map(|e| (e.status, e.why.as_str())))
        };
        let done = Record::new().with(0, 0u64);
        let (s, served) = scripted("stopped", vec![done.encode()]);
        assert_eq!(leaves(whole_on(&s, &stop)), None);
        assert_eq!(asked(s, served), ["{0: 19}"]);
        let unknown = Record::new()
            .with(0, 3u64)
            .with(1, "no such request")
            .encode();
        let (s, served) = scripted("unknown", vec![unknown]);
        assert_eq!(leaves(whole_on(&s, &stop)), None);
        assert_eq!(asked(s, served), ["{0: 19}"]);
        const JOINING: &str =
            "this device is being added to your devices by \"Ana's phone\"; it can no longer be \
             stopped here";
        let (s, served) = scripted("joining", vec![cardinal_interface::error_reply(1, JOINING)]);
        assert_eq!(
            leaves(whole_on(&s, &stop)).as_deref(),
            Some(
                "This device is being added to your devices by \"Ana's phone\"; it can no longer \
                 be stopped here."
            )
        );
        assert_eq!(asked(s, served), ["{0: 19}"]);
    }

    #[test]
    fn a_code_typed_with_an_address_sends_it_and_the_refusal_without_is_said() {
        // The node's words since 6bb0e37.
        const NOT_LOOKING: &str = "this device does not look for others on the local network: \
             give it the address shown with the code on the other device";
        let (s, served) = scripted(
            "no-at",
            vec![cardinal_interface::error_reply(1, NOT_LOOKING)],
        );
        let e = whole_on(&s, &crate::ui::pair_type("4-amber-harbor-quiet", "", false)).unwrap_err();
        assert_eq!((e.status, e.why.as_str()), (1, NOT_LOOKING));
        assert_eq!(asked(s, served), [r#"{0: 16, 1: "4-amber-harbor-quiet"}"#]);
        let added = Record::new().with(0, 0u64).with(2, "Ana's phone");
        let (s, served) = scripted("at", vec![added.encode()]);
        let typed = crate::ui::pair_type("4-amber-harbor-quiet", "10.8.0.2:41234 ", true);
        assert_eq!(whole_on(&s, &typed).unwrap().name, "Ana's phone");
        assert_eq!(
            asked(s, served),
            [r#"{0: 16, 1: "4-amber-harbor-quiet", 2: "10.8.0.2:41234", 3: 1}"#]
        );
    }

    /// A device on no local network or VPN shows its code with no address
    /// (D316), as the service writes it: read, and said as found without
    /// one; a window opened again takes up that code with none too. Where
    /// there are several, each is shown in the service's order.
    #[test]
    fn a_code_with_no_address_is_read_and_said_found_without_one() {
        use cardinal_interface::PairShowArgs;
        let none = PairShowArgs::new().reply_bytes(iface::PairShowReply {
            code: "4-amber-harbor-quiet".into(),
            addrs: Vec::new(),
        });
        let (s, served) = scripted("no-addrs", vec![none]);
        let shown = whole_on(&s, &crate::ui::pair_show("Ana's laptop")).unwrap();
        assert_eq!(shown.code, "4-amber-harbor-quiet");
        assert!(shown.addrs.is_empty());
        assert_eq!(asked(s, served), [r#"{0: 14, 2: "Ana's laptop"}"#]);
        assert_eq!(
            crate::model::pair_addrs_lines(&shown.addrs),
            [crate::model::PAIR_NO_ADDRS]
        );
        let mut on_show = new!(iface::Pairing {
            state: "showing".into()
        });
        on_show.code = Some("4-amber-harbor-quiet".into());
        on_show.addrs = Some(Vec::new());
        assert_eq!(
            crate::model::pairing_on_show(Some(&on_show), None),
            Some(("4-amber-harbor-quiet".to_owned(), Vec::new()))
        );
        let two = PairShowArgs::new().reply_bytes(iface::PairShowReply {
            code: "4-amber-harbor-quiet".into(),
            addrs: vec!["172.20.0.20:41234".into(), "10.232.202.250:41234".into()],
        });
        let (s, served) = scripted("two-addrs", vec![two]);
        let shown = whole_on(&s, &crate::ui::pair_show("")).unwrap();
        drop(asked(s, served));
        assert_eq!(
            crate::model::pair_addrs_lines(&shown.addrs)[1..],
            ["172.20.0.20:41234", "10.232.202.250:41234"]
        );
    }

    /// Without a host and on no local network or VPN, an invitation is
    /// refused (D316), in words that name no command: said as said. With
    /// the address typed under Advanced, it is sent and made.
    #[test]
    fn an_invitation_refused_for_no_address_is_said_and_one_typed_is_sent() {
        const NONE_TO_OFFER: &str = "this device is on no local network or VPN another device \
             can reach it on, and without a host an invitation is only for someone on the same \
             local network or VPN as the device it names. Invite from a device that is on one, \
             make one of your devices a host, or give the address this device is reached at.";
        let (s, served) = scripted(
            "no-address",
            vec![cardinal_interface::error_reply(1, NONE_TO_OFFER)],
        );
        let e = whole_on(&s, &crate::ui::invite_for(false, "", "Bo")).unwrap_err();
        assert_eq!((e.status, e.why.as_str()), (1, NONE_TO_OFFER));
        assert!(!e.why.contains("cardinal2") && !e.why.contains("--"));
        assert!(crate::model::invite_refused(&e.why, "").1);
        assert_eq!(asked(s, served), [r#"{0: 42, 3: 0, 5: "Bo"}"#]);
        let made = Record::new().with(0, 0u64).with(2, "cardinal:abc");
        let (s, served) = scripted("typed", vec![made.encode()]);
        let invite = crate::ui::invite_for(false, "203.0.113.9:7171", "");
        assert_eq!(whole_on(&s, &invite).unwrap().code, "cardinal:abc");
        assert_eq!(
            asked(s, served),
            [r#"{0: 42, 1: "203.0.113.9:7171", 3: 0}"#]
        );
    }
}

/// The window's old way of reading a conversation back from the newest,
/// by name, kept for the tests that show [`newest_typed`] reads the same.
#[cfg(test)]
fn back_from_newest(
    s: &Socket,
    req: &Value,
    limit: u64,
    enough: &dyn Fn(&[Value]) -> bool,
) -> Result<(Value, bool), api::Refused> {
    let spec = api::request(req["cmd"].as_str().unwrap_or(""));
    let Some(api::Page::Before { list }) = spec.map(|s| s.page) else {
        return Err(api::Refused::new(
            api::MALFORMED,
            "that request does not page back from the newest",
        ));
    };
    let mut asked = req.clone();
    asked["limit"] = Value::Uint(limit.max(1));
    let mut items: Vec<Value> = Vec::new();
    let mut pages = 0;
    loop {
        pages += 1;
        let mut page = match exchange(s, &asked) {
            Ok(page) => page,
            // A message too large for a message on its own is left out,
            // and the conversation goes on before it.
            Err(r) if pages < MOST_PAGES => {
                asked["before"] = past(&r, true).ok_or(r)?;
                continue;
            }
            Err(r) => return Err(r),
        };
        let next = page["next"].clone();
        let more = page["more"] == true && !next.is_null();
        if let Value::List(mut older) = std::mem::take(&mut page[list]) {
            older.append(&mut items);
            items = older;
        }
        if !more || enough(&items) || pages >= MOST_PAGES {
            page[list] = Value::List(items);
            if let Some(m) = page.as_object_mut() {
                m.remove("more");
                m.remove("next");
            }
            return Ok((page, more));
        }
        asked["before"] = next;
    }
}

// ---- Asked typed (`cardinal-interface`): no tree of names, bytes as bytes ----

/// A connection to the service, as the crate's client carries a request's
/// message on it and its reply's back (`client::Transport`).
/// for as long as it takes or until whoever asked has left.
pub struct Link<'a>(pub &'a Socket, pub &'a dyn Fn() -> bool);

impl Transport for Link<'_> {
    type Error = api::Refused;
    fn exchange(&mut self, request: &[u8]) -> Result<Vec<u8>, api::Refused> {
        exchange_bytes(self.0, request, self.1)
    }
}

/// A request the encoding cannot hold, as the window says it.
impl From<Unencodable> for api::Refused {
    fn from(e: Unencodable) -> api::Refused {
        api::Refused::new(api::MALFORMED, e.0)
    }
}

/// A reply that is not what was asked, as the window has always said it:
/// what could not be read, as the crate says it.
impl From<Unreadable> for api::Refused {
    fn from(e: Unreadable) -> api::Refused {
        api::Refused::new(api::MALFORMED, e.0)
    }
}

/// The service's refusal of `name`, as the window says it: its why, or,
/// where the service said none, that it refused, and the error's number.
pub fn refusal(name: &str, failed: Failed) -> api::Refused {
    let why = if failed.why.is_empty() {
        format!("the service refused {name} ({})", failed.status)
    } else {
        failed.why
    };
    api::Refused {
        status: failed.status,
        why,
        at: failed.at,
        id: failed.id,
        choose_admins: failed
            .choose_admins
            .unwrap_or_default()
            .into_iter()
            .map(|s| (s.id, s.name))
            .collect(),
        relayed_for: failed
            .relayed_for
            .unwrap_or_default()
            .into_iter()
            .map(|p| (p.a, p.b))
            .collect(),
    }
}

/// Asks the service with a request's own typed arguments, without holding
/// up the window, and gives its whole reply, every page joined; or why
/// not, in words for a person.
pub async fn asked<A: Ask>(args: A) -> Result<A::Reply, String>
where
    A::Reply: Send + 'static,
{
    match on_worker(job(args)).await {
        Ok(reply) => Ok(reply_of::<A>(reply)),
        Err(r) => Err(r.why),
    }
}

/// The same, with the error's number for a window that tells errors apart.
pub async fn refused_typed<A: Ask>(args: A) -> Result<A::Reply, api::Refused>
where
    A::Reply: Send + 'static,
{
    on_worker(job(args)).await.map(reply_of::<A>)
}

/// A reply read on the worker, of whichever request it answers.
type Read = Box<dyn std::any::Any + Send>;

/// What the worker does for one request: asks it on the connection given,
/// and reads its whole reply, or says why not in words for a person.
type Job = Box<dyn FnOnce(&Socket, &dyn Fn() -> bool) -> Result<Read, api::Refused> + Send>;

/// `args` as the worker asks them. What is written for each request is
/// only its own: its message made, and its reply read ([`read_as`]); the
/// carrying and what is said of a refusal are written once ([`answer`]).
fn job<A: Ask>(args: A) -> Job
where
    A::Reply: Send + 'static,
{
    if const { matches!(A::REQUEST.page, cardinal_interface::Page::Whole) } {
        Box::new(move |s, left| answer((s, left), args.encode(), A::REQUEST.name, read_as::<A>))
    } else {
        Box::new(move |s, left| {
            whole_while(s, &args, left)
                .map(|reply| Box::new(reply) as Read)
                .map_err(|r| api::Refused { why: said(&r), ..r })
        })
    }
}

/// A reply of `A`, read from its message.
type Reader = fn(&[u8]) -> Result<Result<Read, Failed>, Unreadable>;

fn read_as<A: Ask>(reply: &[u8]) -> Result<Result<Read, Failed>, Unreadable>
where
    A::Reply: Send + 'static,
{
    cardinal_interface::typed::read_reply::<A>(reply)
        .map(|r| r.map(|reply| Box::new(reply) as Read))
}

/// A request's one message out and its reply back, read by `read`; or why
/// not, in words for a person: written once for every request whose reply
/// comes whole, as [`whole_on`] asks it.
#[inline(never)]
fn answer(
    (s, left): (&Socket, &dyn Fn() -> bool),
    msg: Result<Vec<u8>, Unencodable>,
    name: &'static str,
    read: Reader,
) -> Result<Read, api::Refused> {
    let asked = || -> Result<Read, api::Refused> {
        let reply = exchange_bytes(s, &msg?, left)?;
        read(&reply)?.map_err(|failed| refusal(name, failed))
    };
    asked().map_err(|r| api::Refused { why: said(&r), ..r })
}

/// The reply of `A` that its job read.
fn reply_of<A: Ask>(read: Read) -> A::Reply
where
    A::Reply: 'static,
{
    *read
        .downcast()
        .expect("a job reads the reply of its own request")
}

/// Runs `f` on a thread of its own, without holding up the window, nor
/// whatever else it asks: a request may be waited for long, and the threads
/// GLib keeps are few. `f` is given whether whoever waits for it has gone,
/// the future having been dropped.
async fn off_thread<T: Send + 'static>(
    f: impl FnOnce(&dyn Fn() -> bool) -> T + Send + 'static,
) -> Option<T> {
    let (tx, rx) = async_channel::bounded(1);
    let run = move || {
        let left = tx.clone();
        let _ = tx.send_blocking(f(&|| left.is_closed()));
    };
    std::thread::Builder::new().spawn(run).ok()?;
    rx.recv().await.ok()
}

/// Runs a request's job on a thread, on a connection of its own, without
/// holding up the window: written once for every request.
#[inline(never)]
async fn on_worker(job: Job) -> Result<Read, api::Refused> {
    match off_thread(move |left| job(&opened()?, left)).await {
        Some(read) => read,
        None => Err(api::Refused::new(1, "the request failed")),
    }
}

/// A connection to the service, for one request and its pages.
fn opened() -> Result<Socket, api::Refused> {
    let gone = |e: io::Error| api::Refused::new(api::MALFORMED, e.to_string());
    let s = connect(&socket()).map_err(gone)?;
    s.set_read_timeout(Some(TICK)).map_err(gone)?;
    s.set_write_timeout(Some(TICK)).map_err(gone)?;
    Ok(s)
}

/// How often a wait for a reply looks at whether it is late, or left.
pub const TICK: Duration = Duration::from_millis(250);

/// How many replies are late now, and whom to tell when that changes.
static LATE: AtomicUsize = AtomicUsize::new(0);
static LATE_TOLD: OnceLock<async_channel::Sender<usize>> = OnceLock::new();

/// Tells how many replies are late, each time that changes.
pub fn lates() -> async_channel::Receiver<usize> {
    let (tx, rx) = async_channel::unbounded();
    let _ = LATE_TOLD.set(tx);
    rx
}

/// How many replies are late: asked for, and not here after
/// [`ANSWER_WITHIN`].
pub fn late() -> usize {
    LATE.load(Ordering::SeqCst)
}

/// A reply that is late, until it came or its wait ended.
struct Late;

impl Late {
    fn new() -> Late {
        Late::told(LATE.fetch_add(1, Ordering::SeqCst) + 1);
        Late
    }

    fn told(now: usize) {
        if let Some(tx) = LATE_TOLD.get() {
            let _ = tx.send_blocking(now);
        }
    }
}

impl Drop for Late {
    fn drop(&mut self) {
        Late::told(LATE.fetch_sub(1, Ordering::SeqCst) - 1);
    }
}

#[cfg(test)]
thread_local! {
    /// How long before a reply is late, on a test's thread.
    static LATE_AFTER: std::cell::Cell<Duration> = const { std::cell::Cell::new(ANSWER_WITHIN) };
}

fn late_after() -> Duration {
    #[cfg(test)]
    return LATE_AFTER.get();
    #[cfg(not(test))]
    ANSWER_WITHIN
}

/// One message out and its reply back, waited for as long as it takes, or
/// until `left`: written once, not for each request. One that is late is
/// counted ([`late`]).
#[inline(never)]
fn exchange_bytes(
    s: &Socket,
    msg: &[u8],
    left: &dyn Fn() -> bool,
) -> Result<Vec<u8>, api::Refused> {
    let began = std::time::Instant::now();
    let timing = crate::times::start();
    let mut is_late: Option<Late> = None;
    let mut wait = |e: io::Error| -> Result<(), api::Refused> {
        use io::ErrorKind::{Interrupted, TimedOut, WouldBlock};
        if !matches!(e.kind(), Interrupted | TimedOut | WouldBlock) {
            return Err(api::Refused::new(api::MALFORMED, e.to_string()));
        }
        if left() {
            return Err(api::Refused::new(api::MALFORMED, "left"));
        }
        if is_late.is_none() && began.elapsed() >= late_after() {
            is_late = Some(Late::new());
        }
        Ok(())
    };
    while let Err(e) = send(s, msg) {
        wait(e)?;
    }
    loop {
        match recv(s) {
            Ok(Some(reply)) => {
                timing.done(|| {
                    let spec = cardinal_interface::decode_record(msg).map(|(spec, _)| spec.name);
                    format!("asked {} {}", spec.unwrap_or("?"), reply.len())
                });
                return Ok(reply);
            }
            Ok(None) => {
                return Err(api::Refused::new(
                    api::MALFORMED,
                    "the service closed the connection",
                ))
            }
            Err(e) => wait(e)?,
        }
    }
}

/// A typed request's whole answer on a connection, as the crate's client
/// asks it (`client::ask_past`): page after page where it comes in pages,
/// unless its arguments ask for one page themselves; an item too large for
/// a message on its own is left out and the rest shown, and how many were
/// left out is said in the window's log.
pub(crate) fn whole_while<A: Ask>(
    s: &Socket,
    args: &A,
    left: &dyn Fn() -> bool,
) -> Result<A::Reply, api::Refused> {
    // A reply that does not come in pages is the one message back, read
    // as the crate's pages would read it, with nothing to join; known when
    // the window is compiled, so that a request of either kind is compiled
    // with only its own way of asking.
    if const { matches!(A::REQUEST.page, cardinal_interface::Page::Whole) } {
        let reply = exchange_bytes(s, &args.encode()?, left)?;
        return cardinal_interface::typed::read_reply::<A>(&reply)?
            .map_err(|failed| refusal(A::REQUEST.name, failed));
    }
    let whole = client::ask_past(&mut Link(s, left), args)?
        .map_err(|failed| refusal(A::REQUEST.name, failed))?;
    left_out(A::REQUEST.name, whole.left_out.len());
    Ok(whole.reply)
}

/// [`whole_while`], for as long as it takes.
#[cfg(test)]
pub(crate) fn whole_on<A: Ask>(s: &Socket, args: &A) -> Result<A::Reply, api::Refused> {
    whole_while(s, args, &|| false)
}

/// Says in the window's log how many of a reply's items were left out,
/// each too large for a message on its own.
fn left_out(name: &str, n: usize) {
    if n > 0 {
        eprintln!("cardinal2-gtk: {n} of {name}'s items too large for a message left out");
    }
}

/// The newest of a conversation's messages, typed, a page of `limit` at a
/// time, until `enough` says so of what has come or nothing is older: one
/// reply with them all, oldest first, and whether anything older is left.
pub async fn newest_typed(
    args: MessagesArgs,
    limit: u64,
    enough: impl Fn(&[cardinal_interface::Message]) -> bool + Send + 'static,
) -> Result<(MessagesReply, bool), String> {
    let back = move |left: &dyn Fn() -> bool| {
        back_from_newest_while(&opened()?, &args, limit, &enough, left)
    };
    match off_thread(back).await {
        Some(r) => r.map_err(|r| said(&r)),
        None => Err("the request failed".to_owned()),
    }
}

/// [`newest_typed`], on a connection: the crate's pages, every one asked
/// for (`limit` is how many each holds), past a message too large for a
/// message on its own, until there are enough.
fn back_from_newest_while(
    s: &Socket,
    args: &MessagesArgs,
    limit: u64,
    enough: &dyn Fn(&[cardinal_interface::Message]) -> bool,
    left: &dyn Fn() -> bool,
) -> Result<(MessagesReply, bool), api::Refused> {
    let asked = MessagesArgs {
        limit: Some(limit.max(1)),
        ..args.clone()
    };
    let mut pages = Pages::new(&asked).every_page().past_too_large();
    let mut link = Link(s, left);
    while let Some(msg) = pages.next()? {
        let reply = link.exchange(&msg)?;
        if !pages.took(&reply)? || pages.so_far().is_some_and(|r| enough(&r.messages)) {
            break;
        }
    }
    let more = pages.more();
    let whole = pages
        .whole()
        .map_err(|failed| refusal(MessagesArgs::REQUEST.name, failed))?;
    left_out(MessagesArgs::REQUEST.name, whole.left_out.len());
    Ok((whole.reply, more))
}

/// [`back_from_newest_while`], for as long as it takes.
#[cfg(test)]
pub(crate) fn back_from_newest_on(
    s: &Socket,
    args: &MessagesArgs,
    limit: u64,
    enough: &dyn Fn(&[cardinal_interface::Message]) -> bool,
) -> Result<(MessagesReply, bool), api::Refused> {
    back_from_newest_while(s, args, limit, enough, &|| false)
}

/// News from the service.
#[derive(Clone, Debug, PartialEq)]
pub enum News {
    /// Something changed, or the service has just been found.
    Changed,
    /// The service went away.
    Gone,
    /// An invitation put this person back in touch with a contact they
    /// had (D109): the start of their identity, as `contacts` and
    /// `conversations` give it, and the name they see them by. Told once,
    /// as it happens, or, where no window was watching then, to the next
    /// that watches with `window`.
    /// With `same`, the others remembered by a name that matches it
    /// (events 2 to 4 carry `same_name`).
    Reached {
        identity: [u8; 8],
        name: String,
        same: Vec<cardinal_interface::SameName>,
    },
    /// An invitation made someone a contact (D110): the start of their
    /// identity, as the lists give it, the name recorded, the one they
    /// suggest, and whom it was meant for, on the inviter's device. Told
    /// once, as `Reached` is.
    NewContact {
        identity: [u8; 8],
        name: String,
        suggested: Option<String>,
        meant_for: Option<String>,
        same: Vec<cardinal_interface::SameName>,
    },
    /// A contact was renamed where no reply could say so, as by renaming
    /// their folder (event 4): the start of their identity and the new
    /// name. Told once, as `Reached` is.
    Renamed {
        identity: [u8; 8],
        name: String,
        same: Vec<cardinal_interface::SameName>,
    },
    /// Someone this device knows to be contested or frozen used one of
    /// this person's invitations, and nothing was made (event 5): the
    /// start of their identity, and what the person is told, in the
    /// service's words.
    InvitationRefused { identity: [u8; 8], text: String },
    /// A key someone listed for one of their devices was refused by the
    /// suite it was listed for (event 6): whose, by the start of their
    /// identity and the name the person knows them by, and the suite. A
    /// window MUST tell its person.
    SpaceKeyRefused {
        identity: [u8; 8],
        name: String,
        suite: u64,
    },
    /// This person and a contact both moved their relationship at once,
    /// and neither move was taken (event 7, D219): a window MUST tell its
    /// person that nothing changed and either may move it again.
    MovedAtOnce { identity: [u8; 8], name: String },
    /// A member of a space the person shares, who is not their contact,
    /// wrote an invitation there for them (event 8, D324): told once for
    /// each inviter, by the name they give themselves.
    Invited(crate::invited::Told),
}

/// Says on the watch connection whether the window is shown: the service
/// keeps Bluetooth on "while Cardinal is open" (`open`, D74) while a
/// watch says `"window": true`. A change watches again at once, as the
/// other kind, with no news that the service went away.
///
/// It also carries what the window knows of this device's network: on a
/// metered one or not, from GNetworkMonitor, said (`conditions` with
/// `metered` alone, D291) on the watch connection before its `watch`, so
/// that it stands while the window is open and lapses when it closes. A
/// change watches again at once, saying it first.
#[derive(Clone, Default)]
pub struct Watching {
    shown: Arc<AtomicBool>,
    stream: Arc<Mutex<Option<Socket>>>,
    /// Metered: 0 not known, 1 not, 2 metered.
    metered: Arc<AtomicU8>,
}

impl Watching {
    pub fn set_shown(&self, shown: bool) {
        if self.shown.swap(shown, Ordering::SeqCst) == shown {
            return;
        }
        self.again();
    }

    /// Whether this device's network is metered, as the window knows it.
    pub fn set_metered(&self, metered: bool) {
        let m = if metered { 2 } else { 1 };
        if self.metered.swap(m, Ordering::SeqCst) == m {
            return;
        }
        self.again();
    }

    /// What is said of the network: nothing to a service this window has
    /// not read as its own (`hello`), which is asked nothing more.
    fn metered(&self) -> Option<bool> {
        if !READ.load(Ordering::SeqCst) {
            return None;
        }
        match self.metered.load(Ordering::SeqCst) {
            1 => Some(false),
            2 => Some(true),
            _ => None,
        }
    }

    /// The watch connection closed, to be opened again as things now are.
    fn again(&self) {
        let held = self.stream.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(s) = held.as_ref() {
            let _ = s.shutdown(std::net::Shutdown::Both);
        }
    }
}

/// Whether the service answered `hello` as one this window reads; and the
/// watch, to say the network again once that changes.
static READ: AtomicBool = AtomicBool::new(false);
static WATCHERS: OnceLock<Watching> = OnceLock::new();

/// The service answered `hello` as one this window reads, or not: only
/// then is anything said to it past `hello` and `watch`.
pub fn readable(yes: bool) {
    if READ.swap(yes, Ordering::SeqCst) != yes {
        if let Some(w) = WATCHERS.get() {
            w.again();
        }
    }
}

/// What the window says of this device's network (`conditions` with
/// `metered` alone, D291): power it leaves to the service, which reads it
/// itself.
pub(crate) fn conditions_said(metered: bool) -> cardinal_interface::ConditionsArgs {
    cardinal_interface::ConditionsArgs {
        plugged_in: None,
        metered: Some(metered),
    }
}

/// What the watch connection asks: with `window` while the window is shown.
fn watch_request(window: bool) -> cardinal_interface::WatchArgs {
    cardinal_interface::WatchArgs {
        window: window.then_some(true),
    }
}

/// What a `watch` event says, read by its key 0: that something changed,
/// whatever its count; what an invitation did (D109, D110), or was refused
/// (event 5); a contact renamed (event 4); a key refused (event 6); two
/// moves at once (event 7); or an invitation from a shared space (event 8,
/// D324). One this window does not know says nothing.
fn news_of(msg: &[u8]) -> Option<News> {
    match Event::read(msg) {
        Ok(Some(Event::Changed(_))) => Some(News::Changed),
        Ok(Some(Event::Reached(r))) => Some(News::Reached {
            identity: r.identity,
            name: r.name,
            same: r.same_name.unwrap_or_default(),
        }),
        Ok(Some(Event::NewContact(c))) => Some(News::NewContact {
            identity: c.identity,
            name: c.name,
            suggested: c.suggested,
            meant_for: c.meant_for,
            same: c.same_name.unwrap_or_default(),
        }),
        Ok(Some(Event::Renamed(r))) => Some(News::Renamed {
            identity: r.identity,
            name: r.name,
            same: r.same_name.unwrap_or_default(),
        }),
        Ok(Some(Event::InvitationRefused(r))) => Some(News::InvitationRefused {
            identity: r.identity,
            text: r.text,
        }),
        Ok(Some(Event::SpaceKeyRefused(r))) => Some(News::SpaceKeyRefused {
            identity: r.identity,
            name: r.name,
            suite: r.suite,
        }),
        Ok(Some(Event::MovedAtOnce(m))) => Some(News::MovedAtOnce {
            identity: m.identity,
            name: m.name,
        }),
        Ok(Some(Event::Invited(i))) => Some(News::Invited(crate::invited::Told {
            identity: i.identity,
            name: i.name,
            space_name: i.space_name,
            id: i.id,
        })),
        _ => None,
    }
}

/// Listens for news until the window is gone, saying whether it is shown.
pub fn listen(shown: bool) -> (async_channel::Receiver<News>, Watching) {
    let watching = Watching::default();
    watching.shown.store(shown, Ordering::SeqCst);
    let (tx, rx) = async_channel::unbounded();
    let _ = WATCHERS.set(watching.clone());
    let w = watching.clone();
    std::thread::spawn(move || watch_at(&socket(), &w, &tx));
    (rx, watching)
}

fn watch_at(path: &Path, w: &Watching, tx: &async_channel::Sender<News>) {
    loop {
        let window = w.shown.load(Ordering::SeqCst);
        let metered = w.metered();
        if let Ok(s) = connect(path) {
            *w.stream.lock().unwrap_or_else(|e| e.into_inner()) = s.try_clone().ok();
            // Shown or hidden while connecting: what is asked would be stale.
            // The reply comes first; then each event says something changed.
            let patient = s.set_read_timeout(Some(TICK));
            // What the window knows of the network, said first on this
            // connection, which stands while it is open (D291). A service
            // that does not take it alone refuses it, and is watched all
            // the same.
            if let (Some(m), true) = (metered, patient.is_ok()) {
                let _ = client::ask(&mut Link(&s, &|| false), &conditions_said(m));
            }
            if w.shown.load(Ordering::SeqCst) == window
                && w.metered() == metered
                && patient.is_ok()
                && matches!(
                    client::ask(&mut Link(&s, &|| false), &watch_request(window)),
                    Ok(Ok(_))
                )
            {
                // Then news comes when there is some.
                let _ = s.set_read_timeout(None);
                while let Ok(Some(msg)) = recv(&s) {
                    let Some(news) = news_of(&msg) else {
                        continue;
                    };
                    // What an invitation did is the person's to see: while
                    // the window is hidden the service keeps it for the next
                    // watch with `window`, and it is told then.
                    if !window && !matches!(news, News::Changed) {
                        continue;
                    }
                    if tx.send_blocking(news).is_err() {
                        break;
                    }
                }
            }
            w.stream.lock().unwrap_or_else(|e| e.into_inner()).take();
            if w.shown.load(Ordering::SeqCst) != window || w.metered() != metered {
                continue;
            }
        }
        if tx.send_blocking(News::Gone).is_err() {
            return;
        }
        std::thread::sleep(LOOK_AGAIN);
    }
}
