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
use crate::notify::{self, Ring};
use crate::named;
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
        Option::<String>::deserialize(d)?.map(|s| bytes(&s)).transpose()
    }

    pub fn list<'de, D: Deserializer<'de>, const N: usize>(d: D) -> Result<Vec<[u8; N]>, D::Error> {
        Vec::<String>::deserialize(d)?.iter().map(|s| bytes(s)).collect()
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
    pub fn find_call_group(groups: &[(Conversation, Vec<Member>)], wanted: &[String]) -> Option<String> {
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
    }

    impl Introduction {
        pub fn line(&self) -> String {
            if self.kind == "meet" {
                format!("{} would like you to meet {}.", self.from, self.name)
            } else {
                format!("{} introduced you to {}, who said yes.", self.from, self.name)
            }
        }

        pub fn yes(&self) -> &'static str {
            if self.kind == "meet" {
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
        any.then(|| format!("This device keeps in touch with {name}'s, so that news reaches you both."))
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


    pub fn not_saved_line(status: &Value) -> Option<String> {
        let all = status["not_saved"].as_u64().unwrap_or(0);
        let undone = status["not_saved_undone"].as_u64().unwrap_or(0).min(all);
        let kept = match all - undone {
            0 => None,
            1 => Some(
                "1 change in your Cardinal folder could not be saved. It is still on this device."
                    .to_owned(),
            ),
            n => Some(format!(
                "{n} changes in your Cardinal folder could not be saved. They are still on this \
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

    pub fn copies_line(status: &Value) -> String {
        let c = &status["copies"];
        match c["count"].as_u64() {
            Some(0) | None => "No copies of your files have been checked yet".to_owned(),
            Some(1) => "Your files older than an hour are on one device".to_owned(),
            Some(n) => format!("Your files older than an hour are on {n} devices"),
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
}

/// The old way's folder entry, for the benchmark.
pub use old::FileEntry as OldFileEntry;

/// One reply captured from a real service: where it was kept, the request
/// it answers, and its bytes.
pub struct Captured {
    pub at: String,
    pub request: String,
    pub reply: Vec<u8>,
}

/// The first piece's captures, each the one reply in its file: the files
/// of each request.
const BINS: &[(&str, &[&str])] = &[
    ("hello", &["hello"]),
    ("conversations", &["conversations"]),
    ("groups", &["groups", "groups-offered", "groups-after-call"]),
    ("contacts", &["contacts", "contacts-ben"]),
    ("messages", &["messages", "messages-page", "messages-group", "messages-none"]),
    (
        "call",
        &[
            "call-none", "call-calling", "call-ringing", "call-live", "call-live-ben",
            "call-ended", "call-ended-ben", "call-group-calling", "call-group-ringing",
            "call-group-live", "call-group-cy", "call-group-ended",
        ],
    ),
    ("files", &["files-top", "files-people", "files-groups", "files-ben"]),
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
                all.push(Captured { at: format!("{f}.bin"), request: (*request).into(), reply });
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
                let (Some(request), Some(_), Some(reply), None) =
                    (parts.next(), parts.next(), parts.next(), parts.next())
                else {
                    panic!("{name}:{}: not a request, its message and the reply", i + 1);
                };
                let reply = hex::decode(reply).unwrap_or_else(|e| panic!("{name}:{}: {e}", i + 1));
                all.push(Captured { at: format!("{name}:{}", i + 1), request: request.into(), reply });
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
        let mut old: Vec<Conversation> = api::from_value(v["conversations"].clone()).unwrap();
        for (c, raw) in old.iter_mut().zip(v["conversations"].as_array().unwrap()) {
            c.reach_said = raw.get("reach").is_some_and(Value::is_object);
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
        seen.2 += reply.groups.iter().filter(|g| g.last_call.is_some()).count();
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
        assert_eq!(old, new, "{}", c.at);
        // Where the next page begins, back from the newest.
        assert_eq!(v["more"].as_bool(), Some(reply.more), "{}", c.at);
        assert_eq!(v["next"].as_str(), reply.next.map(|n| hex(&n)).as_deref(), "{}", c.at);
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

fn call_typed(call: Option<&iface::Call>, members: &[iface::Member]) -> Option<CallShown> {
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
        let admins = reply.call.as_ref().and_then(|c| c.admins.clone()).unwrap_or_default();
        // A call's members never say how they are reached, nor that they
        // were taken out: `group-members` does (node 4320b4e).
        let caller = reply.call.as_ref().and_then(|c| c.caller.clone());
        for m in admins.iter().chain(caller.iter()) {
            assert!(m.reach.is_none() && m.reaches_you.is_none() && m.through.is_none(), "{}", c.at);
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
    type Entry = (String, bool, Option<u64>, Option<u64>, bool, Option<String>, Option<String>, Option<String>);
    both_ways::<iface::FilesArgs>(|c, v, reply| {
        let old: Vec<old::FileEntry> = api::from_value(v["files"].clone()).unwrap();
        let old: Vec<Entry> = old
            .into_iter()
            .map(|e| (e.name, e.folder, e.size, e.time, e.category, e.who, e.group, e.added_by))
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
                ..iface::new!(iface::File { folder: *folder, name: name.clone() })
            })
            .collect();
        let names = |entries: &[model::FileEntry], sort, search| -> Vec<String> {
            model::shown_files(entries, sort, search).into_iter().map(|f| f.name).collect()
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
        assert_eq!(by_old.heading(path), place.heading(path), "{}", c.at);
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
        assert_eq!(v["identity"].as_str(), st.identity.map(|i| hex(&i)).as_deref(), "{at}");
        assert_eq!(v["identity"].is_null(), st.identity.is_none(), "{at}");
        let sync = model::sync_line(st.progress.files_pending, st.pending_changes);
        assert_eq!(old::sync_line(v), sync, "{at}");
        let not_saved = model::not_saved_line(st.not_saved, st.not_saved_undone);
        assert_eq!(old::not_saved_line(v), not_saved, "{at}");
        assert_eq!(old::copies_line(v), model::copies_line(st.copies.as_ref()), "{at}");
        assert_eq!(old::holder_lines(v), model::holder_lines(st.copies.as_ref()), "{at}");
        let old_devices: Vec<model::DeviceShown> =
            v["devices"].as_array().into_iter().flatten().map(old::device_shown).collect();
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
        assert_eq!((b.line(), b.nearby(), b.closed_too()), (typed_b.line(), typed_b.nearby(), typed_b.closed_too()));
        assert_eq!(v["mounted"].as_str(), st.mounted.as_deref(), "{at}");
        assert_eq!(v["retention"].as_str().unwrap_or_default(), st.retention, "{at}");
        assert_eq!(v["name"].as_str().unwrap_or_default(), st.name, "{at}");
        assert_eq!(v["conditions"]["metered"] == true, st.conditions.metered, "{at}");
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
                (m.id, m.name, m.picture, m.shown, m.you, m.contact, m.role, m.left, m.taken_out,
                 m.introduce, words)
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
        assert_eq!(old::taken_out_members_line(&old), model::taken_out_members_line(new), "{}", c.at);
        assert_eq!(old::no_route_line("Choir", &old), model::no_route_line("Choir", new), "{}", c.at);
        assert_eq!(old::others_in(&old), model::others_in(new), "{}", c.at);
        // The group made for a call of exactly the others, found both ways.
        let as_call = Conversation {
            for_call: true,
            group: Some(reply.group),
            id: ChatId::Group(reply.group).key(),
            ..Conversation::default()
        };
        let wanted_old: Vec<String> =
            old.iter().filter(|m| !m.you && !m.left && !m.taken_out).map(|m| m.id.clone()).collect();
        let wanted_new: Vec<[u8; 8]> =
            new.iter().filter(|m| !m.you && model::still_in(m)).map(|m| m.id).collect();
        assert_eq!(
            old::find_call_group(&[(as_call.clone(), old.clone())], &wanted_old),
            model::find_call_group(&[(as_call, new.clone())], &wanted_new).map(|g| ChatId::Group(g).key()),
            "{}",
            c.at
        );
        assert_eq!(v["group"].as_str(), Some(&*hex(&reply.group)), "{}", c.at);
        assert_eq!(v["next"].as_u64(), reply.next, "{}", c.at);
        seen[0] += new.len();
        seen[1] += new.iter().filter(|m| m.left).count();
        seen[2] += new.iter().filter(|m| model::reach_words(m).is_some()).count();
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
        let id: [u8; 8] = hex::decode(m["id"].as_str().unwrap()).unwrap().try_into().unwrap();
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
            relayed_for: vec![iface::RelayedFor { a: "Kids".into(), a_id: [1; 8], b: "Claude".into(), b_id: [2; 8] }],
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
        let typed: Vec<(String, String)> =
            new.introductions(&[t1, t2]).iter().map(|(a, b)| (hex(a), hex(b))).collect();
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
        assert_eq!(v["group"].as_str().map(str::to_owned), r.group.map(|g| hex(&g)), "{}", c.at);
        joined += usize::from(r.group.is_some());
    });
    assert!(joined > 0);
    let (_, refused) = both_ways::<iface::GroupReachArgs>(|c, v, r| {
        assert_eq!(v["waiting"] == true, r.waiting == Some(true), "{}", c.at);
    });
    assert!(refused > 0, "sharing with no always-on device is refused");
    both_ways::<iface::GroupLeaveArgs>(|c, v, r| {
        let made: Vec<String> = api::from_value(v["admins"].clone()).unwrap_or_default();
        assert_eq!(model::admins_made_line(&made), model::admins_made_line(&r.admins), "{}", c.at);
    });
    both_ways::<iface::GroupRejoinArgs>(|c, v, r| {
        assert_eq!(v["name"].as_str(), Some(&*r.name), "{}", c.at);
    });
    let mut said = (0, 0);
    both_ways::<iface::ContactArgs>(|c, v, r| {
        let named = (v["named"].as_str().unwrap_or_default(), r.named.as_deref().unwrap_or_default());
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
        assert_eq!(old::still_sees("Bo", &old), model::still_sees("Bo", &new), "{}", c.at);
        let groups: Vec<String> = new.iter().map(|g| hex(&g.group)).collect();
        assert_eq!(old.iter().map(|g| g.group.clone()).collect::<Vec<_>>(), groups, "{}", c.at);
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
        let old: Vec<model::FileVersion> = api::from_value::<Vec<old::FileVersion>>(v["versions"].clone())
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
        assert_eq!(v["conflicts"].as_array().map_or(0, Vec::len), r.conflicts.len(), "{}", c.at);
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
        assert_eq!(model::undeleted_note("list.txt", at), model::undeleted_note("list.txt", &r.path), "{}", c.at);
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
        assert_eq!(old::neighbour_line(v, "Ana"), model::neighbour_line(&r.devices, "Ana"), "{}", c.at);
        assert_eq!(v["next"].as_u64(), r.next, "{}", c.at);
        seen[0] += r.devices.iter().filter(|d| d.online).count();
        seen[1] += r.devices.iter().filter(|d| d.path.is_some()).count();
        seen[2] += usize::from(r.devices.iter().any(|d| d.neighbour));
        seen[3] += usize::from(new.starts_with("Not") || new.starts_with("Last") || new.starts_with("Looking"));
    });
    assert!(seen.iter().all(|n| *n > 0), "{seen:?}");
}

/// The introductions waiting for this person, as what waits shows them.
#[test]
fn introductions_show_the_same() {
    type Shown = (String, String, &'static str, Option<String>, Option<String>);
    let mut seen = 0;
    both_ways::<iface::IntroductionsArgs>(|c, v, r| {
        let old: Vec<old::Introduction> = api::from_value(v["introductions"].clone()).unwrap_or_default();
        let old: Vec<Shown> =
            old.iter().map(|i| (i.id.clone(), i.line(), i.yes(), i.note.clone(), i.group.clone())).collect();
        let new: Vec<Shown> = r
            .introductions
            .iter()
            .map(|i| {
                (hex(&i.id), model::introduction_line(i), model::introduction_yes(i), i.note.clone(), i.group.clone())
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
    both_ways::<iface::HelloArgs>(|c, v, h| {
        assert_eq!(v["api"].as_u64(), Some(h.api), "{}", c.at);
        assert_eq!(v["version"].as_str(), Some(&*h.version), "{}", c.at);
        assert!(crate::service::fits(Some(h.api)), "{}", c.at);
        assert!(iface::new_enough(&h.version), "{}: {}", c.at, h.version);
    });
    both_ways::<iface::SayArgs>(|c, v, said| {
        assert_eq!(v["reachable"].as_bool(), said.reachable, "{}", c.at);
    });
    both_ways::<iface::MarkReadArgs>(|c, v, m| {
        assert_eq!((v["kept"].as_bool(), v["marked"].as_bool()), (Some(m.kept), Some(m.marked)));
        assert_eq!(v["why"].as_str(), m.why.as_deref(), "{}", c.at);
    });
    let say = captured("say").find(|c| c.at == "say-refused.bin").unwrap();
    let new = iface::typed::read_reply::<iface::SayArgs>(&say.reply).unwrap().unwrap_err();
    assert_eq!(new.why, "no contact called \"Nobody\"");
}

/// The requests the window reads typed: every optional field of their
/// replies, and of the records in them, is to be seen present in some
/// reply captured from a real service (`scripts/capture_states.py` brings
/// about the states that have them), so that each is read both ways
/// present as well as absent.
const READ_TYPED: &[&str] = &[
    "hello", "conversations", "contacts", "groups", "messages", "say", "mark-read", "call",
    "call-start", "call-answer", "call-end", "files", "watch", "call-media", "status",
    "group-members", "group-leaving", "group-create", "group-join", "group-decline",
    "group-reach", "group-add", "group-set", "group-role", "group-remove", "group-connect",
    "group-moved-seen", "group-post-again", "group-confirm-move", "group-leave", "group-rejoin",
    "introduce", "contact", "react", "edit-message", "delete-message", "save-attachment",
    "contact-status", "introductions", "introduction-accept", "introduction-decline",
    "history", "conflicts", "deleted", "move", "mkdir", "remove", "put", "copy", "save",
    "restore", "undelete", "share",
];

/// Optional fields no real service sends in what [`READ_TYPED`] asks, with
/// why: each is still checked to be absent from every reply captured, so
/// that this list says what services do.
const NEVER_SENT: &[(&str, &str)] = &[
    (
        "group reach.named",
        "declared, but the service never sets it (node 4320b4e, groups.rs `telling_of`)",
    ),
    (
        "contact reply.category",
        "said only of a contact's category set (`contact`'s `category`), which the window never sets",
    ),
    (
        "group-reach reply.taken_out",
        "said only of one host taken out of a group by name (`group-reach`'s `host`), which the \
         window never asks",
    ),
];

/// Optional fields of what [`READ_TYPED`] asks that services do send, in
/// states no capture here brings about, with why: each is still checked to
/// be absent from every reply captured, so that one captured is moved off
/// this list.
const NOT_CAPTURED: &[(&str, &str)] = &[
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
    (
        "reach seen.device",
        "a host in a contact's reach node that is one of their own devices; the captures' have none",
    ),
    ("bluetooth.psm", "the channel a radio listens on; no capture opens a radio"),
    ("device.redial_s", "a device dialled again after it could not be reached, for a while"),
    ("device.through", "a device reached through a host's relay; the captures' meet directly"),
    ("inspection.until", "inspection switched on for a time; the window neither turns it on nor reads it"),
    ("old versions.at", "old versions of files kept on this device alone after a cleanup"),
    ("old versions.bytes", "the same"),
    ("old versions.only_here", "the same"),
    ("old versions.unchecked", "the same"),
    ("pairing.admin", "the device joining, as the other shows it while they pair; too quick to catch"),
    ("pairing.error", "a pairing that failed part of the way"),
    ("pairing.power", "as pairing.admin"),
    ("progress.last_error", "a fetch that failed"),
    ("redial.sparing", "a device that does not help (on battery or metered), sparing its redials"),
    ("router.external", "a router that maps a port; the captures' router is on loopback, where none answers"),
    ("router.protocol", "the same"),
    ("router.seconds_left", "the same"),
    ("status reply.mount_unavailable", "a folder that cannot be mounted (no FUSE)"),
    ("status reply.moved_from", "a service that moved off a port another program took"),
    ("unreadable.version", "the version an unreadable device says, which v0.1.18 does not say"),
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
    let list = |r: &Record, k| r.get(k).and_then(Wire::as_list).unwrap_or_default().to_vec();
    let text = |r: &Record, k| r.get(k).and_then(Wire::as_text).unwrap_or_default().to_owned();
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
                let (name, fs) = if k == 5 { (text(r, 2), list(r, 1)) } else { (text(r, 5), list(r, 8)) };
                (name, fields(&fs))
            })
            .collect()
    };
    Export { records: named(5), replies: named(6) }
}

impl Export {
    fn record(&self, name: &str) -> &[ExportField] {
        &self.records.iter().find(|r| r.0 == name).unwrap().1
    }

    /// Every optional field held in `fields` (of `owner`), and in the
    /// records they hold, as `owner.field`.
    fn optional(&self, owner: &str, fields: &[ExportField], out: &mut BTreeSet<String>, held: &mut Vec<String>) {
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
    fn present(&self, owner: &str, fields: &[ExportField], rec: &Record, out: &mut BTreeSet<String>) {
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
    let listed = |f: &str| NEVER_SENT.iter().chain(NOT_CAPTURED).any(|n| n.0 == f);
    let never: Vec<&String> = optional.iter().filter(|f| !present.contains(*f) && !listed(f)).collect();
    assert!(never.is_empty(), "optional fields never seen present: {never:?}");
    for (f, why) in NEVER_SENT.iter().chain(NOT_CAPTURED) {
        assert!(optional.contains(*f), "{f} is no optional field of what is read typed");
        assert!(!present.contains(*f), "{f} is in a captured reply after all ({why})");
    }
}
