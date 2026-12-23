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
//!   requests still asked by name, at the place they are asked. A request
//!   names an id by its bytes ([`id`]).

use cardinal_interface as iface;
use iface::typed::Reference;

use crate::model::{self, Conversation};

/// Bytes in lower-case hex: the window's keys, and only those.
pub fn hex(b: &[u8]) -> String {
    iface::hex(b)
}

/// An id the service gave, as a request's `ref` names it: its bytes (a
/// group's, a member's, a contact's).
pub fn id(b: &[u8]) -> Reference {
    Reference::Id(b.to_vec())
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

    /// The person's id, for a person's conversation.
    pub fn person(&self) -> Option<[u8; 8]> {
        match self {
            ChatId::Person(id) => Some(*id),
            _ => None,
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
            waiting: r.waiting,
            said_no: r.said_no,
            ..model::Reach::default()
        }
    }
}

/// This person's own always-on devices of those the recovery sheet names:
/// not a contact's that stores for them, which says whose it is (`who`).
pub fn own_hosts(sheet: &iface::RecoverySheetReply) -> impl Iterator<Item = &iface::Host> {
    sheet.hosts.iter().filter(|h| h.who.is_none())
}

/// An always-on device of this person's, as the recovery sheet names it:
/// its key in hex, as this window notes the ones it has asked about on
/// disk, where text is all there is room for.
impl From<&iface::Host> for model::AlwaysOn {
    fn from(h: &iface::Host) -> Self {
        model::AlwaysOn {
            name: h.name.clone(),
            key: hex(&h.key),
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
            group: c.group,
            taken_out: c.taken_out.clone(),
            roles: roles(&c.roles),
            device: c.device.clone(),
            lost: c.lost == Some(true),
            fresh: c.fresh == Some(true),
            waits: c.waits == Some(true),
            handed_to: c.handed_to.clone(),
            to: c.to,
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
            group: c.group,
            to: c.to,
            fresh: c.fresh == Some(true),
            handed_to: c.handed_to.clone(),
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
            group: o.group,
            name: o.name.clone(),
            from: o.from.clone(),
            reach: (&o.reach).into(),
            members: o.members,
            for_call: o.for_call.unwrap_or(false),
            last_call: o.last_call.as_ref().map(Into::into),
            handed_on: o.handed_on.clone(),
            was: o.was,
        }
    }
}

impl From<&iface::FrozenMember> for model::FrozenShown {
    fn from(f: &iface::FrozenMember) -> Self {
        model::FrozenShown {
            id: f.id,
            name: f.name.clone(),
            owner: f.owner,
            added: f.added.clone(),
        }
    }
}

impl From<&iface::Rejoin> for model::Rejoin {
    fn from(r: &iface::Rejoin) -> Self {
        model::Rejoin {
            group: r.group,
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
            since: c.since,
            reach: (&c.reach).into(),
            reach_said: true,
            own: Some(c.own),
            suggested: c.suggested.clone(),
            picture: c.picture.clone(),
            untrusted: c.untrusted.clone(),
            // Which of the two, as `contacts` says it (D276).
            contested: c.contested == Some(true),
            is_frozen: c.frozen == Some(true),
            ..Conversation::default()
        }
    }
}

