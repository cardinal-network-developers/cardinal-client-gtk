//! How long the window takes, and how many allocations it makes, to read a
//! conversation list of a few hundred and a folder of 5,000 entries, the
//! old way by name and typed: every page asked over a real socket of
//! messages, from a service of the test's own that answers each page with
//! bytes the interface's declarations cut beforehand, and the window's own
//! types made of what came. Only the window's thread is counted.
//!
//!     cargo test --release bench -- --ignored --nocapture --test-threads 1

#![cfg(test)]

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::collections::HashMap;
use std::time::{Duration, Instant};

use cardinal_interface as iface;
use iface::typed::Ask;
use socket2::{Domain, Socket, Type};

use crate::api::{self, Value};
use crate::model::Conversation;
use crate::named;
use crate::service;

struct Counting;

thread_local! {
    static ALLOCATIONS: Cell<u64> = const { Cell::new(0) };
}

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        let _ = ALLOCATIONS.try_with(|a| a.set(a.get() + 1));
        System.alloc(l)
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        System.dealloc(p, l)
    }
    unsafe fn realloc(&self, p: *mut u8, l: Layout, n: usize) -> *mut u8 {
        let _ = ALLOCATIONS.try_with(|a| a.set(a.get() + 1));
        System.realloc(p, l, n)
    }
}

#[global_allocator]
static COUNTING: Counting = Counting;

fn allocations() -> u64 {
    ALLOCATIONS.with(Cell::get)
}

/// Every page of `whole`, by the `after` that asks for it, as the service
/// cuts them.
fn pages_of<A: Ask<Answered = <A as Ask>::Reply>>(
    first: A,
    whole: A::Reply,
) -> HashMap<Option<u64>, Vec<u8>>
where
    A::Reply: Clone,
{
    let mut out = HashMap::new();
    let mut asked = first;
    loop {
        let msg = asked.reply_bytes(whole.clone());
        let page = iface::typed::read_reply::<A>(&msg).unwrap().unwrap();
        let key = after_of(&asked.encode().unwrap());
        out.insert(key, msg);
        match asked.next_page(&page) {
            Some(n) => asked = n,
            None => return out,
        }
    }
}

/// The `after` a request asks from, by its row.
fn after_of(request: &[u8]) -> Option<u64> {
    let (spec, r) = iface::decode_record(request).unwrap();
    let n = spec.args.iter().find(|f| f.name == "after")?.n;
    r.get(n).and_then(cardinal_encoding::Value::as_uint)
}

/// A service on a socket of messages answering each page from `pages`.
fn serving(pages: HashMap<Option<u64>, Vec<u8>>) -> Socket {
    let (mine, theirs) = Socket::pair(Domain::UNIX, Type::SEQPACKET, None).unwrap();
    let _ = mine.set_send_buffer_size(2 * api::MAX_MESSAGE);
    let _ = theirs.set_send_buffer_size(2 * api::MAX_MESSAGE);
    std::thread::spawn(move || {
        while let Ok(Some(req)) = service::recv(&theirs) {
            let page = &pages[&after_of(&req)];
            if service::send(&theirs, page).is_err() {
                return;
            }
        }
    });
    mine
}

/// The best of `n` runs of `f`, and its allocations.
fn best(n: usize, mut f: impl FnMut() -> usize) -> (Duration, u64, usize) {
    let mut out = (Duration::MAX, u64::MAX, 0);
    for _ in 0..n {
        let (t, a) = (Instant::now(), allocations());
        let got = f();
        let (t, a) = (t.elapsed(), allocations() - a);
        if t < out.0 {
            out = (t, a, got);
        }
    }
    out
}

fn report(what: &str, old: (Duration, u64, usize), new: (Duration, u64, usize)) {
    assert_eq!(old.2, new.2, "{what}: as many either way");
    println!(
        "{what}: by name {:.2} ms, {} allocations; typed {:.2} ms, {} allocations ({:.1}x, {:.1}x)",
        old.0.as_secs_f64() * 1e3,
        old.1,
        new.0.as_secs_f64() * 1e3,
        new.1,
        old.0.as_secs_f64() / new.0.as_secs_f64(),
        old.1 as f64 / new.1 as f64,
    );
}

#[test]
#[ignore]
fn bench_a_folder_of_5000() {
    let entries: Vec<iface::File> = (0..5000u64)
        .map(|i| {
            let name = format!("IMG_{i:05} holiday picture.jpg");
            iface::File {
                size: Some(1_000_000 + i),
                time: Some(1_795_000_000_000 + i),
                versions: Some(1),
                mine: Some(true),
                ..iface::new!(iface::File {
                    folder: i % 50 == 0,
                    name
                })
            }
        })
        .collect();
    let place = iface::new!(iface::Place {
        kind: "mine".into()
    });
    let whole = iface::new!(iface::FilesReply {
        files: entries,
        path: "Photos".into(),
        place,
        more: false
    });
    let s = serving(pages_of(crate::ui::files_in("Photos"), whole));
    let old = best(20, || {
        let v = service::pages(&s, &named!({"cmd": "files", "path": "Photos"})).unwrap();
        let entries: Vec<crate::same_reading::OldFileEntry> =
            api::from_value(v["files"].clone()).unwrap_or_default();
        entries.len()
    });
    let new = best(20, || {
        let v = service::whole_on(&s, &crate::ui::files_in("Photos")).unwrap();
        v.files.len()
    });
    report("files, 5,000 entries", old, new);
}

#[test]
#[ignore]
fn bench_a_conversation_list_of_300() {
    let list: Vec<iface::Conversation> = (0..300u64)
        .map(|i| {
            let reach = iface::new!(iface::ContactReach {
                named: Vec::new(),
                said_no: false,
                shared: false,
                waiting: false
            });
            let last = iface::Last {
                time: Some(1_795_000_000_000 + i),
                ..iface::new!(iface::Last {
                    mine: i % 2 == 0,
                    text: format!("see you at {i} tomorrow")
                })
            };
            iface::Conversation {
                last: Some(last),
                suggested: Some(format!("Person {i}")),
                ..iface::new!(iface::Conversation {
                    connected: i % 3 == 0,
                    id: (i << 8).to_be_bytes(),
                    introductions: true,
                    name: format!("Person {i}"),
                    nearby: false,
                    own: true,
                    reach,
                    relayed: false,
                    trusted: true,
                    unread: i % 7
                })
            }
        })
        .collect();
    let whole = iface::new!(iface::ConversationsReply {
        conversations: list,
        more: false
    });
    let s = serving(pages_of(iface::ConversationsArgs::new(), whole));
    let old = best(20, || {
        let v = service::pages(&s, &named!({"cmd": "conversations"})).unwrap();
        let mut list: Vec<Conversation> =
            api::from_value(v["conversations"].clone()).unwrap_or_default();
        for (c, raw) in list
            .iter_mut()
            .zip(v["conversations"].as_array().into_iter().flatten())
        {
            c.reach_said = raw.get("reach").is_some_and(Value::is_object);
        }
        list.len()
    });
    let new = best(20, || {
        let v = service::whole_on(&s, &iface::ConversationsArgs::new()).unwrap();
        let list: Vec<Conversation> = v.conversations.iter().map(Into::into).collect();
        list.len()
    });
    report("conversations, 300", old, new);
}
