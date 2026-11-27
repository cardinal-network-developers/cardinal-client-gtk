//! What the window says to the service, the old way by name and the typed
//! way, compared byte for byte (the first proof of `TYPED.md`): for every
//! request of the slice now asked typed, each as the window builds it, by
//! the same intent; and every frame of a call's media, both ways. The old
//! way's builders are the window's own (`api::encode_request`, `ui::about`,
//! `ui::with_formats`), kept for this.

#![cfg(test)]

use cardinal_interface::{self as iface, new};
use iface::typed::{Ask, Failed, Reference, Streamed};

use crate::api::{self, Frame, Value};
use crate::named;
use crate::records::{self, id_ref, ChatId};
use crate::ui;

/// A person's id as the service gives it, a group's, a message's.
const P: &str = "d0aeded7697d8bcc";
fn g() -> String {
    "27da117b2794e0a3a4b999c5569f57c655aceecf102765bdf0eaa6287a1022a6".to_owned()
}
const M: &str = "80b80d4105da1f425fb9ad71ad1b853c";

fn gkey() -> String {
    format!("{}{}", crate::model::GROUP_ID, g())
}

/// The bytes the old way sends for `old`.
fn by_name(old: &Value) -> Vec<u8> {
    api::encode_request(old).unwrap().1
}

/// The same request both ways: the same bytes.
fn same<A: Ask>(old: Value, new: A) {
    let typed = new.encode().unwrap();
    assert_eq!(
        by_name(&old),
        typed,
        "{}: by name {}, typed {}",
        A::REQUEST.name,
        iface::render_request(&by_name(&old)),
        iface::render_request(&typed)
    );
}

fn m() -> [u8; 16] {
    hex::decode(M).unwrap().try_into().unwrap()
}

#[test]
fn requests_with_nothing_to_say() {
    same(named!({"cmd": "hello"}), iface::HelloArgs::new());
    same(named!({"cmd": "call"}), iface::CallArgs::new());
    same(named!({"cmd": "call-end"}), iface::CallEndArgs::new());
    same(named!({"cmd": "call-media"}), iface::CallMediaArgs::new());
    same(named!({"cmd": "conversations"}), iface::ConversationsArgs::new());
    same(named!({"cmd": "contacts"}), iface::ContactsArgs::new());
    same(named!({"cmd": "groups"}), iface::GroupsArgs::new());
    same(named!({"cmd": "status"}), iface::StatusArgs::new());
    // and its next page, as the crate asks it
    same(named!({"cmd": "status", "after": 3u64}), iface::StatusArgs { after: Some(3), ..iface::StatusArgs::new() });
    // The watch, while the window is hidden and while it is shown.
    same(named!({"cmd": "watch"}), iface::WatchArgs { window: None });
    same(named!({"cmd": "watch", "window": true}), iface::WatchArgs { window: Some(true) });
}

/// A list's next page, and the page past an item too large for a message,
/// as the old way asked them and the crate's paging does.
#[test]
fn pages_after_the_first() {
    let first = iface::ConversationsArgs::new();
    let page = iface::ConversationsReply {
        next: Some(3),
        ..new!(iface::ConversationsReply { conversations: Vec::new(), more: true })
    };
    same(named!({"cmd": "conversations", "after": 3u64}), first.next_page(&page).unwrap());
    let page = iface::ContactsReply {
        next: Some(40),
        ..new!(iface::ContactsReply { contacts: Vec::new(), more: true })
    };
    let next = iface::ContactsArgs::new().next_page(&page).unwrap();
    same(named!({"cmd": "contacts", "after": 40u64}), next);
    let page = iface::GroupsReply {
        next: Some(2),
        ..new!(iface::GroupsReply { groups: Vec::new(), offers: Vec::new(), more: true })
    };
    let next = iface::GroupsArgs::new().next_page(&page).unwrap();
    same(named!({"cmd": "groups", "after": 2u64}), next);
    let place = new!(iface::Place { kind: "mine".into() });
    let page = iface::FilesReply {
        next: Some(5000),
        ..new!(iface::FilesReply { files: Vec::new(), path: "Trip".into(), place, more: true })
    };
    let next = ui::files_in("Trip").next_page(&page).unwrap();
    same(named!({"cmd": "files", "path": "Trip", "after": 5000u64}), next);
    // Past an item too large, as the crate asks past it: after one more
    // than its place, or before its id.
    let too_large = Failed {
        status: iface::status::TOO_LARGE,
        why: "too large".into(),
        at: Some(7),
        id: Some(m().to_vec()),
    };
    let past = ui::files_in("Trip").past(&too_large).unwrap();
    same(named!({"cmd": "files", "path": "Trip", "after": 8u64}), past);
    let asked = iface::MessagesArgs {
        who: ChatId::of_key(P).who(),
        limit: Some(100),
        ..iface::MessagesArgs::new()
    };
    let past = asked.past(&too_large).unwrap();
    same(
        named!({"cmd": "messages", "who": api::id(P), "limit": 100u64, "before": api::id(M)}),
        past,
    );
}

