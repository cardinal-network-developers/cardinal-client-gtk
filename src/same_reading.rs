//! What the window shows from real replies, read the old way, by name, and
//! the typed way, compared (the second proof of `TYPED.md`): the replies are
//! a real service's, captured by `scripts/capture_replies.py` into
//! `tests/replies`, holding optional fields both given and left out. The
//! old reading is kept here whole: the types the window read by name, and
//! the functions that read a call by name, as they were on `main` (112fa3a).

#![cfg(test)]

use std::path::Path;

use cardinal_interface as iface;
use iface::typed::Ask;

use crate::api::{self, Value};
use crate::model::{self, Conversation, GroupRing, Member, Reach, GROUP_CALL};
use crate::notify::{self, Ring};
use crate::records::{hex, ChatId};
use crate::service::read_reply;

/// The old way's own types and functions, as they were.
#[allow(dead_code)]
mod old {
    use super::*;
    use model::{and_list, CallVoice, Camera};
    use serde::Deserialize;

    /// One message.
    #[derive(Clone, Debug, Default, Deserialize, PartialEq)]
    pub struct Message {
        pub id: String,
        pub mine: bool,
        pub text: String,
        pub time: Option<u64>,
        pub state: Option<String>,
        #[serde(default)]
        pub reply_to: Option<String>,
        #[serde(default)]
        pub edited: bool,
        #[serde(default)]
        pub reactions: Vec<Reactions>,
        #[serde(default)]
        pub attachments: Vec<Attached>,
        /// Who wrote it, in a group.
        #[serde(default)]
        pub from: Option<String>,
    }

    /// A file that came with a message.
    #[derive(Clone, Debug, Default, Deserialize, PartialEq)]
    pub struct Attached {
        pub name: String,
        pub size: Option<u64>,
        /// Its media type, such as `image/jpeg`.
        #[serde(rename = "type", default)]
        pub kind: String,
    }

    /// One reaction to a message, with how many gave it.
    #[derive(Clone, Debug, Default, Deserialize, PartialEq)]
    pub struct Reactions {
        pub text: String,
        pub count: u64,
        pub mine: bool,
    }


    /// One name in a folder.
    #[derive(Clone, Debug, Default, Deserialize, PartialEq)]
    pub struct FileEntry {
        pub name: String,
        pub folder: bool,
        pub size: Option<u64>,
        pub time: Option<u64>,
        /// A folder of people, such as People.
        #[serde(default)]
        pub category: bool,
        /// Whose folder this is, for one shared with someone.
        #[serde(default)]
        pub who: Option<String>,
        /// The group's id, for a group's folder.
        #[serde(default)]
        pub group: Option<String>,
        /// Who added it, where it was someone other than this person.
        #[serde(default)]
        pub added_by: Option<String>,
    }


    /// What a folder of the Cardinal folder is, as the service says.
    #[derive(Clone, Debug, Default, Deserialize, PartialEq)]
    pub struct Place {
        #[serde(default)]
        pub kind: String,
        #[serde(default)]
        pub who: Option<String>,
        #[serde(default)]
        pub group: Option<String>,
        #[serde(default)]
        pub name: Option<String>,
    }

    impl Place {
        pub fn chat(&self) -> Option<String> {
            match (&self.group, &self.who) {
                (Some(g), _) => Some(format!("{}{g}", model::GROUP_ID)),
                (None, who) => who.clone(),
            }
        }
    }

    /// A message with no words says what came with it instead.
    pub fn said_text(m: &Message) -> String {
        let mut text = m.text.clone();
        if text.trim().is_empty() {
            if let Some(first) = m.attachments.first() {
                text = if first.kind.starts_with("image/") {
                    "Sent a picture".to_owned()
                } else {
                    first.name.clone()
                };
                if m.attachments.len() > 1 {
                    text = format!("{text} and {} more", m.attachments.len() - 1);
                }
            }
        }
        text
    }