impl From<&iface::Group> for Conversation {
    /// A group's conversation, listed with the people's.
    fn from(g: &iface::Group) -> Self {
        Conversation {
            name: g.name.clone(),
            id: ChatId::Group(g.group).key(),
            chat: ChatId::Group(g.group),
            trusted: true,
            introductions: g.introductions,
            unread: g.unread,
            last: g.last.as_ref().map(Into::into),
            since: g.since,
            group: Some(g.group),
            members: g.members,
            admin: g.admin,
            introduce_unasked: g.introduce_unasked,
            reach: (&g.reach).into(),
            was: g.was,
            ended: g.ended.clone(),
            held_back: g.held_back,
            not_posted: g.not_posted,
            did_not_stand: g.did_not_stand.clone(),
            did_not_stand_changes: g.did_not_stand_changes.iter().map(Into::into).collect(),
            moved: g.moved.as_ref().map(Into::into),
            confirm: g.confirm.clone().unwrap_or_default(),
            to_confirm: g.to_confirm.iter().flatten().map(Into::into).collect(),
            role: g.role.as_ref().map(|r| r.to_string()),
            for_call: g.for_call.unwrap_or(false),
            last_call: g.last_call.as_ref().map(Into::into),
            frozen: g.frozen.iter().flatten().map(Into::into).collect(),
            refused: g.refused.unwrap_or(0),
            refused_added: g.refused_added,
            moved_by_frozen: g.moved_by_frozen == Some(true),
            carried_by: g.carried_by.clone(),
            suite: g.suite,
            move_to: g.move_to,
            take_on: g.take_on.clone(),
            asked_take_on: g.asked_take_on.clone().unwrap_or_default(),
            asked_take_on_ids: g.asked_take_on_ids.clone().unwrap_or_default(),
            not_added: g.not_added.clone().unwrap_or_default(),
            not_added_ids: g.not_added_ids.clone().unwrap_or_default(),
            ..Conversation::default()
        }
    }
}

impl From<&iface::Network> for model::Network {
    /// The network this device is on, as `status` says it.
    fn from(n: &iface::Network) -> Self {
        model::Network {
            known: n.known,
            router: n.router.clone(),
            name: n.name.clone(),
            answered: n.answered == Some(true),
            mine: n.mine,
            ask: n.ask,
            routers: n.routers,
        }
    }
}

impl From<&iface::Router> for model::Routers {
    /// Whether this person's devices ask routers, as `status` says it.
    fn from(r: &iface::Router) -> Self {
        model::Routers {
            on: r.on,
            this_device: r.this_device,
            everywhere: r.everywhere,
        }
    }
}

impl From<&iface::BluetoothShown> for model::Bluetooth {
    /// Bluetooth on this computer, as `status` says it.
    fn from(b: &iface::BluetoothShown) -> Self {
        model::Bluetooth {
            mode: b.mode.to_string(),
            on: b.on,
            available: b.available,
            why_not: b.why_not.clone(),
            error: b.error.clone(),
            too_old: b.too_old == Some(true),
        }
    }
}

impl From<&iface::BluetoothReply> for model::Bluetooth {
    /// Bluetooth on this computer, as its own request says it.
    fn from(b: &iface::BluetoothReply) -> Self {
        model::Bluetooth {
            mode: b.mode.to_string(),
            on: b.on,
            available: b.available,
            why_not: b.why_not.clone(),
            error: b.error.clone(),
            too_old: b.too_old == Some(true),
        }
    }
}

impl From<&iface::SpaceUsage> for model::SpaceUsage {
    fn from(u: &iface::SpaceUsage) -> Self {
        model::SpaceUsage {
            space: u.space,
            name: u.name.clone(),
            live_bytes: u.live_bytes,
            history_bytes: u.history_bytes,
            log_bytes: u.log_bytes,
            full: u.full,
            retention: u.retention.to_string(),
            history_days: u.history_days,
            kind: u.kind.as_ref().map(|k| k.to_string()),
        }
    }
}

impl From<&iface::Hostable> for model::Hostable {
    fn from(h: &iface::Hostable) -> Self {
        model::Hostable {
            name: h.name.clone(),
            outside: h.outside,
            sees: h.sees.to_string(),
            services: h.services.iter().map(|s| s.to_string()).collect(),
        }
    }
}