#[test]
fn files_by_their_folder() {
    for path in ["", "People", "People/Ana", "Groups/Family/Trip"] {
        same(named!({"cmd": "files", "path": path}), ui::files_in(path));
    }
}

/// A conversation's messages, back from the newest, a person's and a
/// group's: the first page, and the one before the oldest had.
#[test]
fn messages_back_from_the_newest() {
    for key in [P.to_owned(), gkey()] {
        let chat = ChatId::of_key(&key);
        let mut old = ui::about("messages", &key, named!({}));
        old["limit"] = Value::Uint(100);
        let asked = iface::MessagesArgs {
            who: chat.who(),
            group: chat.group(),
            limit: Some(100),
            ..iface::MessagesArgs::new()
        };
        same(old.clone(), asked.clone());
        let page = iface::MessagesReply {
            next: Some(m()),
            ..new!(iface::MessagesReply { messages: Vec::new(), more: true })
        };
        old["before"] = api::id(M);
        same(old, asked.next_page(&page).unwrap());
    }
}

/// A message said, as Send says it: to a person or a group, replying or
/// not, with files or none (a list either way); and from Share with…,
/// where the person is named by their id as text.
#[test]
fn messages_said() {
    let files = vec!["/home/a/plan.pdf".to_owned(), "/tmp/photo.jpg".to_owned()];
    for key in [P.to_owned(), gkey()] {
        let chat = ChatId::of_key(&key);
        for reply in [None, Some(m())] {
            for attach in [Vec::new(), files.clone()] {
                let old = ui::about(
                    "say",
                    &key,
                    named!({"text": "lunch?", "reply_to": reply.map(|_| api::id(M)),
                            "attach": attach.clone()}),
                );
                same(old, ui::say_args(chat, "lunch?", reply, attach));
            }
        }
    }
    let old = named!({"cmd": "say", "who": P, "text": "a picture", "attach": files.clone()});
    let new = iface::SayArgs {
        who: Some(Reference::Typed(P.to_owned())),
        text: Some("a picture".into()),
        attach: Some(files),
        ..iface::SayArgs::new()
    };
    same(old, new);
}

#[test]
fn conversations_marked_read() {
    for key in [P.to_owned(), gkey()] {
        same(ui::about("mark-read", &key, named!({})), ui::mark_read(ChatId::of_key(&key)));
    }
}

/// Every way the window starts, answers and rings a call.
#[test]
fn calls_say_what_they_said_by_name() {
    for video in [false, true] {
        // Call, from a conversation: a person's, a group's.
        for key in [P.to_owned(), gkey()] {
            let old = ui::with_formats(ui::about("call-start", &key, named!({})), video);
            same(old, ui::call_start_with(ChatId::of_key(&key), None, video));
        }
    }
    // A group's call again, from Calls; and after making its group.
    let group = g();
    same(
        named!({"cmd": "call-start", "group": api::id(&group)}),
        iface::CallStartArgs { group: Some(id_ref(&group)), ..iface::CallStartArgs::new() },
    );
    // Ringing some of its people into it.
    let mut old = named!({"cmd": "call-start", "group": api::id(&group)});
    old["ring"] = Value::List(vec![api::id(P), api::id("bb472ca8db10584e")]);
    let new = iface::CallStartArgs {
        group: Some(id_ref(&group)),
        ring: Some(vec![id_ref(P), id_ref("bb472ca8db10584e")]),
        ..iface::CallStartArgs::new()
    };
    same(old, new);
    // Answer, from the page or a notification; joining a group; with the
    // answer about the always-on device.
    let answer = || ui::with_formats(named!({"cmd": "call-answer"}), true);
    same(answer(), ui::call_answer());
    let mut old = answer();
    old["join"] = named!(true);
    same(old, iface::CallAnswerArgs { join: Some(true), ..ui::call_answer() });
    for share in [false, true] {
        let mut old = answer();
        old["reach"] = named!(share);
        same(old.clone(), iface::CallAnswerArgs { reach: Some(share), ..ui::call_answer() });
        old["join"] = named!(true);
        let new = iface::CallAnswerArgs { reach: Some(share), join: Some(true), ..ui::call_answer() };
        same(old, new);
    }
    // Show video and Hide video, between two: a new answer.
    for show in [false, true] {
        let old = named!({"cmd": "call-answer", "format_names": crate::model::taking(show)});
        let new = iface::CallAnswerArgs {
            format_names: Some(crate::model::taking(show).into_iter().map(str::to_owned).collect()),
            ..iface::CallAnswerArgs::new()
        };
        same(old, new);
    }
}

