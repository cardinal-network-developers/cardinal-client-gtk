//! What the window shows from real replies, read the old way, by name, and
//! the typed way, compared (the second proof of `TYPED.md`). The replies
//! are real services': in `tests/replies`, the first piece's `*.bin`
//! (`scripts/capture_replies.py`), and in `*.txt` a line each, a request's
//! name, its message and the reply in hex: v0.1.27's (`services-0.1.27`),
//! the Android client's drives and its states rarely reached
//! (`android-*`), and this window's own (`scripts/capture_states.py`,
//! `states-*`). Every reply of a request read typed is read both ways, and
//! every optional field of what it holds is seen present in one of them
//! ([`every_optional_field_read_typed_is_seen_present`]). The old reading
//! is kept here whole: the types the window read by name, and the
//! functions that read a call by name, as they were on `main` (112fa3a).

#![cfg(test)]

use std::collections::BTreeSet;
use std::path::Path;
use std::sync::OnceLock;

use cardinal_encoding::{Record, Value as Wire};
use cardinal_interface as iface;
use iface::typed::Ask;

use crate::api::{self, Value};
use crate::model::{self, Conversation, GroupRing, Reach, GROUP_CALL};
use crate::named;
use crate::notify::{self, Ring};
use crate::records::{self, hex, ChatId};
use crate::service;

/// Ids as the way by name held them, in hex, read into the bytes the window
/// holds now: for the window's types of a group as the old way read them
/// (`api::from_value`). Strict: hex of any other length is no id.
pub mod ids {
    use serde::{de::Error, Deserialize, Deserializer};

    fn bytes<E: Error, const N: usize>(s: &str) -> Result<[u8; N], E> {
        let b = hex::decode(s).ok().and_then(|b| b.try_into().ok());
        b.ok_or_else(|| E::custom(format!("{s:?} is no id of {N} bytes")))
    }

    pub fn one<'de, D: Deserializer<'de>, const N: usize>(d: D) -> Result<[u8; N], D::Error> {
        bytes(&String::deserialize(d)?)
    }

    pub fn opt<'de, D: Deserializer<'de>, const N: usize>(
        d: D,
    ) -> Result<Option<[u8; N]>, D::Error> {
        Option::<String>::deserialize(d)?
            .map(|s| bytes(&s))
            .transpose()
    }

    pub fn list<'de, D: Deserializer<'de>, const N: usize>(d: D) -> Result<Vec<[u8; N]>, D::Error> {
        Vec::<String>::deserialize(d)?
            .iter()
            .map(|s| bytes(s))
            .collect()
    }
}

/// The old way's own types and functions, as they were.
#[allow(dead_code)]
pub mod old {
    use super::*;
    use model::{and_list, CallVoice, Camera};
    use serde::Deserialize;

    /// One member of a group, as `group-members` was read by name.
    #[derive(Clone, Debug, Default, Deserialize, PartialEq)]
    pub struct Member {
        pub name: String,
        #[serde(default)]
        pub picture: Option<String>,
        #[serde(default)]
        pub shown: Option<String>,
        #[serde(default)]
        pub you: bool,
        #[serde(default)]
        pub contact: bool,
        #[serde(default)]
        pub role: String,
        #[serde(default)]
        pub left: bool,
        #[serde(default)]
        pub taken_out: bool,
        #[serde(default)]
        pub id: String,
        #[serde(default)]
        pub introduce: bool,
        #[serde(default)]
        pub reach: Option<String>,
        #[serde(default)]
        pub through: Option<String>,
        #[serde(default)]
        pub reaches_you: Option<bool>,
    }

    impl Member {
        pub fn reach_words(&self) -> Option<String> {
            if self.you || self.left || self.taken_out {
                return None;
            }
            Some(match self.reach.as_deref()? {
                "contact" => "Contact".to_owned(),
                "host" => "Through their host".to_owned(),
                "through" => match self.through.as_deref() {
                    Some(t) if !t.is_empty() => format!("Through {t}"),
                    _ => "Through someone in the group".to_owned(),
                },
                "none" => "Can't reach".to_owned(),
                _ => return None,
            })
        }
    }

    pub fn left_line(members: &[Member]) -> Option<String> {
        let names: Vec<&str> = members
            .iter()
            .filter(|m| m.left)
            .map(|m| &*m.name)
            .collect();
        (!names.is_empty()).then(|| format!("Left the group: {}", names.join(", ")))
    }

    pub fn taken_out_members_line(members: &[Member]) -> Option<String> {
        let names: Vec<&str> = members
            .iter()
            .filter(|m| m.taken_out)
            .map(|m| &*m.name)
            .collect();
        (!names.is_empty()).then(|| format!("Taken out of the group: {}", names.join(", ")))
    }

    pub fn no_route_line(group: &str, members: &[Member]) -> Option<String> {
        let here = || members.iter().filter(|m| !m.you && !m.left && !m.taken_out);
        let unreached: Vec<String> = here()
            .filter(|m| m.reach.as_deref() == Some("none"))
            .map(|m| m.name.clone())
            .collect();
        let unreaching: Vec<String> = here()
            .filter(|m| m.reach.as_deref() != Some("none") && m.reaches_you == Some(false))
            .map(|m| m.name.clone())
            .collect();
        let mut says = Vec::new();
        if !unreached.is_empty() {
            says.push(format!(
                "You can't reach {} right now: nobody in {group} connects you.",
                and_list(&unreached)
            ));
        }
        if !unreaching.is_empty() {
            says.push(format!(
                "{} can't reach you right now: nobody in {group} connects you.",
                and_list(&unreaching)
            ));
        }
        (!says.is_empty()).then(|| says.join(" "))
    }

    pub fn others_in(members: &[Member]) -> Vec<String> {
        members
            .iter()
            .filter(|m| !m.you && !m.left && !m.taken_out)
            .map(|m| m.name.clone())
            .collect()
    }

    fn ids_in(members: &[Member]) -> std::collections::BTreeSet<String> {
        members
            .iter()
            .filter(|m| !m.you && !m.left && !m.taken_out)
            .map(|m| m.id.clone())
            .collect()
    }

    /// By the conversation's key, as it was: only its key, whether it is
    /// one made for a call and whether it ended are read of it.
    pub fn find_call_group(
        groups: &[(Conversation, Vec<Member>)],
        wanted: &[String],
    ) -> Option<String> {
        let wanted: std::collections::BTreeSet<String> = wanted.iter().cloned().collect();
        groups
            .iter()
            .find(|(c, members)| {
                c.for_call
                    && c.open()
                    && members.iter().any(|m| m.you && !m.left && !m.taken_out)
                    && ids_in(members) == wanted
            })
            .map(|(c, _)| c.id.clone())
    }

    /// Two others this person's devices have been passing messages
    /// between, as `group-leaving` was read by name.
    #[derive(Clone, Debug, Default, Deserialize, PartialEq)]
    #[serde(default)]
    pub struct Relayed {
        pub a: String,
        pub a_id: String,
        pub b: String,
        pub b_id: String,
    }

    #[derive(Clone, Debug, Default, Deserialize, PartialEq)]
    #[serde(default)]
    pub struct Leaving {
        pub group: String,
        pub name: String,
        pub admins: Vec<String>,
        pub choose_admin: bool,
        pub relayed_for: Vec<Relayed>,
    }

    impl Leaving {
        pub fn who_looks_after(&self) -> String {
            format!("Who looks after {}?", self.name)
        }

        pub fn relayed_warning(&self) -> Option<String> {
            let pairs: Vec<String> = self
                .relayed_for
                .iter()
                .map(|p| format!("{} and {}", p.a, p.b))
                .collect();
            match pairs.as_slice() {
                [] => None,
                [one] => Some(format!(
                    "Your devices have been passing messages between {one}, and neither has \
                     named a host in {}. They may not reach each other once you leave.",
                    self.name
                )),
                many => Some(format!(
                    "Your devices have been passing messages between {}, and none of them has \
                     named a host in {}. They may not reach each other once you leave.",
                    many.join("; between "),
                    self.name
                )),
            }
        }

        pub fn introductions(&self, members: &[Member]) -> Vec<(String, String)> {
            let introduces = |id: &str| {
                members
                    .iter()
                    .any(|m| m.id == id && !id.is_empty() && m.contact && m.introduce && !m.left)
            };
            self.relayed_for
                .iter()
                .filter(|p| introduces(&p.a_id) && introduces(&p.b_id))
                .map(|p| (p.a_id.clone(), p.b_id.clone()))
                .collect()
        }
    }

    /// A group where someone just refused still sees the always-on
    /// device's address, as the way by name read `contact`'s `reach`.
    #[derive(Clone, Debug, Default, Deserialize, PartialEq)]
    #[serde(default)]
    pub struct StillSees {
        pub group: String,
        pub name: String,
        pub what: Vec<String>,
    }

    pub fn still_sees(who: &str, groups: &[StillSees]) -> Option<String> {
        let names: Vec<&str> = groups.iter().map(|g| &*g.name).collect();
        (!names.is_empty()).then(|| {
            format!(
                "{who} is in {} and can still see your always-on device's address there.",
                names.join(", ")
            )
        })
    }

    pub fn refused_reach(reply: &Value) -> Vec<StillSees> {
        api::from_value(reply["reach"].clone()).unwrap_or_default()
    }

    /// One version of a file, as `history` was read by name.
    #[derive(Clone, Debug, Default, Deserialize, PartialEq)]
    pub struct FileVersion {
        pub version: u64,
        #[serde(default)]
        pub time: Option<u64>,
        #[serde(default)]
        pub device: String,
        #[serde(default)]
        pub size: Option<u64>,
        #[serde(default)]
        pub current: bool,
        #[serde(default = "yes")]
        pub here: bool,
        #[serde(default)]
        pub by: Option<String>,
    }

    fn yes() -> bool {
        true
    }

    impl FileVersion {
        /// As the window's own type holds it now: the same fields.
        pub fn now(&self) -> model::FileVersion {
            model::FileVersion {
                version: self.version,
                time: self.time,
                device: self.device.clone(),
                size: self.size,
                current: self.current,
                here: self.here,
                by: self.by.clone(),
            }
        }
    }

    /// Something deleted, as `deleted` was read by name.
    #[derive(Clone, Debug, Default, Deserialize, PartialEq)]
    pub struct DeletedFile {
        pub id: String,
        pub name: String,
        #[serde(default)]
        pub folder: bool,
        #[serde(default)]
        pub time: Option<u64>,
        #[serde(default)]
        pub by: Option<String>,
        #[serde(default)]
        pub mine: bool,
        #[serde(default)]
        pub size: Option<u64>,
    }

    impl DeletedFile {
        pub fn now(&self) -> model::DeletedFile {
            model::DeletedFile {
                id: hex::decode(&self.id).unwrap().try_into().unwrap(),
                name: self.name.clone(),
                folder: self.folder,
                time: self.time,
                by: self.by.clone(),
                mine: self.mine,
                size: self.size,
            }
        }
    }

    /// An introduction waiting for this person, as read by name.
    #[derive(Clone, Debug, Default, Deserialize, PartialEq)]
    pub struct Introduction {
        pub id: String,
        pub from: String,
        pub name: String,
        #[serde(default)]
        pub note: Option<String>,
        #[serde(default)]
        pub group: Option<String>,
        pub kind: String,
        /// One of a contact already, introduced again (D257).
        #[serde(default)]
        pub contact: Option<bool>,
        #[serde(default)]
        pub self_given: Option<String>,
        /// What this person calls the contact (D282).
        #[serde(default)]
        pub contact_name: Option<String>,
        #[serde(default)]
        pub contact_own: Option<bool>,
    }

    impl Introduction {
        pub fn line(&self) -> String {
            if self.contact == Some(true) && self.kind == "meet" {
                let name = match (self.name.trim(), &self.self_given) {
                    ("", Some(s)) => format!("“{s}”"),
                    ("", None) => "Someone".to_owned(),
                    _ => self.name.clone(),
                };
                let contact = match (self.contact_name.as_deref(), self.contact_own) {
                    (Some(n), Some(false)) if !n.trim().is_empty() => {
                        format!("This is your contact “{}”.", n.trim())
                    }
                    (Some(n), _) if !n.trim().is_empty() => {
                        format!("This is your contact {}.", n.trim())
                    }
                    _ => "They are your contact already.".to_owned(),
                };
                format!(
                    "{} says {name} wants to reach you again. {contact}",
                    self.from
                )
            } else {
                // The introducer's claim, and the name they give
                // themselves in quotation marks (D143).
                let claim = Some(self.name.trim()).filter(|n| !n.is_empty());
                let theirs = self
                    .self_given
                    .as_deref()
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .filter(|s| claim.is_none_or(|c| c.to_lowercase() != s.to_lowercase()));
                let whom = match (claim, theirs) {
                    (Some(c), Some(t)) => format!("{c}, who calls themselves “{t}”"),
                    (Some(c), None) => c.to_owned(),
                    (None, Some(t)) => format!("“{t}”"),
                    (None, None) => "someone".to_owned(),
                };
                if self.kind == "meet" {
                    format!("{} would like you to meet {whom}.", self.from)
                } else if claim.is_some() && theirs.is_some() {
                    format!("{} introduced you to {whom}, and they said yes.", self.from)
                } else {
                    format!("{} introduced you to {whom}, who said yes.", self.from)
                }
            }
        }

