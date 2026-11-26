//! The service's typed records (`cardinal-interface`), as the window holds
//! them: the pattern every request follows as it leaves the tree of names
//! (`api::Value`) behind. See TYPED.md for the whole of it.
//!
//! - A request is asked with its own arguments' type, `FilesArgs { path:
//!   Some(..), ..FilesArgs::new() }`, through `service::asked`, and its reply
//!   read as its own type, every page joined.
//! - A record the window shows as it comes is held as the crate's own type
//!   (a message, a file, a call), with its ids as bytes and its fields that
//!   a service may leave out as `Option`, read where they are used.
//! - Where the window makes one thing of several records (a person's
//!   conversation and a group's are one list), it keeps its own small type,
//!   filled here from theirs, field by field.
//! - Text is made from an id only where text is all there is room for: the
//!   window's own keys for a conversation (`ChatId::key`), which go into a
//!   widget's name, an action's target, a notification and the cache's
//!   folders; a colour picked from it; and, until each is typed, the
//!   requests still asked by name, at the place they are asked.

use cardinal_interface as iface;
use iface::typed::Reference;

use crate::model::{self, Conversation};

/// Bytes in lower-case hex: the window's keys, and only those.
pub fn hex(b: &[u8]) -> String {
    iface::hex(b)
}

/// An id the window still holds as hex, from a reply not yet typed (a
/// group's from `group-create`, a member's from `group-members`), as a
/// typed request's `ref`: as the bytes it is when it is an id's length, and
/// otherwise as the text it is, exactly as the way by name sends it
/// (`api::id`). It goes when the reply it came from is typed.
pub fn id_ref(held: &str) -> Reference {
    match iface::unhex(held) {
        Some(b) if [8, 16, 32].contains(&b.len()) => Reference::Id(b),
        _ => Reference::Typed(held.to_owned()),
    }
}

/// Whose a conversation is, by the id the service gave it: a person's (the
/// first eight bytes of their identity, as the service gives them) or a
/// group's. What a request about it names, as bytes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ChatId {
    /// None yet: a conversation not listed by the service.
    #[default]
    None,
    Person([u8; 8]),
    Group([u8; 32]),
}

impl ChatId {
    /// The window's key for it, as GTK and the disk carry it: the person's
    /// id in hex, or `g:` and the group's.
    pub fn key(&self) -> String {
        match self {
            ChatId::None => String::new(),
            ChatId::Person(id) => hex(id),
            ChatId::Group(g) => format!("{}{}", model::GROUP_ID, hex(g)),
        }
    }

    /// The conversation a key names, where it came back as text from where
    /// GTK carried it (a notification's button). Nothing else is read so.
    pub fn of_key(key: &str) -> ChatId {
        let bytes = |h: &str| iface::unhex(h);
        match key.strip_prefix(model::GROUP_ID) {
            Some(g) => bytes(g)
                .and_then(|b| b.try_into().ok())
                .map_or(ChatId::None, ChatId::Group),
            None => bytes(key)
                .and_then(|b| b.try_into().ok())
                .map_or(ChatId::None, ChatId::Person),
        }
    }

    /// A request's `who`, for a person's conversation.
    pub fn who(&self) -> Option<Reference> {
        match self {
            ChatId::Person(id) => Some(Reference::Id(id.to_vec())),
            _ => None,
        }
    }

    /// A request's `group`, for a group's.
    pub fn group(&self) -> Option<Reference> {
        match self {
            ChatId::Group(g) => Some(Reference::Id(g.to_vec())),
            _ => None,
        }
    }
}

impl From<&iface::Last> for model::Last {
    fn from(l: &iface::Last) -> Self {
        model::Last {
            mine: l.mine,
            text: l.text.clone(),
            time: l.time,
            from: l.from.clone(),
        }
    }
}

impl From<&iface::ContactReach> for model::Reach {
    fn from(r: &iface::ContactReach) -> Self {
        model::Reach {
            shared: r.shared,
            waiting: r.waiting,
            said_no: r.said_no,
            named: r.named.clone(),
            ..model::Reach::default()
        }
    }
}

impl From<&iface::GroupReach> for model::Reach {
    fn from(r: &iface::GroupReach) -> Self {
        model::Reach {
            shared: r.shared,
            ask: r.ask,
            who: r.who.clone(),
            what: r.what.clone(),
            added: r.added.clone(),
            public: r.public,
            waiting: r.waiting,
            said_no: r.said_no,
            named: r.named.clone().unwrap_or_default(),
        }
    }
}