/// Every frame the window sends, the same bytes; and every frame it is
/// sent, read the same.
#[test]
fn frames_both_ways() {
    let format = crate::call::draft_format_bytes(crate::call::VIDEO_FORMAT);
    let f32: [u8; 32] = format.clone().try_into().unwrap();
    let voice = vec![3u8; 8];
    let packet = vec![0x80, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12];
    let out: Vec<(Frame, Vec<u8>)> = vec![
        (
            Frame::Audio { audio: packet.clone(), from: None },
            iface::AudioFrame { audio: packet.clone().into(), from: None }.message(),
        ),
        (
            Frame::Other { frame: packet.clone(), format: format.clone(), from: None, size: None },
            iface::OtherFrame { frame: packet.clone().into(), format: f32, from: None, size: None }
                .message(),
        ),
        (
            Frame::Other { frame: packet.clone(), format: format.clone(), from: None, size: Some(2) },
            iface::OtherFrame { frame: packet.clone().into(), format: f32, from: None, size: Some(2) }
                .message(),
        ),
        (Frame::Camera { on: true }, iface::CameraFrame { camera: true }.message()),
        (Frame::Camera { on: false }, iface::CameraFrame { camera: false }.message()),
        (
            Frame::Viewport { width: 640, height: 360, from: None },
            iface::ViewportFrame { width: 640, height: 360, from: None }.message(),
        ),
        (
            Frame::Level { level: 1, from: voice.clone() },
            iface::LevelFrame { level: 1, from: records::voice(&voice) }.message(),
        ),
        (
            Frame::Key { from: Some(voice.clone()), size: 2 },
            iface::KeyFrame { from: records::voice(&voice), size: 2 }.message(),
        ),
    ];
    for (old, new) in &out {
        assert_eq!(api::frame_message(old), *new, "{old:?}");
    }
    // What the service sends: sound and pictures from a voice, viewports,
    // what is asked of this window's camera.
    let came: Vec<Vec<u8>> = vec![
        iface::AudioFrame { audio: packet.clone().into(), from: Some([3; 8]) }.message(),
        iface::AudioFrame { audio: packet.clone().into(), from: None }.message(),
        iface::OtherFrame { frame: packet.clone().into(), format: f32, from: Some([3; 8]), size: Some(1) }
            .message(),
        iface::ViewportFrame { width: 9, height: 16, from: Some([3; 8]) }.message(),
        iface::ViewportFrame { width: 0, height: 16, from: None }.message(),
        iface::ViewportFrame { width: 70_000, height: 16, from: None }.message(),
        iface::AskedFrame { small: true, large: false }.message(),
        iface::KeyFrame { from: None, size: 2 }.message(),
        iface::KeyFrame { from: Some([3; 8]), size: 1 }.message(),
        iface::LevelFrame { level: 2, from: Some([3; 8]) }.message(),
        iface::CameraFrame { camera: true }.message(),
        cardinal_encoding::Record::new().with(0, 99u64).encode(),
        b"not a record".to_vec(),
    ];
    for msg in &came {
        let old = api::read_frame(msg);
        let new = crate::call::frame_in(msg);
        // What the window does with each: the same.
        let acted = |f: Option<&Frame>| match f {
            Some(Frame::Audio { audio, from }) => format!("audio {audio:?} {from:?}"),
            Some(Frame::Other { frame, format, from, size }) => {
                format!("picture {frame:?} {format:?} {from:?} {size:?}")
            }
            Some(Frame::Viewport { width, height, from }) => format!("view {width} {height} {from:?}"),
            Some(Frame::Asked { small, large }) => format!("asked {small} {large}"),
            Some(Frame::Key { from: None, size }) => format!("key {size}"),
            Some(Frame::Key { .. } | Frame::Level { .. } | Frame::Camera { .. }) | None => {
                "nothing".into()
            }
        };
        let acted_typed = match &new {
            Some(iface::Frame::Audio(a)) => {
                format!("audio {:?} {:?}", a.audio.to_vec(), a.from.map(|f| f.to_vec()))
            }
            Some(iface::Frame::Other(o)) => format!(
                "picture {:?} {:?} {:?} {:?}",
                o.frame.to_vec(),
                o.format.to_vec(),
                o.from.map(|f| f.to_vec()),
                o.size
            ),
            Some(iface::Frame::Viewport(v)) => {
                format!("view {} {} {:?}", v.width, v.height, v.from.map(|f| f.to_vec()))
            }
            Some(iface::Frame::Asked(a)) => format!("asked {} {}", a.small, a.large),
            Some(iface::Frame::Key(k)) if k.from.is_none() => format!("key {}", k.size),
            Some(iface::Frame::Key(_) | iface::Frame::Level(_) | iface::Frame::Camera(_))
            | None => "nothing".into(),
        };
        assert_eq!(acted(old.as_ref()), acted_typed, "{msg:?}");
    }
}