        pub fn yes(&self) -> &'static str {
            if self.kind == "meet" && self.contact == Some(true) {
                "Meet again"
            } else if self.kind == "meet" {
                "Meet"
            } else {
                "Connect"
            }
        }
    }

    pub fn reach_now_line(status: &Value) -> String {
        let devices: Vec<&Value> = status["devices"].as_array().into_iter().flatten().collect();
        let online: Vec<&&Value> = devices.iter().filter(|d| d["online"] == true).collect();
        if !online.is_empty() {
            return if online.iter().any(|d| d["route"].as_str() != Some("relay")) {
                "Reachable now".to_owned()
            } else {
                "Reachable now, through an always-on device".to_owned()
            };
        }
        let paths: Vec<&Value> = devices
            .iter()
            .map(|d| &d["path"])
            .filter(|p| p.is_object())
            .collect();
        let seen = paths
            .iter()
            .filter_map(|p| p["confirmed_s_ago"].as_u64())
            .min();
        let looking = status["looking"] == true || paths.iter().any(|p| p["checking"] == true);
        let last = seen.map(|s| format!("last seen {}", ago(s)));
        match (looking, last) {
            (true, Some(l)) => format!("Looking for them now, {l}"),
            (true, None) => "Looking for them now".to_owned(),
            (false, Some(l)) => {
                let mut c = l.chars();
                c.next().map_or(String::new(), |f| {
                    f.to_uppercase().collect::<String>() + c.as_str()
                })
            }
            (false, None) if devices.is_empty() => "Not reached yet".to_owned(),
            (false, None) => "Not reachable now".to_owned(),
        }
    }

    pub fn neighbour_line(status: &Value, name: &str) -> Option<String> {
        let any = status["devices"]
            .as_array()
            .into_iter()
            .flatten()
            .any(|d| d["neighbour"] == true);
        any.then(|| {
            format!("This device keeps in touch with {name}'s, so that news reaches you both.")
        })
    }

    fn ago(secs: u64) -> String {
        let (n, unit) = match secs {
            0..=59 => return "just now".to_owned(),
            60..=3599 => (secs / 60, "minute"),
            3600..=86_399 => (secs / 3600, "hour"),
            _ => (secs / 86_400, "day"),
        };
        format!("{n} {unit}{} ago", if n == 1 { "" } else { "s" })
    }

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
        m["name"]
            .as_str()
            .filter(|n| !n.is_empty())
            .map(str::to_owned)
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
            ask: (joins && reach.ask).then(|| reach.question("this group")),
        }
    }

    /// Whether answering a ring must say whether to share the always-on
    /// device: the window asks, and sends neither answer unasked.
    pub fn ring_asks(call: &Value) -> bool {
        call["joins"] == true && call["reach"]["ask"] == true
    }

    pub fn not_saved_line(status: &Value) -> Option<String> {
        let all = status["not_saved"].as_u64().unwrap_or(0);
        let undone = status["not_saved_undone"].as_u64().unwrap_or(0).min(all);
        let folder = model::folder_name(status["mounted"].as_str());
        let kept = match all - undone {
            0 => None,
            1 => Some(format!(
                "1 change in your {folder} folder could not be saved. It is still on this device."
            )),
            n => Some(format!(
                "{n} changes in your {folder} folder could not be saved. They are still on this \
                 device."
            )),
        };
        let undone = match undone {
            0 => None,
            1 => Some(
                "1 deletion or choice between two versions could not be saved, and is undone: that \
                 file is as it was."
                    .to_owned(),
            ),
            n => Some(format!(
                "{n} deletions or choices between two versions could not be saved, and are undone: \
                 those files are as they were."
            )),
        };
        let both: Vec<String> = [kept, undone].into_iter().flatten().collect();
        (!both.is_empty()).then(|| both.join(" "))
    }

    pub fn holder_lines(status: &Value) -> Vec<String> {
        let empty = Vec::new();
        let holders = status["copies"]["holders"].as_array().unwrap_or(&empty);
        let said = |h: &Value| {
            let name = h["name"].as_str().unwrap_or("A device");
            let what = match h["state"].as_str()? {
                "copying" => "still copying",
                "missing" => "missing pieces",
                "unconfirmed" => "not heard from lately, so not counted until it answers",
                _ => return None,
            };
            Some(format!("{name}: {what}"))
        };
        holders.iter().filter_map(said).collect()
    }

    pub fn sync_line(status: &Value) -> String {
        let files = status["progress"]["files_pending"].as_u64().unwrap_or(0);
        if files == 1 {
            "Fetching 1 file".to_owned()
        } else if files > 1 {
            format!("Fetching {files} files")
        } else if status["pending_changes"] == true {
            "Saving your changes".to_owned()
        } else {
            "Up to date".to_owned()
        }
    }

    /// A device as `draw_devices` drew it: its heading, its note, what is
    /// said of one unreadable, online or not, and the key Rename names.
    pub fn device_shown(d: &Value) -> model::DeviceShown {
        let note = if d["this"] == true {
            "This device"
        } else {
            match d["power"].as_str() {
                Some("admin") | Some("root") => "Manages your other devices",
                _ => "One of your devices",
            }
        };
        model::DeviceShown {
            name: d["name"].as_str().unwrap_or("?").to_owned(),
            note,
            unreadable: model::said(&d["unreadable"]["says"]),
            online: d["this"] == true || d["online"] == true,
            key: d["key"].as_str().unwrap_or_default().to_owned(),
            old_software: d["old_software"] == true,
            this: d["this"] == true,
        }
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

    // ---- Guardians and recovery, as the window read them by name (ui.rs
    // ---- on 7e85917: draw_mine, draw_own_change, draw_guarding,
    // ---- draw_guarded, draw_recovery, draw_change, draw_progress,
    // ---- show_new_words, and the waits), each line and button said as the
    // ---- typed way says them (`model::Shown`).

    use model::{Heed, Shown};

    pub fn wait_words(secs: u64) -> String {
        let (n, unit) = match secs {
            0..=59 => (secs.max(1), "second"),
            60..=3599 => (secs.div_ceil(60), "minute"),
            _ if secs.is_multiple_of(86_400) => (secs / 86_400, "day"),
            3600..=172_799 => (secs.div_ceil(3600), "hour"),
            _ => (secs.div_ceil(86_400), "day"),
        };
        format!("{n} {unit}{}", if n == 1 { "" } else { "s" })
    }

    pub fn strings(v: &Value) -> Vec<String> {
        v.as_array()
            .map(|a| {
                a.iter()
                    .filter_map(|n| n.as_str().map(str::to_owned))
                    .collect()
            })
            .unwrap_or_default()
    }

    pub fn waits_shown(theirs: &Value, now: u64) -> Vec<String> {
        waits(theirs)
            .into_iter()
            .map(|t| match t > now {
                true => wait_words((t - now).div_ceil(1000)),
                false => "over".to_owned(),
            })
            .collect()
    }

    pub fn waits(theirs: &Value) -> Vec<u64> {
        let mut at = Vec::new();
        for g in theirs["guarding"].as_array().into_iter().flatten() {
            for r in g["recoveries"].as_array().into_iter().flatten() {
                at.extend(r["confirm_from_ms"].as_u64());
            }
            for c in g["changes"].as_array().into_iter().flatten() {
                at.extend(c["confirm_from_ms"].as_u64());
            }
        }
        at
    }

    pub fn next_wait(theirs: &Value, now: u64) -> Option<u64> {
        waits(theirs)
            .into_iter()
            .filter(|t| *t > now)
            .min()
            .map(|t| t - now)
    }

    pub fn own_waits_shown(mine: &Value, now: u64) -> Vec<String> {
        mine["changes"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|c| c["waits_until_ms"].as_u64())
            .map(|t| match t > now {
                true => wait_words((t - now).div_ceil(1000)),
                false => "over".to_owned(),
            })
            .collect()
    }

    pub fn mine_shown(mine: &Value, now: u64) -> model::MineShown {
        let names = strings(&mine["names"]);
        let count = mine["guardians"].as_u64().unwrap_or(0);
        let wait = mine["delay_text"].as_str().unwrap_or("").to_owned();
        let text = if count == 0 {
            "If you lose every device and your 24 words, people you trust can give \
             you back who you are. Ask a few of them, and once they accept, choose them \
             as your guardians."
                .to_owned()
        } else {
            let who = if names.is_empty() {
                format!("{count} guardians")
            } else {
                and_list(&names)
            };
            match mine["threshold"].as_u64().unwrap_or(0) {
                t if t >= count => {
                    let all = if count == 1 { "" } else { ", all of them," };
                    format!("{who}{all} can give you back who you are, after {wait}.")
                }
                t => format!("{who}: any {t} of them can give you back who you are, after {wait}."),
            }
        };
        let choose = if count == 0 {
            "Choose guardians…"
        } else {
            "Change guardians…"
        };
        let (asked, ready) = (strings(&mine["asked"]), strings(&mine["ready"]));
        let mut said = Vec::new();
        if !ready.is_empty() {
            said.push(format!(
                "Accepted, and can be chosen: {}.",
                and_list(&ready)
            ));
        }
        if !asked.is_empty() {
            said.push(format!("Asked, with no answer yet: {}.", and_list(&asked)));
        }
        let mut changing = Vec::new();
        for c in mine["changes"].as_array().into_iter().flatten() {
            own_change(&mut changing, c, now);
        }
        let mut recovering = Vec::new();
        if mine["frozen"] == true {
            recovering.push(Shown::Line(model::FROZEN.to_owned(), &["warning"]));
        }
        for r in mine["recoveries"].as_array().into_iter().flatten() {
            let print = r["fingerprint"].as_str().unwrap_or("").to_owned();
            if r["in_effect"] == true {
                recovering.push(Shown::Line(
                    format!(
                        "Your guardians gave you back who you are, on the new device that \
                         showed “{print}”."
                    ),
                    &["dim-label"],
                ));
                continue;
            }
            recovering.push(Shown::Line(
                format!(
                    "Someone asked your guardians to recover who you are, on a new device \
                     that shows “{print}”: {} of them agreed, {} confirmed. If it is not you, \
                     say so here, and tell your guardians.",
                    r["endorsed"].as_u64().unwrap_or(0),
                    r["confirmed"].as_u64().unwrap_or(0),
                ),
                &["warning"],
            ));
            if r["objected"] == true {
                recovering.push(Shown::Line(
                    "You said it is not you, so your guardians wait twice as long.".to_owned(),
                    &["dim-label"],
                ));
                continue;
            }
            recovering.push(Shown::NotMe { print, tip: None });
        }
        model::MineShown {
            text,
            choose,
            said: said.join(" "),
            changing,
            recovering,
        }
    }

    fn own_change(out: &mut Vec<Shown>, c: &Value, now: u64) {
        let when = match c["waits_until_ms"].as_u64() {
            Some(t) if t > now => format!(
                "They can confirm it in about {}.",
                wait_words((t - now).div_ceil(1000))
            ),
            _ => "They can confirm it now.".to_owned(),
        };
        out.push(Shown::Line(
            format!(
                "A change of your guardians to {}, any {} of them, waits for your guardians: \
                 {} of the {} needed confirmed. {when} Until then your guardians stay as they \
                 are.",
                and_list(&strings(&c["names"])),
                c["threshold"].as_u64().unwrap_or(0),
                c["confirmed"].as_u64().unwrap_or(0),
                c["needed"].as_u64().unwrap_or(0),
            ),
            &["dim-label"],
        ));
        if c["objected"] == true {
            out.push(Shown::Line(
                "You said it is not you, so your guardians wait twice as long.".to_owned(),
                &["dim-label"],
            ));
            return;
        }
        out.push(Shown::NotMe {
            print: c["fingerprint"].as_str().unwrap_or("").to_owned(),
            tip: Some("If you did not ask for this change"),
        });
    }

    pub fn guarding_shown(theirs: &Value, now: u64) -> Vec<Shown> {
        let mut out = Vec::new();
        let asked = strings(&theirs["asked"]);
        let accepted = model::accepted_guarding(
            &strings(&theirs["accepted"]),
            &strings(&theirs["named_in_change"]),
        );
        let people = theirs["guarding"].as_array().cloned().unwrap_or_default();
        let gone: Vec<String> = theirs["no_longer_needed"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|n| n["name"].as_str())
            .map(model::no_longer_needed)
            .collect();
        // whom the lost device held guardian keys for (D247)
        let held = strings(&theirs["lost_held"]);
        let lost = match theirs["lost_held_words"].as_str().map(str::trim) {
            Some(w) if !w.is_empty() => Some(match w.ends_with('.') {
                true => w.to_owned(),
                false => format!("{w}."),
            }),
            _ if !held.is_empty() => Some(format!(
                "Your lost device held your guardian keys for {}. Tell them, so they can renew \
                 you as their guardian.",
                model::and_list(&held)
            )),
            _ => None,
        };
        if asked.is_empty()
            && accepted.is_empty()
            && people.is_empty()
            && gone.is_empty()
            && lost.is_none()
        {
            return out;
        }
        out.push(Shown::Line("People you guard".to_owned(), &["heading"]));
        if let Some(l) = lost {
            out.push(Shown::Line(l, &["warning"]));
        }
        let ids: Option<Vec<[u8; 8]>> = theirs["asked_ids"].as_array().map(|a| {
            a.iter()
                .filter_map(|i| hex::decode(i.as_str()?).ok()?.try_into().ok())
                .collect()
        });
        out.extend(model::asked_by(&asked, ids.as_deref()));
        for words in accepted {
            out.push(Shown::Line(words, &["dim-label"]));
        }
        for g in &people {
            guarded(&mut out, g, now);
        }
        for words in gone {
            out.push(Shown::Line(words, &["dim-label"]));
        }
        out
    }

    fn guarded(out: &mut Vec<Shown>, g: &Value, now: u64) {
        let name = g["name"].as_str().unwrap_or("?").to_owned();
        let who: [u8; 32] = hex::decode(g["id"].as_str().unwrap_or_default())
            .ok()
            .and_then(|b| b.try_into().ok())
            .unwrap_or_default();
        let threshold = g["threshold"].as_u64().unwrap_or(0);
        out.push(Shown::Guards {
            name: name.clone(),
            who,
            line: format!(
                "{name}: one of {} guardians, any {threshold} of them after {}.",
                g["guardians"].as_u64().unwrap_or(0),
                g["delay_text"].as_str().unwrap_or("")
            ),
        });
        let mut more = Vec::new();
        if g["account_copy"] == true {
            more.push(Shown::Line(
                format!(
                    "You hold a sealed copy of {name}'s account, which you cannot read, to give \
                     back if they recover."
                ),
                &["dim-label", "small"],
            ));
        }
        for r in g["recoveries"].as_array().into_iter().flatten() {
            recovery(&mut more, (&name, &who), threshold, r, now);
        }
        if let Some(w) = g["warning"].as_str() {
            more.push(Shown::Line(w.to_owned(), &["warning"]));
        }
        for fp in strings(&g["never"]) {
            more.push(Shown::Line(
                format!("You said never to confirm the recovery “{fp}”."),
                &["dim-label", "small"],
            ));
        }
        for ch in g["changes"].as_array().into_iter().flatten() {
            change(&mut more, (&name, &who), ch, now);
        }
        if !more.is_empty() {
            out.push(Shown::Under(more));
        }
    }

    fn recovery(
        col: &mut Vec<Shown>,
        (name, who): (&str, &[u8; 32]),
        threshold: u64,
        r: &Value,
        now: u64,
    ) {
        let print = r["fingerprint"].as_str().unwrap_or("").to_owned();
        if r["in_effect"] == true {
            col.push(Shown::Line(
                format!("{name} is back, on their new device."),
                &["dim-label"],
            ));
            return;
        }
        let endorsed = r["endorsed"].as_u64().unwrap_or(0);
        let wait_over = r["confirm_from_ms"].as_u64().is_none_or(|t| t <= now);
        let (state, act) = if r["keeps_keys"] == true {
            (
                format!(
                    "Someone asked to recover {name} keeping some of their old devices. \
                     Guardians never agree to that: someone else may be trying to pass \
                     themselves off as {name}."
                ),
                None,
            )
        } else if r["confirmed_by_me"] == true {
            (
                format!(
                    "{name} is recovering on a new device. You confirmed; {} of the {threshold} \
                     needed have.",
                    r["confirmed"].as_u64().unwrap_or(0)
                ),
                None,
            )
        } else if r["endorsed_by_me"] == true && r["pending"] == true {
            match r["confirm_from_ms"].as_u64() {
                Some(t) if t > now => (
                    format!(
                        "{name} is recovering on a new device, and enough of their guardians \
                         agreed. You can confirm in {}, after checking with {name} again.",
                        wait_words((t - now).div_ceil(1000))
                    ),
                    None,
                ),
                _ => (
                    format!(
                        "{name} is recovering on a new device, and the wait is over. Confirm it \
                         only if it is still them: check with them again."
                    ),
                    Some(Heed::Confirm),
                ),
            }
        } else if r["endorsed_by_me"] == true {
            (
                format!(
                    "{name} is recovering on a new device. You agreed; {endorsed} of the \
                     {threshold} needed have."
                ),
                None,
            )
        } else {
            (
                format!(
                    "{name} is recovering on a new device: {endorsed} of the {threshold} needed \
                     agreed. Agree only once {name} has read you, themselves, the five words their \
                     new device shows."
                ),
                Some(Heed::Endorse),
            )
        };
        col.push(Shown::Line(
            format!("The new device shows “{print}”."),
            &["dim-label"],
        ));
        col.push(Shown::Line(state, &[]));
        if r["objected"] == true {
            col.push(Shown::Line(
                format!(
                    "One of {name}'s own devices said it is not them, so the wait is twice as \
                     long."
                ),
                &["warning"],
            ));
        }
        let caution = r["caution"].as_str().map(str::to_owned);
        col.push(Shown::Heeding {
            act: act
                .filter(|a| *a != Heed::Confirm || wait_over)
                .map(|a| (a, caution)),
            name: name.to_owned(),
            who: *who,
            print,
        });
    }

    fn change(col: &mut Vec<Shown>, (name, who): (&str, &[u8; 32]), ch: &Value, now: u64) {
        if ch["in_effect"] == true {
            return;
        }
        let what = format!(
            "{name} asked to change their guardians: {} guardians, any {} of them after {}.",
            ch["guardians"].as_u64().unwrap_or(0),
            ch["threshold"].as_u64().unwrap_or(0),
            ch["delay_text"].as_str().unwrap_or("")
        );
        let (state, act) = if ch["confirmed_by_me"] == true {
            (
                format!(
                    "You confirmed; {} have.",
                    ch["confirmed"].as_u64().unwrap_or(0)
                ),
                false,
            )
        } else {
            match ch["confirm_from_ms"].as_u64() {
                Some(t) if t > now => (
                    format!(
                        "You can confirm it in {}, after checking with {name} that they asked.",
                        wait_words((t - now).div_ceil(1000))
                    ),
                    false,
                ),
                _ => (
                    format!("Confirm it once {name} tells you they asked for it."),
                    true,
                ),
            }
        };
        col.push(Shown::Line(format!("{what} {state}"), &[]));
        if ch["objected"] == true {
            col.push(Shown::Line(
                format!("One of {name}'s own devices objected, so the wait is twice as long."),
                &["warning"],
            ));
        }
        if act {
            col.push(Shown::ConfirmChange {
                name: name.to_owned(),
                who: *who,
                caution: ch["caution"].as_str().map(str::to_owned),
                print: ch["fingerprint"].as_str().map(str::to_owned),
            });
        }
    }

    pub fn progress(v: &Value) -> model::Progress {
        let n = |k: &str| v[k].as_u64().unwrap_or(0);
        let (met, threshold) = (n("guardians"), n("threshold"));
        let in_effect = v["in_effect"] == true;
        let of = |k: &str| match threshold {
            0 => format!("{}", n(k)),
            t => format!("{} of the {t} needed", n(k)),
        };
        let steps = vec![
            (
                met > 0,
                match met {
                    0 => "No guardian is in touch yet. Their device may be away; it can take \
                          a moment."
                        .to_owned(),
                    1 => "1 guardian is in touch.".to_owned(),
                    m => format!("{m} guardians are in touch."),
                },
            ),
            (
                v["asked"] == true,
                if v["asked"] == true {
                    "Asked: a guardian's device proposed your recovery.".to_owned()
                } else {
                    "Waiting for a guardian's device to propose your recovery.".to_owned()
                },
            ),
            (
                threshold > 0 && n("endorsed") >= threshold,
                format!("Agreed: {}.", of("endorsed")),
            ),
            (
                in_effect,
                format!("Confirmed, after the wait: {}.", of("confirmed")),
            ),
            (
                in_effect,
                if in_effect {
                    "In effect: you are you again, once you finish.".to_owned()
                } else {
                    "In effect once enough of them confirm.".to_owned()
                },
            ),
            (
                n("held") > 0,
                if n("held") > 0 {
                    "Your guardians gave back what they hold of yours, your account among it."
                        .to_owned()
                } else {
                    "Your account comes back once a guardian who holds it and this device are \
                     in touch."
                        .to_owned()
                },
            ),
        ];
        model::Progress {
            fingerprint: v["fingerprint"].as_str().unwrap_or("").to_owned(),
            steps,
            in_effect,
            held: n("held"),
        }
    }

    pub fn new_words(v: &Value) -> model::NewWords {
        let words = v["words"]
            .as_str()
            .unwrap_or("")
            .split_whitespace()
            .map(str::to_owned)
            .collect();
        let mut pair = Vec::new();
        for p in v["pair_again"].as_array().into_iter().flatten() {
            let name = p["name"]
                .as_str()
                .unwrap_or("A device whose name is not remembered");
            pair.push((name.to_owned(), p["key"].as_str().unwrap_or("").to_owned()));
        }
        let mut set_aside = Vec::new();
        for l in v["lost_devices"].as_array().into_iter().flatten() {
            let n = l["set_aside"].as_u64().unwrap_or(0);
            if n == 0 {
                continue;
            }
            let name = l["name"]
                .as_str()
                .map(str::to_owned)
                .unwrap_or_else(|| format!("the device {}", l["key"].as_str().unwrap_or("")));
            set_aside.push(format!(
                "{n} things written with {name} wait for your review, and are shown marked \
                 until then."
            ));
        }
        model::NewWords {
            words,
            pair,
            set_aside,
        }
    }

    /// A group change kept after a recovery, as `recover` was read by name.
    #[derive(Clone, Debug, Default, Deserialize, PartialEq)]
    #[serde(default)]
    pub struct KeptChange {
        pub group: String,
        pub to: String,
        pub name: String,
        pub by: String,
        pub at: Option<u64>,
        pub device: Option<String>,
        pub taken_out: Vec<String>,
        pub roles: Vec<RoleChange>,
        pub handed_to: Option<String>,
        pub can_undo: bool,
        pub undo: String,
        pub undone: Option<String>,
    }

    #[derive(Clone, Debug, Default, Deserialize, PartialEq)]
    #[serde(default)]
    pub struct RoleChange {
        pub name: String,
        pub from: String,
        pub to: String,
    }

    fn named(name: &str) -> String {
        if name == "You" {
            "you".to_owned()
        } else {
            name.to_owned()
        }
    }

    impl KeptChange {
        /// In the words both ways say since node 0.2.5, whose list is of a
        /// recovery's devices and of one removed as lost (D334).
        pub fn line(&self) -> String {
            let by = match self.device.as_deref().map(str::trim) {
                Some(d) if !d.is_empty() => format!("Your lost {d}"),
                _ => "One of your lost devices".to_owned(),
            };
            let mut did = Vec::new();
            if !self.taken_out.is_empty() {
                let who: Vec<String> = self.taken_out.iter().map(|n| named(n)).collect();
                did.push(format!("removed {} from {}", and_list(&who), self.name));
            }
            for r in &self.roles {
                did.push(format!(
                    "made {} {} in {}",
                    named(&r.name),
                    model::a_role(&r.to),
                    self.name
                ));
            }
            if let Some(h) = self.handed_to.as_deref().filter(|h| !h.is_empty()) {
                did.push(format!("handed {} to {}", self.name, named(h)));
            }
            let what = if did.is_empty() {
                format!("moved {} on", self.name)
            } else {
                and_list(&did)
            };
            format!("{by} {what}.")
        }

        pub fn undoable(&self) -> bool {
            self.can_undo && self.undone.is_none()
        }
    }

    pub fn kept_changes(v: &Value) -> Vec<KeptChange> {
        api::from_value(v["kept_changes"].clone()).unwrap_or_default()
    }

    // ---- The rest, as read by name (notify.rs and model.rs on 7e85917).

    pub fn clip_is_news(clip: &Value, told: Option<&(String, String)>) -> Option<(String, String)> {
        let text = clip["text"].as_str()?;
        let from = clip["from"].as_str()?;
        let now = (from.to_owned(), text.to_owned());
        (clip["here"] == false && told != Some(&now)).then_some(now)
    }

    pub fn emptied_line(v: &Value) -> String {
        match v["bytes"].as_u64().unwrap_or(0) {
            0 => "No history to empty on this device.".to_owned(),
            b => format!("Emptied {} of history on this device.", model::size(b)),
        }
    }
}

/// The old way's folder entry, for the benchmark.
pub use old::FileEntry as OldFileEntry;

/// One reply captured from a real service: where it was kept, the request
/// it answers, and its bytes.
pub struct Captured {
    pub at: String,
    pub request: String,
    /// The request's message, where it was kept (not of the first
    /// piece's files).
    pub message: Vec<u8>,
    pub reply: Vec<u8>,
}

/// The first piece's captures, each the one reply in its file: the files
/// of each request.
const BINS: &[(&str, &[&str])] = &[
    ("hello", &["hello"]),
    ("conversations", &["conversations"]),
    ("groups", &["groups", "groups-offered", "groups-after-call"]),
    ("contacts", &["contacts", "contacts-ben"]),
    (
        "messages",
        &[
            "messages",
            "messages-page",
            "messages-group",
            "messages-none",
        ],
    ),
    (
        "call",
        &[
            "call-none",
            "call-calling",
            "call-ringing",
            "call-live",
            "call-live-ben",
            "call-ended",
            "call-ended-ben",
            "call-group-calling",
            "call-group-ringing",
            "call-group-live",
            "call-group-cy",
            "call-group-ended",
        ],
    ),
    (
        "files",
        &["files-top", "files-people", "files-groups", "files-ben"],
    ),
    ("say", &["say", "say-refused"]),
    ("mark-read", &["mark-read"]),
];

