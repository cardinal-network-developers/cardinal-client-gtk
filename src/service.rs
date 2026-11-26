//! The Cardinal service, as this client reaches it: one record in the base
//! encoding per message, over a socket that keeps messages apart
//! (`apps.md#the-local-interface`). Nothing else of Cardinal is linked in
//! here but the encoding.

use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use gtk::gio;
use socket2::{Domain, SockAddr, Socket, Type};

use cardinal_encoding::{Record, Value as Wire};
use cardinal_interface::typed::{Ask, At, Fields};
use cardinal_interface::{MessagesArgs, MessagesReply, Page};

use crate::api::{self, Value};
#[cfg(test)]
use crate::named;

/// The interface this client was written for.
pub const API: u64 = 2;
/// The interface with groups made for a call and ringing some of a group
/// (D92 to D94): against an older service the window offers neither, since
/// it would ignore their arguments.
pub const API_CALL_GROUPS: u64 = 3;

/// Whether this window speaks the interface a service says (`hello`'s
/// `api`): the one it was written for, or the one with call groups.
pub fn fits(api: Option<u64>) -> bool {
    api.is_some_and(|a| (API..=API_CALL_GROUPS).contains(&a))
}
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
/// the record `cardinald --store` writes (`apps.md`, What the program
/// says), asked when no service answers: a socket says nothing of why
/// nothing listens on it. It starts nothing and changes nothing. Nothing,
/// if it cannot be asked, or what it wrote is not that record.
pub fn why_gone() -> Option<Value> {
    let (ok, said, _) = run("store")?;
    ok.then(|| api::decode_program("--store", &said).ok())?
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
/// what it wrote to its standard output as it is, and to its standard
/// error as text. Nothing, if it cannot be asked about
/// the same Cardinal as the window, or takes too long.
fn run(what: &str) -> Option<(bool, Vec<u8>, String)> {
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
    let err = String::from_utf8_lossy(&out.stderr).into_owned();
    Some((out.status.success(), out.stdout, err))
}

/// Sends a request on a connection and reads its reply.
fn exchange(s: &Socket, req: &Value) -> Result<Value, api::Refused> {
    let gone = |e: io::Error| api::Refused::new(api::MALFORMED, e.to_string());
    let (spec, msg) = api::encode_request(req)?;
    send(s, &msg).map_err(gone)?;
    let reply = recv(s)
        .map_err(gone)?
        .ok_or_else(|| api::Refused::new(api::MALFORMED, "the service closed the connection"))?;
    api::decode_reply(spec, &reply)
}

/// Asks the service, and gives its whole answer. A request whose answer
/// comes in pages (`apps.md`, Pages) is asked again for each, on the same
/// connection, unless it names its own `limit`: then the one page is the
/// answer, with `more` and `next`. What is refused says why for a person.
fn call(req: &Value) -> Result<Value, api::Refused> {
    let gone = |e: io::Error| api::Refused::new(api::MALFORMED, e.to_string());
    let s = connect(&socket()).map_err(gone)?;
    s.set_read_timeout(Some(ANSWER_WITHIN)).map_err(gone)?;
    pages(&s, req).map_err(|r| api::Refused { why: said(&r), ..r })
}

/// Where to ask from to go on past an item too large for a message on its
/// own, which error 4 names (`apps.md`, Pages): `after` one more than its
/// place, or `before` its id. Nothing, where the error does not say.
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
        eprintln!("cardinal-gtk: {left_out} of {cmd}'s items too large for a message left out");
    }
    let mut whole = whole.unwrap_or_default();
    if let Some(m) = whole.as_object_mut() {
        m.remove("more");
        m.remove("next");
    }
    Ok(whole)
}

/// The most pages one answer is asked in, against a cursor that never ends.
const MOST_PAGES: usize = 10_000;