impl From<&iface::RoleChange> for model::RoleChange {
    fn from(r: &iface::RoleChange) -> Self {
        model::RoleChange {
            name: r.name.clone(),
            from: r.from.to_string(),
            to: r.to.to_string(),
        }
    }
}

fn roles(r: &[iface::RoleChange]) -> Vec<model::RoleChange> {
    r.iter().map(Into::into).collect()
}

impl From<&iface::GroupChange> for model::Change {
    fn from(c: &iface::GroupChange) -> Self {
        model::Change {
            group: c.group.as_ref().map(|g| hex(g)).unwrap_or_default(),
            taken_out: c.taken_out.clone(),
            roles: roles(&c.roles),
        }
    }
}

impl From<&iface::GroupChange> for model::Moved {
    fn from(c: &iface::GroupChange) -> Self {
        model::Moved {
            by: c.by.clone().unwrap_or_default(),
            at: c.at,
            seen: c.seen,
            taken_out: c.taken_out.clone(),
            roles: roles(&c.roles),
            device: c.device.clone(),
            group: c.group.as_ref().map(|g| hex(g)),
            to: c.to.as_ref().map(|g| hex(g)),
        }
    }
}

impl From<&iface::CallEnded> for model::CallEnded {
    fn from(e: &iface::CallEnded) -> Self {
        model::CallEnded {
            id: hex(&e.id),
            how: e.how.to_string(),
            at: e.at,
        }
    }
}

impl From<&iface::Met> for model::Met {
    fn from(m: &iface::Met) -> Self {
        model::Met {
            how: m.how.to_string(),
            by: m.by.clone(),
            group: m.group.clone(),
        }
    }
}

impl From<&iface::Offer> for model::Offer {
    fn from(o: &iface::Offer) -> Self {
        model::Offer {
            group: hex(&o.group),
            name: o.name.clone(),
            from: o.from.clone(),
            public: o.public,
            reach: (&o.reach).into(),
            members: o.members,
            for_call: o.for_call.unwrap_or(false),
            last_call: o.last_call.as_ref().map(Into::into),
        }
    }
}

impl From<&iface::Rejoin> for model::Rejoin {
    fn from(r: &iface::Rejoin) -> Self {
        model::Rejoin {
            group: hex(&r.group),
            name: r.name.clone(),
            members: r.members,
        }
    }
}

impl From<&iface::Place> for model::Place {
    fn from(p: &iface::Place) -> Self {
        model::Place {
            kind: p.kind.to_string(),
            who: p.who,
            group: p.group,
            name: p.name.clone(),
        }
    }
}

impl From<&iface::Conversation> for Conversation {
    /// A person's conversation.
    fn from(c: &iface::Conversation) -> Self {
        Conversation {
            name: c.name.clone(),
            id: hex(&c.id),
            chat: ChatId::Person(c.id),
            trusted: c.trusted,
            introductions: c.introductions,
            connected: c.connected,
            relayed: c.relayed,
            nearby: c.nearby,
            unread: c.unread,
            last: c.last.as_ref().map(Into::into),
            reach: (&c.reach).into(),
            reach_said: true,
            own: Some(c.own),
            suggested: c.suggested.clone(),
            picture: c.picture.clone(),
            ..Conversation::default()
        }
    }
}

impl From<&iface::Group> for Conversation {
    /// A group's conversation, listed with the people's.
    fn from(g: &iface::Group) -> Self {
        let group = hex(&g.group);
        Conversation {
            name: g.name.clone(),
            id: format!("{}{group}", model::GROUP_ID),
            chat: ChatId::Group(g.group),
            trusted: true,
            introductions: g.introductions,
            unread: g.unread,
            last: g.last.as_ref().map(Into::into),
            group: Some(group),
            members: g.members,
            admin: g.admin,
            public: g.public,
            reach: (&g.reach).into(),
            was: g.was.as_ref().map(|w| hex(w)),
            ended: g.ended.clone(),
            held_back: g.held_back,
            not_posted: g.not_posted,
            did_not_stand: g.did_not_stand.iter().map(|d| hex(d)).collect(),
            did_not_stand_changes: g.did_not_stand_changes.iter().map(Into::into).collect(),
            moved: g.moved.as_ref().map(Into::into),
            confirm: g.confirm.iter().flatten().map(|c| hex(c)).collect(),
            to_confirm: g.to_confirm.iter().flatten().map(Into::into).collect(),
            role: g.role.as_ref().map(|r| r.to_string()),
            for_call: g.for_call.unwrap_or(false),
            last_call: g.last_call.as_ref().map(Into::into),
            ..Conversation::default()
        }
    }
}