    pub fn missed_or_not(
        rang: Option<Ring>,
        now: Option<(Ring, String)>,
        declined: Option<&str>,
        ended: &Value,
    ) -> (Option<Ring>, Option<Ring>) {
        if let Some((ring, state)) = &now {
            if state == "ringing" {
                return (Some(ring.clone()), None);
            }
        }
        let Some(was) = rang else {
            return (None, None);
        };
        let answered = now
            .as_ref()
            .is_some_and(|(r, state)| state == "live" && r.id == was.id);
        let said = (ended["id"].as_str() == Some(was.id.as_str()))
            .then(|| ended["how"].as_str())
            .flatten();
        let not_missed = said.is_some_and(|how| how != "missed");
        if answered || not_missed || declined == Some(was.id.as_str()) {
            return (None, None);
        }
        (None, Some(was))
    }

    pub fn they_take_video(call: &Value) -> bool {
        let video = crate::call::draft_format(crate::call::VIDEO_FORMAT);
        let list = if call["they_take"].as_array().is_some() {
            &call["they_take"]
        } else {
            &call["taken"]
        };
        list.as_array()
            .is_some_and(|l| l.iter().any(|f| f.as_str() == Some(video.as_str())))
    }


    pub fn call_cameras(call: &Value, name: &str) -> Option<Vec<Camera>> {
        if call["group"].is_null() {
            return call["camera"]
                .as_bool()
                .map(|on| vec![(Vec::new(), name.to_owned(), on)]);
        }
        let voices = call["voices"]
            .as_array()
            .map(Vec::as_slice)
            .unwrap_or_default();
        voices
            .iter()
            .map(|v| {
                let voice = hex::decode(v["voice"].as_str()?).ok()?;
                let name = v["name"]
                    .as_str()
                    .filter(|n| !n.is_empty())
                    .unwrap_or("Someone")
                    .to_owned();
                Some((voice, name, v["camera"].as_bool()?))
            })
            .collect()
    }


    pub fn call_voices(call: &Value) -> std::collections::HashMap<Vec<u8>, CallVoice> {
        call["voices"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|v| {
                let voice = hex::decode(v["voice"].as_str()?).ok()?;
                let name = v["name"].as_str().filter(|n| !n.is_empty())?.to_owned();
                let picture = v["picture"]
                    .as_str()
                    .filter(|p| !p.is_empty())
                    .map(str::to_owned);
                let you = v["you"] == true;
                Some((voice, CallVoice { name, picture, you }))
            })
            .collect()
    }


    /// A name in a sentence: "you" for this person.
    pub fn member_named(m: &Value) -> Option<String> {
        if m["you"] == true {
            return Some("you".to_owned());
        }
        m["name"].as_str().filter(|n| !n.is_empty()).map(str::to_owned)
    }

    /// Who is calling, as the service says it (`caller`): only where a ring
    /// came from one of their own devices, and never this person. None means
    /// the heading is the group, not a guess.
    pub fn ring_caller(call: &Value) -> Option<String> {
        let c = &call["caller"];
        if !c.is_object() || c["you"] == true {
            return None;
        }
        member_named(c)
    }