/// Every reply captured, of every request.
pub fn all_captured() -> &'static [Captured] {
    static ALL: OnceLock<Vec<Captured>> = OnceLock::new();
    ALL.get_or_init(|| {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/replies");
        let mut all = Vec::new();
        for (request, files) in BINS {
            for f in *files {
                let at = dir.join(format!("{f}.bin"));
                let reply = std::fs::read(&at).unwrap_or_else(|e| panic!("{}: {e}", at.display()));
                all.push(Captured {
                    at: format!("{f}.bin"),
                    request: (*request).into(),
                    message: Vec::new(),
                    reply,
                });
            }
        }
        let mut texts: Vec<_> = std::fs::read_dir(&dir)
            .unwrap()
            .map(|e| e.unwrap().path())
            .filter(|p| p.extension().is_some_and(|x| x == "txt"))
            .collect();
        texts.sort();
        for t in texts {
            let name = t.file_name().unwrap().to_string_lossy().into_owned();
            for (i, line) in std::fs::read_to_string(&t).unwrap().lines().enumerate() {
                let mut parts = line.split('\t');
                let (Some(request), Some(message), Some(reply), None) =
                    (parts.next(), parts.next(), parts.next(), parts.next())
                else {
                    panic!("{name}:{}: not a request, its message and the reply", i + 1);
                };
                let reply = hex::decode(reply).unwrap_or_else(|e| panic!("{name}:{}: {e}", i + 1));
                let message =
                    hex::decode(message).unwrap_or_else(|e| panic!("{name}:{}: {e}", i + 1));
                all.push(Captured {
                    at: format!("{name}:{}", i + 1),
                    request: request.into(),
                    message,
                    reply,
                });
            }
        }
        all
    })
}

/// The replies captured of `request`.
fn captured(request: &str) -> impl Iterator<Item = &'static Captured> + '_ {
    all_captured().iter().filter(move |c| c.request == request)
}

/// Every captured reply of `A`'s request, read both ways: a refusal is the
/// same refusal, as the window says it, both ways; a reply that was done
/// is given to `each`, read by name and typed, which compares what the
/// window shows of it. How many of each there were.
fn both_ways<A: Ask>(mut each: impl FnMut(&Captured, &Value, &A::Reply)) -> (usize, usize) {
    let name = A::REQUEST.name;
    let mut n = (0, 0);
    for c in captured(name) {
        let old = api::decode_reply(api::request(name).unwrap(), &c.reply);
        let new = iface::typed::read_reply::<A>(&c.reply);
        match (old, new) {
            (Ok(v), Ok(Ok(reply))) => {
                each(c, &v, &reply);
                n.0 += 1;
            }
            (Err(old), Ok(Err(failed))) => {
                assert_eq!(old, service::refusal(name, failed), "{}", c.at);
                n.1 += 1;
            }
            (old, new) => panic!(
                "{}: read one way, not the other: {:?}, {:?}",
                c.at,
                old.map(drop),
                new.map(|r| r.map(drop))
            ),
        }
    }
    assert!(n.0 > 0, "{name}: no reply captured");
    n
}

/// The conversations listed, a person's with a last message and one
/// without: the window's own type, the same both ways, whole.
#[test]
fn conversations_show_the_same() {
    let mut seen = (0, 0);
    both_ways::<iface::ConversationsArgs>(|c, v, reply| {
        // A person's `frozen` is whether they are (D276), a group's its
        // frozen members: read apart, as the window reads each.
        let mut raws = v["conversations"].clone();
        if let Value::List(list) = &mut raws {
            for r in list.iter_mut().filter_map(Value::as_object_mut) {
                r.remove("frozen");
            }
        }
        let mut old: Vec<Conversation> = api::from_value(raws).unwrap();
        for (c, raw) in old.iter_mut().zip(v["conversations"].as_array().unwrap()) {
            c.reach_said = raw.get("reach").is_some_and(Value::is_object);
            c.contested = raw.get("contested").is_some_and(|x| *x == true);
            c.is_frozen = raw.get("frozen").is_some_and(|x| *x == true);
            // The old way had only the key; the typed way keeps the bytes too.
            c.chat = ChatId::of_key(&c.id);
        }
        let new: Vec<Conversation> = reply.conversations.iter().map(Into::into).collect();
        assert_eq!(old, new, "{}", c.at);
        assert!(new.iter().all(|c| matches!(c.chat, ChatId::Person(_))));
        assert_eq!(v["more"].as_bool(), Some(reply.more), "{}", c.at);
        assert_eq!(v["next"].as_u64(), reply.next, "{}", c.at);
        seen.0 += new.iter().filter(|c| c.last.is_some()).count();
        seen.1 += new.iter().filter(|c| c.last.is_none()).count();
    });
    assert!(seen.0 > 0 && seen.1 > 0, "{seen:?}");
}

/// Groups as the list of conversations shows them, offers and those to
/// rejoin: the same both ways, whole.
#[test]
fn groups_show_the_same() {
    let mut seen = (0, 0, 0);
    both_ways::<iface::GroupsArgs>(|c, v, reply| {
        let old: Vec<Conversation> = api::from_value::<Vec<Conversation>>(v["groups"].clone())
            .unwrap()
            .into_iter()
            .map(Conversation::of_group)
            .collect();
        let new: Vec<Conversation> = reply.groups.iter().map(Into::into).collect();
        assert_eq!(old, new, "{}", c.at);
        let old: Vec<model::Offer> = api::from_value(v["offers"].clone()).unwrap();
        let new: Vec<model::Offer> = reply.offers.iter().map(Into::into).collect();
        assert_eq!(old, new, "{}", c.at);
        let old: Vec<model::Rejoin> = api::from_value(v["rejoin"].clone()).unwrap_or_default();
        let new: Vec<model::Rejoin> = reply.rejoin.iter().flatten().map(Into::into).collect();
        assert_eq!(old, new, "{}", c.at);
        assert_eq!(v["next"].as_u64(), reply.next, "{}", c.at);
        seen.0 += reply.groups.len();
        seen.1 += reply.offers.len();
        seen.2 += reply
            .groups
            .iter()
            .filter(|g| g.last_call.is_some())
            .count();
    });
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
        Option<String>,
    );
    both_ways::<iface::ContactsArgs>(|c, v, reply| {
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
                    x["picture"].as_str().map(str::to_owned),
                )
            })
            .collect();
        let new: Vec<Shown> = reply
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
                    x.picture.clone(),
                )
            })
            .collect();
        assert_eq!(old, new, "{}", c.at);
        assert_eq!(v["next"].as_u64(), reply.next, "{}", c.at);
    });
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
    both_ways::<iface::MessagesArgs>(|c, v, reply| {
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
                reactions: m
                    .reactions
                    .iter()
                    .map(|r| (r.text.clone(), r.count, r.mine))
                    .collect(),
                attachments: m
                    .attachments
                    .iter()
                    .map(|a| (a.name.clone(), a.size, a.kind.clone()))
                    .collect(),
                from: m.from.clone(),
                told: old::said_text(m),
            })
            .collect();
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
                reactions: m
                    .reactions
                    .iter()
                    .map(|r| (r.text.clone(), r.count, r.mine))
                    .collect(),
                attachments: m
                    .attachments
                    .iter()
                    .map(|a| (a.name.clone(), a.size, a.r#type.clone()))
                    .collect(),
                from: m.from.clone(),
                told: notify::said_from(m).text,
            })
            .collect();
        assert_eq!(old, new, "{}", c.at);
        // Where the next page begins, back from the newest.
        assert_eq!(v["more"].as_bool(), Some(reply.more), "{}", c.at);
        assert_eq!(
            v["next"].as_str(),
            reply.next.map(|n| hex(&n)).as_deref(),
            "{}",
            c.at
        );
        for m in &new {
            seen[0] += usize::from(m.reply_to.is_some());
            seen[1] += usize::from(m.edited);
            seen[2] += usize::from(!m.reactions.is_empty());
            seen[3] += usize::from(!m.attachments.is_empty());
            seen[4] += usize::from(m.from.is_some());
            seen[5] += usize::from(m.state.is_none());
        }
    });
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

fn call_by_name(call: &Value, members: &[old::Member]) -> Option<CallShown> {
    let name = call["name"].as_str()?;
    let face_id = call["group"]
        .as_str()
        .or_else(|| call["who"].as_str())
        .unwrap_or_default();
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

fn call_typed(call: Option<&iface::Call>, members: &[iface::Member]) -> Option<CallShown> {
    let call_ = call?;
    let video = crate::call::draft_format_bytes(crate::call::VIDEO_FORMAT);
    let face_id = match call_.group {
        Some(g) => hex(&g),
        None => hex(&call_.who),
    };
    let mut on_call: Vec<String> = call_
        .voices
        .iter()
        .flatten()
        .map(|v| hex(&v.identity))
        .collect();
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
        admins: call_
            .admins
            .iter()
            .flatten()
            .map(|m| m.name.clone())
            .collect(),
        on_call,
        told: Ring::of(call),
    })
}

/// Every call captured: none, calling, ringing, live, between two and in a
/// group, rung into a group one is offered, and how each ended; what the
/// call's page, its group lines and its notifications show, both ways.
#[test]
fn calls_show_the_same() {
    let mut seen = [0; 4];
    both_ways::<iface::CallArgs>(|c, v, reply| {
        // Who is in the group, as `group-members` says: the call's own
        // admins, as members, each way.
        let members: Vec<old::Member> = v["call"]["admins"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|m| api::from_value(m.clone()).unwrap())
            .collect();
        let admins = reply
            .call
            .as_ref()
            .and_then(|c| c.admins.clone())
            .unwrap_or_default();
        // A call's members never say how they are reached, nor that they
        // were taken out: `group-members` does (node 4320b4e).
        let caller = reply.call.as_ref().and_then(|c| c.caller.clone());
        for m in admins.iter().chain(caller.iter()) {
            assert!(
                m.reach.is_none() && m.reaches_you.is_none() && m.through.is_none(),
                "{}",
                c.at
            );
            assert!(m.taken_out.is_none(), "{}", c.at);
        }
        let old = call_by_name(&v["call"], &members);
        let new = call_typed(reply.call.as_ref(), &admins);
        assert_eq!(old, new, "{}", c.at);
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
            "{}",
            c.at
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
                    "{}",
                    c.at
                );
            }
        }
        if let Some(c) = &new {
            seen[0] += usize::from(c.in_group);
            seen[1] += usize::from(c.caller.is_some());
            seen[2] += usize::from(!c.voices.is_empty());
        }
        seen[3] += usize::from(typed_ended.is_some());
    });
    assert!(seen.iter().all(|n| *n > 0), "{seen:?}");
}

/// A folder's entries and what the folder is: the top, the folders of
/// people and of groups, and one shared with someone; and what the window
/// shows of them, each way of sorting and searched.
#[test]
fn files_show_the_same() {
    type Entry = (
        String,
        bool,
        Option<u64>,
        Option<u64>,
        bool,
        Option<String>,
        Option<String>,
        Option<String>,
    );
    both_ways::<iface::FilesArgs>(|c, v, reply| {
        let old: Vec<old::FileEntry> = api::from_value(v["files"].clone()).unwrap();
        let old: Vec<Entry> = old
            .into_iter()
            .map(|e| {
                (
                    e.name, e.folder, e.size, e.time, e.category, e.who, e.group, e.added_by,
                )
            })
            .collect();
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
        assert_eq!(old, new, "{}", c.at);
        assert_eq!(v["next"].as_u64(), reply.next, "{}", c.at);
        // The folder as Files shows it, sorted and searched: from what was
        // read by name, made into entries, and from the typed reply.
        let from_old: Vec<model::FileEntry> = old
            .iter()
            .map(|(name, folder, size, time, ..)| iface::File {
                size: *size,
                time: *time,
                ..iface::new!(iface::File {
                    folder: *folder,
                    name: name.clone()
                })
            })
            .collect();
        let names = |entries: &[model::FileEntry], sort, search| -> Vec<String> {
            model::shown_files(entries, sort, search)
                .into_iter()
                .map(|f| f.name)
                .collect()
        };
        for sort in [model::Sort::Name, model::Sort::Modified, model::Sort::Size] {
            for search in ["", "a", "people"] {
                assert_eq!(
                    names(&from_old, sort, search),
                    names(&reply.files, sort, search),
                    "{} {sort:?} {search:?}",
                    c.at
                );
            }
        }
        let path = reply.path.as_str();
        let old_place: old::Place = api::from_value(v["place"].clone()).unwrap();
        let place = model::Place::from(&reply.place);
        assert_eq!(v["path"].as_str(), Some(path), "{}", c.at);
        assert_eq!(old_place.kind, place.kind, "{}", c.at);
        assert_eq!(old_place.name, place.name, "{}", c.at);
        assert_eq!(old_place.chat(), place.chat(), "{}", c.at);
        assert_eq!(old_place.group.is_some(), place.group.is_some(), "{}", c.at);
        assert_eq!(old_place.who.is_some(), place.who.is_some(), "{}", c.at);
        let by_old = model::Place {
            kind: old_place.kind.clone(),
            name: old_place.name.clone(),
            group: place.group,
            who: place.who,
        };
        let folder = model::FOLDER;
        assert_eq!(
            by_old.heading(path, folder),
            place.heading(path, folder),
            "{}",
            c.at
        );
    });
}

/// Everything the window shows from `status`: the foot of the list of
/// people, what could not be saved, the copies, Your devices, the network
/// and its question, the routers' switches, Bluetooth where its own
/// request is not answered, where the folder is, and whether the link is
/// metered.
#[test]
fn status_shows_the_same() {
    let mut seen = [0; 6];
    both_ways::<iface::StatusArgs>(|c, v, st| {
        let at = &c.at;
        assert_eq!(
            v["identity"].as_str(),
            st.identity.map(|i| hex(&i)).as_deref(),
            "{at}"
        );
        assert_eq!(v["identity"].is_null(), st.identity.is_none(), "{at}");
        let sync = model::sync_line(st.progress.files_pending, st.pending_changes);
        assert_eq!(old::sync_line(v), sync, "{at}");
        let folder = model::folder_name(st.mounted.as_deref());
        let not_saved = model::not_saved_line(st.not_saved, st.not_saved_undone, &folder);
        assert_eq!(old::not_saved_line(v), not_saved, "{at}");
        assert_eq!(
            old::holder_lines(v),
            model::holder_lines(st.copies.as_ref()),
            "{at}"
        );
        let old_devices: Vec<model::DeviceShown> = v["devices"]
            .as_array()
            .into_iter()
            .flatten()
            .map(old::device_shown)
            .collect();
        let devices: Vec<model::DeviceShown> = st.devices.iter().map(Into::into).collect();
        assert_eq!(old_devices, devices, "{at}");
        let n: model::Network = api::from_value(v["network"].clone()).unwrap_or_default();
        assert_eq!(n, model::Network::from(&st.network), "{at}");
        assert_eq!(n.line(), model::Network::from(&st.network).line(), "{at}");
        let r: model::Routers = api::from_value(v["router"].clone()).unwrap_or_default();
        assert_eq!(r, model::Routers::from(&st.router), "{at}");
        let b: model::Bluetooth = api::from_value(v["bluetooth"].clone()).unwrap_or_default();
        let typed_b = model::Bluetooth::from(&st.bluetooth);
        assert_eq!(b, typed_b, "{at}");
        assert_eq!(
            (b.line(), b.nearby(), b.closed_too()),
            (typed_b.line(), typed_b.nearby(), typed_b.closed_too())
        );
        assert_eq!(v["mounted"].as_str(), st.mounted.as_deref(), "{at}");
        assert_eq!(
            v["retention"].as_str().unwrap_or_default(),
            st.retention,
            "{at}"
        );
        assert_eq!(v["name"].as_str().unwrap_or_default(), st.name, "{at}");
        assert_eq!(
            v["conditions"]["metered"] == true,
            st.conditions.metered,
            "{at}"
        );
        assert_eq!(v["next"].as_u64(), st.next, "{at}");
        seen[0] += usize::from(st.identity.is_none());
        seen[1] += usize::from(st.devices.len() > 1);
        seen[2] += usize::from(st.copies.as_ref().is_some_and(|c| !c.holders.is_empty()));
        seen[3] += usize::from(sync != "Up to date");
        seen[4] += usize::from(st.network.known);
        seen[5] += usize::from(st.mounted.is_some());
    });
    assert!(seen.iter().all(|n| *n > 0), "{seen:?}");
}

/// Every reply captured of `A`'s request, a refusal the same refusal both
/// ways, where none may have been done: what the window reads of one done
/// is nothing but that it was.
fn refused_the_same<A: Ask>() -> (usize, usize) {
    let name = A::REQUEST.name;
    let mut n = (0, 0);
    for c in captured(name) {
        let old = api::decode_reply(api::request(name).unwrap(), &c.reply);
        let new = iface::typed::read_reply::<A>(&c.reply);
        match (old, new) {
            (Ok(_), Ok(Ok(_))) => n.0 += 1,
            (Err(old), Ok(Err(failed))) => {
                assert_eq!(old, service::refusal(name, failed), "{}", c.at);
                n.1 += 1;
            }
            (old, new) => panic!(
                "{}: read one way, not the other: {:?}, {:?}",
                c.at,
                old.map(drop),
                new.map(|r| r.map(drop))
            ),
        }
    }
    assert!(n.0 + n.1 > 0, "{name}: no reply captured");
    n
}

/// Who is in a group, each as the members list, the call's page and
/// Leave group show them: the same both ways, and what is said beneath
/// them, how each is reached, who the others are, and the group made for
/// a call that holds exactly them.
#[test]
fn group_members_show_the_same() {
    type Shown = (
        String,
        String,
        Option<String>,
        Option<String>,
        bool,
        bool,
        String,
        bool,
        bool,
        bool,
        Option<String>,
    );
    let mut seen = [0; 5];
    let (done, _) = both_ways::<iface::GroupMembersArgs>(|c, v, reply| {
        let old: Vec<old::Member> = api::from_value(v["members"].clone()).unwrap();
        let new = &reply.members;
        let shown_old: Vec<Shown> = old
            .iter()
            .map(|m| {
                let m = m.clone();
                let words = m.reach_words();
                (
                    m.id,
                    m.name,
                    m.picture,
                    m.shown,
                    m.you,
                    m.contact,
                    m.role,
                    m.left,
                    m.taken_out,
                    m.introduce,
                    words,
                )
            })
            .collect();
        let shown_new: Vec<Shown> = new
            .iter()
            .map(|m| {
                (
                    hex(&m.id),
                    m.name.clone(),
                    m.picture.clone(),
                    m.shown.clone(),
                    m.you,
                    m.contact,
                    m.role.to_string(),
                    m.left,
                    model::taken_out(m),
                    m.introduce,
                    model::reach_words(m),
                )
            })
            .collect();
        assert_eq!(shown_old, shown_new, "{}", c.at);
        assert_eq!(old::left_line(&old), model::left_line(new), "{}", c.at);
        assert_eq!(
            old::taken_out_members_line(&old),
            model::taken_out_members_line(new),
            "{}",
            c.at
        );
        assert_eq!(
            old::no_route_line("Choir", &old),
            model::no_route_line("Choir", new),
            "{}",
            c.at
        );
        assert_eq!(old::others_in(&old), model::others_in(new), "{}", c.at);
        // The group made for a call of exactly the others, found both ways.
        let as_call = Conversation {
            for_call: true,
            group: Some(reply.group),
            id: ChatId::Group(reply.group).key(),
            ..Conversation::default()
        };
        let wanted_old: Vec<String> = old
            .iter()
            .filter(|m| !m.you && !m.left && !m.taken_out)
            .map(|m| m.id.clone())
            .collect();
        let wanted_new: Vec<[u8; 8]> = new
            .iter()
            .filter(|m| !m.you && model::still_in(m))
            .map(|m| m.id)
            .collect();
        assert_eq!(
            old::find_call_group(&[(as_call.clone(), old.clone())], &wanted_old),
            model::find_call_group(&[(as_call, new.clone())], &wanted_new)
                .map(|g| ChatId::Group(g).key()),
            "{}",
            c.at
        );
        assert_eq!(v["group"].as_str(), Some(&*hex(&reply.group)), "{}", c.at);
        assert_eq!(v["next"].as_u64(), reply.next, "{}", c.at);
        seen[0] += new.len();
        seen[1] += new.iter().filter(|m| m.left).count();
        seen[2] += new
            .iter()
            .filter(|m| model::reach_words(m).is_some())
            .count();
        seen[3] += new.iter().filter(|m| m.picture.is_some()).count();
        seen[4] += usize::from(reply.next.is_some());
    });
    assert!(done > 0 && seen.iter().all(|n| *n > 0), "{seen:?}");
}