/// A frame of a call's media coming in (`call-media`), as the interface's
/// own record of its kind: key 0 says which. Read straight from the
/// message, its picture or sound taken without a copy.
#[derive(Debug, PartialEq)]
pub enum FrameIn {
    Audio(iface::AudioFrame),
    Other(iface::OtherFrame),
    Viewport(iface::ViewportFrame),
    Asked(iface::AskedFrame),
    Key(iface::KeyFrame),
    /// One this window has nothing to do with when it comes: a level or a
    /// camera, which only the window sends.
    Ignored,
}

/// A frame off the wire; `None` for one this window does not know, or
/// that is not what its kind says it is. A viewport's sides are each
/// between 1 and 65,535, or it is no viewport.
pub fn read_frame(msg: &[u8]) -> Option<FrameIn> {
    use cardinal_encoding::Record;
    use iface::typed::{At, Fields};
    let r = Record::decode(msg).ok()?;
    let n = r.get(0)?.as_uint()?;
    fn take<F: Fields>(r: Record, name: &str) -> Option<F> {
        F::take_fields(r, &At::Top(name)).ok()
    }
    Some(match n {
        iface::frame::AUDIO => FrameIn::Audio(take(r, "audio")?),
        iface::frame::OTHER => FrameIn::Other(take(r, "frame")?),
        iface::frame::VIEWPORT => {
            let v: iface::ViewportFrame = take(r, "viewport")?;
            let side = 1..=u64::from(u16::MAX);
            if !side.contains(&v.width) || !side.contains(&v.height) {
                return None;
            }
            FrameIn::Viewport(v)
        }
        iface::frame::ASKED => FrameIn::Asked(take(r, "asked")?),
        iface::frame::KEY => FrameIn::Key(take(r, "key")?),
        iface::frame::LEVEL | iface::frame::CAMERA => FrameIn::Ignored,
        _ => return None,
    })
}

/// The first eight bytes of a voice, as a frame's `from` names one.
pub fn voice(v: &[u8]) -> Option<[u8; 8]> {
    v.try_into().ok()
}

/// For the tests: typed records written as the tests wrote them by name.
#[cfg(test)]
pub mod test {
    use cardinal_interface as iface;
    use iface::typed::{At, Fields};

    use crate::api::{self, table, Value};
    use crate::named;

    /// A typed record from one written by name, through the tables by name
    /// (`api`): `base` gives what the record always has and a test leaves
    /// out.
    pub fn record<F: Fields>(rec: &table::Rec, base: Value, v: Value) -> F {
        let mut m = base.as_object().cloned().unwrap_or_default();
        m.extend(v.as_object().cloned().unwrap_or_default());
        let r = api::record_to_wire(rec.fields, &m, rec.name).unwrap();
        F::take_fields(r, &At::Top(rec.name)).unwrap()
    }

    /// A call, of what a test says of it; between two and live otherwise.
    pub fn call(v: Value) -> iface::Call {
        let base = named!({"id": "00".repeat(16), "name": "", "state": "live",
                           "who": "00".repeat(8)});
        record(&table::CALL, base, v)
    }

    /// How a call ended.
    pub fn ended(v: Value) -> iface::CallEnded {
        let base = named!({"id": "00".repeat(16), "name": "", "how": "missed",
                           "who": "00".repeat(8)});
        record(&table::CALL_ENDED, base, v)
    }

    /// A message.
    pub fn message(v: Value) -> iface::Message {
        let base = named!({"attachments": [], "edited": false, "id": "00".repeat(16),
                           "mine": false, "reactions": [], "text": ""});
        record(&table::MESSAGE, base, v)
    }

    /// An entry of a folder.
    pub fn file(v: Value) -> iface::File {
        record(&table::FILE, named!({"folder": false, "name": ""}), v)
    }

    /// An id of `n` bytes, each `b`, in hex, as a test writes one.
    pub fn id(b: u8, n: usize) -> String {
        hex::encode(vec![b; n])
    }
}