/// What the service said, for a person: a request the service does not know
/// means the service is older than this window, which a person can fix.
fn said(r: &api::Refused) -> String {
    if r.status == api::UNKNOWN_REQUEST {
        "The Cardinal service on this computer is older than this window. Update it \
         (cardinal update) to do this."
            .to_owned()
    } else {
        r.why.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cardinal_encoding::Record;

    #[test]
    fn a_request_an_older_service_does_not_know_is_said_plainly() {
        let unknown = api::Refused::new(api::UNKNOWN_REQUEST, "this service has no request 105");
        assert!(said(&unknown).starts_with("The Cardinal service on this computer is older"));
        let failed = api::Refused::new(1, "Ana is not listed");
        assert_eq!(said(&failed), "Ana is not listed");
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
        std::env::set_var("CARDINAL_SOCKET", &path);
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
    /// service went away. Its reply comes first, then the events.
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
        w.set_shown(true);
        let (_second, asked) = next();
        assert_eq!(asked, "{0: 3, 1: 1}");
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
}

/// Asks the service something, without holding up the window: its whole
/// answer, or why not in words for a person.
pub async fn ask(req: Value) -> Result<Value, String> {
    refused(req).await.map_err(|r| r.why)
}

/// The same, with the error's number for a window that tells errors apart.
pub async fn refused(req: Value) -> Result<Value, api::Refused> {
    match gio::spawn_blocking(move || call(&req)).await {
        Ok(reply) => reply,
        Err(_) => Err(api::Refused::new(1, "the request failed")),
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

/// Asks the service with a request's own typed arguments, without holding
/// up the window, and gives its whole reply, every page joined; or why
/// not, in words for a person, as [`ask`] does.
pub async fn asked<A: Ask>(args: A) -> Result<A::Reply, String>
where
    A::Reply: 'static,
{
    refused_typed(args).await.map_err(|r| r.why)
}

/// The same, with the error's number for a window that tells errors apart.
pub async fn refused_typed<A: Ask>(args: A) -> Result<A::Reply, api::Refused>
where
    A::Reply: 'static,
{
    let call = move || {
        let s = opened()?;
        typed_pages(&s, &args).map_err(|r| api::Refused { why: said(&r), ..r })
    };
    match gio::spawn_blocking(call).await {
        Ok(reply) => reply,
        Err(_) => Err(api::Refused::new(1, "the request failed")),
    }
}

/// A connection to the service, for one request and its pages.
fn opened() -> Result<Socket, api::Refused> {
    let gone = |e: io::Error| api::Refused::new(api::MALFORMED, e.to_string());
    let s = connect(&socket()).map_err(gone)?;
    s.set_read_timeout(Some(ANSWER_WITHIN)).map_err(gone)?;
    Ok(s)
}

/// Sends a typed request on a connection and reads its reply, typed.
pub fn exchange_typed<A: Ask>(s: &Socket, args: &A) -> Result<A::Reply, api::Refused> {
    let msg = args
        .encode()
        .map_err(|e| api::Refused::new(api::MALFORMED, e.0))?;
    read_reply::<A>(&exchange_bytes(s, &msg)?)
}

/// One message out and its reply back: written once, not for each request.
#[inline(never)]
fn exchange_bytes(s: &Socket, msg: &[u8]) -> Result<Vec<u8>, api::Refused> {
    let gone = |e: io::Error| api::Refused::new(api::MALFORMED, e.to_string());
    send(s, msg).map_err(gone)?;
    recv(s)
        .map_err(gone)?
        .ok_or_else(|| api::Refused::new(api::MALFORMED, "the service closed the connection"))
}

/// A reply off the wire, read as the request's own reply type; an error
/// as the window has always read one ([`api::refusal`]).
pub fn read_reply<A: Ask>(msg: &[u8]) -> Result<A::Reply, api::Refused> {
    let r = reply_fields(A::REQUEST.name, msg)?;
    // Keys 0 and 1 are no field of a reply's, and are passed over.
    A::Reply::take_fields(r, &At::Top(A::REQUEST.name))
        .map_err(|why| api::Refused::new(api::MALFORMED, why))
}

/// A reply's record, once it says it was done: written once.
#[inline(never)]
fn reply_fields(name: &str, msg: &[u8]) -> Result<Record, api::Refused> {
    let malformed = |why: String| api::Refused::new(api::MALFORMED, why);
    let r = Record::decode(msg).map_err(|e| malformed(format!("not one record: {e}")))?;
    let status = r
        .get(0)
        .and_then(Wire::as_uint)
        .ok_or_else(|| malformed("a reply's key 0 is its status".to_owned()))?;
    if status != api::OK {
        return Err(api::refusal(name, status, &r));
    }
    Ok(r)
}

/// Where to ask from to go on past an item too large for a message on its
/// own, which error 4 names (`apps.md`, Pages): the same arguments with
/// `after` one more than its place, or `before` its id. Nothing, where the
/// error does not say, or the request is not paged.
pub(crate) fn past_typed<A: Ask>(asked: &A, r: &api::Refused) -> Option<A> {
    if r.status != api::TOO_LARGE {
        return None;
    }
    let (name, at) = match A::REQUEST.page {
        Page::Whole => return None,
        Page::After => ("after", Wire::from(r.at? + 1)),
        Page::Before { .. } => ("before", Wire::Bytes(r.id.clone()?)),
    };
    let n = A::FIELDS.iter().find(|f| f.name == name)?.n;
    // The arguments' own record, with the cursor moved: rare enough to be
    // made through the encoding rather than by a setter for each request.
    let mut rec = Record::decode(&asked.encode().ok()?).ok()?;
    rec.insert(n, at);
    A::from_request(rec).ok()
}

/// A typed request's whole answer on a connection, page by page where it
/// comes in pages, unless its arguments ask for one page themselves. An item
/// too large for a message on its own is left out, and the rest is shown.
pub(crate) fn typed_pages<A: Ask>(s: &Socket, args: &A) -> Result<A::Reply, api::Refused> {
    if A::REQUEST.page == Page::Whole || args.one_page() {
        return exchange_typed(s, args);
    }
    let mut asked = args.clone();
    let mut whole: Option<A::Reply> = None;
    let mut left_out = 0;
    for _ in 0..MOST_PAGES {
        let page = match exchange_typed(s, &asked) {
            Ok(page) => page,
            Err(r) => {
                asked = past_typed(&asked, &r).ok_or(r)?;
                left_out += 1;
                continue;
            }
        };
        let next = asked.next_page(&page);
        match whole.as_mut() {
            None => whole = Some(page),
            Some(w) => {
                A::join(w, page);
            }
        }
        match next {
            Some(n) => asked = n,
            None => break,
        }
    }
    if left_out > 0 {
        let cmd = A::REQUEST.name;
        eprintln!("cardinal-gtk: {left_out} of {cmd}'s items too large for a message left out");
    }
    let mut whole = whole.ok_or_else(|| {
        api::Refused::new(api::TOO_LARGE, "every item is too large for a message")
    })?;
    A::whole(&mut whole);
    Ok(whole)
}

/// The newest of a conversation's messages, typed, a page of `limit` at a
/// time, until `enough` says so of what has come or nothing is older: one
/// reply with them all, oldest first, and whether anything older is left.
pub async fn newest_typed(
    args: MessagesArgs,
    limit: u64,
    enough: impl Fn(&[cardinal_interface::Message]) -> bool + Send + 'static,
) -> Result<(MessagesReply, bool), String> {
    let back = move || back_from_newest_typed(&opened()?, &args, limit, &enough);
    match gio::spawn_blocking(back).await {
        Ok(r) => r.map_err(|r| said(&r)),
        Err(_) => Err("the request failed".to_owned()),
    }
}

/// [`newest_typed`], on a connection.
fn back_from_newest_typed(
    s: &Socket,
    args: &MessagesArgs,
    limit: u64,
    enough: &dyn Fn(&[cardinal_interface::Message]) -> bool,
) -> Result<(MessagesReply, bool), api::Refused> {
    let mut asked = MessagesArgs {
        limit: Some(limit.max(1)),
        ..args.clone()
    };
    let mut whole: Option<MessagesReply> = None;
    let mut pages = 0;
    loop {
        pages += 1;
        let page = match exchange_typed(s, &asked) {
            Ok(page) => page,
            // A message too large for a message on its own is left out,
            // and the conversation goes on before it.
            Err(r) if pages < MOST_PAGES => {
                asked = past_typed(&asked, &r).ok_or(r)?;
                continue;
            }
            Err(r) => return Err(r),
        };
        let more = page.more && page.next.is_some();
        let next = page.next;
        let w = match whole.as_mut() {
            None => whole.insert(page),
            Some(w) => {
                <MessagesArgs as Ask>::join(w, page);
                w
            }
        };
        if !more || enough(&w.messages) || pages >= MOST_PAGES {
            let mut w = whole.take().expect("a page came");
            <MessagesArgs as Ask>::whole(&mut w);
            return Ok((w, more));
        }
        asked.before = next.map(|id| cardinal_interface::typed::Reference::Id(id.to_vec()));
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
    stream: Arc<Mutex<Option<Socket>>>,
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

/// What the watch connection asks: with `window` while the window is shown.
fn watch_request(window: bool) -> cardinal_interface::WatchArgs {
    cardinal_interface::WatchArgs {
        window: window.then_some(true),
    }
}

/// Whether a `watch` event says something changed: the one event there is,
/// whatever its count.
fn changed(msg: &[u8]) -> bool {
    let n = cardinal_interface::EVENT_CHANGED.n;
    Record::decode(msg).is_ok_and(|r| r.get(0).and_then(Wire::as_uint) == Some(n))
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

fn watch_at(path: &Path, w: &Watching, tx: &async_channel::Sender<News>) {
    loop {
        let window = w.shown.load(Ordering::SeqCst);
        if let Ok(s) = connect(path) {
            *w.stream.lock().unwrap_or_else(|e| e.into_inner()) = s.try_clone().ok();
            // Shown or hidden while connecting: what is asked would be stale.
            // The reply comes first; then each event says something changed.
            if w.shown.load(Ordering::SeqCst) == window
                && exchange_typed(&s, &watch_request(window)).is_ok()
            {
                while let Ok(Some(msg)) = recv(&s) {
                    if !changed(&msg) {
                        continue;
                    }
                    if tx.send_blocking(News::Changed).is_err() {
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