/// A hosting, as the window holds it: whom with, the message it comes
/// after and whose end it was, in hex, as the window's keys for a person
/// and the host cards it keeps on disk name them, where text is all there
/// is room for.
impl From<&iface::Hosting> for model::Hosting {
    fn from(h: &iface::Hosting) -> Self {
        model::Hosting {
            accepted: h.accepted,
            devices: h.devices.clone(),
            ended: h.ended,
            envelopes: h.envelopes,
            mine: h.mine,
            name: h.name.clone(),
            relay_bytes: h.relay_bytes,
            sees: h.sees.to_string(),
            waiting: h.waiting,
            who: hex(&h.who),
            serving: h.serving.iter().map(Into::into).collect(),
            offered_at: h.offered_at,
            accepted_at: h.accepted_at,
            ended_at: h.ended_at,
            after: h.after.map(|a| hex(&a)),
            ended_by: h.ended_by.map(|b| hex(&b)),
            declined: h.declined,
        }
    }
}

impl From<&iface::HostingReply> for model::HostingList {
    fn from(r: &iface::HostingReply) -> Self {
        model::HostingList {
            can: r.can.clone(),
            devices: r.devices.iter().map(Into::into).collect(),
            hosting: r.hosting.iter().map(Into::into).collect(),
            why_not: r.why_not.as_ref().map(|w| w.to_string()),
        }
    }
}

/// An id the window holds as hex, where it is the window's key for whom it
/// names (a host card's, a device's), as a request names it: its bytes
/// where it is an id's length (8, 16 or 32 bytes), as the way by name sent
/// it, and otherwise the text it is.
pub fn held(key: &str) -> Reference {
    match iface::unhex(key) {
        Some(b) if [8, 16, 32].contains(&b.len()) => Reference::Id(b),
        _ => Reference::Typed(key.to_owned()),
    }
}

/// The first eight bytes of a voice, as a frame's `from` names one.
pub fn voice(v: &[u8]) -> Option<[u8; 8]> {
    v.try_into().ok()
}

/// For the tests: typed records as a test begins them, made with `new!`
/// (each field it always has named), the rest set after it by name.
#[cfg(test)]
pub mod test {
    use cardinal_interface::{self as iface, new};

    /// A call between two, live, of nobody in particular.
    pub fn call() -> iface::Call {
        new!(iface::Call {
            id: [0; 16],
            name: String::new(),
            state: "live".into(),
            who: [0; 8]
        })
    }

    /// How call `id` ended.
    pub fn ended(id: [u8; 16], how: &'static str) -> iface::CallEnded {
        new!(iface::CallEnded {
            how: how.into(),
            id,
            name: String::new(),
            who: [0; 8]
        })
    }

    /// A message with nothing in it, not this person's.
    pub fn message() -> iface::Message {
        new!(iface::Message {
            attachments: Vec::new(),
            edited: false,
            id: [0; 16],
            mine: false,
            reactions: Vec::new(),
            text: String::new()
        })
    }

    /// A file of a folder, with no name.
    pub fn file() -> iface::File {
        new!(iface::File {
            folder: false,
            name: String::new()
        })
    }

    /// One who is in a group, by what a test says of them.
    pub fn member(id: [u8; 8], name: &str) -> iface::Member {
        new!(iface::Member {
            contact: false,
            id,
            introduce: false,
            left: false,
            name: name.into(),
            role: "member".into(),
            you: false
        })
    }

    /// One on a call, by one byte of their voice and identity.
    pub fn voice(v: u8, name: &str) -> iface::Voice {
        new!(iface::Voice {
            contact: false,
            identity: [v; 8],
            name: name.into(),
            voice: [v; 8],
            you: false,
            camera: false
        })
    }

    /// An attachment, by its name and media type.
    pub fn attachment(name: &str, kind: &str) -> iface::Attachment {
        new!(iface::Attachment {
            name: name.into(),
            r#type: kind.into()
        })
    }

    /// An id of `n` bytes, each `b`, in hex, as the window keys one.
    pub fn id(b: u8, n: usize) -> String {
        hex::encode(vec![b; n])
    }
}