/// What leaving a group would leave behind: the dialog's heading, the
/// warning, who looks after it, and whom it could introduce first.
#[test]
fn group_leaving_shows_the_same() {
    let mut seen = [0; 2];
    both_ways::<iface::GroupLeavingArgs>(|c, v, reply| {
        let old: old::Leaving = api::from_value(v.clone()).unwrap();
        let new = model::Leaving::from(reply.clone());
        assert_eq!(
            (&old.name, &old.admins, old.choose_admin),
            (&new.name, &new.admins, new.choose_admin),
            "{}",
            c.at
        );
        let relayed: Vec<(String, String, String, String)> = new
            .relayed_for
            .iter()
            .map(|p| (p.a.clone(), hex(&p.a_id), p.b.clone(), hex(&p.b_id)))
            .collect();
        let relayed_old: Vec<(String, String, String, String)> = old
            .relayed_for
            .iter()
            .map(|p| (p.a.clone(), p.a_id.clone(), p.b.clone(), p.b_id.clone()))
            .collect();
        assert_eq!(relayed_old, relayed, "{}", c.at);
        assert_eq!(old.who_looks_after(), new.who_looks_after(), "{}", c.at);
        assert_eq!(old.relayed_warning(), new.relayed_warning(), "{}", c.at);
        assert_eq!(v["group"].as_str(), Some(&*hex(&reply.group)), "{}", c.at);
        seen[0] += usize::from(new.choose_admin);
        seen[1] += usize::from(!new.choose_admin);
    });
    assert!(seen.iter().all(|n| *n > 0), "{seen:?}");
    // Whom leaving could introduce first, by members' ids, as each way
    // holds them: two contacts the group introduces, and not otherwise.
    let pair = |a: u8, b: u8| {
        named!({"name": "Band", "group": records::test::id(9, 32), "admins": [], "choose_admin": false,
                "relayed_for": [{"a": "Kids", "a_id": records::test::id(a, 8), "b": "Claude",
                                 "b_id": records::test::id(b, 8)}]})
    };
    let member = |b: u8, contact: bool, introduce: bool| {
        named!({"name": "M", "id": records::test::id(b, 8), "role": "member", "contact": contact,
                "introduce": introduce, "left": false, "you": false})
    };
    let read = |m: &Value| -> (old::Member, iface::Member) {
        let id: [u8; 8] = hex::decode(m["id"].as_str().unwrap())
            .unwrap()
            .try_into()
            .unwrap();
        let typed = iface::Member {
            contact: m["contact"] == true,
            introduce: m["introduce"] == true,
            ..records::test::member(id, "M")
        };
        (api::from_value(m.clone()).unwrap(), typed)
    };
    for (a, b) in [(true, true), (true, false), (false, true)] {
        let (m1, t1) = read(&member(1, true, a));
        let (m2, t2) = read(&member(2, b, true));
        let old: old::Leaving = api::from_value(pair(1, 2)).unwrap();
        let reply = iface::GroupLeavingReply {
            relayed_for: vec![iface::RelayedFor {
                a: "Kids".into(),
                a_id: [1; 8],
                b: "Claude".into(),
                b_id: [2; 8],
            }],
            ..iface::new!(iface::GroupLeavingReply {
                admins: Vec::new(),
                choose_admin: false,
                group: [9; 32],
                name: "Band".into(),
                relayed_for: Vec::new()
            })
        };
        let new = model::Leaving::from(reply);
        let by_name: Vec<(String, String)> = old.introductions(&[m1, m2]);
        let typed: Vec<(String, String)> = new
            .introductions(&[t1, t2])
            .iter()
            .map(|(a, b)| (hex(a), hex(b)))
            .collect();
        assert_eq!(by_name, typed);
        assert_eq!(typed.is_empty(), !(a && b));
    }
}

/// What the window reads of each change to a group or a contact it asks
/// for: the group made, joined or come back to and what it is called,
/// whether a yes waits for the always-on device, whom leaving made admins,
/// what is said of the always-on devices for a contact, and the groups a
/// refused person still sees the address in; and that each was done, or
/// the same refusal, both ways.
#[test]
fn group_and_contact_changes_read_the_same() {
    let key = |g: &str| format!("{}{g}", model::GROUP_ID);
    both_ways::<iface::GroupCreateArgs>(|c, v, r| {
        let g = v["group"].as_str().unwrap();
        assert_eq!(key(g), ChatId::Group(r.group).key(), "{}", c.at);
        assert_eq!(v["name"].as_str(), Some(&*r.name), "{}", c.at);
    });
    let mut joined = 0;
    both_ways::<iface::GroupJoinArgs>(|c, v, r| {
        assert_eq!(v["waiting"] == true, r.waiting == Some(true), "{}", c.at);
        assert_eq!(v["name"].as_str(), r.name.as_deref(), "{}", c.at);
        assert_eq!(
            v["group"].as_str().map(str::to_owned),
            r.group.map(|g| hex(&g)),
            "{}",
            c.at
        );
        joined += usize::from(r.group.is_some());
    });
    assert!(joined > 0);
    let (_, refused) = both_ways::<iface::GroupReachArgs>(|c, v, r| {
        assert_eq!(v["waiting"] == true, r.waiting == Some(true), "{}", c.at);
    });
    assert!(refused > 0, "sharing with no always-on device is refused");
    both_ways::<iface::GroupLeaveArgs>(|c, v, r| {
        let made: Vec<String> = api::from_value(v["admins"].clone()).unwrap_or_default();
        assert_eq!(
            model::admins_made_line(&made),
            model::admins_made_line(&r.admins),
            "{}",
            c.at
        );
    });
    both_ways::<iface::GroupRejoinArgs>(|c, v, r| {
        assert_eq!(v["name"].as_str(), Some(&*r.name), "{}", c.at);
    });
    let mut said = (0, 0);
    both_ways::<iface::ContactArgs>(|c, v, r| {
        let named = (
            v["named"].as_str().unwrap_or_default(),
            r.named.as_deref().unwrap_or_default(),
        );
        assert_eq!(named.0, named.1, "{}", c.at);
        for device in [None, Some("attic")] {
            assert_eq!(
                model::named_line(named.0, "Bo", device),
                model::named_line(named.1, "Bo", device),
                "{}",
                c.at
            );
        }
        let old = old::refused_reach(v);
        let new = r.reach.clone().unwrap_or_default();
        assert_eq!(
            old::still_sees("Bo", &old),
            model::still_sees("Bo", &new),
            "{}",
            c.at
        );
        let groups: Vec<String> = new.iter().map(|g| hex(&g.group)).collect();
        assert_eq!(
            old.iter().map(|g| g.group.clone()).collect::<Vec<_>>(),
            groups,
            "{}",
            c.at
        );
        said.0 += usize::from(r.named.is_some());
        said.1 += usize::from(r.reach.is_some());
    });
    assert!(said.0 > 0 && said.1 > 0, "{said:?}");
    // The rest are only done or refused.
    refused_the_same::<iface::GroupDeclineArgs>();
    refused_the_same::<iface::GroupAddArgs>();
    refused_the_same::<iface::GroupSetArgs>();
    refused_the_same::<iface::GroupRemoveArgs>();
    refused_the_same::<iface::GroupRoleArgs>();
    refused_the_same::<iface::GroupConnectArgs>();
    refused_the_same::<iface::GroupMovedSeenArgs>();
    refused_the_same::<iface::GroupConfirmMoveArgs>();
    refused_the_same::<iface::IntroduceArgs>();
    // Posting again was only refused: nothing was held back.
    let (done, no) = refused_the_same::<iface::GroupPostAgainArgs>();
    assert!(done == 0 && no > 0, "{done} {no}");
}

/// The versions of a file, as Versions lists them, each with what is said
/// of it; and how many files have two versions.
#[test]
fn versions_and_conflicts_show_the_same() {
    let now = gtk::glib::DateTime::now_local().unwrap();
    let mut seen = [0; 3];
    both_ways::<iface::HistoryArgs>(|c, v, r| {
        let old: Vec<model::FileVersion> =
            api::from_value::<Vec<old::FileVersion>>(v["versions"].clone())
                .unwrap_or_default()
                .iter()
                .map(old::FileVersion::now)
                .collect();
        let new = model::versions_of(&r.versions);
        assert_eq!(old, new, "{}", c.at);
        let said = |l: Vec<model::FileVersion>| -> Vec<(String, String)> {
            model::versions_shown(l)
                .iter()
                .map(|v| (model::version_title(v, &now), model::version_line(v)))
                .collect()
        };
        assert_eq!(said(old), said(new.clone()), "{}", c.at);
        assert_eq!(v["next"].as_u64(), r.next, "{}", c.at);
        seen[0] += new.len();
        seen[1] += usize::from(new.iter().any(|v| v.by.is_some()));
    });
    both_ways::<iface::ConflictsArgs>(|c, v, r| {
        assert_eq!(
            v["conflicts"].as_array().map_or(0, Vec::len),
            r.conflicts.len(),
            "{}",
            c.at
        );
        seen[2] += 1;
    });
    assert!(seen.iter().all(|n| *n > 0), "{seen:?}");
}

/// What was deleted from a folder, as Recently deleted lists it: each
/// with what is said of it, and whether its Restore names it by its id.
#[test]
fn deleted_shows_the_same() {
    let now = gtk::glib::DateTime::now_local().unwrap();
    let mut seen = [0; 2];
    both_ways::<iface::DeletedArgs>(|c, v, r| {
        let old: Vec<model::DeletedFile> = v["files"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|d| api::from_value::<old::DeletedFile>(d.clone()).ok())
            .map(|d| d.now())
            .collect();
        let new: Vec<model::DeletedFile> = r.files.iter().map(Into::into).collect();
        assert_eq!(old, new, "{}", c.at);
        for d in &new {
            assert_eq!(
                model::deleted_line(d, &now),
                model::deleted_line(&old[new.iter().position(|x| x == d).unwrap()], &now)
            );
            let id = model::undelete_needs_id(&new, &d.name);
            assert_eq!(id, model::undelete_needs_id(&old, &d.name), "{}", c.at);
            seen[1] += usize::from(id);
        }
        assert_eq!(v["next"].as_u64(), r.next, "{}", c.at);
        seen[0] += new.len();
    });
    assert!(seen.iter().all(|n| *n > 0), "{seen:?}");
}

/// What the window asks of the Cardinal folder: done, or the same
/// refusal; where something deleted came back, both ways.
#[test]
fn files_changes_read_the_same() {
    for (done, refused) in [
        refused_the_same::<iface::MoveArgs>(),
        refused_the_same::<iface::PutArgs>(),
        refused_the_same::<iface::RemoveArgs>(),
        refused_the_same::<iface::CopyArgs>(),
        refused_the_same::<iface::SaveArgs>(),
        refused_the_same::<iface::RestoreArgs>(),
        refused_the_same::<iface::ShareArgs>(),
    ] {
        assert!(done > 0 && refused > 0, "{done} {refused}");
    }
    let (done, _) = refused_the_same::<iface::MkdirArgs>();
    assert!(done > 0);
    let (_, refused) = both_ways::<iface::UndeleteArgs>(|c, v, r| {
        let at = v["path"].as_str().unwrap_or("Trip/list.txt");
        assert_eq!(
            model::undeleted_note("list.txt", at),
            model::undeleted_note("list.txt", &r.path),
            "{}",
            c.at
        );
    });
    assert!(refused > 0);
}

/// About a person: whether they can be reached now, and whether this
/// device keeps in touch with theirs, the same both ways.
#[test]
fn reaching_a_contact_shows_the_same() {
    let mut seen = [0; 4];
    both_ways::<iface::ContactStatusArgs>(|c, v, r| {
        let new = model::reach_now_line(&r.devices, r.looking);
        assert_eq!(old::reach_now_line(v), new, "{}", c.at);
        assert_eq!(
            old::neighbour_line(v, "Ana"),
            model::neighbour_line(&r.devices, "Ana"),
            "{}",
            c.at
        );
        assert_eq!(v["next"].as_u64(), r.next, "{}", c.at);
        seen[0] += r.devices.iter().filter(|d| d.online).count();
        seen[1] += r.devices.iter().filter(|d| d.path.is_some()).count();
        seen[2] += usize::from(r.devices.iter().any(|d| d.neighbour));
        seen[3] += usize::from(
            new.starts_with("Not") || new.starts_with("Last") || new.starts_with("Looking"),
        );
    });
    assert!(seen.iter().all(|n| *n > 0), "{seen:?}");
}

/// Piece 6 from what real services sent (`states-a715ea0-2026-12-17.txt`,
/// its step asked of the always-on device):
/// a request in a group and one to be put back in touch, each said with
/// whom it names; the reintroduction of a contact (D257); rejoining with
/// how the group stands for the always-on device (D278); and a program's
/// space offered, by who shared it in which program.
#[test]
fn groups_hosts_and_adding_are_said_from_what_services_send() {
    let ok = |c: &Captured| {
        Record::decode(&c.reply)
            .unwrap()
            .get(0)
            .and_then(Wire::as_uint)
            == Some(iface::status::OK)
    };
    let (mut in_group, mut back, mut again) = (0, 0, 0);
    for c in captured("introductions").filter(|c| ok(c)) {
        let r = iface::typed::read_reply::<iface::IntroductionsArgs>(&c.reply)
            .unwrap()
            .unwrap();
        for q in r.requests.iter().flatten() {
            let lines = model::request_lines(q);
            // Their own name for them plain; one they give themselves quoted (D141).
            let named = if q.own {
                q.name.clone()
            } else {
                format!("“{}”", q.name)
            };
            // One the person does not know is said so: they cannot
            // introduce them (a full capture has one, Dee asking for Cy).
            let second = if q.contact {
                format!("That is your contact {named}.")
            } else {
                format!("That is {named}, who is not your contact, so you cannot introduce them.")
            };
            assert_eq!(lines[1], second, "{}", c.at);
            match &q.group {
                Some(g) => {
                    assert!(
                        lines[0].ends_with(&format!(", in {g}.")),
                        "{}: {lines:?}",
                        c.at
                    );
                    in_group += 1;
                }
                None => {
                    assert!(
                        lines[0].contains("put them back in touch"),
                        "{}: {lines:?}",
                        c.at
                    );
                    back += 1;
                }
            }
        }
        for i in r
            .introductions
            .iter()
            .filter(|i| i.contact == Some(true) && i.kind == "meet")
        {
            let line = model::reintroduction_line(i).unwrap();
            // Node a715ea0 says what this person calls them (D282).
            let whole = match &i.contact_name {
                Some(_) => line.contains("wants to reach you again. This is your contact "),
                None => line.ends_with("wants to reach you again. They are your contact already."),
            };
            assert!(whole, "{line}");
            assert_eq!(model::introduction_yes(i), "Meet again");
            again += 1;
        }
    }
    assert!(
        in_group > 0 && back > 0 && again > 0,
        "{in_group} {back} {again}"
    );
    let rejoined: Vec<String> = captured("group-rejoin")
        .filter(|c| ok(c))
        .map(|c| {
            iface::typed::read_reply::<iface::GroupRejoinArgs>(&c.reply)
                .unwrap()
                .unwrap()
        })
        .filter(|r| r.shared.is_some())
        .map(|r| model::rejoined_line(&r.name, r.shared, r.waiting))
        .collect();
    // Node a715ea0 (D278): Orchard, shared as it was made, is shared
    // still once left and rejoined; Shed, which was not, is not. (Node
    // d81014b said neither was.) Each capture of that step has the two.
    let distinct: std::collections::BTreeSet<&String> = rejoined.iter().collect();
    assert_eq!(distinct.len(), 2, "{rejoined:?}");
    assert!(
        rejoined.contains(
            &"You are back in Orchard. Your always-on device is still shared with Orchard."
                .to_owned()
        ) && rejoined.iter().any(
            |l| l.starts_with("You are back in Shed.") && l.contains("is not shared with Shed")
        ),
        "{rejoined:?}"
    );
    let offered: Vec<Vec<String>> = captured("app-offers")
        .filter(|c| ok(c))
        .flat_map(|c| {
            iface::typed::read_reply::<iface::AppOffersArgs>(&c.reply)
                .unwrap()
                .unwrap()
                .offers
        })
        .map(|o| model::app_offer_lines(&o))
        .collect();
    assert!(
        offered
            .iter()
            .any(|l| l[0].starts_with("Ivo wants to share Picking days with you")),
        "{offered:?}"
    );
}

/// The introductions waiting for this person, as what waits shows them.
/// Piece 5 from what real services sent (`states-names-2026-12-17.txt`):
/// every name said with whose it is. A contact taken up with no name of the
/// person's is shown by theirs, in quotation marks; a group leads with
/// Introduce as, and says the group's name for someone else in italics, as
/// the group's; the names sheet and the people seen say each claim with
/// who made it; and the same-name warning is said wherever it came.
#[test]
fn names_are_said_with_whose_each_is_from_what_services_send() {
    fn typed<A: iface::typed::Ask>(c: &Captured) -> Option<A::Reply> {
        let ok = Record::decode(&c.reply)
            .unwrap()
            .get(0)
            .and_then(Wire::as_uint);
        (ok == Some(iface::status::OK))
            .then(|| iface::typed::read_reply::<A>(&c.reply).unwrap().unwrap())
    }
    let none = |_: &iface::SameName| None;
    let mut seen = [0usize; 9];
    for c in captured("accept") {
        let Some(r) = typed::<iface::AcceptArgs>(c) else {
            continue;
        };
        if r.own == Some(false) && r.same_name.is_some() {
            let said = model::named_after(
                &r.name,
                false,
                r.suggested.as_deref(),
                r.same_name.as_deref(),
            );
            assert_eq!(
                said[0],
                format!("They call themselves “{}”.", r.name),
                "{}",
                c.at
            );
            assert!(said[1].starts_with("Same name as "), "{}: {said:?}", c.at);
            seen[0] += 1;
        }
    }
    for c in captured("group-members") {
        let Some(r) = typed::<iface::GroupMembersArgs>(c) else {
            continue;
        };
        for m in &r.members {
            let n = model::in_group(m, &r.name, &none);
            if let Some(p) = m.public_name.as_deref().filter(|_| m.contact) {
                assert_eq!(n.lead, model::Named::own(p), "{}", c.at);
                seen[1] += 1;
            }
            // Someone else leads with the name they give themselves where
            // the service gives it (D283), the group's name for them
            // beneath; with none, the group's name leads.
            if !m.contact && !m.you && m.shown.is_some() {
                let group = model::Whose::Others(r.name.clone());
                if m.suggested.as_deref().is_some_and(|t| !t.trim().is_empty()) {
                    assert_eq!(n.lead.whose, model::Whose::Theirs, "{}", c.at);
                } else {
                    assert_eq!(n.lead.whose, group, "{}", c.at);
                }
                seen[2] += 1;
            }
            if m.same_name.is_some() {
                assert!(
                    n.same
                        .as_deref()
                        .is_some_and(|s| s.starts_with("Same name as ")),
                    "{}",
                    c.at
                );
                seen[3] += 1;
            }
        }
    }
    for c in captured("names") {
        let Some(r) = typed::<iface::NamesArgs>(c) else {
            continue;
        };
        let lines = model::names_lines(&r);
        let what: Vec<&str> = lines.iter().map(|l| &*l.what).collect();
        for claim in &r.introduced_as {
            assert!(
                lines.iter().any(|l| l.what == "Introduced as"
                    && l.markup.contains(&format!("<i>{}</i>", claim.name))),
                "{}: {what:?}",
                c.at
            );
            seen[4] += 1;
        }
        if !r.asked_as.is_empty() {
            assert!(what.contains(&"Asked for as"), "{}", c.at);
            seen[5] += 1;
        }
        if r.petname.is_some() && r.contact {
            assert_eq!(
                model::names_lead(&r),
                model::Named::own(&r.name),
                "{}",
                c.at
            );
            assert_eq!(what[0], "Saved as", "{}", c.at);
        }
    }
    for c in captured("contacts") {
        let Some(r) = typed::<iface::ContactsArgs>(c) else {
            continue;
        };
        for x in &r.contacts {
            let p = model::seen_shown(x);
            if x.not_contact == Some(true) {
                assert!(!p.contact, "{}", c.at);
                // Never shown as the person's own (D180).
                assert_ne!(p.lead.whose, model::Whose::Own, "{}: {:?}", c.at, x.name);
                seen[6] += 1;
            }
        }
    }
    for c in captured("introductions") {
        let Some(r) = typed::<iface::IntroductionsArgs>(c) else {
            continue;
        };
        for i in r.introductions.iter().filter(|i| i.same_name.is_some()) {
            assert!(
                model::same_name_said(i.same_name.as_deref()).is_some(),
                "{}",
                c.at
            );
            // The introducer's claim, in italics, as theirs.
            if !i.name.is_empty() {
                assert!(model::introduction_says(i, true).contains(&format!("<i>{}</i>", i.name)));
            }
            seen[7] += 1;
        }
        seen[8] += r
            .requests
            .iter()
            .flatten()
            .filter(|q| q.same_name.is_some())
            .count();
    }
    assert!(seen.iter().all(|n| *n > 0), "{seen:?}");
}