    /// The lines of a ring in a group, from `call` and who is in the group, as
    /// `group-members` says.
    pub fn group_ring(call: &Value, members: &[Member]) -> GroupRing {
        let caller_id = ring_caller(call).and(call["caller"]["id"].as_str());
        let others: Vec<String> = members
            .iter()
            .filter(|m| !m.you && !m.left && !m.taken_out)
            .filter(|m| Some(m.id.as_str()) != caller_id)
            .map(|m| m.name.clone())
            .collect();
        let with = if others.is_empty() {
            GROUP_CALL.to_owned()
        } else {
            format!("{GROUP_CALL} with {}", and_list(&others))
        };
        let admins: Vec<String> = call["admins"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(member_named)
            .collect();
        let admins = (!admins.is_empty()).then(|| format!("Looked after by {}", and_list(&admins)));
        let joins = call["joins"] == true;
        let reach: Reach = crate::api::from_value(call["reach"].clone()).unwrap_or_default();
        GroupRing {
            with,
            admins,
            joins: joins.then(|| "Answering adds you to this group.".to_owned()),
            ask: (joins && reach.ask).then(|| reach.question()),
        }
    }

    /// Whether answering a ring must say whether to share the always-on
    /// device: the window asks, and sends neither answer unasked.
    pub fn ring_asks(call: &Value) -> bool {
        call["joins"] == true && call["reach"]["ask"] == true
    }


    pub fn ring_of(call: &Value) -> Option<(Ring, String)> {
        let state = call["state"].as_str()?.to_owned();
        let conversation = match call["group"].as_str() {
            Some(g) => format!("{}{g}", crate::model::GROUP_ID),
            None => call["who"].as_str()?.to_owned(),
        };
        let name = call["name"].as_str().unwrap_or("Someone").to_owned();
        let id = call["id"].as_str().unwrap_or_default().to_owned();
        let group = call["group"].as_str().is_some();
        let caller = call["caller"]["name"]
            .as_str()
            .filter(|n| !n.is_empty() && call["caller"]["you"] != true)
            .map(str::to_owned);
        Some((
            Ring {
                id,
                conversation,
                name,
                group,
                caller,
            },
            state,
        ))
    }
}

/// The old way's folder entry, for the benchmark.
pub use old::FileEntry as OldFileEntry;

/// A captured reply's bytes.
fn reply(name: &str) -> Vec<u8> {
    let at = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/replies").join(format!("{name}.bin"));
    std::fs::read(&at).unwrap_or_else(|e| panic!("{}: {e}", at.display()))
}

/// It read the old way, by name.
fn by_name(request: &str, name: &str) -> Value {
    api::decode_reply(api::request(request).unwrap(), &reply(name)).unwrap()
}

/// It read typed.
fn typed<A: Ask>(name: &str) -> A::Reply {
    read_reply::<A>(&reply(name)).unwrap()
}

/// The conversations listed, a person's with a last message and one
/// without: the window's own type, the same both ways, whole.
#[test]
fn conversations_show_the_same() {
    let v = by_name("conversations", "conversations");
    let mut old: Vec<Conversation> = api::from_value(v["conversations"].clone()).unwrap();
    for (c, raw) in old.iter_mut().zip(v["conversations"].as_array().unwrap()) {
        c.reach_said = raw.get("reach").is_some_and(Value::is_object);
        // The old way had only the key; the typed way keeps the bytes too.
        c.chat = ChatId::of_key(&c.id);
    }
    let reply = typed::<iface::ConversationsArgs>("conversations");
    let new: Vec<Conversation> = reply.conversations.iter().map(Into::into).collect();
    assert_eq!(old, new);
    assert!(new.iter().any(|c| c.last.is_some()) && new.iter().any(|c| c.last.is_none()));
    assert!(new.iter().all(|c| matches!(c.chat, ChatId::Person(_))));
    assert_eq!(v["more"].as_bool(), Some(reply.more));
}

/// Groups as the list of conversations shows them, offers and those to
/// rejoin: the same both ways, whole.
#[test]
fn groups_show_the_same() {
    let mut seen = (0, 0, 0);
    for name in ["groups", "groups-offered", "groups-after-call"] {
        let v = by_name("groups", name);
        let old: Vec<Conversation> = api::from_value::<Vec<Conversation>>(v["groups"].clone())
            .unwrap()
            .into_iter()
            .map(Conversation::of_group)
            .collect();
        let reply = typed::<iface::GroupsArgs>(name);
        let new: Vec<Conversation> = reply.groups.iter().map(Into::into).collect();
        assert_eq!(old, new, "{name}");
        let old: Vec<model::Offer> = api::from_value(v["offers"].clone()).unwrap();
        let new: Vec<model::Offer> = reply.offers.iter().map(Into::into).collect();
        assert_eq!(old, new, "{name}");
        let old: Vec<model::Rejoin> = api::from_value(v["rejoin"].clone()).unwrap_or_default();
        let new: Vec<model::Rejoin> =
            reply.rejoin.iter().flatten().map(Into::into).collect();
        assert_eq!(old, new, "{name}");
        seen.0 += reply.groups.len();
        seen.1 += reply.offers.len();
        seen.2 += reply.groups.iter().filter(|g| g.last_call.is_some()).count();
    }
    assert!(seen.0 > 0 && seen.1 > 0 && seen.2 > 0, "{seen:?}");
}

/// What the window shows of a contact: in their conversation's header, in
/// Share with…, and in Ask someone to be a guardian.
#[test]
fn contacts_show_the_same() {
    type Shown = (
        String,
        String,
        String,
        bool,
        bool,
        Option<model::Met>,
        Option<String>,
        Option<u64>,
        Option<u64>,
        bool,
        Option<String>,
    );
    for name in ["contacts", "contacts-ben"] {
        let v = by_name("contacts", name);
        let old: Vec<Shown> = v["contacts"]
            .as_array()
            .unwrap()
            .iter()
            .map(|x| {
                (
                    x["identity"].as_str().unwrap().to_owned(),
                    x["name"].as_str().unwrap_or("?").to_owned(),
                    x["category"].as_str().unwrap_or("").to_owned(),
                    x["refused"] == true,
                    x["trusted"] == true,
                    api::from_value(x["met"].clone()).ok(),
                    x["recovered"].as_str().map(str::to_owned),
                    x["recovered_seen"].as_u64(),
                    x["recovered_delay"].as_u64(),
                    x["recovered_new_guardians"] == true,
                    model::said(&x["unreadable"]),
                )
            })
            .collect();
        let new: Vec<Shown> = typed::<iface::ContactsArgs>(name)
            .contacts
            .iter()
            .map(|x| {
                (
                    hex(&x.identity),
                    x.name.clone(),
                    x.category.clone(),
                    x.refused,
                    x.trusted,
                    x.met.as_ref().map(Into::into),
                    x.recovered.clone(),
                    x.recovered_seen,
                    x.recovered_delay,
                    x.recovered_new_guardians == Some(true),
                    model::said_text(x.unreadable.as_deref()),
                )
            })
            .collect();
        assert_eq!(old, new, "{name}");
        assert!(!new.is_empty() && new.iter().all(|c| c.5.is_some()));
    }
}

/// Everything the window reads of a message, in the conversation and in
/// a notification.
#[derive(Debug, PartialEq)]
struct MessageShown {
    id: String,
    mine: bool,
    text: String,
    time: Option<u64>,
    state: Option<String>,
    reply_to: Option<String>,
    edited: bool,
    reactions: Vec<(String, u64, bool)>,
    attachments: Vec<(String, Option<u64>, String)>,
    from: Option<String>,
    told: String,
}

#[test]
fn messages_show_the_same() {
    let mut seen = [0; 6];
    for name in ["messages", "messages-page", "messages-group", "messages-none"] {
        let v = by_name("messages", name);
        let old: Vec<old::Message> = api::from_value(v["messages"].clone()).unwrap();
        let old: Vec<MessageShown> = old
            .iter()
            .map(|m| MessageShown {
                id: m.id.clone(),
                mine: m.mine,
                text: m.text.clone(),
                time: m.time,
                state: m.state.clone(),
                reply_to: m.reply_to.clone(),
                edited: m.edited,
                reactions: m.reactions.iter().map(|r| (r.text.clone(), r.count, r.mine)).collect(),
                attachments: m
                    .attachments
                    .iter()
                    .map(|a| (a.name.clone(), a.size, a.kind.clone()))
                    .collect(),
                from: m.from.clone(),
                told: old::said_text(m),
            })
            .collect();
        let reply = typed::<iface::MessagesArgs>(name);
        let new: Vec<MessageShown> = reply
            .messages
            .iter()
            .map(|m| MessageShown {
                id: hex(&m.id),
                mine: m.mine,
                text: m.text.clone(),
                time: m.time,
                state: m.state.as_ref().map(|s| s.to_string()),
                reply_to: m.reply_to.map(|r| hex(&r)),
                edited: m.edited,
                reactions: m.reactions.iter().map(|r| (r.text.clone(), r.count, r.mine)).collect(),
                attachments: m
                    .attachments
                    .iter()
                    .map(|a| (a.name.clone(), a.size, a.r#type.clone()))
                    .collect(),
                from: m.from.clone(),
                told: notify::said_from(m).text,
            })
            .collect();
        assert_eq!(old, new, "{name}");
        // Where the next page begins, back from the newest.
        assert_eq!(v["more"].as_bool(), Some(reply.more), "{name}");
        assert_eq!(v["next"].as_str(), reply.next.map(|n| hex(&n)).as_deref(), "{name}");
        for m in &new {
            seen[0] += usize::from(m.reply_to.is_some());
            seen[1] += usize::from(m.edited);
            seen[2] += usize::from(!m.reactions.is_empty());
            seen[3] += usize::from(!m.attachments.is_empty());
            seen[4] += usize::from(m.from.is_some());
            seen[5] += usize::from(m.state.is_none());
        }
    }
    assert!(seen.iter().all(|n| *n > 0), "{seen:?}");
}

/// Everything the call's page and its notifications read of `call`.
#[derive(Debug, PartialEq)]
struct CallShown {
    name: String,
    face_id: String,
    in_group: bool,
    caller: Option<String>,
    caller_face: Option<(String, Option<String>)>,
    picture: Option<String>,
    state: String,
    seconds: u64,
    id: String,
    people: Option<u64>,
    voices: Vec<(Vec<u8>, model::CallVoice)>,
    with: String,
    offered_video: bool,
    they_take_video: bool,
    cameras: Option<Vec<model::Camera>>,
    ring: GroupRing,
    asks: bool,
    joins: bool,
    admins: Vec<String>,
    on_call: Vec<String>,
    told: Option<(Ring, String)>,
}

fn sorted<K: Ord, V>(m: std::collections::HashMap<K, V>) -> Vec<(K, V)> {
    let mut v: Vec<_> = m.into_iter().collect();
    v.sort_by(|a, b| a.0.cmp(&b.0));
    v
}

fn call_by_name(call: &Value, members: &[Member]) -> Option<CallShown> {
    let name = call["name"].as_str()?;
    let face_id = call["group"].as_str().or_else(|| call["who"].as_str()).unwrap_or_default();
    let video = crate::call::draft_format(crate::call::VIDEO_FORMAT);
    let mut on_call: Vec<String> = call["voices"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|v| v["identity"].as_str().map(str::to_owned))
        .collect();
    on_call.sort();
    Some(CallShown {
        name: name.to_owned(),
        face_id: face_id.to_owned(),
        in_group: !call["group"].is_null(),
        caller: old::ring_caller(call),
        caller_face: old::ring_caller(call).map(|_| {
            let id = call["caller"]["id"].as_str().unwrap_or(face_id).to_owned();
            (id, call["caller"]["picture"].as_str().map(str::to_owned))
        }),
        picture: call["picture"].as_str().map(str::to_owned),
        state: call["state"].as_str().unwrap_or_default().to_owned(),
        seconds: call["seconds"].as_u64().unwrap_or(0),
        id: call["id"].as_str().unwrap().to_owned(),
        people: call["people"].as_u64(),
        voices: sorted(old::call_voices(call)),
        with: match call["group"].as_str() {
            Some(g) => format!("{}{g}", model::GROUP_ID),
            None => call["who"].as_str().unwrap().to_owned(),
        },
        offered_video: call["offered"]
            .as_array()
            .is_some_and(|t| t.iter().any(|f| f.as_str() == Some(&video))),
        they_take_video: old::they_take_video(call),
        cameras: old::call_cameras(call, name),
        ring: old::group_ring(call, members),
        asks: old::ring_asks(call),
        joins: call["joins"] == true,
        admins: call["admins"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|m| m["name"].as_str().map(str::to_owned))
            .collect(),
        on_call,
        told: old::ring_of(call),
    })
}

fn call_typed(call: Option<&iface::Call>, members: &[Member]) -> Option<CallShown> {
    let call_ = call?;
    let video = crate::call::draft_format_bytes(crate::call::VIDEO_FORMAT);
    let face_id = match call_.group {
        Some(g) => hex(&g),
        None => hex(&call_.who),
    };
    let mut on_call: Vec<String> = call_.voices.iter().flatten().map(|v| hex(&v.identity)).collect();
    on_call.sort();
    Some(CallShown {
        name: call_.name.clone(),
        face_id,
        in_group: call_.group.is_some(),
        caller: model::ring_caller(call_),
        caller_face: model::ring_caller(call_)
            .and(call_.caller.as_ref())
            .map(|by| (hex(&by.id), by.picture.clone())),
        picture: call_.picture.clone(),
        state: call_.state.to_string(),
        seconds: call_.seconds.unwrap_or(0),
        id: hex(&call_.id),
        people: call_.people,
        voices: sorted(model::call_voices(call_)),
        with: match call_.group {
            Some(g) => ChatId::Group(g).key(),
            None => ChatId::Person(call_.who).key(),
        },
        offered_video: call_
            .offered
            .as_ref()
            .is_some_and(|t| t.iter().any(|f| f[..] == video[..])),
        they_take_video: model::they_take_video(call_),
        cameras: model::call_cameras(call_, &call_.name),
        ring: model::group_ring(call_, members),
        asks: model::ring_asks(call_),
        joins: call_.joins == Some(true),
        admins: call_.admins.iter().flatten().map(|m| m.name.clone()).collect(),
        on_call,
        told: Ring::of(call),
    })
}

/// Every call captured: none, calling, ringing, live, between two and in a
/// group, rung into a group one is offered, and how each ended; what the
/// call's page, its group lines and its notifications show, both ways.
#[test]
fn calls_show_the_same() {
    let names = [
        "call-none", "call-calling", "call-ringing", "call-live", "call-live-ben", "call-ended",
        "call-ended-ben", "call-group-calling", "call-group-ringing", "call-group-live",
        "call-group-cy", "call-group-ended",
    ];
    let mut seen = [0; 4];
    for name in names {
        let v = by_name("call", name);
        let reply = typed::<iface::CallArgs>(name);
        // Who is in the group, as `group-members` (still by name) says: the
        // call's own voices and admins, as members.
        let members: Vec<Member> = v["call"]["admins"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|m| api::from_value(m.clone()).unwrap())
            .collect();
        let old = call_by_name(&v["call"], &members);
        let new = call_typed(reply.call.as_ref(), &members);
        assert_eq!(old, new, "{name}");
        // How the last call ended: whether one rung here was missed.
        let ended = (
            v["ended"]["id"].as_str().map(str::to_owned),
            v["ended"]["how"].as_str().map(str::to_owned),
            v["ended"]["name"].as_str().map(str::to_owned),
        );
        let typed_ended = reply.ended.as_ref();
        assert_eq!(
            ended,
            (
                typed_ended.map(|e| hex(&e.id)),
                typed_ended.map(|e| e.how.to_string()),
                typed_ended.map(|e| e.name.clone()),
            ),
            "{name}"
        );
        if let Some(id) = &ended.0 {
            let rang = Ring {
                id: id.clone(),
                conversation: String::new(),
                name: "Ben".into(),
                group: false,
                caller: None,
            };
            for declined in [None, Some(id.as_str())] {
                assert_eq!(
                    old::missed_or_not(Some(rang.clone()), None, declined, &v["ended"]),
                    notify::missed_or_not(Some(rang.clone()), None, declined, typed_ended),
                    "{name}"
                );
            }
        }
        if let Some(c) = &new {
            seen[0] += usize::from(c.in_group);
            seen[1] += usize::from(c.caller.is_some());
            seen[2] += usize::from(!c.voices.is_empty());
        }
        seen[3] += usize::from(typed_ended.is_some());
    }
    assert!(seen.iter().all(|n| *n > 0), "{seen:?}");
}

/// A folder's entries and what the folder is: the top, the folders of
/// people and of groups, and one shared with someone.
#[test]
fn files_show_the_same() {
    type Entry = (String, bool, Option<u64>, Option<u64>, bool, Option<String>, Option<String>, Option<String>);
    for (name, path) in [
        ("files-top", ""),
        ("files-people", "People"),
        ("files-groups", "Groups"),
        ("files-ben", "People/Ben"),
    ] {
        let v = by_name("files", name);
        let old: Vec<old::FileEntry> = api::from_value(v["files"].clone()).unwrap();
        let old: Vec<Entry> = old
            .into_iter()
            .map(|e| (e.name, e.folder, e.size, e.time, e.category, e.who, e.group, e.added_by))
            .collect();
        let reply = typed::<iface::FilesArgs>(name);
        let new: Vec<Entry> = reply
            .files
            .iter()
            .map(|e| {
                (
                    e.name.clone(),
                    e.folder,
                    e.size,
                    e.time,
                    e.category == Some(true),
                    e.who.map(|w| hex(&w)),
                    e.group.map(|g| hex(&g)),
                    e.added_by.clone(),
                )
            })
            .collect();
        assert_eq!(old, new, "{name}");
        let shown = |e: &[Entry]| {
            let typed: Vec<model::FileEntry> = reply.files.clone();
            let _ = e;
            model::shown_files(&typed, model::Sort::Name, "")
                .iter()
                .map(|f| f.name.clone())
                .collect::<Vec<_>>()
        };
        assert_eq!(shown(&new).len(), new.len());
        let old_place: old::Place = api::from_value(v["place"].clone()).unwrap();
        let place = model::Place::from(&reply.place);
        assert_eq!(old_place.kind, place.kind, "{name}");
        assert_eq!(old_place.name, place.name, "{name}");
        assert_eq!(old_place.chat(), place.chat(), "{name}");
        assert_eq!(old_place.group.is_some(), place.group.is_some(), "{name}");
        assert_eq!(old_place.who.is_some(), place.who.is_some(), "{name}");
        let by_old = model::Place {
            kind: old_place.kind.clone(),
            name: old_place.name.clone(),
            group: place.group,
            who: place.who,
        };
        assert_eq!(by_old.heading(path), place.heading(path), "{name}");
    }
}

/// `hello`'s interface version, a message said, a conversation marked read,
/// and a refusal: the same both ways.
#[test]
fn the_rest_reads_the_same() {
    let v = by_name("hello", "hello");
    assert_eq!(v["api"].as_u64(), Some(typed::<iface::HelloArgs>("hello").api));
    assert!(crate::service::fits(Some(typed::<iface::HelloArgs>("hello").api)));
    let v = by_name("say", "say");
    assert_eq!(v["reachable"].as_bool(), typed::<iface::SayArgs>("say").reachable);
    let v = by_name("mark-read", "mark-read");
    let m = typed::<iface::MarkReadArgs>("mark-read");
    assert_eq!((v["kept"].as_bool(), v["marked"].as_bool()), (Some(m.kept), Some(m.marked)));
    let old = api::decode_reply(api::request("say").unwrap(), &reply("say-refused")).unwrap_err();
    let new = read_reply::<iface::SayArgs>(&reply("say-refused")).unwrap_err();
    assert_eq!(old, new);
    assert_eq!(new.why, "no contact called \"Nobody\"");
}