#[test]
fn introductions_show_the_same() {
    type Shown = (String, String, &'static str, Option<String>, Option<String>);
    let mut seen = 0;
    both_ways::<iface::IntroductionsArgs>(|c, v, r| {
        let old: Vec<old::Introduction> =
            api::from_value(v["introductions"].clone()).unwrap_or_default();
        let old: Vec<Shown> = old
            .iter()
            .map(|i| {
                (
                    i.id.clone(),
                    i.line(),
                    i.yes(),
                    i.note.clone(),
                    i.group.clone(),
                )
            })
            .collect();
        let new: Vec<Shown> = r
            .introductions
            .iter()
            .map(|i| {
                let line =
                    model::reintroduction_line(i).unwrap_or_else(|| model::introduction_line(i));
                (
                    hex(&i.id),
                    line,
                    model::introduction_yes(i),
                    i.note.clone(),
                    i.group.clone(),
                )
            })
            .collect();
        assert_eq!(old, new, "{}", c.at);
        assert_eq!(v["next"].as_u64(), r.next, "{}", c.at);
        seen += new.len();
    });
    assert!(seen > 0);
}

/// What the window asks about a message, and the answers to an
/// introduction: the window reads nothing of their replies but that they
/// were done; done or the same refusal, both ways.
#[test]
fn message_changes_and_answers_read_the_same() {
    // A reaction, given or taken back, was never refused.
    let (done, _) = refused_the_same::<iface::ReactArgs>();
    assert!(done > 0);
    for (done, refused) in [
        refused_the_same::<iface::EditMessageArgs>(),
        refused_the_same::<iface::DeleteMessageArgs>(),
        refused_the_same::<iface::SaveAttachmentArgs>(),
        refused_the_same::<iface::IntroductionDeclineArgs>(),
    ] {
        assert!(done > 0 && refused > 0, "{done} {refused}");
    }
    let (done, _) = refused_the_same::<iface::IntroductionAcceptArgs>();
    assert!(done > 0);
}

/// `hello`'s interface version and the service's, a message said, a
/// conversation marked read, and a refusal: the same both ways.
#[test]
fn the_rest_reads_the_same() {
    let mut two = 0;
    both_ways::<iface::HelloArgs>(|c, v, h| {
        assert_eq!(v["api"].as_u64(), Some(h.api), "{}", c.at);
        assert_eq!(v["version"].as_str(), Some(&*h.version), "{}", c.at);
        // The 2 line's services are read, and only they: the 1 line's,
        // captured before (interface 2 to 4, 0.1.x), are not.
        let line2 = h.api == 5 && h.version.starts_with("0.2.");
        assert_eq!(crate::service::fits(Some(h.api)), h.api == 5, "{}", c.at);
        assert_eq!(
            crate::service::fits(Some(h.api)) && crate::service::new_enough(&h.version),
            line2,
            "{}: {}",
            c.at,
            h.version
        );
        two += usize::from(line2);
    });
    assert!(two > 0, "no hello of the 2 line captured");
    both_ways::<iface::SayArgs>(|c, v, said| {
        assert_eq!(v["reachable"].as_bool(), said.reachable, "{}", c.at);
    });
    both_ways::<iface::MarkReadArgs>(|c, v, m| {
        assert_eq!(
            (v["kept"].as_bool(), v["marked"].as_bool()),
            (Some(m.kept), Some(m.marked))
        );
        assert_eq!(v["why"].as_str(), m.why.as_deref(), "{}", c.at);
    });
    let say = captured("say").find(|c| c.at == "say-refused.bin").unwrap();
    let new = iface::typed::read_reply::<iface::SayArgs>(&say.reply)
        .unwrap()
        .unwrap_err();
    assert_eq!(new.why, "no contact called \"Nobody\"");
}

/// The moments to draw a reply as of: before, at and after each wait it
/// gives ends, and long before and long after.
fn moments(waits: impl IntoIterator<Item = u64>) -> Vec<u64> {
    let mut at = vec![0, u64::MAX / 4];
    for t in waits {
        at.extend([
            t.saturating_sub(90_000_000),
            t.saturating_sub(3_601_000),
            t.saturating_sub(1),
            t,
            t + 1,
        ]);
    }
    at
}

/// This person's own guardians, as the devices page and the two dialogs
/// show them: the same both ways, at every moment a wait could change.
#[test]
fn guardians_show_the_same() {
    let mut seen = [0; 6];
    both_ways::<iface::GuardiansArgs>(|c, v, m| {
        let at = &c.at;
        let ends = m.changes.iter().filter_map(|c| c.waits_until_ms);
        for now in moments(ends) {
            assert_eq!(
                old::mine_shown(v, now),
                model::mine_shown(m, now),
                "{at} at {now}"
            );
            assert_eq!(
                old::own_waits_shown(v, now),
                model::own_waits_shown(m, now),
                "{at} at {now}"
            );
        }
        // What Ask and Choose read of it.
        assert_eq!(old::strings(&v["asked"]), m.asked, "{at}");
        assert_eq!(old::strings(&v["ready"]), m.ready, "{at}");
        assert_eq!(old::strings(&v["names"]), m.names, "{at}");
        assert_eq!(v["guardians"].as_u64().unwrap_or(0), m.guardians, "{at}");
        assert_eq!(v["delay_text"].as_str().unwrap_or(""), m.delay_text, "{at}");
        seen[0] += usize::from(m.guardians > 0);
        seen[1] += usize::from(!m.asked.is_empty() && !m.ready.is_empty());
        seen[2] += m.changes.len();
        seen[3] += m.changes.iter().filter(|c| c.objected).count();
        seen[4] += m.recoveries.len();
        seen[5] += m.recoveries.iter().filter(|r| r.objected).count();
    });
    assert!(seen.iter().all(|n| *n > 0), "{seen:?}");
    // Nothing said: as the page shows it while no service answers.
    assert_eq!(
        old::mine_shown(&Value::Null, 5),
        model::mine_shown(&model::no_guardians(), 5)
    );
}

/// Those this person guards, and what they are asked, as the devices page
/// and Whom is this for? show them: the same both ways, at every moment.
#[test]
fn guarding_shows_the_same() {
    let mut seen = [0; 8];
    both_ways::<iface::GuardingArgs>(|c, v, t| {
        let at = &c.at;
        assert_eq!(v["now_ms"].as_u64(), Some(t.now_ms), "{at}");
        assert_eq!(old::waits(v), model::guarding_waits(t), "{at}");
        for now in moments(model::guarding_waits(t).into_iter().chain([t.now_ms])) {
            assert_eq!(
                old::guarding_shown(v, now),
                model::guarding_shown(t, now),
                "{at} at {now}"
            );
            assert_eq!(
                old::waits_shown(v, now),
                model::guarding_waits_shown(t, now),
                "{at} at {now}"
            );
            assert_eq!(
                old::next_wait(v, now),
                model::next_wait(t, now),
                "{at} at {now}"
            );
        }
        let whom: Vec<String> = v["guarding"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|g| g["name"].as_str().unwrap_or("").to_owned())
            .collect();
        assert_eq!(
            whom,
            t.guarding
                .iter()
                .map(|g| g.name.clone())
                .collect::<Vec<_>>(),
            "{at}"
        );
        let rs = || t.guarding.iter().flat_map(|g| &g.recoveries);
        seen[0] += t.asked.len();
        seen[1] += t.accepted.len() + t.named_in_change.len();
        seen[2] += t.guarding.iter().filter(|g| g.account_copy).count();
        seen[3] += t.guarding.iter().map(|g| g.changes.len()).sum::<usize>();
        seen[4] += rs().filter(|r| r.endorsed_by_me == Some(true)).count();
        seen[5] += rs()
            .filter(|r| r.confirmed_by_me == Some(true) || r.in_effect)
            .count();
        seen[6] += t.guarding.iter().map(|g| g.never.len()).sum::<usize>();
        seen[7] += t.no_longer_needed.len();
    });
    assert!(seen.iter().all(|n| *n > 0), "{seen:?}");
    let none = Value::Null;
    assert_eq!(
        old::guarding_shown(&none, 5),
        model::guarding_shown(&model::no_guarding(), 5)
    );
}

/// A recovery on this device: how far it has come, the new words and the
/// devices to pair again, whether it is under way or finished, and the
/// group changes kept after it, with Undo; the same both ways.
#[test]
fn recovery_shows_the_same() {
    let mut seen = [0; 6];
    let kept_both = |at: &str, old: Vec<old::KeptChange>, new: &[iface::KeptChange]| {
        let old: Vec<_> = old
            .iter()
            .map(|k| (k.line(), k.undoable(), k.to.clone(), k.undone.is_some()))
            .collect();
        let new: Vec<_> = new
            .iter()
            .map(|k| {
                (
                    model::kept_change_line(k),
                    model::kept_undoable(k),
                    hex(&k.to),
                    k.undone.is_some(),
                )
            })
            .collect();
        assert_eq!(old, new, "{at}");
        new.len()
    };
    both_ways::<iface::RecoverArgs>(|c, v, r| {
        let at = &c.at;
        assert_eq!(old::progress(v), model::progress(r), "{at}");
        assert_eq!(old::new_words(v), model::recovered(r), "{at}");
        assert_eq!(v["finished"] == true, r.finished == Some(true), "{at}");
        assert_eq!(v["under_way"] == true, r.under_way, "{at}");
        seen[0] += kept_both(at, old::kept_changes(v), &model::kept_changes(r));
        seen[1] += usize::from(r.under_way);
        seen[2] += usize::from(r.in_effect == Some(true));
        seen[3] += model::recovered(r).pair.len();
        seen[4] += usize::from(r.asked == Some(true));
        seen[5] += usize::from(r.held.is_some_and(|h| h > 0));
    });
    // Finished as `recover` says it only of a finish the service stopped
    // before its end (NOT_CAPTURED): its words are compared where
    // `recover-finish` says them.
    assert!(seen.iter().all(|n| *n > 0), "{seen:?}");
    let mut finished = 0;
    both_ways::<iface::RecoverFinishArgs>(|c, v, r| {
        assert_eq!(old::new_words(v), model::finished(r), "{}", c.at);
        finished += model::finished(r).words.len();
    });
    assert!(finished > 0);
    // An undo done is not captured (NOT_CAPTURED, `kept change.undone`):
    // its refusals are, the same both ways.
    let (_, refused) = refused_the_same::<iface::RecoverUndoArgs>();
    assert!(refused > 1, "{refused}");
    both_ways::<iface::RecoverKeptSeenArgs>(|c, v, r| {
        kept_both(&c.at, old::kept_changes(v), &r.kept_changes);
    });
    both_ways::<iface::RecoverStartArgs>(|c, v, r| {
        assert_eq!(
            v["fingerprint"].as_str().unwrap_or(""),
            r.fingerprint,
            "{}",
            c.at
        );
    });
    both_ways::<iface::RecoverInviteArgs>(|c, v, r| {
        assert_eq!(v["code"].as_str().unwrap_or(""), r.code, "{}", c.at);
    });
}

/// What a guardian's own requests read, and the others done or refused
/// the same: the recovery words' refusal (error 5) among them, as the
/// window says it.
#[test]
fn guardian_requests_read_the_same() {
    both_ways::<iface::GuardingInviteArgs>(|c, v, r| {
        assert_eq!(v["code"].as_str().unwrap_or(""), r.code, "{}", c.at);
    });
    both_ways::<iface::GuardingAcceptArgs>(|c, v, r| {
        assert_eq!(v["name"].as_str(), Some(&*r.name), "{}", c.at);
    });
    both_ways::<iface::GuardingCautionArgs>(|c, v, r| {
        assert_eq!(v["caution"].as_str().unwrap_or(""), r.caution, "{}", c.at);
    });
    let (done, refused) = both_ways::<iface::GuardiansSetArgs>(|c, v, r| {
        assert_eq!(v["pending"] == true, r.pending, "{}", c.at);
    });
    assert!(done > 1 && refused > 0, "{done} {refused}");
    let words = captured("guardians-set")
        .filter_map(|c| {
            iface::typed::read_reply::<iface::GuardiansSetArgs>(&c.reply)
                .unwrap()
                .err()
        })
        .filter(|f| f.status == iface::status::NEEDS_WORDS)
        .count();
    assert!(words > 0, "no refusal for want of the words captured");
    for (done, refused) in [
        refused_the_same::<iface::GuardiansAskArgs>(),
        refused_the_same::<iface::GuardiansObjectArgs>(),
        refused_the_same::<iface::GuardingConfirmChangeArgs>(),
        refused_the_same::<iface::GuardingNeverArgs>(),
        refused_the_same::<iface::GuardingEndorseArgs>(),
        refused_the_same::<iface::GuardingConfirmArgs>(),
        refused_the_same::<iface::SetupFinishArgs>(),
    ] {
        assert!(done > 0 && refused > 0, "{done} {refused}");
    }
    let mut hosts = 0;
    both_ways::<iface::RecoverySheetArgs>(|c, v, r| {
        let own = v["hosts"].as_array().into_iter().flatten();
        let old: Vec<model::AlwaysOn> = own
            .filter(|h| h["who"].is_null())
            .map(|h| api::from_value(h.clone()).unwrap())
            .collect();
        let new: Vec<model::AlwaysOn> = crate::records::own_hosts(r).map(Into::into).collect();
        assert_eq!(old, new, "{}", c.at);
        hosts += new.len();
    });
    assert!(hosts > 0);
    both_ways::<iface::SetupBeginArgs>(|c, v, r| {
        let words: Vec<String> = api::from_value(v["words"].clone()).unwrap_or_default();
        let at: Vec<usize> = api::from_value(v["ask"].clone()).unwrap_or_default();
        assert_eq!(words, r.words, "{}", c.at);
        assert_eq!(
            at,
            r.ask.iter().map(|&a| a as usize).collect::<Vec<_>>(),
            "{}",
            c.at
        );
    });
}

/// What the window reads of its settings, the copy between devices, its
/// name, freeing space and hosting: the same both ways.
#[test]
fn settings_and_hosting_read_the_same() {
    let mut seen = [0; 8];
    both_ways::<iface::ClipArgs>(|c, v, r| {
        let told = ("Bo".to_owned(), "an older copy".to_owned());
        assert_eq!(
            old::clip_is_news(v, None),
            notify::clip_is_news(r, None),
            "{}",
            c.at
        );
        assert_eq!(
            old::clip_is_news(v, Some(&told)),
            notify::clip_is_news(r, Some(&told)),
            "{}",
            c.at
        );
        // Copy here: the text, and whence.
        assert_eq!(v["text"].as_str(), r.text.as_deref(), "{}", c.at);
        assert_eq!(
            v["from"].as_str().unwrap_or("your other device"),
            r.from.as_deref().unwrap_or("your other device")
        );
        seen[0] += usize::from(notify::clip_is_news(r, None).is_some());
    });
    both_ways::<iface::ClipCopyArgs>(|c, v, r| {
        assert_eq!(v["devices"].as_u64().unwrap_or(0), r.devices, "{}", c.at);
    });
    both_ways::<iface::MyPictureArgs>(|c, v, r| {
        assert_eq!(v["picture"].as_str(), r.picture.as_deref(), "{}", c.at);
    });
    both_ways::<iface::MeArgs>(|c, v, r| {
        assert_eq!(v["name"].as_str().unwrap_or_default(), r.name, "{}", c.at);
        assert_eq!(v["name"].as_str().unwrap_or("Someone"), r.name, "{}", c.at);
    });
    both_ways::<iface::ReadMarkersArgs>(|c, v, r| {
        assert_eq!(v["on"].as_bool(), Some(r.on), "{}", c.at);
        seen[1] += usize::from(!r.on);
    });
    both_ways::<iface::BluetoothArgs>(|c, v, r| {
        let old: Option<model::Bluetooth> = api::from_value(v.clone()).ok();
        assert_eq!(old, Some(model::Bluetooth::from(r)), "{}", c.at);
    });
    both_ways::<iface::HostingArgs>(|c, v, r| {
        let old: model::HostingList = api::from_value(v.clone()).unwrap();
        assert_eq!(old, model::HostingList::from(r), "{}", c.at);
        seen[2] += r.hosting.len();
    });
    both_ways::<iface::HostOfferArgs>(|c, v, r| {
        assert_eq!(old::strings(&v["devices"]), r.devices, "{}", c.at);
        assert_eq!(
            v["sees"].as_str().filter(|s| !s.is_empty()),
            Some(&*r.sees).filter(|s| !s.is_empty())
        );
    });
    both_ways::<iface::SpaceUsageArgs>(|c, v, r| {
        let old: Vec<model::SpaceUsage> = api::from_value(v["spaces"].clone()).unwrap_or_default();
        let new = model::usage(r);
        assert_eq!(old, new, "{}", c.at);
        let lines = |all: &[model::SpaceUsage]| -> Vec<String> {
            all.iter()
                .map(|u| u.line())
                .chain(all.first().map(model::retention_line))
                .collect()
        };
        assert_eq!(lines(&old), lines(&new), "{}", c.at);
        assert_eq!(
            model::usage_total(&old).line(),
            model::usage_total(&new).line(),
            "{}",
            c.at
        );
        seen[3] += new.iter().filter(|u| u.history_bytes > 0).count();
    });
    both_ways::<iface::HistoryEmptyArgs>(|c, v, r| {
        assert_eq!(old::emptied_line(v), model::emptied_line(r), "{}", c.at);
        // Counted as done: nothing old enough to empty is captured, and the
        // words for some emptied are model's own test's.
        seen[4] += 1;
    });
    both_ways::<iface::KeepOldArgs>(|c, v, r| {
        assert_eq!(v["keep"].as_str().unwrap_or(""), r.keep, "{}", c.at);
    });
    both_ways::<iface::InviteArgs>(|c, v, r| {
        assert_eq!(v["code"].as_str().unwrap_or_default(), r.code, "{}", c.at);
    });
    both_ways::<iface::AcceptArgs>(|c, v, r| {
        assert_eq!(
            v["recovery_of"].is_string(),
            r.recovery_of.is_some(),
            "{}",
            c.at
        );
        seen[5] += usize::from(r.recovery_of.is_some());
    });
    // Whom a recovery's invitation is for, asked again: error 6, kept.
    let needs_for = captured("accept")
        .filter_map(|c| {
            iface::typed::read_reply::<iface::AcceptArgs>(&c.reply)
                .unwrap()
                .err()
        })
        .filter(|f| f.status == iface::status::NEEDS_FOR)
        .count();
    assert!(needs_for > 0);
    both_ways::<iface::PairShowArgs>(|c, v, r| {
        assert_eq!(v["code"].as_str().unwrap_or_default(), r.code, "{}", c.at);
        // What is said under Advanced, of the addresses given.
        let old: Vec<String> = v["addrs"]
            .as_array()
            .map(|a| {
                a.iter()
                    .filter_map(|x| x.as_str())
                    .map(str::to_owned)
                    .collect()
            })
            .unwrap_or_default();
        assert_eq!(
            model::pair_addrs_lines(&old),
            model::pair_addrs_lines(&r.addrs),
            "{}",
            c.at
        );
    });
    both_ways::<iface::PairStatusArgs>(|c, v, r| {
        let old = match v["state"].as_str() {
            Some("joining") => Some(model::joining_line(
                v["admin"].as_str(),
                v["power"].as_str(),
            )),
            Some("joined") => model::joined_line(v["power"].as_str()).map(str::to_owned),
            Some("failed") => Some(
                v["error"]
                    .as_str()
                    .unwrap_or("That did not work.")
                    .to_owned(),
            ),
            _ => None,
        };
        let new = match &*r.state {
            "joining" => Some(model::joining_line(r.admin.as_deref(), r.power.as_deref())),
            "joined" => model::joined_line(r.power.as_deref()).map(str::to_owned),
            "failed" => Some(
                r.error
                    .as_deref()
                    .unwrap_or("That did not work.")
                    .to_owned(),
            ),
            _ => None,
        };
        assert_eq!(old, new, "{}", c.at);
        seen[6] += usize::from(&*r.state == "showing");
        seen[7] += usize::from(&*r.state == "joined");
    });
    // A code typed that pairs is not captured (the window names no
    // address, and the captures' devices find none by multicast): its
    // refusals are, the same both ways.
    let (_, refused) = refused_the_same::<iface::PairTypeArgs>();
    assert!(refused > 0);
    for (done, refused) in [
        refused_the_same::<iface::RouterArgs>(),
        refused_the_same::<iface::NetworkArgs>(),
        refused_the_same::<iface::HostAcceptArgs>(),
        refused_the_same::<iface::HostEndArgs>(),
        refused_the_same::<iface::DeviceRenameArgs>(),
    ] {
        assert!(done > 0, "{done} {refused}");
    }
    assert!(seen.iter().all(|n| *n > 0), "{seen:?}");
}

/// What the simplified interface (api 4) says, read both ways and shown in
/// the window's words: a program's questions, a space question's choices
/// (D105) and the one picked; the approvals by what each covers; an
/// invitation that put two contacts back in touch (D109); and one of the
/// person's devices on software this one cannot sync with (D113).
#[test]
fn what_the_simplified_interface_says_reads_the_same() {
    let mut seen = [0usize; 5];
    both_ways::<iface::AppQuestionsArgs>(|c, v, r| {
        let old = v["questions"].as_array().cloned().unwrap_or_default();
        assert_eq!(old.len(), r.questions.len(), "{}", c.at);
        for (o, q) in old.iter().zip(&r.questions) {
            assert_eq!(o["what"].as_str(), Some(q.what.as_str()), "{}", c.at);
            assert_eq!(o["asks"].as_str(), Some(&*q.asks), "{}", c.at);
            let (what, by) = model::app_question_lines(q);
            assert!(!what.is_empty(), "{}", c.at);
            // The program by the name it gave itself, never its path (G34).
            let named = if q.name.trim().is_empty() {
                &q.program
            } else {
                &q.name
            };
            assert_eq!(by, format!("Asked by {}", named.trim()), "{}", c.at);
            assert!(
                q.name.trim().is_empty() || !by.contains(&q.program),
                "{}",
                c.at
            );
            let names: Vec<&str> = o["spaces"]
                .as_array()
                .map(|l| l.iter().filter_map(|s| s["name"].as_str()).collect())
                .unwrap_or_default();
            let typed: Vec<&str> = q.spaces.iter().flatten().map(|s| s.name.as_str()).collect();
            assert_eq!(names, typed, "{}", c.at);
            if &*q.asks == "space" {
                seen[0] += 1;
                // Nothing picked: a yes waits for a pick where there are
                // several, and takes the only one where there is one.
                let listed = q.spaces.as_deref().unwrap_or_default();
                let only = model::app_space_picked(q, None);
                assert_eq!(only.is_some(), listed.len() == 1, "{}", c.at);
                if let Some(last) = listed.last() {
                    let picked = model::app_space_picked(q, Some(last.space));
                    assert_eq!(picked, Some(last.space));
                    assert!(model::app_yes_ready(q, picked.as_ref()));
                }
            }
        }
    });
    both_ways::<iface::ApprovalsArgs>(|c, v, r| {
        let old = v["approvals"].as_array().cloned().unwrap_or_default();
        assert_eq!(old.len(), r.approvals.len(), "{}", c.at);
        for (o, a) in old.iter().zip(&r.approvals) {
            assert_eq!(o["covers"].as_str(), Some(a.covers.as_str()), "{}", c.at);
            assert_eq!(o["space"].as_str().is_some(), a.space.is_some(), "{}", c.at);
        }
        // Each that stands is on the page of its program.
        let refused = r.refused.clone().unwrap_or_default();
        let shown = crate::allowed::programs(&r.approvals, &refused, |_| true);
        let on = |p: &crate::allowed::Program| p.kinds.len() + p.singles.len();
        let gone = |a: &&iface::ApprovalShown| a.all.is_none() && (a.revoked || a.under.is_some());
        assert_eq!(
            shown.iter().map(on).sum::<usize>() + r.approvals.iter().filter(gone).count(),
            r.approvals.len() + refused.len(),
            "{}",
            c.at
        );
        if r.approvals.iter().any(|a| a.space.is_some()) {
            seen[1] += 1;
        }
    });
    both_ways::<iface::AcceptArgs>(|c, v, r| {
        assert_eq!(
            v["again"].as_bool() == Some(true),
            r.again == Some(true),
            "{}",
            c.at
        );
        if r.again == Some(true) {
            seen[2] += 1;
            assert_eq!(
                model::reached_again(&r.name),
                format!("Reached {} again.", r.name)
            );
        }
    });
    both_ways::<iface::StatusArgs>(|c, v, st| {
        let old = v["devices"].as_array().cloned().unwrap_or_default();
        for (o, d) in old.iter().zip(&st.devices) {
            let shown = model::DeviceShown::from(d);
            assert_eq!(old::device_shown(o), shown, "{}", c.at);
            if shown.old_software {
                seen[3] += 1;
            }
        }
    });
    let (revoked, _) = refused_the_same::<iface::ApprovalRevokeArgs>();
    let (answered, _) = refused_the_same::<iface::AppAnswerArgs>();
    seen[4] = revoked.min(answered);
    assert!(seen.iter().all(|n| *n > 0), "{seen:?}");
}

/// Recovery, step by step, from what services send (`crate::steps`): each
/// `recover` captured, on a device not set up yet, is step 1, 2 or 3 while
/// a recovery is under way there, and none otherwise; on the person's
/// device, the contacts each `contacts` captured lists unreached are those
/// step 6 lists, each with the device that recorded them.
#[test]
fn the_steps_are_read_from_what_services_send() {
    use crate::steps::{self, Notes, Seen, Step};
    let typed = |c: &Captured| {
        iface::typed::read_reply::<iface::StatusArgs>(&c.reply)
            .ok()
            .and_then(Result::ok)
    };
    let mut status = captured("status").find_map(typed).unwrap();
    status.identity = None;
    let notes = Notes::default();
    let (mut under_way, mut none) = (0, 0);
    for c in captured("recover") {
        let Ok(Ok(r)) = iface::typed::read_reply::<iface::RecoverArgs>(&c.reply) else {
            continue;
        };
        let step = steps::step(&Seen::of(Some(&r), &status, &[]), None, &notes);
        if r.under_way {
            assert!(matches!(step.number(), Some(1..=3)), "{}: {step:?}", c.at);
            under_way += 1;
        } else {
            assert_eq!(step, Step::None, "{}", c.at);
            none += 1;
        }
    }
    status.identity = Some([1; 8]);
    let mut listed = 0;
    for c in captured("contacts") {
        let Ok(Ok(r)) = iface::typed::read_reply::<iface::ContactsArgs>(&c.reply) else {
            continue;
        };
        let seen = Seen::of(None, &status, &r.contacts);
        let unreached: Vec<_> = r
            .contacts
            .iter()
            .filter(|x| x.unreached == Some(true) && !x.refused)
            .collect();
        assert_eq!(seen.unreached.len(), unreached.len(), "{}", c.at);
        for (u, x) in seen.unreached.iter().zip(&unreached) {
            assert_eq!(u.name, x.name);
            assert_eq!(u.added_by, x.added_by);
        }
        if let Step::After(a) = steps::step(&seen, None, &notes) {
            assert_eq!(a.reach, steps::Left::Some(unreached.len()), "{}", c.at);
            listed += 1;
        }
    }
    assert!(
        under_way > 0 && none > 0 && listed > 0,
        "{under_way} {none} {listed}"
    );
}

/// What programs ask of the person since node round-1220a (D318-D321), and
/// what they send through them, read both ways, as the window shows it: a
/// change to a space, named by who and where, its yes in words; a message
/// proposed, its text, files, kind and the conversations and groups to
/// pick, and the card it is drawn as; the spaces taken for programs; the
/// cards of nodes of a link's and a letter's kind under messages; and
/// leaving an application's space, its question of whom to make admins.
#[test]
fn what_programs_ask_and_send_reads_the_same() {
    use crate::programs;
    // changes, proposals, taken, cards, leaving
    let mut seen = [0usize; 5];
    both_ways::<iface::AppQuestionsArgs>(|c, v, r| {
        let old = v["questions"].as_array().cloned().unwrap_or_default();
        assert_eq!(old.len(), r.questions.len(), "{}", c.at);
        for (o, q) in old.iter().zip(&r.questions) {
            match &*q.asks {
                "unshare" | "set-role" => {
                    assert_eq!(o["who"].as_str(), q.who.as_deref(), "{}", c.at);
                    assert_eq!(
                        o["space_name"].as_str(),
                        q.space_name.as_deref(),
                        "{}",
                        c.at
                    );
                    let who = q.who.as_deref().unwrap_or_default();
                    assert!(
                        !who.is_empty() && programs::yes_words(q).contains(who),
                        "{}",
                        c.at
                    );
                    let note = programs::change_note(q);
                    assert!(
                        note.is_some() || q.role.as_deref() == Some("writer"),
                        "{}",
                        c.at
                    );
                    seen[0] += 1;
                }
                "propose" => {
                    assert_eq!(o["text"].as_str(), q.text.as_deref(), "{}", c.at);
                    let files: Vec<&str> = o["files"]
                        .as_array()
                        .map(|l| l.iter().filter_map(|f| f.as_str()).collect())
                        .unwrap_or_default();
                    let typed: Vec<&str> = q.files.iter().flatten().map(String::as_str).collect();
                    assert_eq!(files, typed, "{}", c.at);
                    assert_eq!(
                        o["kind"].as_str(),
                        q.kind.map(|k| hex(&k)).as_deref(),
                        "{}",
                        c.at
                    );
                    let groups: Vec<bool> = o["spaces"]
                        .as_array()
                        .map(|l| {
                            l.iter()
                                .map(|s| s["group"].as_bool() == Some(true))
                                .collect()
                        })
                        .unwrap_or_default();
                    let typed: Vec<bool> = q
                        .spaces
                        .iter()
                        .flatten()
                        .map(|s| s.group == Some(true))
                        .collect();
                    assert_eq!(groups, typed, "{}", c.at);
                    assert!(typed.contains(&true) && typed.contains(&false), "{}", c.at);
                    let cards = programs::proposed(q).expect("a link or a letter");
                    assert!(cards.link.is_some() || cards.subject.is_some(), "{}", c.at);
                    // Where it goes is always the person's pick.
                    assert_eq!(model::app_space_picked(q, None), None, "{}", c.at);
                    seen[1] += 1;
                }
                _ => {}
            }
        }
    });
    both_ways::<iface::AppTakenArgs>(|c, v, r| {
        let old = v["taken"].as_array().cloned().unwrap_or_default();
        assert_eq!(old.len(), r.taken.len(), "{}", c.at);
        for (o, t) in old.iter().zip(&r.taken) {
            assert_eq!(o["name"].as_str(), Some(t.name.as_str()), "{}", c.at);
            assert_eq!(o["revoked"].as_bool(), Some(t.revoked), "{}", c.at);
            assert_eq!(
                o["application"].as_str(),
                t.application.as_deref(),
                "{}",
                c.at
            );
            seen[2] += 1;
        }
        let things = crate::allowed::things(&[], &r.taken);
        let stands = r.taken.iter().filter(|t| t.left != Some(true));
        assert_eq!(things.len(), stands.count(), "{}", c.at);
    });
    both_ways::<iface::BasicNodesArgs>(|c, v, r| {
        let old = v["nodes"].as_array().cloned().unwrap_or_default();
        assert_eq!(old.len(), r.nodes.len(), "{}", c.at);
        for (o, n) in old.iter().zip(&r.nodes) {
            assert_eq!(
                o["parent"].as_str(),
                Some(hex(&n.parent).as_str()),
                "{}",
                c.at
            );
            let link = programs::link_of(&n.fields);
            let subject = programs::subject_of(&n.fields);
            assert!(link.is_some() || subject.is_some(), "{}", c.at);
            if let Some(l) = link {
                assert!(
                    l.uri.starts_with("cardinal-guests:") && l.app.is_some(),
                    "{}",
                    c.at
                );
            }
            seen[3] += 1;
        }
    });
    let leave = api::request("app-leave").unwrap();
    for c in captured("app-leave") {
        let new = iface::typed::read_reply::<iface::AppLeaveArgs>(&c.reply);
        match (api::decode_reply(leave, &c.reply), new) {
            (Err(why), Ok(Err(failed))) => {
                // Whom to choose, by id and name, the same both ways.
                assert_eq!(why, service::refusal("app-leave", failed), "{}", c.at);
                // The ids to name them by, since node 3213299; before it
                // (2717543) only the words, which the window says as they
                // are, never sending a name back.
                if why.why.contains("Choose one or more of Lia to be") {
                    seen[4] += 1;
                    let chosen: Vec<&str> =
                        why.choose_admins.iter().map(|(_, n)| n.as_str()).collect();
                    assert!(chosen.is_empty() || chosen == ["Lia"], "{}", c.at);
                }
            }
            (Ok(v), Ok(Ok(r))) => {
                let names: Vec<&str> = v["admins"]
                    .as_array()
                    .map(|l| l.iter().filter_map(|n| n.as_str()).collect())
                    .unwrap_or_default();
                assert_eq!(names, r.admins, "{}", c.at);
            }
            (old, new) => panic!("{}: read one way, not the other: {old:?}, {new:?}", c.at),
        }
    }
    assert!(seen.iter().all(|n| *n > 0), "{seen:?}");
}

/// An application's space's members (`app-members`, 236; node 7bfa902),
/// read both ways: Wes, no contact of Uma's, whom the window adds by his
/// id; Tom, her contact; and Uma herself; a space no one here took is
/// refused. An invitation a newer one replaced, used: refused at once, in
/// words the window knows (round 1220d). Leaving an application's space
/// asks whom to make its admins by id and name (`choose_admins`), which
/// the window sends back by id.
#[test]
fn an_application_s_members_and_a_replaced_invitation_read_the_same() {
    use crate::invited;
    // not contacts, contacts, the person
    let mut seen = [0usize; 3];
    let (_, refused) = both_ways::<iface::AppMembersArgs>(|c, v, r| {
        let old = v["members"].as_array().cloned().unwrap_or_default();
        assert_eq!(old.len(), r.members.len(), "{}", c.at);
        for (o, m) in old.iter().zip(&r.members) {
            assert_eq!(o["id"].as_str(), Some(hex(&m.id).as_str()), "{}", c.at);
            assert_eq!(o["contact"].as_bool(), Some(m.contact), "{}", c.at);
            assert_eq!(o["you"].as_bool(), Some(m.you), "{}", c.at);
            assert_eq!(o["name"].as_str(), Some(m.name.as_str()), "{}", c.at);
            if m.you {
                seen[2] += 1;
            } else if m.contact {
                seen[1] += 1;
            } else {
                seen[0] += 1;
                let ask = crate::ui::space_invite(&r.space, &m.id);
                assert_eq!(ask.who, Some(records::id(&m.id)), "{}", c.at);
            }
        }
    });
    assert!(refused > 0, "a space no one here took");
    assert!(seen.iter().all(|n| *n > 0), "{seen:?}");
    let accept = api::request("space-invitation-accept").unwrap();
    let no_longer = captured("space-invitation-accept")
        .filter(|c| {
            matches!(api::decode_reply(accept, &c.reply),
                     Err(r) if invited::no_longer_taken(&r.why))
        })
        .count();
    assert!(no_longer > 0, "no replaced invitation used");
    let chose: Vec<api::Refused> = captured("app-leave")
        .filter_map(
            |c| match iface::typed::read_reply::<iface::AppLeaveArgs>(&c.reply) {
                Ok(Err(f)) => Some(service::refusal("app-leave", f)),
                _ => None,
            },
        )
        .filter(|r| r.choose_admins.iter().any(|(_, n)| n.starts_with("Uma")))
        .collect();
    assert!(!chose.is_empty(), "Tom asked whom to make Deck's admin");
    for r in chose {
        let ids: Vec<[u8; 8]> = r.choose_admins.iter().map(|(id, _)| *id).collect();
        let ask = crate::ui::app_leave(&[1; 32], &ids, false);
        let named: Vec<iface::typed::Reference> = ids.iter().map(|id| records::id(id)).collect();
        assert_eq!(ask.admins, Some(named));
    }
}

/// Contacts from a shared space (D324) and handing an application's space
/// on (round 1220c), read both ways and shown in the window's words: the
/// invitations, the person's own and theirs, declined, with what else is
/// shared; one accepted; the owner's ask to take a space on, stepping out;
/// the space handed on, offered; and the program's question.
#[test]
fn contacts_from_a_shared_space_and_handing_on_read_the_same() {
    use crate::{invited, programs};
    // mine, theirs, declined, shared, accepted, asked, stepping out,
    // offered handed on, the program's question
    let mut seen = [0usize; 9];
    both_ways::<iface::SpaceInvitationsArgs>(|c, v, r| {
        let old = v["invitations"].as_array().cloned().unwrap_or_default();
        assert_eq!(old.len(), r.invitations.len(), "{}", c.at);
        for (o, i) in old.iter().zip(&r.invitations) {
            assert_eq!(o["name"].as_str(), Some(i.name.as_str()), "{}", c.at);
            assert_eq!(o["mine"].as_bool(), Some(i.mine), "{}", c.at);
            assert_eq!(o["declined"].as_bool(), i.declined, "{}", c.at);
            assert_eq!(o["told"].as_u64(), i.told, "{}", c.at);
            if i.mine {
                assert!(invited::yours_line(i).ends_with("Waiting for them to accept."));
                assert!(i.told.is_none() && i.declined.is_none(), "{}", c.at);
                seen[0] += 1;
                continue;
            }
            seen[1] += 1;
            let lines = invited::for_you_lines(i);
            assert_eq!(
                lines.iter().any(|l| l == invited::DECLINED_MARK),
                i.declined == Some(true),
                "{}",
                c.at
            );
            if i.declined == Some(true) {
                seen[2] += 1;
            }
            if !i.shared.as_deref().unwrap_or_default().is_empty() {
                assert!(lines.iter().any(|l| l.starts_with("You are also both in ")));
                seen[3] += 1;
            }
            // Its notice, once told, answers the newest from them.
            let mut n = invited::Notices::default();
            let mut start = [0u8; 8];
            start.copy_from_slice(&i.identity[..8]);
            n.invited(invited::Told {
                identity: start,
                name: i.name.clone(),
                space_name: i.space_name.clone(),
                id: i.id,
            });
            let shown = n.standing(&r.invitations);
            assert_eq!(
                shown.len(),
                usize::from(i.declined != Some(true)),
                "{}",
                c.at
            );
        }
    });
    both_ways::<iface::SpaceInvitationAcceptArgs>(|c, _, r| {
        assert!(
            invited::accepted_line(r).starts_with(&format!("{} is now your contact.", r.name)),
            "{}",
            c.at
        );
        seen[4] += 1;
    });
    both_ways::<iface::AppTakenArgs>(|c, v, r| {
        let old = v["taken"].as_array().cloned().unwrap_or_default();
        for (o, t) in old.iter().zip(&r.taken) {
            assert_eq!(
                o["take_on_from"].as_str(),
                t.take_on_from.as_deref(),
                "{}",
                c.at
            );
            assert_eq!(o["owner_leaves"].as_bool(), t.owner_leaves, "{}", c.at);
            let Some(says) = programs::take_on_says(t) else {
                continue;
            };
            seen[5] += 1;
            assert_eq!(
                says.contains("and step out of it"),
                t.owner_leaves == Some(true),
                "{}",
                c.at
            );
            if t.owner_leaves == Some(true) {
                seen[6] += 1;
            }
        }
    });
    both_ways::<iface::AppOffersArgs>(|c, v, r| {
        let old = v["offers"].as_array().cloned().unwrap_or_default();
        for (o, f) in old.iter().zip(&r.offers) {
            assert_eq!(o["handed_on"].as_str(), f.handed_on.as_deref(), "{}", c.at);
            if let Some(h) = &f.handed_on {
                assert!(
                    model::app_offer_lines(f)[0].starts_with(h.trim()),
                    "{}",
                    c.at
                );
                seen[7] += 1;
            }
        }
    });
    both_ways::<iface::AppQuestionsArgs>(|c, _, r| {
        for q in r.questions.iter().filter(|q| q.asks == "hand-on") {
            let (who, space) = (q.who.as_deref(), q.space_name.as_deref());
            assert_eq!(
                programs::yes_words(q),
                format!("Hand {} to {}", space.unwrap(), who.unwrap()),
                "{}",
                c.at
            );
            assert_eq!(
                model::app_question_lines(q).1,
                "Asked by Guests",
                "{}",
                c.at
            );
            seen[8] += 1;
        }
    });
    let (_, refused) = both_ways::<iface::SpaceInviteArgs>(|c, _, r| {
        assert_ne!(r.id, [0; 16], "{}", c.at);
    });
    assert!(refused > 0, "asking a contact, or oneself, is refused");
    both_ways::<iface::AppTakeOnArgs>(|_, _, _| {});
    both_ways::<iface::SpaceInvitationDeclineArgs>(|_, _, _| {});
    both_ways::<iface::SpaceInvitationWithdrawArgs>(|_, _, _| {});
    assert!(seen.iter().all(|n| *n > 0), "{seen:?}");
}

/// What deleting, leaving, sharing and copies ask, and the copies in a
/// conversation (D367, D368), as the service says them: read the same both
/// ways, and drawn as the windows and the card say.
#[test]
fn leaving_and_copies_read_the_same() {
    use crate::asking::{self, Leaving, Offer};
    let mut seen = [0; 8];
    both_ways::<iface::AppQuestionsArgs>(|c, v, r| {
        let old = v["questions"].as_array().cloned().unwrap_or_default();
        for (o, q) in old.iter().zip(&r.questions) {
            let l = q.leaving.as_ref();
            assert_eq!(o["leaving"]["alone"].as_bool(), l.map(|l| l.alone));
            assert_eq!(
                o["leaving"]["days"].as_u64(),
                l.and_then(|l| l.days),
                "{}",
                c.at
            );
            assert_eq!(
                o["copy"]["called"].as_str(),
                q.copy.as_ref().map(|c| &*c.called)
            );
            match &*q.asks {
                "leave" => {
                    let l = Leaving::asked(q);
                    let n = |f: &str| o[f].as_array().map_or(0, |l| l.len());
                    assert_eq!(n("choose_admins"), l.choose.len(), "{}", c.at);
                    assert_eq!(n("relayed_for"), l.relayed.len(), "{}", c.at);
                    // The window says it as the service does.
                    let says = format!("{} {}", l.title(), l.says());
                    assert!(q.what.starts_with(&says), "{}: {says}: {}", c.at, q.what);
                    seen[usize::from(l.alone)] += 1;
                    seen[2] += l.choose.len();
                }
                // A share of before D368 is a share alone.
                "share" | "send-copy" if q.copy.is_some() => {
                    let to = q.spaces.as_ref().expect("whom a copy may go to");
                    assert!(to.iter().any(|s| s.group == Some(true)), "{}", c.at);
                    assert_eq!(
                        asking::share_title(q).starts_with(asking::SEND_COPY),
                        &*q.asks == "send-copy",
                        "{}",
                        c.at
                    );
                    seen[3] += 1;
                }
                _ => {}
            }
        }
    });
    both_ways::<iface::MessagesArgs>(|c, v, r| {
        let old = v["messages"].as_array().cloned().unwrap_or_default();
        for (o, m) in old.iter().zip(&r.messages) {
            let Some(copy) = &m.copy else {
                assert!(o["copy"]["called"].as_str().is_none(), "{}", c.at);
                continue;
            };
            assert_eq!(
                o["copy"]["called"].as_str(),
                Some(&*copy.called),
                "{}",
                c.at
            );
            // The card says all that the message's text does.
            assert!(asking::card_says_it(&m.text, copy), "{}: {}", c.at, m.text);
            match asking::offer(copy, m.mine) {
                Offer::Nothing => assert!(m.mine, "{}", c.at),
                Offer::In(_) => seen[4] += 1,
                Offer::Keep => seen[5] += 1,
                Offer::AddTo(_) => seen[6] += 1,
                Offer::Which(_) => seen[7] += 1,
            }
        }
    });
    assert!(seen.iter().all(|n| *n > 0), "{seen:?}");
}

/// What was deleted (D369), read both ways, and drawn as the page says it.
#[test]
fn what_was_deleted_reads_the_same() {
    let mut seen = [0; 4];
    both_ways::<iface::DeletedSpacesArgs>(|c, v, r| {
        let old = v["spaces"].as_array().cloned().unwrap_or_default();
        assert_eq!(old.len(), r.spaces.len(), "{}", c.at);
        for (o, s) in old.iter().zip(&r.spaces) {
            assert_eq!(o["days"].as_u64(), s.days, "{}", c.at);
            let row = crate::deleted::row(s, false);
            assert_eq!(o["name"].as_str(), Some(&*row.name), "{}", c.at);
            let earlier = s.days.is_none() && s.waits != Some(true);
            assert_eq!((row.may_clear, row.may_erase), (earlier, !earlier));
            let which = ["whole", "rejoin", "read", "ask"];
            let which = which.iter().position(|w| *w == &*s.back).unwrap();
            assert_eq!(row.may_bring_back, !earlier && which != 3, "{}", c.at);
            seen[which] += 1;
        }
    });
    both_ways::<iface::SpaceBringBackArgs>(|_, _, _| {});
    // What leaving does is always said, by either of days and names.
    both_ways::<iface::AppMembersArgs>(|c, _, r| {
        let l = &r.leaving;
        assert!(l.days.is_none() == l.ask.is_some(), "{}", c.at);
    });
    assert!(seen.iter().all(|n| *n > 0), "{seen:?}");
}

/// The requests the window reads typed: every optional field of their
/// replies, and of the records in them, is to be seen present in some
/// reply captured from a real service (`scripts/capture_states.py` brings
/// about the states that have them), so that each is read both ways
/// present as well as absent.
const READ_TYPED: &[&str] = &[
    "hello",
    "conversations",
    "contacts",
    "groups",
    "messages",
    "say",
    "mark-read",
    "call",
    "call-start",
    "call-answer",
    "call-end",
    "files",
    "watch",
    "call-media",
    "status",
    "group-members",
    "group-leaving",
    "group-create",
    "group-join",
    "group-decline",
    "group-reach",
    "group-add",
    "group-set",
    "group-role",
    "group-remove",
    "group-connect",
    "group-moved-seen",
    "group-post-again",
    "group-confirm-move",
    "group-leave",
    "group-rejoin",
    "introduce",
    "contact",
    "react",
    "edit-message",
    "delete-message",
    "save-attachment",
    "contact-status",
    "introductions",
    "introduction-accept",
    "introduction-decline",
    "history",
    "conflicts",
    "deleted",
    "move",
    "mkdir",
    "remove",
    "put",
    "copy",
    "save",
    "restore",
    "undelete",
    "share",
    "guardians",
    "guarding",
    "recover",
    "recover-start",
    "recover-invite",
    "recover-finish",
    "recover-undo",
    "recover-kept-seen",
    "recovery-sheet",
    "guardians-set",
    "guardians-object",
    "guardians-ask",
    "guarding-accept",
    "guarding-invite",
    "guarding-caution",
    "guarding-confirm-change",
    "guarding-never",
    "guarding-endorse",
    "guarding-confirm",
    "setup-begin",
    "setup-finish",
    "clip",
    "clip-copy",
    "me",
    "my-picture",
    "read-markers",
    "bluetooth",
    "router",
    "network",
    "hosting",
    "host-offer",
    "host-accept",
    "host-end",
    "space-usage",
    "history-empty",
    "keep-old",
    "device-rename",
    "invite",
    "accept",
    "pair-show",
    "pair-status",
    "pair-type",
    "app-questions",
    "app-answer",
    "approvals",
    "approval-revoke",
    "app-offers",
    "app-join",
    "review",
    "review-keep",
    "remove-device",
    "names",
    "contact-move",
    "group-move",
    "starts-at-boot",
    "journal-replace",
    "recover-steps",
    "app-decline",
    "group-not-added-seen",
    "app-taken",
    "app-taken-revoke",
    "app-leave",
    "basic-nodes",
    "space-invite",
    "space-invitations",
    "space-invitation-accept",
    "space-invitation-decline",
    "space-invitation-withdraw",
    "app-take-on",
    "app-members",
];

/// Optional fields no real service sends in what [`READ_TYPED`] asks, with
/// why: each is still checked to be absent from every reply captured, so
/// that this list says what services do.
const NEVER_SENT: &[(&str, &str)] = &[
    (
        "contact reply.category",
        "said only of a contact's category set (`contact`'s `category`), which the window never sets",
    ),
    (
        "group-reach reply.taken_out",
        "said only of one host taken out of a group by name (`group-reach`'s `host`), which the \
         window never asks",
    ),
    (
        "group-rejoin reply.same_name",
        "node d81014b's `group-rejoin` answers `same_name` none, always (`groups::rejoin`), though \
         interface.md says it gives it of the names it gave",
    ),
    (
        "review reply.next",
        "`review` lists every space on one page (`more` false), whatever `limit` says (node \
         d81014b `review::list`)",
    ),
];

/// Optional fields of what [`READ_TYPED`] asks that services do send, in
/// states no capture here brings about, with why: each is still checked to
/// be absent from every reply captured, so that one captured is moved off
/// this list.
const NOT_CAPTURED: &[(&str, &str)] = &[
    (
        "app-offers reply.next",
        "more than a page of programs' spaces offered; the capture offers one, and the window \
         asks with no limit",
    ),
    ("bluetooth.error", "what stopped a radio; no capture opens a radio"),
    (
        "conflicts reply.next",
        "files with two versions, more than a page of them; no capture writes one file on two \
         devices at once",
    ),
    (
        "contact's device.through",
        "a contact's device reached through a host's relay; the captures' meet directly",
    ),
    (
        "endpoint.why_not",
        "an address in a contact's reach node this device did not try; the captures' name none",
    ),
    (
        "introduction-accept reply.recovery_of",
        "an introduction a guardian made for someone recovering; the captures recover no one",
    ),
    ("bluetooth.psm", "the channel a radio listens on; no capture opens a radio"),
    ("bluetooth reply.error", "as bluetooth.error"),
    ("bluetooth reply.psm", "as bluetooth.psm"),
    ("router reply.external", "as router.external"),
    ("router reply.protocol", "as router.external"),
    ("router reply.seconds_left", "as router.external"),
    ("pair-status reply.error", "as pairing.error"),
    ("device.redial_s", "a device dialled again after it could not be reached, for a while"),
    ("device.through", "a device reached through a host's relay; the captures' meet directly"),
    (
        "kept change.handed_to",
        "a group the old devices handed on to someone; the capture's move takes someone out",
    ),
    (
        "recover reply.finished",
        "a finish the service stopped before its end, said again by `recover`; no capture stops one",
    ),
    (
        "kept change.undone",
        "a kept change undone; on node 4320b4e the capture's undo is refused (as nothing left to \
         undo, the one taken out not having heard of the recovery), and the refusals are compared",
    ),
    ("inspection.until", "inspection switched on for a time; the window neither turns it on nor reads it"),
    ("pairing.admin", "the device joining, as the other shows it while they pair; too quick to catch"),
    ("pairing.error", "a pairing that failed part of the way"),
    ("pairing.power", "as pairing.admin"),
    (
        "pairing.addrs",
        "where a code on show listens (D315), which the captures, made against node dcbe2bf, \
         predate; read by model::pairing_on_show and driven by scripts/pair_stop.py",
    ),
    ("pair-status reply.addrs", "as pairing.addrs"),
    ("progress.last_error", "a fetch that failed"),
    ("redial.sparing", "a device that does not help (on battery or metered), sparing its redials"),
    ("router.external", "a router that maps a port; the captures' router is on loopback, where none answers"),
    ("router.protocol", "the same"),
    ("router.seconds_left", "the same"),
    ("status reply.mount_unavailable", "a folder that cannot be mounted (no FUSE)"),
    ("status reply.moved_from", "a service that moved off a port another program took"),
    ("unreadable.version", "the version an unreadable device says, which v0.1.18 does not say"),
    // What a window MUST tell (piece 2 of the port, gtk2-2): shown, in
    // states no capture brings about. Contested, frozen and locked out
    // are captured since node 792078d's debug switches bring them about
    // (`states-792078d-2026-12-17.txt`, D276), and someone refused added
    // to a group in `states-refused-2026-12-17.txt`; scripts/trust.py
    // shows the rest to the window from a stand-in.
    ("secrets.key_in", "secrets kept under a key the platform keeps; the captures run with no keyring"),
    ("group.moved_by_frozen", "a group moved by an owner since known to be frozen"),
    (
        "message.carried",
        "a group opened on a state this device could not check (`carried_by`); the captures' \
         successors are all checked",
    ),
    ("file.carried", "as message.carried"),
    // After a loss (piece 3, gtk2-3): shown, in states the capture of a
    // lost device's removal does not bring about.
    (
        "remove-device reply.keys_added",
        "a removed device that had added devices of the person's; the capture's lost phone added \
         none",
    ),
    (
        "remove-device reply.members_added",
        "a removed device that had added members to a space held here, the addition witnessed; \
         the capture's lost phone added none",
    ),
    (
        "contact.old_devices",
        "someone only an old journal noted, after a recovery by guardians and before its review \
         (D258): the capture's recovery asks `contacts` with `seen`, and finds nobody so",
    ),
    ("past name.old_devices", "as contact.old_devices"),
    // Node 1c40cff (D270, D296): shown, in states no capture brings about;
    // the drives recovering.py and restoring.py bring each about.
    (
        "pair again.back",
        "a device paired again after a recovery by guardians: the capture's lost phone and laptop \
         are never paired again",
    ),
    (
        "recover reply.restored",
        "a way back by the recovery sheet (`restore-from-host`), which no capture takes",
    ),
    // Node a715ea0 (D282): shown, in a state no capture brings about.
    (
        "group change.lost",
        "a change to a group made by a device of the person's since removed as lost, which fell \
         with its removal: the capture's lost phone changes no group",
    ),
    // Node eea0225 (D295): shown, in a state no capture brings about.
    (
        "group.not_added",
        "an addition made after the cut of a succession by someone who had not yet seen it: \
         the captures' successions are each seen before anyone adds again",
    ),
    ("group.not_added_ids", "as group.not_added"),
    // Names (piece 5, gtk2-5): shown, and captured
    // (`states-names-2026-12-17.txt`) but for this.
    (
        "contact.heard",
        "a name heard from someone seen who is no contact: a device hears the name someone gives \
         themselves only in an invitation's session (`hello`) or its invitation, which make them a \
         contact, so only someone since forgotten, or noted by old devices (D258), has one",
    ),
    // Newer than the captures (node 0.2.5): shown, and driven.
    ("group change.handed_to", "a group handed on by another device (D334); scripts/kept.py"),
    ("group change.id", "what a review names a group change by (D334); scripts/review.py"),
    ("group change.waits", "a lost device's change awaiting the review (D334); scripts/review.py"),
    ("review.changes", "as group change.waits"),
    ("invite reply.could_pass_on", "a friend's device that could pass someone on; scripts/far.py"),
    ("invite reply.through", "the same, once it does"),
    ("invite reply.nearby", "no way in from afar; scripts/far.py"),
    ("kept member.device", "whom a lost device added (D338); scripts/kept.py"),
    ("kept member.owner", "the same, in a group of someone else's"),
    ("recover reply.kept_members", "as kept member.device"),
    ("recover-kept-seen reply.kept_members", "as kept member.device"),
    ("remove-device reply.kept_changes", "what a lost device changed (D334); scripts/kept.py"),
    ("remove-device reply.kept_members", "as kept member.device"),
    ("remove-device reply.waiting_changes", "as group change.waits"),
    ("message.taken_down", "removed by the group's owner (D335); scripts/taken_down.py"),
    (
        "recover reply.words_unreadable",
        "new recovery words whose key is gone; scripts/said.py, from a stand-in",
    ),
    // Storage and copies (D329 to D333): the service counts them with
    // time, and with someone who keeps some, which no capture waits for.
    (
        "copies.partly",
        "who keeps the person's files, and how many copies; scripts/storage.py",
    ),
    (
        "copies.tally",
        "who keeps the person's files, and how many copies; scripts/storage.py",
    ),
    (
        "copies.wanted",
        "who keeps the person's files, and how many copies; scripts/storage.py",
    ),
    (
        "copies.wanted_away",
        "who keeps the person's files, and how many copies; scripts/storage.py",
    ),
    (
        "keeper.contact",
        "who keeps the person's files, and how many copies; scripts/storage.py",
    ),
    (
        "keeper.last_fail",
        "who keeps the person's files, and how many copies; scripts/storage.py",
    ),
    (
        "keeper.last_heard",
        "who keeps the person's files, and how many copies; scripts/storage.py",
    ),
    (
        "keeper.last_pass",
        "who keeps the person's files, and how many copies; scripts/storage.py",
    ),
    (
        "keeper.reason",
        "who keeps the person's files, and how many copies; scripts/storage.py",
    ),
    (
        "tally.young",
        "files too new to judge, absent where there are none; scripts/storage.py",
    ),
    (
        "group change.name",
        "what a group is called whose change waits, from a service newer than the capture; \
         scripts/kept.py",
    ),
];

/// Optional fields of the 2 line (cardinal2, node 984613c) that no
/// capture here brings about and that the window does not show yet: known
/// unread, each with the piece of the port that shows it
/// (`night-builds/2026-12-16.1/survey-gtk.md`) and what it is. As with
/// [`NOT_CAPTURED`], each is checked to be absent from every reply
/// captured, so that one captured is moved off this list.
const KNOWN_UNREAD: &[(&str, &str)] = &[
    // piece 3 (after a loss: the review): the window shows whom the lost
    // device held guardian keys for from `guarding`, which it asks again
    // after each answer; it reads them from no answer's reply.
    (
        "guarding-confirm reply.lost_held",
        "piece 3 (after a loss: the review): shown from `guarding`, not read from this reply",
    ),
    (
        "guarding-confirm reply.lost_held_words",
        "piece 3 (after a loss: the review): shown from `guarding`, not read from this reply",
    ),
    (
        "guarding-confirm-change reply.lost_held",
        "piece 3 (after a loss: the review): shown from `guarding`, not read from this reply",
    ),
    (
        "guarding-confirm-change reply.lost_held_words",
        "piece 3 (after a loss: the review): shown from `guarding`, not read from this reply",
    ),
    (
        "guarding-endorse reply.lost_held",
        "piece 3 (after a loss: the review): shown from `guarding`, not read from this reply",
    ),
    (
        "guarding-endorse reply.lost_held_words",
        "piece 3 (after a loss: the review): shown from `guarding`, not read from this reply",
    ),
    (
        "guarding-never reply.lost_held",
        "piece 3 (after a loss: the review): shown from `guarding`, not read from this reply",
    ),
    (
        "guarding-never reply.lost_held_words",
        "piece 3 (after a loss: the review): shown from `guarding`, not read from this reply",
    ),
];

/// The interface's export (`crates/interface/interface.bin`), for the
/// optional fields of what the window reads.
struct Export {
    records: Vec<(String, Vec<ExportField>)>,
    replies: Vec<(String, Vec<ExportField>)>,
}

struct ExportField {
    n: u64,
    name: String,
    optional: bool,
    /// The record it holds, alone or in a list.
    record: Option<String>,
}

fn export() -> Export {
    let at = Path::new(env!("CARGO_MANIFEST_DIR")).join("../node/crates/interface/interface.bin");
    let ex = Record::decode(&std::fs::read(&at).unwrap()).unwrap();
    let list = |r: &Record, k| {
        r.get(k)
            .and_then(Wire::as_list)
            .unwrap_or_default()
            .to_vec()
    };
    let text = |r: &Record, k| {
        r.get(k)
            .and_then(Wire::as_text)
            .unwrap_or_default()
            .to_owned()
    };
    fn held(t: &Record) -> Option<String> {
        match t.get(1).and_then(Wire::as_text)? {
            "record" => t.get(3).and_then(Wire::as_text).map(str::to_owned),
            "list" => held(t.get(2)?.as_record()?),
            _ => None,
        }
    }
    let fields = |v: &[Wire]| -> Vec<ExportField> {
        v.iter()
            .filter_map(Wire::as_record)
            .filter(|f| f.get(1).and_then(Wire::as_bool) != Some(true))
            .map(|f| ExportField {
                n: f.get(2).and_then(Wire::as_uint).unwrap(),
                name: text(f, 3),
                optional: f.get(4).and_then(Wire::as_bool) == Some(true),
                record: f.get(5).and_then(Wire::as_record).and_then(held),
            })
            .collect()
    };
    let named = |k| -> Vec<(String, Vec<ExportField>)> {
        list(&ex, k)
            .iter()
            .filter_map(Wire::as_record)
            .map(|r| {
                let (name, fs) = if k == 5 {
                    (text(r, 2), list(r, 1))
                } else {
                    (text(r, 5), list(r, 8))
                };
                (name, fields(&fs))
            })
            .collect()
    };
    Export {
        records: named(5),
        replies: named(6),
    }
}

impl Export {
    fn record(&self, name: &str) -> &[ExportField] {
        &self.records.iter().find(|r| r.0 == name).unwrap().1
    }

    /// Every optional field held in `fields` (of `owner`), and in the
    /// records they hold, as `owner.field`.
    fn optional(
        &self,
        owner: &str,
        fields: &[ExportField],
        out: &mut BTreeSet<String>,
        held: &mut Vec<String>,
    ) {
        for f in fields {
            if f.optional {
                out.insert(format!("{owner}.{}", f.name));
            }
            if let Some(r) = &f.record {
                if !held.contains(r) {
                    held.push(r.clone());
                    self.optional(r, self.record(r), out, held);
                }
            }
        }
    }

    /// The fields of `fields` that `rec` holds, and those of the records
    /// in them, as `owner.field`.
    fn present(
        &self,
        owner: &str,
        fields: &[ExportField],
        rec: &Record,
        out: &mut BTreeSet<String>,
    ) {
        for f in fields {
            let Some(v) = rec.get(f.n) else { continue };
            out.insert(format!("{owner}.{}", f.name));
            let Some(r) = &f.record else { continue };
            let items: Vec<&Wire> = match v {
                Wire::List(items) => items.iter().collect(),
                v => vec![v],
            };
            for item in items {
                if let Some(inner) = item.as_record() {
                    self.present(r, self.record(r), inner, out);
                }
            }
        }
    }
}

#[test]
fn every_optional_field_read_typed_is_seen_present() {
    let ex = export();
    let (mut optional, mut present) = (BTreeSet::new(), BTreeSet::new());
    let mut counted = std::collections::BTreeMap::new();
    for name in READ_TYPED {
        let reply = &ex.replies.iter().find(|r| r.0 == *name).unwrap().1;
        let owner = format!("{name} reply");
        ex.optional(&owner, reply, &mut optional, &mut Vec::new());
        for c in captured(name) {
            let rec = Record::decode(&c.reply).unwrap();
            if rec.get(0).and_then(Wire::as_uint) != Some(iface::status::OK) {
                continue;
            }
            *counted.entry(*name).or_insert(0) += 1;
            ex.present(&owner, reply, &rec, &mut present);
        }
    }
    println!("replies of each request read typed: {counted:?}");
    let listed = |f: &str| {
        NEVER_SENT
            .iter()
            .chain(NOT_CAPTURED)
            .chain(KNOWN_UNREAD)
            .any(|n| n.0 == f)
    };
    let never: Vec<&String> = optional
        .iter()
        .filter(|f| !present.contains(*f) && !listed(f))
        .collect();
    assert!(
        never.is_empty(),
        "optional fields never seen present: {never:?}"
    );
    for (f, why) in NEVER_SENT.iter().chain(NOT_CAPTURED).chain(KNOWN_UNREAD) {
        assert!(
            optional.contains(*f),
            "{f} is no optional field of what is read typed"
        );
        assert!(
            !present.contains(*f),
            "{f} is in a captured reply after all ({why})"
        );
    }
}

/// Piece 7 from what real services sent (`states-a715ea0-2026-12-17.txt`,
/// its step a conversation moved): a conversation that moved has a
/// divider where each part ends, with the suite it moved to and the
/// earlier part's cut, above the first message shown of the later part
/// or after the last; one that never moved has none. A move answers the
/// new space and that its invitation went, or is refused in words; a
/// group's move answers where it went. And piece 8's: starting before
/// anyone signs in says how the secrets are kept.
#[test]
fn moved_conversations_are_said_from_what_services_send() {
    let now = gtk::glib::DateTime::now_local().unwrap();
    let (mut moved, mut never) = (0, 0);
    for c in captured("messages") {
        let Ok(Ok(r)) = iface::typed::read_reply::<iface::MessagesArgs>(&c.reply) else {
            continue;
        };
        let parts = r.parts.unwrap_or_default();
        let dividers = model::part_dividers(&parts, &now);
        assert_eq!(dividers.len(), parts.len().saturating_sub(1), "{}", c.at);
        if parts.len() < 2 {
            never += 1;
            continue;
        }
        moved += 1;
        let d = &dividers[0];
        assert_eq!(parts[0].suite, Some(1), "{}", c.at);
        assert_eq!(parts[1].suite, Some(2), "{}", c.at);
        assert!(
            d.title.starts_with("Moved from suite 1 to suite 2."),
            "{}: {d:?}",
            c.at
        );
        assert!(parts[0].cut.is_some() && parts[1].cut.is_none(), "{}", c.at);
        assert!(d.cut.is_some(), "{}: {d:?}", c.at);
        match d.before {
            Some(id) => assert!(
                r.messages.is_empty() || r.messages.iter().any(|m| m.id == id) || r.more,
                "{}",
                c.at
            ),
            None => assert!(parts[1].first.is_none(), "{}", c.at),
        }
    }
    assert!(moved > 0 && never > 0, "{moved} {never}");
    let (mut sent, mut refused) = (0, 0);
    for c in captured("contact-move") {
        match iface::typed::read_reply::<iface::ContactMoveArgs>(&c.reply).unwrap() {
            Ok(r) => {
                assert!(r.sent, "{}", c.at);
                sent += 1;
            }
            Err(f) => {
                let why = service::refusal("contact-move", f).why;
                println!("contact-move refused: {why}");
                assert!(!why.is_empty(), "{}", c.at);
                refused += 1;
            }
        }
    }
    assert!(sent > 0 && refused > 0, "{sent} {refused}");
    let groups: Vec<iface::GroupMoveReply> = captured("group-move")
        .filter_map(|c| {
            iface::typed::read_reply::<iface::GroupMoveArgs>(&c.reply)
                .unwrap()
                .ok()
        })
        .collect();
    assert!(!groups.is_empty() && groups.iter().all(|g| g.group != g.was));
    let boot: Vec<iface::StartsAtBootReply> = captured("starts-at-boot")
        .filter_map(|c| {
            iface::typed::read_reply::<iface::StartsAtBootArgs>(&c.reply)
                .unwrap()
                .ok()
        })
        .collect();
    assert!(boot.iter().any(|b| b.on) && boot.iter().any(|b| !b.on));
    assert!(boot
        .iter()
        .all(|b| model::secrets_line(b.secrets.as_ref()).is_some()));
    assert!(captured("journal-replace").any(|c| {
        iface::typed::read_reply::<iface::JournalReplaceArgs>(&c.reply)
            .unwrap()
            .is_ok()
    }));
}

/// This round's fields from what real services sent
/// (`states-1c40cff-2026-12-17.txt`): a request introduced, then refused
/// (D284, D286); a group's messages each with its writer (D283); the
/// guardian lists with their ids; a move offered only where `move_to`
/// says (D290); Storage's kinds (D291); and what the account holds of
/// steps 5 to 7 (D296).
#[test]
fn this_rounds_fields_are_said_from_what_services_send() {
    let ok = |c: &Captured| {
        Record::decode(&c.reply)
            .unwrap()
            .get(0)
            .and_then(Wire::as_uint)
            == Some(iface::status::OK)
    };
    let mut stands = BTreeSet::new();
    for c in captured("introductions").filter(|c| ok(c)) {
        let r = iface::typed::read_reply::<iface::IntroductionsArgs>(&c.reply)
            .unwrap()
            .unwrap();
        for q in r.requests.iter().flatten() {
            let s = model::request_stands(q);
            if s == model::RequestStands::Refused {
                // Whom it names as this person calls them: theirs quoted.
                let named = if q.own {
                    q.name.clone()
                } else {
                    format!("“{}”", q.name)
                };
                assert_eq!(
                    model::request_refused_line(q),
                    format!("{named} said no."),
                    "{}",
                    c.at
                );
            }
            stands.insert(format!("{s:?}"));
        }
    }
    assert!(
        stands.contains("Introduced") && stands.contains("Refused") && stands.contains("Open"),
        "{stands:?}"
    );
    // Each message of another's in a group says whose it is, the
    // person's own none; and its writer is found by it.
    let (mut by, mut mine) = (0, 0);
    for c in captured("messages").filter(|c| ok(c)) {
        let r = iface::typed::read_reply::<iface::MessagesArgs>(&c.reply)
            .unwrap()
            .unwrap();
        for m in &r.messages {
            match (m.mine, m.author) {
                (true, a) => {
                    assert_eq!(a, None, "{}", c.at);
                    mine += 1;
                }
                (false, Some(_)) => by += 1,
                _ => {}
            }
        }
    }
    assert!(by > 0 && mine > 0, "{by} {mine}");
    let mut paired = 0;
    for c in captured("guardians").filter(|c| ok(c)) {
        let r = iface::typed::read_reply::<iface::GuardiansArgs>(&c.reply)
            .unwrap()
            .unwrap();
        for (ids, names) in [
            (&r.asked_ids, &r.asked),
            (&r.ready_ids, &r.ready),
            (&r.ids, &r.names),
        ] {
            if let Some(ids) = ids {
                assert_eq!(ids.len(), names.len(), "{}", c.at);
                for (id, name) in ids.iter().zip(names.iter()) {
                    assert!(model::listed(id, name, Some(ids), names));
                    assert!(!model::listed(&[0xee; 8], name, Some(ids), names));
                }
                paired += names.len();
            }
        }
    }
    assert!(paired > 0);
    let moves = captured("contacts")
        .filter(|c| ok(c))
        .flat_map(|c| {
            iface::typed::read_reply::<iface::ContactsArgs>(&c.reply)
                .unwrap()
                .unwrap()
                .contacts
        })
        .filter(|x| x.move_to.is_some())
        .count();
    assert!(moves > 0);
    let kinds: BTreeSet<String> = captured("space-usage")
        .filter(|c| ok(c))
        .flat_map(|c| {
            iface::typed::read_reply::<iface::SpaceUsageArgs>(&c.reply)
                .unwrap()
                .unwrap()
                .spaces
        })
        .filter_map(|u| model::usage_kind(&(&u).into(), None).map(str::to_owned))
        .collect();
    assert!(
        kinds.contains("journal") && kinds.contains("account"),
        "{kinds:?}"
    );
    // What the account holds of steps 5 to 7 stands in for the notes.
    let status = captured("status")
        .find_map(|c| {
            iface::typed::read_reply::<iface::StatusArgs>(&c.reply)
                .ok()
                .and_then(Result::ok)
        })
        .unwrap();
    let mut held = 0;
    for c in captured("recover").filter(|c| ok(c)) {
        let r = iface::typed::read_reply::<iface::RecoverArgs>(&c.reply)
            .unwrap()
            .unwrap();
        if r.set_aside.is_none() {
            continue;
        }
        let seen = crate::steps::Seen::of(Some(&r), &status, &[]);
        let n = crate::steps::held(&crate::steps::Notes::default(), &seen);
        let want: Vec<u8> = r.set_aside.iter().flatten().map(|x| *x as u8).collect();
        assert_eq!(n.aside, want, "{}", c.at);
        held += 1;
    }
    assert!(held > 0);
    let steps: Vec<iface::RecoverStepsReply> = captured("recover-steps")
        .filter_map(|c| {
            iface::typed::read_reply::<iface::RecoverStepsArgs>(&c.reply)
                .unwrap()
                .ok()
        })
        .collect();
    assert!(steps
        .iter()
        .any(|s| !s.no_longer_had.is_empty() && !s.still_had.is_empty()));
}

/// This round's fields from what real services sent
/// (`states-eea0225-2026-12-17.txt`): any recovery of the person's that
/// their guardians endorsed, shown on their own device with Object (D292);
/// a group's owner asking a member to take it on, as each of the two sees
/// it (D293); what a fresh start carried of a removed device's, said with
/// the removal and offered for deletion (D295); and the review naming the
/// contact whose conversation it leads to (D300).
#[test]
fn handing_on_alerts_and_carried_work_are_said_from_what_services_send() {
    let ok = |c: &Captured| {
        Record::decode(&c.reply)
            .unwrap()
            .get(0)
            .and_then(Wire::as_uint)
            == Some(iface::status::OK)
    };
    let mut alerts = 0;
    for c in captured("guardians").filter(|c| ok(c)) {
        let r = iface::typed::read_reply::<iface::GuardiansArgs>(&c.reply)
            .unwrap()
            .unwrap();
        let shown = model::recovery_alerts(&r, 0, true);
        let pending = r
            .recoveries
            .iter()
            .filter(|x| x.pending == Some(true) && !x.in_effect)
            .count();
        // The changes another device of the person's made follow (D305).
        assert!(shown.len() >= pending, "{}", c.at);
        for a in &shown[..pending] {
            assert_eq!(a.lines[0], model::RECOVERY_ALERT, "{}", c.at);
        }
        alerts += pending;
    }
    // No capture asks the person's own device while a recovery of them is
    // pending (the capture's are of devices already lost, or not yet
    // endorsed by enough); scripts/guarding.py shows it.
    println!("recoveries pending, shown: {alerts}");
    let (mut asked, mut asking) = (0, 0);
    for c in captured("groups").filter(|c| ok(c)) {
        let r = iface::typed::read_reply::<iface::GroupsArgs>(&c.reply)
            .unwrap()
            .unwrap();
        for g in &r.groups {
            let conv = Conversation::from(g);
            if let Some(owner) = &g.take_on {
                assert!(
                    model::take_on_says(owner, &g.name).starts_with(&format!("{owner} wants")),
                    "{}",
                    c.at
                );
                asked += 1;
            }
            let pairs = model::asked_take_on(&conv);
            assert_eq!(
                pairs.len(),
                g.asked_take_on.as_ref().map_or(0, Vec::len),
                "{}",
                c.at
            );
            assert_eq!(
                g.asked_take_on.as_ref().map(Vec::len),
                g.asked_take_on_ids.as_ref().map(Vec::len),
                "{}",
                c.at
            );
            for (_, id) in &pairs {
                assert!(model::was_asked_take_on(&conv, id));
            }
            asking += pairs.len();
        }
    }
    assert!(asked > 0 && asking > 0, "{asked} {asking}");
    let mut carried = 0;
    for c in captured("remove-device").filter(|c| ok(c)) {
        let r = iface::typed::read_reply::<iface::RemoveDeviceArgs>(&c.reply)
            .unwrap()
            .unwrap();
        let work = r.carried.clone().unwrap_or_default();
        let lines = model::carried_lines(&r.name, &work);
        assert!(
            lines
                .iter()
                .all(|l| model::removed_lines(&r, false, &[]).contains(l)),
            "{}",
            c.at
        );
        let messages: usize = work.iter().map(|w| w.messages.len()).sum();
        assert_eq!(
            crate::ui::carried_deletions(&work).len(),
            messages,
            "{}",
            c.at
        );
        carried += messages;
    }
    assert!(carried > 0);
    // Each contact a review names is one `contacts` lists, by the same
    // start of their identity, and the review leads to them.
    let known: BTreeSet<[u8; 8]> = captured("contacts")
        .filter(|c| ok(c))
        .flat_map(|c| {
            iface::typed::read_reply::<iface::ContactsArgs>(&c.reply)
                .unwrap()
                .unwrap()
                .contacts
        })
        .map(|x| x.identity)
        .collect();
    let mut led = 0;
    for c in captured("review").filter(|c| ok(c)) {
        let r = iface::typed::read_reply::<iface::ReviewArgs>(&c.reply)
            .unwrap()
            .unwrap();
        for s in &r.spaces {
            let Some(who) = s.who else {
                continue;
            };
            assert!(!s.group, "{}", c.at);
            assert!(known.contains(&who), "{}", c.at);
            let conv = Conversation {
                id: crate::records::ChatId::Person(who).key(),
                chat: crate::records::ChatId::Person(who),
                name: "someone else's name".into(),
                ..Conversation::default()
            };
            assert_eq!(
                model::review_chat(s, &Default::default(), std::slice::from_ref(&conv)),
                Some(conv.id.clone()),
                "{}",
                c.at
            );
            led += 1;
        }
    }
    assert!(led > 0);
}

/// D305 from what real services sent (`states-523e540-2026-12-18.txt`): a
/// change of guardians another device of the person's made is alerted,
/// with Object, where the service names that device, and on the device
/// that made it is not; a move that was a fresh start is said as one; a
/// removal's preview is said in the dialog that asks first, with what a
/// successor carried, and a preview of this device is refused; the
/// not-added note is put aside.
#[test]
fn a_changes_device_a_fresh_start_and_a_removal_previewed_are_said_from_what_services_send() {
    let ok = |c: &Captured| {
        Record::decode(&c.reply)
            .unwrap()
            .get(0)
            .and_then(Wire::as_uint)
            == Some(iface::status::OK)
    };
    let (mut named, mut unnamed) = (0, 0);
    for c in captured("guardians").filter(|c| ok(c)) {
        let r = iface::typed::read_reply::<iface::GuardiansArgs>(&c.reply)
            .unwrap()
            .unwrap();
        let alerts = model::recovery_alerts(&r, 0, true);
        let pending = r
            .recoveries
            .iter()
            .filter(|x| x.pending == Some(true) && !x.in_effect)
            .count();
        let from_others: Vec<&iface::GuardianChange> =
            r.changes.iter().filter(|x| x.device.is_some()).collect();
        assert_eq!(alerts.len(), pending + from_others.len(), "{}", c.at);
        for (a, x) in alerts[pending..].iter().zip(&from_others) {
            assert_eq!(
                a.lines[0],
                model::change_alert(x.device.as_deref().unwrap()),
                "{}",
                c.at
            );
            assert_eq!(a.object.is_some(), !x.objected, "{}", c.at);
        }
        named += from_others.len();
        unnamed += r.changes.len() - from_others.len();
    }
    assert!(named > 0 && unnamed > 0, "{named} {unnamed}");
    let mut fresh = 0;
    for c in captured("groups").filter(|c| ok(c)) {
        let r = iface::typed::read_reply::<iface::GroupsArgs>(&c.reply)
            .unwrap()
            .unwrap();
        for g in &r.groups {
            let conv = Conversation::from(g);
            let Some(m) = g.moved.as_ref().filter(|m| m.fresh == Some(true)) else {
                continue;
            };
            let by = m.by.clone().unwrap_or_default();
            if conv.confirm_move() {
                continue;
            }
            assert_eq!(
                conv.moved_line(),
                Some(format!(
                    "{} started {} fresh. {}",
                    if by.is_empty() { "Its owner" } else { &by },
                    g.name,
                    model::FRESH_LEFT
                )),
                "{}",
                c.at
            );
            fresh += 1;
        }
    }
    assert!(fresh > 0);
    let preview = |c: &Captured| {
        Record::decode(&c.message)
            .ok()
            .and_then(|m| m.get(4).and_then(Wire::as_bool))
            == Some(true)
    };
    let (mut shown, mut refused) = (0, 0);
    for c in captured("remove-device").filter(|c| preview(c)) {
        match iface::typed::read_reply::<iface::RemoveDeviceArgs>(&c.reply).unwrap() {
            Ok(r) => {
                assert_eq!(r.dropped, 0, "{}", c.at);
                let body = model::remove_device_body(&r.name, Some(&r), &[]);
                let work = r.carried.clone().unwrap_or_default();
                for line in model::carried_lines(&r.name, &work) {
                    assert!(body.contains(&line), "{}", c.at);
                }
                shown += work.len();
            }
            Err(f) => {
                assert_eq!(f.status, iface::status::FAILED, "{}", c.at);
                refused += 1;
            }
        }
    }
    assert!(shown > 0 && refused > 0, "{shown} {refused}");
    assert!(captured("group-not-added-seen").any(ok));
}
