//! What the service says, and the words for it. Words a person sees are kept
//! to `experience.md`: nothing here says host, key or session.

use gtk::glib;
use serde::Deserialize;

#[cfg(test)]
use crate::api;
use crate::records::ChatId;
use cardinal_interface as iface;

/// The last message in a conversation.
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
pub struct Last {
    pub mine: bool,
    pub text: String,
    pub time: Option<u64>,
    /// Who wrote it, in a group.
    #[serde(default)]
    pub from: Option<String>,
}

/// What a conversation was marked read at: its count of unread and its
/// last message, as the list said them.
#[derive(Clone, Debug, PartialEq)]
pub struct MarkedAt {
    pub unread: u64,
    pub last: Option<Last>,
}

impl MarkedAt {
    pub fn of(c: &Conversation) -> MarkedAt {
        MarkedAt {
            unread: c.unread,
            last: c.last.clone(),
        }
    }
}

/// Whether a conversation open in front is to be marked read: something in
/// it is unread, and it is not as it was when this window last marked it.
/// Marked once, it is not marked again for the same unread: a service that
/// goes on counting something unread after it was marked (as node 984613c
/// does in a group) would otherwise be asked again on every change, each
/// asking itself a change, and the window would redraw for ever.
pub fn mark_again(before: Option<&MarkedAt>, now: &MarkedAt) -> bool {
    now.unread > 0 && before != Some(now)
}

/// Whether two drawings of a group's members are of the same: the same
/// conversation, as open, with the same role for this person, and the same
/// members, in whatever order the service listed them.
pub fn same_people<M: PartialEq>(
    was: &(String, bool, String, Vec<M>),
    now: &(String, bool, String, Vec<M>),
) -> bool {
    (&was.0, was.1, &was.2) == (&now.0, now.1, &now.2)
        && was.3.len() == now.3.len()
        && was.3.iter().all(|m| now.3.contains(m))
        && now.3.iter().all(|m| was.3.contains(m))
}

/// One person this person talks to, or a group.
#[derive(Clone, Debug, Default, PartialEq)]
#[cfg_attr(test, derive(Deserialize), serde(default))]
pub struct Conversation {
    pub name: String,
    pub id: String,
    pub trusted: bool,
    pub introductions: bool,
    pub connected: bool,
    pub relayed: bool,
    /// Found on the local network: a session with one of their devices
    /// there, not a tag seen alone (`hosts.md#local-discovery`, D74).
    pub nearby: bool,
    pub unread: u64,
    pub last: Option<Last>,
    /// When they connected, or this person joined the group: one with
    /// nothing said in it is as new as that.
    pub since: Option<u64>,
    /// A group's id, for a group.
    #[cfg_attr(test, serde(deserialize_with = "crate::same_reading::ids::opt"))]
    pub group: Option<[u8; 32]>,
    pub members: u64,
    /// This person may change who is in it.
    pub admin: bool,
    /// For a group this person owns or looks after: whether their devices
    /// make the introductions people in it ask for without asking them
    /// (D167); none where the service does not say, to anyone else.
    pub introduce_unasked: Option<bool>,
    /// What a group's people are told of this person's always-on device;
    /// for a person, what they are told of this person's always-on
    /// devices (D75).
    pub reach: Reach,
    /// For a person: the service said what they are told of this person's
    /// always-on devices (`reach`), so that it can be shown.
    #[cfg_attr(test, serde(skip))]
    pub reach_said: bool,
    /// Whether `name` is this person's own for them; `false` where it is
    /// the name they suggest for themselves (no petname). A service that
    /// does not say is taken to mean their own.
    pub own: Option<bool>,
    /// The name they suggest for themselves, as last heard.
    pub suggested: Option<String>,
    /// The picture this person sees for them: a file on this computer.
    pub picture: Option<String>,
    /// For a person, from `contacts`: whether that is one this person chose
    /// for them; false where it is their own (D371).
    #[cfg_attr(test, serde(skip))]
    pub own_picture: Option<bool>,
    /// For a person, from `contacts`: whether they give one themselves,
    /// whichever is shown.
    #[cfg_attr(test, serde(skip))]
    pub their_picture: bool,
    /// For a person, from `contacts`: what this person calls them to
    /// others, Introduce as (D143).
    #[cfg_attr(test, serde(skip))]
    pub public_name: Option<String>,
    /// For a person, from `contacts`: the others remembered by a name that
    /// matches theirs (D141).
    #[cfg_attr(test, serde(skip))]
    pub same_name: Vec<iface::SameName>,
    /// For a group that moved on: the id it had before, as the service
    /// says it (`was`).
    #[cfg_attr(test, serde(deserialize_with = "crate::same_reading::ids::opt"))]
    pub was: Option<[u8; 32]>,
    /// For a group that ended here with nothing in its place: why, in the
    /// service's words. It is kept, to read.
    pub ended: Option<String>,
    /// How much of what this device wrote before the group moved on waits
    /// to be posted again, since someone is in it now who was not then.
    pub held_back: u64,
    /// How much of it was not posted again: this person's role there no
    /// longer allows it.
    pub not_posted: u64,
    /// Changes this person made to the group that did not stand, since
    /// another was made at the same time.
    #[cfg_attr(test, serde(deserialize_with = "crate::same_reading::ids::list"))]
    pub did_not_stand: Vec<[u8; 32]>,
    /// What each of those would have changed, where the service says.
    pub did_not_stand_changes: Vec<Change>,
    /// Who moved the group here and what that changed, until the person
    /// says they have seen it (`group-moved-seen`) or a week has gone.
    pub moved: Option<Moved>,
    /// While another of this person's devices moved the group and nothing
    /// of theirs keeps that move yet: the earlier groups it left, which the
    /// person's OK keeps (`group-confirm-move`).
    #[cfg_attr(test, serde(deserialize_with = "crate::same_reading::ids::list"))]
    pub confirm: Vec<[u8; 32]>,
    /// Each of those moves, nearest first: the group it left (`group`),
    /// the one it moved to (`to`), which device moved it and what it
    /// changed (`to_confirm`). The OK names exactly those shown.
    pub to_confirm: Vec<Moved>,
    /// This person's role in a group (`owner`, `admin`, `member`,
    /// `reader`), where the service says it.
    pub role: Option<String>,
    /// A group made for a call (D92): listed with calls, not with groups.
    pub for_call: bool,
    /// The last call in a group that ended on this device, and how; this
    /// device's own (D92).
    pub last_call: Option<CallEnded>,
    /// For a group made for a call, the name it was made with, as the
    /// service says it: `name` is then what this person calls its people.
    #[cfg_attr(test, serde(skip))]
    pub stored: Option<String>,
    /// Whose it is, by the id the service gave, as bytes: what a request
    /// about it names. `id` is the window's key for it, made from this.
    #[cfg_attr(test, serde(skip))]
    pub chat: ChatId,
    /// For a person this device knows to be contested or frozen: what the
    /// service says of it, in its words (`untrusted`).
    pub untrusted: Option<String>,
    /// For a person, from `contacts`: their identity is contested.
    #[cfg_attr(test, serde(skip))]
    pub contested: bool,
    /// For a person, from `contacts`: their identity is frozen.
    #[cfg_attr(test, serde(skip))]
    pub is_frozen: bool,
    /// For a person, from `contacts`: the device this person met them
    /// through was removed (D199).
    #[cfg_attr(test, serde(skip))]
    pub met_device_removed: bool,
    /// For a group: its members this device knows to be frozen.
    pub frozen: Vec<FrozenShown>,
    /// For a group: how many people this person refused are in it.
    pub refused: u64,
    /// For a group: when someone this person refused was last added, until
    /// they say they have seen it (`group-refused-seen`).
    pub refused_added: Option<u64>,
    /// For a group: it was moved here by an owner this device has since
    /// learned is frozen.
    pub moved_by_frozen: bool,
    /// For a group opened on a state this device could not check: who
    /// wrote it.
    pub carried_by: Option<String>,
    /// Its space suite, by the number of its document in `suites/`
    /// (D206): a group's from `groups`, a person's from `contacts`.
    pub suite: Option<u64>,
    /// The suite a move would go to, where the service says one is
    /// possible (`move_to`, D290): of a group, only for its owner.
    pub move_to: Option<u64>,
    /// For a group: its owner asks this person to take it on, by the
    /// owner's name, until they answer (D293, `take_on`).
    pub take_on: Option<String>,
    /// For a group this person owns: whom they asked to take it on who
    /// has not, by name, and by id beside (D293).
    pub asked_take_on: Vec<String>,
    #[cfg_attr(test, serde(deserialize_with = "crate::same_reading::ids::list"))]
    pub asked_take_on_ids: Vec<[u8; 8]>,
    /// For a group that moved on: whom this person added after the cut,
    /// whom it does not hold, by name, and by id beside (D295).
    pub not_added: Vec<String>,
    #[cfg_attr(test, serde(deserialize_with = "crate::same_reading::ids::list"))]
    pub not_added_ids: Vec<[u8; 8]>,
}

/// A call that ended on this device, as the service says it (*call
/// ended*): how, and when, in milliseconds.
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[serde(default)]
pub struct CallEnded {
    pub id: String,
    pub how: String,
    pub at: Option<u64>,
}

/// What moving a group on changed: who was taken out, and whose role
/// changed, by the names this person sees.
#[derive(Clone, Debug, Default, PartialEq)]
#[cfg_attr(test, derive(Deserialize), serde(default))]
pub struct Change {
    #[cfg_attr(test, serde(deserialize_with = "crate::same_reading::ids::opt"))]
    pub group: Option<[u8; 32]>,
    pub taken_out: Vec<String>,
    pub roles: Vec<RoleChange>,
    /// The person's device that made it, by name, where the service says.
    pub device: Option<String>,
    /// Of a change that did not stand: the device that made it was removed
    /// as lost or by a recovery, as the service says (D282).
    pub lost: bool,
    /// It was a fresh start (D294, D305).
    pub fresh: bool,
    /// Of a change that did not stand: it waits for the person's review,
    /// and was not undone (D334).
    pub waits: bool,
    /// Whom the group was handed on to, where it was (D334).
    pub handed_to: Option<String>,
    /// The group it moved to.
    #[cfg_attr(test, serde(deserialize_with = "crate::same_reading::ids::opt"))]
    pub to: Option<[u8; 32]>,
}

/// One member's role before and after.
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[serde(default)]
pub struct RoleChange {
    pub name: String,
    pub from: String,
    pub to: String,
}

/// Who moved a group on, when by their clock, and what it changed.
#[derive(Clone, Debug, Default, PartialEq)]
#[cfg_attr(test, derive(Deserialize), serde(default))]
pub struct Moved {
    pub by: String,
    pub at: Option<u64>,
    pub seen: Option<u64>,
    pub taken_out: Vec<String>,
    pub roles: Vec<RoleChange>,
    /// Which of this person's devices moved it, where one of theirs did.
    pub device: Option<String>,
    /// In a move awaiting the person's OK: the group it left.
    #[cfg_attr(test, serde(deserialize_with = "crate::same_reading::ids::opt"))]
    pub group: Option<[u8; 32]>,
    /// In a move awaiting the person's OK: the group it moved to.
    #[cfg_attr(test, serde(deserialize_with = "crate::same_reading::ids::opt"))]
    pub to: Option<[u8; 32]>,
    /// The move was a fresh start (D294, D305): what was deleted was left
    /// behind.
    pub fresh: bool,
    /// Whom the group was handed on to, where it was (D334).
    pub handed_to: Option<String>,
}

/// "Bo", "Bo and Cy", "Bo, Cy and Dee".
pub(crate) fn and_list(items: &[String]) -> String {
    match items {
        [] => String::new(),
        [one] => one.clone(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
    }
}

/// A name as it goes in the middle of a sentence: the service calls this
/// person "You".
fn named(name: &str) -> String {
    if name == "You" {
        "you".to_owned()
    } else {
        name.to_owned()
    }
}

/// What moving a group on did, each as done ("took Bo out of Choir") or
/// as doing ("taking Bo out of Choir").
fn changes(taken_out: &[String], roles: &[RoleChange], group: &str, doing: bool) -> Vec<String> {
    let (take, make) = if doing {
        ("taking", "making")
    } else {
        ("took", "made")
    };
    let mut out = Vec::new();
    if !taken_out.is_empty() {
        let who: Vec<String> = taken_out.iter().map(|n| named(n)).collect();
        out.push(format!("{take} {} out of {group}", and_list(&who)));
    }
    for r in roles {
        out.push(format!("{make} {} {}", named(&r.name), a_role(&r.to)));
    }
    out
}

/// What a device of the person's did to a group, each in words that follow
/// the device: "removed Cy from Garden club", "handed Choir to Bo". Empty
/// where the service says nothing of it but that the group moved on.
fn did_to(
    group: &str,
    taken_out: &[String],
    roles: &[(&str, &str)],
    handed_to: Option<&str>,
) -> Vec<String> {
    let mut did = Vec::new();
    if !taken_out.is_empty() {
        let who: Vec<String> = taken_out.iter().map(|n| named(n)).collect();
        did.push(format!("removed {} from {group}", and_list(&who)));
    }
    // Handed on, its owner's role changed with it: said once, as that.
    match handed_to.map(str::trim).filter(|h| !h.is_empty()) {
        Some(to) => did.push(format!("handed {group} to {}", named(to))),
        None => did.extend(
            roles
                .iter()
                .map(|(who, to)| format!("made {} {} in {group}", named(who), a_role(to))),
        ),
    }
    did
}

impl Change {
    /// [`did_to`] of this change, and what is said where the service says
    /// no more than that the group moved on.
    fn did(&self, group: &str) -> String {
        let roles: Vec<(&str, &str)> = self.roles.iter().map(|r| (&*r.name, &*r.to)).collect();
        let did = did_to(group, &self.taken_out, &roles, self.handed_to.as_deref());
        if !did.is_empty() {
            and_list(&did)
        } else if self.fresh {
            format!("started {}", fresh_name(group))
        } else {
            format!("moved {group} on")
        }
    }
}

/// Whose doing a lost device's is: "Your lost phone", or, where nothing
/// says which, one of them.
fn lost_device(device: Option<&str>) -> String {
    match device.map(str::trim).filter(|d| !d.is_empty()) {
        Some(d) => format!("Your lost {d}"),
        None => "One of your lost devices".to_owned(),
    }
}

/// What the people in a group are told of where this person's always-on
/// device is, as the service says it. The service says when to ask; the
/// window only asks, and sends the answer.
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[serde(default)]
pub struct Reach {
    /// Its address is shared with the group now.
    pub shared: bool,
    /// The person has to be asked before joining.
    pub ask: bool,
    /// The people in the group this person has not connected with.
    pub who: Vec<String>,
    /// The addresses they would see.
    pub what: Vec<String>,
    /// People added to the group who can see it now, of whom this device
    /// has not yet told its person.
    pub added: Vec<String>,
    /// The person said yes, and this device keeps that until the always-on
    /// device can be reached.
    pub waiting: bool,
    /// The person said no here, so their always-on devices do not name
    /// themselves until they say yes again (D75).
    pub said_no: bool,
    /// For a person: the always-on devices of this person's named to them
    /// now, by name, each of which can be taken out.
    pub named: Vec<String>,
}

/// The answers to whether a group may see where the always-on device is.
pub const JOIN_SHARING: &str = "Join and share it";
pub const JOIN_NOT_SHARING: &str = "Join without sharing it";
pub const KEEP_SHARING: &str = "Keep sharing it";
pub const STOP_SHARING: &str = "Stop sharing it";
/// The same choice later, in About the group.
pub const SHARE_HERE: &str = "Share my always-on device with this group";
/// The answers about someone just refused who is in a group that sees it.
pub const STOP_SHARING_THERE: &str = "Stop sharing it there";
/// The answers about an always-on device that is new.
pub const SHARE: &str = "Share";
pub const NOT_NOW: &str = "Not now";
/// What is said under the groups a new always-on device may be shared with.
pub const NEW_DEVICE_SEEN: &str = "People in a group can see its address.";

impl Reach {
    /// What a person is asked before joining `group`, with people in it
    /// they have not connected with named: what sharing is for, and who
    /// sees the address (D280); never that a no is safer.
    pub fn question(&self, group: &str) -> String {
        let what = self.what.join(", ");
        let why = sharing_is_for(group, &what);
        // Where the person has connected with everyone in it there is
        // nobody to name.
        if self.who.is_empty() {
            return why;
        }
        format!("You have not connected with {}. {why}", self.who.join(", "))
    }

    /// What a person is told of each one added to a group who can see the
    /// address, and of whom they have not been told. Nothing waits for
    /// their answer: a yes was to the group, whoever is added to it.
    pub fn told(&self, group: &str) -> Vec<String> {
        let of = |name: &String| {
            format!(
                "{name} was added to {group}, and you are not connected with them. They can \
                 see your always-on device's address."
            )
        };
        self.added.iter().map(of).collect()
    }

    /// The person said yes, and it waits for the always-on device.
    pub fn waits(&self, group: &str) -> Option<String> {
        self.waiting.then(|| waiting_line(group))
    }

    /// Whether there is an always-on device to share with the group, and
    /// so a choice to offer in About it.
    pub fn can_share(&self) -> bool {
        !self.what.is_empty()
    }
}

/// What is said of a yes that waits for the always-on device.
pub fn waiting_line(group: &str) -> String {
    format!(
        "Your always-on device cannot be reached right now. It will be shared with {group} \
         when it can."
    )
}

/// What sharing the always-on device is for, and who sees its address
/// (clients.md, D280): the people there reach the person through it when
/// their other devices are off. It never says a no is safer, nor what a
/// no costs, which depends on who else is there.
fn sharing_is_for(name: &str, what: &str) -> String {
    format!(
        "Sharing your always-on device helps the people in {name} reach you when your other \
         devices are off. They, and anyone added later, can see its address, {what}."
    )
}

/// What the person is asked of their always-on device where they make a
/// group or take up a program's space (D166, D182): the question of a
/// group offered, with nobody named, since they choose who is in it.
/// The yes is to whoever joins later too. `what` is the addresses the
/// recovery sheet names for their always-on devices.
pub fn share_question(name: &str, what: &[String]) -> String {
    sharing_is_for(name, &what.join(", "))
}

/// What `group-create`, `group-rejoin` and `app-join` answer about the
/// always-on device, said after: a yes that waits says so; anything else
/// was the person's to see as they chose.
pub fn shared_after(name: &str, waiting: Option<bool>) -> Option<String> {
    (waiting == Some(true)).then(|| waiting_line(name))
}

/// What is said once the person is back in a group they left (D89). Since
/// rejoining asks nothing, the service says how the group stands for
/// their always-on device (`shared`, `waiting`, D278): a yes given before
/// leaving stands (D280), and is said so, with Change beside it
/// ([`REJOIN_CHANGE`]); where they have none, it says nothing of it.
pub fn rejoined_line(name: &str, shared: Option<bool>, waiting: Option<bool>) -> String {
    let back = format!("You are back in {name}.");
    match (shared, waiting) {
        (_, Some(true)) => format!("{back} {}", waiting_line(name)),
        (Some(true), _) => format!("{back} Your always-on device is still shared with {name}."),
        (Some(false), _) => format!("{back} Your always-on device is not shared with {name}."),
        _ => back,
    }
}

/// Beside what is said on rejoining, where there is an always-on device:
/// the person may change their answer, in the group's Details.
pub const REJOIN_CHANGE: &str = "Change";

/// Whether what is said on rejoining offers Change: where the service said
/// how the group stands for the always-on device.
pub fn rejoin_changes(shared: Option<bool>, waiting: Option<bool>) -> bool {
    shared.is_some() || waiting == Some(true)
}

/// The note on every add (D241, D254): part of the step that adds, in
/// calm words, never a question of its own. `names` are those ticked so
/// far; `space` what they are added to. A new group says it of anyone
/// added later too.
pub fn history_note(names: &[String], space: &str, new: bool) -> String {
    let who = if names.is_empty() {
        "Whoever you add".to_owned()
    } else {
        and_list(names)
    };
    if new {
        format!(
            "{who}, and anyone added later, will see {space}'s whole history: its messages \
             and files, current and deleted."
        )
    } else {
        format!(
            "{who} will see {space}'s whole history: its messages and files, current and deleted."
        )
    }
}

/// The same note for a program's space shared with people (D241). The
/// question names the space in the program's sentence above it, and gives
/// only the program's name besides, so the note says "its": what it holds
/// is the program's, so it is not named either.
pub fn app_history_note(names: &[String], space: Option<&str>) -> String {
    let who = if names.is_empty() {
        "Whoever you share it with".to_owned()
    } else {
        and_list(names)
    };
    // The person's name for it, where the question gives one (D282).
    match space.map(str::trim).filter(|s| !s.is_empty()) {
        Some(s) => format!("{who} will see {s}'s whole history, current and deleted."),
        None => format!("{who} will see its whole history, current and deleted."),
    }
}

/// A program's space offered to the person (`app-offers`): who shared
/// what, with which program, and the program's own sentence beneath.
pub fn app_offer_lines(o: &iface::AppOffer) -> Vec<String> {
    // Named as its application is, the application says nothing more.
    let app = o.application.as_deref().filter(|a| {
        !a.trim().is_empty() && a.trim().to_lowercase() != o.name.trim().to_lowercase()
    });
    // One handed on in place of a space the person took: the service's
    // words of how, in place of who offered it (round 1220c).
    let first = match (said_text(o.handed_on.as_deref()), app) {
        (Some(h), Some(app)) => format!("{} In {app}.", sentence(&h)),
        (Some(h), None) => sentence(&h),
        (None, _) => format!("{} wants to share {} with you.", o.from, o.name),
    };
    let mut lines = vec![first];
    // What it is: by its application's name, where it has another itself.
    let is = o
        .sentence
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());
    match (app.filter(|_| o.handed_on.is_none()), is) {
        (Some(app), Some(s)) => lines.push(format!("{app}: {s}")),
        (Some(app), None) => lines.push(format!("{app}.")),
        (None, Some(s)) => lines.push(s.to_owned()),
        (None, None) => {}
    }
    lines
}

/// Taking a program's space up: where there is an always-on device to
/// ask about, the two answers of a group offered.
pub const APP_JOIN: &str = "Join";
/// clients.md, a group offered: the no to a program's space, too (D282).
pub const APP_DECLINE: &str = "No thanks";

/// In Details of a group, for its owner and admins: whether their devices
/// make the introductions people in it ask for without asking them
/// (D167, `introduce_unasked`).
pub const INTRODUCE_UNASKED: &str = "Introduce people who ask to meet";
pub const INTRODUCE_UNASKED_OFF: &str = "Off, you decide each time.";

/// In About a person: whether they are told where this person's
/// always-on devices are (D75).
pub fn tell_where(name: &str) -> String {
    format!("Tell {name} where your always-on devices are")
}

/// Under it.
pub const TELL_WHERE_WHY: &str =
    "Then their devices can find yours through them when yours can't be reached directly.";

/// Under it, where the person said no.
pub const SAID_NO: &str = "You said no. Your always-on devices stay out until you tick this again.";

/// What is said of the person's answer about their always-on devices for
/// someone, by what the service answers (`named`), or nothing where it
/// says nothing known.
pub fn named_line(named: &str, who: &str, device: Option<&str>) -> Option<String> {
    let device = device.unwrap_or("That always-on device");
    Some(match named {
        "named" => format!("{who} can now find your devices through your always-on devices."),
        "waiting" => format!(
            "Your always-on device cannot be reached right now. {who} is told where it is as \
             soon as it can be."
        ),
        "no host" => "You have no always-on device to tell them of.".to_owned(), // technical: a request word
        "none" => format!(
            "{who} is no longer told where your always-on devices are. They stay out until you \
             say yes again."
        ),
        "taken out" => {
            format!("{device} is no longer named for {who}, and stays out until you say yes again.")
        }
        "not named" => {
            format!("{device} was not named for {who}. It stays out until you say yes again.")
        }
        _ => return None,
    })
}

/// The network this device is on, as the service says it (`network`,
/// D76). The service says when to ask; the window only asks.
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[serde(default)]
pub struct Network {
    /// The device can tell which network it is on.
    pub known: bool,
    /// Its router's hardware address.
    pub router: Option<String>,
    /// What the person calls it.
    pub name: Option<String>,
    pub answered: bool,
    pub mine: bool,
    /// Ask "Is this your network?", quietly.
    pub ask: bool,
    /// This device asks routers at all.
    pub routers: bool,
}

/// The quiet question, and what it is for.
pub const NETWORK_QUESTION: &str = "Is this your network?";
pub const NETWORK_WHY: &str = "If it is, your devices may ask it to let the people you \
     trust reach them here. Say no at someone else's.";

impl Network {
    /// What settings say of the network this device is on.
    pub fn line(&self) -> String {
        if !self.known {
            // technical: Preferences › Network
            return "This computer cannot tell which network it is on, so it never asks a \
                    router."
                .to_owned();
        }
        let which = match &self.name {
            Some(n) if !n.trim().is_empty() => n.trim().to_owned(),
            _ => "The network this computer is on".to_owned(),
        };
        match (self.answered, self.mine) {
            (_, true) => format!("{which} is yours."),
            (true, false) => format!("{which} is not yours."),
            (false, false) => format!("{which}: you have not said whether it is yours."),
        }
    }
}

/// Whether this person's devices ask routers, as the service says it
/// (`router`): the account's switch for all of them, and this device's.
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[serde(default)]
pub struct Routers {
    /// This device asks: both switches on.
    pub on: bool,
    pub this_device: bool,
    pub everywhere: bool,
}

/// The words of network settings.
pub const MY_NETWORK: &str = "This is my network";
// technical: Preferences › Network
pub const MY_NETWORK_WHY: &str = "Your answer holds on all your devices. A network is known by \
     its router, so a network that is not yours stays not yours wherever you take this device.";
// technical: Preferences › Network
pub const ASK_ROUTERS: &str = "Ask routers on my networks";
// technical: Preferences › Network
pub const ASK_ROUTERS_WHY: &str = "On your own networks only, and on all your devices: your \
     devices ask the router to let the people you trust reach them, and tell those people the \
     address it gives.";
pub const THIS_DEVICE_ASKS: &str = "This device asks too";
// technical: Preferences › Network
pub const THIS_DEVICE_ASKS_WHY: &str = "Off, this device never asks a router, wherever it is.";
/// The words of the read-marker setting
/// (`profiles.md`, "Read markers are the person's to give").
pub const READ_MARKERS: &str = "Let others see when I've read their messages";
pub const READ_MARKERS_OFF: &str = "When this is off, others won't see what you've read. You \
     still see what they've read, where they let you.";

/// Bluetooth on this computer, as the service says it (`bluetooth`,
/// `carriers/ble.md`, D74). Two switches and three states: off; on while
/// Cardinal is open (`open`, while a window is shown); on while it is
/// closed too (`always`).
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[serde(default)]
pub struct Bluetooth {
    /// `off`, `open` or `always`; empty where the service has no Bluetooth.
    pub mode: String,
    pub on: bool,
    /// Whether the radio can be used; `None` where it has not been asked.
    pub available: Option<bool>,
    /// Why it cannot be used, in the service's words.
    pub why_not: Option<String>,
    /// What stopped it last, where something did.
    pub error: Option<String>,
    /// This computer's radio cannot send the long (extended) advertisements
    /// Cardinal needs: Bluetooth stays off, whatever the setting.
    pub too_old: bool,
}

/// The choice, on the device typing the code, of the power the new one
/// joins at (`pair-type`, `admin`).
pub const ADD_AS_ADMIN: &str = "It can manage your other devices";

/// Where a pairing code is typed, under "Advanced": the other device's
/// address, for when this one cannot find it (`pair-type`, `at`). Left
/// empty, none is sent.
pub const PAIR_AT_SAYS: &str =
    "If this device cannot find the other one, type an address the other one shows under Advanced.";

/// Where an invitation was refused: the service's words as a sentence,
/// shown on the page in full; and whether to open "Advanced", where an
/// address may be typed: where none was typed, since the refusal may be
/// that this device has none to give (D316).
pub fn invite_refused(why: &str, address: &str) -> (String, bool) {
    let line = match why.trim() {
        "" => "No invitation was made.".to_owned(),
        w => sentence(w),
    };
    (line, address.trim().is_empty())
}

/// The field's placeholder: an address and a port, as `pair-show` gives them.
pub const PAIR_AT_PLACEHOLDER: &str = "IP:PORT";

/// Under the invitation's address, under "Advanced": where it is left
/// empty, the invitation names the always-on device, else this one at its
/// local network's or VPN's address, never one others cannot reach; with
/// neither, the service refuses, saying why (D316).
pub const INVITE_AT_EMPTY: &str = "Left empty, your always-on device answers. With none, this \
    device does, on its local network or VPN.";

/// Where a pairing code is shown with no address (D316: the device is on
/// no local network or VPN another can reach it on): why, and how the code
/// may still be found: over Bluetooth, or, once the device is on a
/// network, by a new code, which gives its address (a code's addresses
/// are those it was shown with).
pub const PAIR_NO_ADDRS: &str = "This device is on no local network or VPN, so it has no \
    address to give. Your other device may still find it over Bluetooth. Once this device is on \
    a network, go back and show a new code, with its address.";

/// Where a pairing code is shown, under "Advanced": what is said of this
/// device's addresses (`pair-show`, `addrs`), then each on its own line,
/// in the service's order, none left out. None given, which a device on
/// no local network or VPN gives (D316), it is said the code is found
/// without one ([`PAIR_NO_ADDRS`]).
pub fn pair_addrs_lines(addrs: &[String]) -> Vec<String> {
    let addrs: Vec<String> = addrs
        .iter()
        .map(|a| a.trim().to_owned())
        .filter(|a| !a.is_empty())
        .collect();
    if addrs.is_empty() {
        return vec![PAIR_NO_ADDRS.to_owned()];
    }
    let mut lines = vec![
        "If your other device cannot find this one, give it one of these addresses.".to_owned(),
    ];
    lines.extend(addrs);
    lines
}

/// Beside the way back where a pairing failed: a new code (`pair-show`).
pub const SHOW_NEW_CODE: &str = "Show a new code";

/// What leaving the page with a code on show comes to, from `pair-stop`'s
/// answer (D315): nothing, and the page goes; or, where the service
/// refused (the device is being added), its words as a sentence, and the
/// page stays. A service that does not know `pair-stop` is left all the
/// same: its code ends by itself.
pub fn pair_stop_stays(refused: Option<(u64, &str)>) -> Option<String> {
    match refused {
        None => None,
        Some((status, _)) if status == crate::api::UNKNOWN_REQUEST => None,
        Some((_, why)) => Some(sentence(why.trim())),
    }
}

/// Where a pairing failed (`pair-status`, `error`): the service's words as
/// a sentence.
pub fn pair_failed_line(error: Option<&str>) -> String {
    match error.map(str::trim).filter(|e| !e.is_empty()) {
        Some(e) => sentence(e),
        None => "That did not work.".to_owned(),
    }
}

/// A code on show as the window opens (`status`'s `pairing`, D315): its
/// code and addresses, for the window to show and follow; nothing where
/// none is on show, or it is the code the person left (a service that
/// does not know `pair-stop` shows it until it ends by itself).
pub fn pairing_on_show(
    p: Option<&iface::Pairing>,
    left: Option<&str>,
) -> Option<(String, Vec<String>)> {
    let p = p.filter(|p| matches!(&*p.state, "showing" | "joining"))?;
    let code = p.code.as_deref().map(str::trim).filter(|c| !c.is_empty())?;
    if left == Some(code) {
        return None;
    }
    Some((code.to_owned(), p.addrs.clone().unwrap_or_default()))
}

/// What the new device says while it waits to join: whose device it waits
/// for, and the power it will join at, as that device chose it
/// (`pair-status`, `power`), before anything is signed.
pub fn joining_line(admin: Option<&str>, power: Option<&str>) -> String {
    let from = admin
        .filter(|a| !a.trim().is_empty())
        .unwrap_or("your other device");
    match power {
        Some("admin") => format!(
            "Waiting for {from}. This device will join as an admin: it can manage your \
             other devices."
        ),
        Some("device") => {
            format!("Waiting for {from}. This device will join as one of your devices.")
        }
        _ => format!("Waiting for {from}"),
    }
}

/// What is said once the new device has joined, of the power it joined at.
pub fn joined_line(power: Option<&str>) -> Option<&'static str> {
    match power {
        Some("admin") => Some("This device joined as an admin: it can manage your other devices."),
        Some("device") => Some("This device joined as one of your devices."),
        _ => None,
    }
}

/// What is said where the radio is too old (`too_old`).
pub const BLUETOOTH_TOO_OLD: &str =
    "This computer's Bluetooth is too old for Cardinal Contact to find \
     people nearby. Wi-Fi and the internet still work.";

impl Bluetooth {
    /// The first switch: on while Cardinal is open, or always. Off, and
    /// not to be turned on, where the radio is too old.
    pub fn nearby(&self) -> bool {
        !self.too_old && (self.mode == "open" || self.mode == "always")
    }

    /// The second: also while Cardinal is closed.
    pub fn closed_too(&self) -> bool {
        self.nearby() && self.mode == "always"
    }

    /// What is said under the switches, plainly; `None` where nothing is.
    pub fn line(&self) -> Option<String> {
        let some = |s: &Option<String>| {
            s.as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(sentence)
        };
        if self.too_old {
            return Some(BLUETOOTH_TOO_OLD.to_owned());
        }
        if let Some(why) = some(&self.why_not) {
            return Some(format!("Bluetooth can't be used now. {why}"));
        }
        if !self.nearby() {
            return None;
        }
        if let Some(e) = some(&self.error) {
            return Some(format!(
                "Bluetooth stopped. {e} It is tried again by itself."
            ));
        }
        self.on.then(|| BLUETOOTH_ON.to_owned())
    }
}

/// The mode the two switches make: the second means nothing with the first off.
pub fn bluetooth_mode(nearby: bool, closed_too: bool) -> &'static str {
    match (nearby, closed_too) {
        (false, _) => "off",
        (true, false) => "open",
        (true, true) => "always",
    }
}

/// A message from the service as a sentence of its own.
pub fn sentence(s: &str) -> String {
    let mut c = s.chars();
    let mut out: String = match c.next() {
        Some(f) => f.to_uppercase().chain(c).collect(),
        None => String::new(),
    };
    if !out.ends_with('.') {
        out.push('.');
    }
    out
}

/// The words of the Bluetooth settings, as on the phone.
pub const BLUETOOTH: &str = "Bluetooth: find people nearby with no network";
pub const BLUETOOTH_WHY: &str = "Your own devices, and the people you trust, are found when they \
     are in range, with no network at all. On while Cardinal Contact is open.";
pub const BLUETOOTH_CLOSED: &str = "Also while Cardinal Contact is closed";
pub const BLUETOOTH_CLOSED_WHY: &str = "Keeps looking with the window closed, and with no window \
     at all, as long as the Cardinal Contact service runs.";
pub const BLUETOOTH_ON: &str =
    "On now: your devices and the people you trust are found when they are in range.";

/// What a person is asked as part of refusing someone who is in groups
/// that can see the always-on device's address, as the service names them
/// in answer to refusing them (`contact`'s `reach`), or nothing where there
/// is none.
pub fn still_sees(who: &str, groups: &[iface::GroupShown]) -> Option<String> {
    let names: Vec<&str> = groups.iter().map(|g| &*g.name).collect();
    (!names.is_empty()).then(|| {
        format!(
            "{who} is in {} and can still see your always-on device's address there.",
            names.join(", ")
        )
    })
}

/// One always-on device, as the service lists them (`recovery-sheet`).
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[serde(default)]
pub struct AlwaysOn {
    pub name: String,
    /// What tells it from any other, whatever it is called: its static
    /// key, in hex.
    pub key: String,
}

/// The letters a recovery sheet writes a key in, and how many bytes of
/// check follow the key's own (the service's `host::sheet_key`).
pub const SHEET_LETTERS: &[u8; 32] = b"0123456789abcdefghjkmnpqrstvwxyz";
pub const SHEET_CHECK: usize = 3;

/// A key as a recovery sheet writes it, however it was typed: its 32
/// bytes, where its check holds (the service's `host::read_sheet_key`).
/// Only for notes this window wrote before keys were bytes ([`seen_key`]):
/// a restore sends the key as typed, and the service checks it (D312).
pub fn read_sheet_key(typed: &str) -> Option<[u8; 32]> {
    let (mut acc, mut bits, mut bytes) = (0u32, 0, Vec::new());
    for c in typed.chars().filter(|c| !matches!(c, '-' | ' ')) {
        let c = match c.to_ascii_lowercase() {
            'o' => '0',
            'i' | 'l' => '1',
            c => c,
        };
        let v = SHEET_LETTERS.iter().position(|a| *a as char == c)?;
        acc = (acc << 5) | v as u32;
        bits += 5;
        if bits >= 8 {
            bits -= 8;
            bytes.push((acc >> bits) as u8);
            acc &= (1 << bits) - 1;
        }
    }
    if bytes.len() != 32 + SHEET_CHECK {
        return None;
    }
    let (key, check) = bytes.split_at(32);
    (blake3::hash(key).as_bytes()[..SHEET_CHECK] == *check).then(|| key.try_into().ok())?
}

/// An always-on device's key as this window noted it, as the service gives
/// it: in hex. A service before keys were bytes gave it as a recovery sheet
/// writes it, and this window noted that; such a note is read into hex, so
/// that a device already asked about is not asked about again. Anything
/// else is kept as it is, and is no device's.
pub fn seen_key(noted: &str) -> String {
    let noted = noted.trim();
    match read_sheet_key(noted) {
        Some(key) => hex::encode(key),
        None => noted.to_owned(),
    }
}

/// The always-on devices this window noted, one to a line, as
/// [`seen_key`] reads each.
pub fn seen_keys(noted: &str) -> Vec<String> {
    noted
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(seen_key)
        .collect()
}

/// What a person is asked of an always-on device that is new.
pub fn new_device_question(device: &str) -> String {
    format!(
        "Share {device} with your groups? It helps the people in them reach you when your other \
         devices are off."
    )
}

/// Whether a group is ticked for a new always-on device: as the person
/// ticked it, where they did; else as the service says it is shared. A
/// host is named unasked only in a relationship (D166), so a group comes
/// ticked only where the person shared it there already.
pub fn device_ticked(choice: Option<bool>, reach: &Reach) -> bool {
    choice.unwrap_or(reach.shared || reach.waiting)
}

/// What Share changes for a group: shares it where it is ticked and not
/// shared, stops where it is shared and not ticked, and leaves the rest.
pub fn device_share(reach: &Reach, ticked: bool) -> Option<bool> {
    (ticked != (reach.shared || reach.waiting)).then_some(ticked)
}

/// The always-on devices that are new to this window: those `now` that
/// `seen` does not hold. Nothing, where nothing was ever noted: a window
/// opened for the first time cannot tell which of them is new, and asks
/// about none.
pub fn new_always_on(seen: Option<&[String]>, now: &[AlwaysOn]) -> Vec<AlwaysOn> {
    let Some(seen) = seen else { return Vec::new() };
    let new = now.iter().filter(|d| !seen.contains(&d.key));
    new.cloned().collect()
}

/// The shared folder's name where the window names it ("your Cardinal Dev
/// folder"): the folder's own, from where `status` says it is mounted, or,
/// where it is not, the name the service gives it unless told otherwise.
pub const FOLDER: &str = "Cardinal Dev";

/// The name of the folder mounted at `mounted` ([`FOLDER`] where nothing
/// is).
pub fn folder_name(mounted: Option<&str>) -> String {
    mounted
        .and_then(|m| std::path::Path::new(m).file_name())
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| FOLDER.to_owned())
}

/// What is said under Files at the top of the folder named `folder`.
pub fn folder_line(folder: &str) -> String {
    format!("Your {folder} folder, the same on every device you own")
}

/// Files that were being saved when Cardinal stopped, and what it had of
/// them put in the folder (`status`, `recovered_files`): how many, and how
/// to tell them; nothing where there are none.
pub fn recovered_files_line(n: u64, folder: &str) -> Option<String> {
    let (files, them, name) = match n {
        0 => return None,
        1 => ("1 file was".to_owned(), "it", "its name"),
        n => (format!("{n} files were"), "them", "the name"),
    };
    Some(format!(
        "{files} being saved when Cardinal stopped. What it had of {them} is in your {folder} \
         folder, with “(recovered)” in {name}."
    ))
}

/// What is said of changes in the folder (named `folder`) that could not
/// be saved, or nothing where every change was. Of them, deletions and
/// choices between two versions are undone, not kept (`not_saved_undone`),
/// and are said apart.
pub fn not_saved_line(all: u64, undone: u64, folder: &str) -> Option<String> {
    let undone = undone.min(all);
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

/// What is said of each device meant to keep a copy of everything that
/// does not count as one now, as the service says: one that has never
/// passed a check is still copying, one that passed and now does not is
/// missing pieces, and one that has not answered lately is not heard from:
/// silence confirms nothing and loses nothing (`unconfirmed`). A device
/// that passed within the week counts, whatever it left unanswered since,
/// and nothing is said of it.
pub fn holder_lines(copies: Option<&iface::Copies>) -> Vec<String> {
    let said = |h: &iface::Holder| {
        let what = match &*h.state {
            "copying" => "still copying",
            "missing" => "missing pieces",
            "unconfirmed" => "not heard from lately, so not counted until it answers",
            _ => return None,
        };
        Some(format!("{}: {what}", h.name))
    };
    copies.map_or_else(Vec::new, |c| c.holders.iter().filter_map(said).collect())
}

/// One of the person's devices as Your devices shows it (`status`'s
/// `devices`): its name, what it is to them, what the service says of one
/// it cannot read, whether it is online, and the key Rename names it by.
#[derive(Clone, Debug, PartialEq)]
pub struct DeviceShown {
    pub name: String,
    pub note: &'static str,
    pub unreadable: Option<String>,
    pub online: bool,
    pub key: String,
    /// It was seen running software from before this one's way of
    /// syncing (D113): the two sync nothing until it is updated.
    pub old_software: bool,
    /// It is this device.
    pub this: bool,
}

/// What is said of one of the person's devices that runs software the
/// service cannot sync with (`old_software`, D113): what is known, and
/// nothing of updating (D132). A service of the 2 line never meets the
/// software D113 names (D194), so it is not said there.
pub const OLD_SOFTWARE: &str = "Speaks something this app doesn't, so the two sync nothing.";

impl From<&iface::Device> for DeviceShown {
    fn from(d: &iface::Device) -> Self {
        DeviceShown {
            name: d.name.clone(),
            note: device_note(d.this, &d.power),
            // It speaks a Cardinal this one cannot read: the service's
            // sentence, plainly, until the two sync.
            unreadable: d.unreadable.as_ref().and_then(|u| said_text(Some(&u.says))),
            online: d.this || d.online,
            key: crate::records::hex(&d.key),
            old_software: d.old_software == Some(true),
            this: d.this,
        }
    }
}

/// What a device is to the person: this one, one that manages the others,
/// or one of theirs.
pub fn device_note(this: bool, power: &str) -> &'static str {
    if this {
        return "This device";
    }
    match power {
        "admin" | "root" => "Manages your other devices",
        _ => "One of your devices",
    }
}

/// What is said where no service answers and it is because one is
/// starting.
pub const STARTING: &str = "Starting Cardinal Contact";
/// And where none is running.
pub const NOT_RUNNING: &str = "Cardinal Contact is not running on this computer.\n\
    Start it, and this window will pick up by itself.";

/// What to say where no service answers, from what the `cardinal2` command
/// said of the data (`cardinal2 store`) and of the service (`cardinal2
/// status`, which failed). Data this version will not read comes first.
/// A service that holds the data and has not answered yet is starting. A
/// data directory that cannot be held is said in the command's own words,
/// which say what to do about it.
pub fn away_words(store: Option<&iface::StoreReply>, status: Option<&str>) -> String {
    if let Some(refused) = store.and_then(refusal) {
        return refused.to_owned();
    }
    let status = status.unwrap_or("").trim();
    if status.contains("a Cardinal service is starting on") {
        return STARTING.to_owned();
    }
    if status.contains("Cardinal cannot lock its data directory") {
        // Its own sentence, without the name of the program before it.
        let said = status
            .strip_prefix("cardinal2:")
            .or(status.strip_prefix("Error:"));
        return said.unwrap_or(status).trim().to_owned();
    }
    NOT_RUNNING.to_owned()
}

/// Those this person accepted to guard who have not chosen them yet, and
/// those who named them in a change of their guardians that waits: the
/// service lists the latter apart (`named_in_change`), not in `accepted`.
pub fn accepted_guarding(accepted: &[String], named: &[String]) -> Vec<String> {
    let mut out = Vec::new();
    for name in accepted.iter().filter(|n| !named.contains(n)) {
        out.push(format!(
            "You accepted guarding {name}. They have not chosen you yet."
        ));
    }
    for name in named {
        out.push(format!(
            "You accepted guarding {name}, and they named you in a change of their \
             guardians, which waits for their guardians now to confirm it."
        ));
    }
    out
}

/// Someone this person guarded whose guardians no longer include them, as
/// the service lists them (`no_longer_needed`): their name, and that what
/// was kept for them has gone.
pub fn no_longer_needed(name: &str) -> String {
    format!(
        "{name} no longer needs you as a guardian. The sealed copy of their account you \
         held is gone from your devices."
    )
}

// ---- Guardians and recovery, as the window shows them: read from the
// ---- crate's records, so that the old way's reading can be held beside
// ---- them in the tests (same_reading).

/// A wait in words: "3 days", "5 hours", "20 minutes".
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

/// A wait that ends at `t` ms, in words, as of `now`; or that it is over.
fn wait_left(t: u64, now: u64) -> String {
    match t > now {
        true => wait_words((t - now).div_ceil(1000)),
        false => "over".to_owned(),
    }
}

/// What a guardian is about to do, after the service's warning.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Heed {
    Endorse,
    Confirm,
    Change,
}

impl Heed {
    pub fn button(self) -> &'static str {
        match self {
            Heed::Endorse => "Agree…",
            Heed::Confirm => "Confirm…",
            Heed::Change => "Confirm the change…",
        }
    }

    pub fn title(self, name: &str) -> String {
        match self {
            Heed::Endorse => format!("Agree to {name}'s recovery"),
            Heed::Confirm => format!("Confirm {name}'s recovery"),
            Heed::Change => format!("Confirm {name}'s change of guardians"),
        }
    }

    pub fn done(self, name: &str) -> String {
        match self {
            Heed::Endorse => format!("You agreed to {name}'s recovery."),
            Heed::Confirm => format!("You confirmed {name}'s recovery."),
            Heed::Change => format!("You confirmed {name}'s change of guardians."),
        }
    }
}

/// One thing the guardians part of the devices page shows, in its order:
/// a line and how it looks, or a button and what it does.
#[derive(Clone, Debug, PartialEq)]
pub enum Shown {
    /// Words, with their style classes.
    Line(String, &'static [&'static str]),
    /// "It is not me": an objection to a change or a recovery of this
    /// person's, by its fingerprint, with the button's tooltip.
    NotMe {
        print: String,
        tip: Option<&'static str>,
    },
    /// Someone who asked this person to guard them, with Accept; `who`,
    /// the start of their identity, where the service gives it
    /// (`asked_ids`, D283), by which Accept names them.
    AskedBy { name: String, who: Option<[u8; 8]> },
    /// Someone this person guards: what is said of them, and Recovery
    /// invitation… for them; `who`, their identity, as requests name them.
    Guards {
        name: String,
        who: [u8; 32],
        line: String,
    },
    /// What is said under someone guarded, set in.
    Under(Vec<Shown>),
    /// A recovery's buttons: what may be done now, with the service's
    /// warning where it gave one, and Never confirm this one….
    Heeding {
        act: Option<(Heed, Option<String>)>,
        name: String,
        who: [u8; 32],
        print: String,
    },
    /// Confirm the change…, of someone's guardians.
    ConfirmChange {
        name: String,
        who: [u8; 32],
        caution: Option<String>,
        print: Option<String>,
    },
}

/// This person's own guardians as the devices page shows them.
#[derive(Clone, Debug, PartialEq)]
pub struct MineShown {
    /// Who guards them, or how guardians would.
    pub text: String,
    /// Choose guardians… or Change guardians….
    pub choose: &'static str,
    /// Who was asked, and who can be chosen now.
    pub said: String,
    /// A change of them that waits.
    pub changing: Vec<Shown>,
    /// A recovery of theirs, and whether the identity is frozen.
    pub recovering: Vec<Shown>,
}

/// What `guardians` says, as the window shows it while no service answers.
pub fn no_guardians() -> iface::GuardiansReply {
    iface::GuardiansReply {
        asked: Vec::new(),
        changes: Vec::new(),
        copy_full: Vec::new(),
        data: false,
        delay: 0,
        delay_text: String::new(),
        frozen: false,
        guardians: 0,
        names: Vec::new(),
        ready: Vec::new(),
        recoveries: Vec::new(),
        threshold: 0,
        asked_ids: None,
        ready_ids: None,
        ids: None,
    }
}

/// What `guarding` says, as the window shows it while no service answers.
pub fn no_guarding() -> iface::GuardingReply {
    iface::GuardingReply {
        accepted: Vec::new(),
        asked: Vec::new(),
        guarding: Vec::new(),
        named_in_change: Vec::new(),
        now_ms: 0,
        no_longer_needed: Vec::new(),
        lost_held: None,
        lost_held_words: None,
        asked_ids: None,
    }
}

/// Those who asked this person to guard them, each with their id where
/// the service pairs one to each name (D283).
pub fn asked_by(names: &[String], ids: Option<&[[u8; 8]]>) -> Vec<Shown> {
    let ids = ids.filter(|i| i.len() == names.len());
    names
        .iter()
        .enumerate()
        .map(|(i, name)| Shown::AskedBy {
            name: name.clone(),
            who: ids.map(|ids| ids[i]),
        })
        .collect()
}

/// Whether a contact is among those a `guardians` list names: by id where
/// the service pairs ids to the names (`asked_ids`, `ready_ids`, `ids`,
/// D283), since a name may be another's too; by name where it gives none.
pub fn listed(id: &[u8; 8], name: &str, ids: Option<&[[u8; 8]]>, names: &[String]) -> bool {
    match ids.filter(|i| i.len() == names.len()) {
        Some(ids) => ids.contains(id),
        None => names.iter().any(|n| n == name),
    }
}

/// The ready and the asked, said: "Accepted, and can be chosen: …".
pub fn asked_and_ready(asked: &[String], ready: &[String]) -> String {
    let mut said = Vec::new();
    if !ready.is_empty() {
        said.push(format!("Accepted, and can be chosen: {}.", and_list(ready)));
    }
    if !asked.is_empty() {
        said.push(format!("Asked, with no answer yet: {}.", and_list(asked)));
    }
    said.join(" ")
}

/// Who guards this person, or how guardians would.
pub fn guardians_text(names: &[String], count: u64, threshold: u64, wait: &str) -> String {
    if count == 0 {
        return "If you lose every device and your 24 words, people you trust can give \
                you back who you are. Ask a few of them, and once they accept, choose them \
                as your guardians."
            .to_owned();
    }
    let who = if names.is_empty() {
        format!("{count} guardians")
    } else {
        and_list(names)
    };
    match threshold {
        t if t >= count => {
            let all = if count == 1 { "" } else { ", all of them," };
            format!("{who}{all} can give you back who you are, after {wait}.")
        }
        t => format!("{who}: any {t} of them can give you back who you are, after {wait}."),
    }
}

/// "Choose guardians…", or, once there are some, "Change guardians…".
pub fn choose_label(count: u64) -> &'static str {
    if count == 0 {
        "Choose guardians…"
    } else {
        "Change guardians…"
    }
}

pub const FROZEN: &str = "Two things were said of your recovery that cannot both be true, so \
     nothing can change who your guardians are now, and your contacts can no longer trust what \
     comes from you. The way on is to start again, and have each of your contacts recognize you \
     in person.";
pub const OBJECTED: &str = "You said it is not you, so your guardians wait twice as long.";

/// A change of this person's guardians under way, with "It is not me".
// Each is one field of the change, as the service lists them.
#[allow(clippy::too_many_arguments)]
pub fn own_change(
    names: &[String],
    threshold: u64,
    confirmed: u64,
    needed: u64,
    waits_until: Option<u64>,
    objected: bool,
    print: &str,
    now: u64,
) -> Vec<Shown> {
    let when = match waits_until {
        Some(t) if t > now => format!(
            "They can confirm it in about {}.",
            wait_words((t - now).div_ceil(1000))
        ),
        _ => "They can confirm it now.".to_owned(),
    };
    let mut out = vec![Shown::Line(
        format!(
            "A change of your guardians to {}, any {threshold} of them, waits for your \
             guardians: {confirmed} of the {needed} needed confirmed. {when} Until then your \
             guardians stay as they are.",
            and_list(names),
        ),
        &["dim-label"],
    )];
    out.push(match objected {
        true => Shown::Line(OBJECTED.to_owned(), &["dim-label"]),
        false => Shown::NotMe {
            print: print.to_owned(),
            tip: Some("If you did not ask for this change"),
        },
    });
    out
}

/// A recovery of this person's, as their own devices show it.
pub fn own_recovery(
    print: &str,
    in_effect: bool,
    endorsed: u64,
    confirmed: u64,
    objected: bool,
) -> Vec<Shown> {
    if in_effect {
        return vec![Shown::Line(
            format!(
                "Your guardians gave you back who you are, on the new device that showed \
                 “{print}”."
            ),
            &["dim-label"],
        )];
    }
    let mut out = vec![Shown::Line(
        format!(
            "Someone asked your guardians to recover who you are, on a new device that \
             shows “{print}”: {endorsed} of them agreed, {confirmed} confirmed. If it is not \
             you, say so here, and tell your guardians."
        ),
        &["warning"],
    )];
    out.push(match objected {
        true => Shown::Line(OBJECTED.to_owned(), &["dim-label"]),
        false => Shown::NotMe {
            print: print.to_owned(),
            tip: None,
        },
    });
    out
}

/// This person's own guardians, a change of them that waits, and any
/// recovery of theirs under way, as of `now` (ms, this computer's clock).
pub fn mine_shown(m: &iface::GuardiansReply, now: u64) -> MineShown {
    let changing = m
        .changes
        .iter()
        .flat_map(|c| {
            own_change(
                c.names.as_deref().unwrap_or_default(),
                c.threshold,
                c.confirmed,
                c.needed.unwrap_or(0),
                c.waits_until_ms,
                c.objected,
                &c.fingerprint,
                now,
            )
        })
        .collect();
    let mut recovering = Vec::new();
    if m.frozen {
        recovering.push(Shown::Line(FROZEN.to_owned(), &["warning"]));
    }
    for r in &m.recoveries {
        recovering.extend(own_recovery(
            &r.fingerprint,
            r.in_effect,
            r.endorsed,
            r.confirmed,
            r.objected,
        ));
    }
    MineShown {
        text: guardians_text(&m.names, m.guardians, m.threshold, &m.delay_text),
        choose: choose_label(m.guardians),
        said: asked_and_ready(&m.asked, &m.ready),
        changing,
        recovering,
    }
}

/// The waits of this person's own changes, in words, as of `now`.
pub fn own_waits_shown(m: &iface::GuardiansReply, now: u64) -> Vec<String> {
    m.changes
        .iter()
        .filter_map(|c| c.waits_until_ms)
        .map(|t| wait_left(t, now))
        .collect()
}

/// When each wait a guardian is shown ends, in ms of the service's clock.
pub fn guarding_waits(t: &iface::GuardingReply) -> Vec<u64> {
    let mut at = Vec::new();
    for g in &t.guarding {
        at.extend(g.recoveries.iter().filter_map(|r| r.confirm_from_ms));
        at.extend(g.changes.iter().filter_map(|c| c.confirm_from_ms));
    }
    at
}

/// The waits a guardian is shown, in words, as of `now`.
pub fn guarding_waits_shown(t: &iface::GuardingReply, now: u64) -> Vec<String> {
    guarding_waits(t)
        .into_iter()
        .map(|t| wait_left(t, now))
        .collect()
}

/// How long until the next wait a guardian is shown ends.
pub fn next_wait(t: &iface::GuardingReply, now: u64) -> Option<u64> {
    guarding_waits(t)
        .into_iter()
        .filter(|t| *t > now)
        .min()
        .map(|t| t - now)
}

/// Someone asked this person to guard them.
pub fn asked_to_guard(name: &str) -> String {
    format!(
        "{name} asked you to be their guardian. If they lose every device and their words, \
         you and their other guardians can give them back who they are."
    )
}

/// Someone this person guards, said in one line.
pub fn guards_line(name: &str, guardians: u64, threshold: u64, wait: &str) -> String {
    format!("{name}: one of {guardians} guardians, any {threshold} of them after {wait}.")
}

/// A recovery of someone this person guards, as the service says it.
pub struct Recovering<'a> {
    pub print: &'a str,
    pub in_effect: bool,
    pub endorsed: u64,
    pub confirmed: u64,
    pub confirm_from: Option<u64>,
    pub keeps_keys: bool,
    pub confirmed_by_me: bool,
    pub endorsed_by_me: bool,
    pub pending: bool,
    pub objected: bool,
    pub caution: Option<&'a str>,
}

/// Where a recovery of someone this person guards stands, and what they
/// may do now.
pub fn recovery_shown(
    (name, who): (&str, &[u8; 32]),
    threshold: u64,
    r: &Recovering<'_>,
    now: u64,
) -> Vec<Shown> {
    if r.in_effect {
        return vec![Shown::Line(
            format!("{name} is back, on their new device."),
            &["dim-label"],
        )];
    }
    let endorsed = r.endorsed;
    let wait_over = r.confirm_from.is_none_or(|t| t <= now);
    let (state, act) = if r.keeps_keys {
        (
            format!(
                "Someone asked to recover {name} keeping some of their old devices. \
                 Guardians never agree to that: someone else may be trying to pass themselves \
                 off as {name}."
            ),
            None,
        )
    } else if r.confirmed_by_me {
        (
            format!(
                "{name} is recovering on a new device. You confirmed; {} of the {threshold} \
                 needed have.",
                r.confirmed
            ),
            None,
        )
    } else if r.endorsed_by_me && r.pending {
        match r.confirm_from {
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
    } else if r.endorsed_by_me {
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
    // What the new device shows, which the person reads out: shown, as the
    // guardian must see it, and typed back as heard.
    let mut out = vec![
        Shown::Line(
            format!("The new device shows “{}”.", r.print),
            &["dim-label"],
        ),
        Shown::Line(state, &[]),
    ];
    if r.objected {
        out.push(Shown::Line(
            format!(
                "One of {name}'s own devices said it is not them, so the wait is twice as \
                 long."
            ),
            &["warning"],
        ));
    }
    out.push(Shown::Heeding {
        act: act
            .filter(|a| *a != Heed::Confirm || wait_over)
            .map(|a| (a, r.caution.map(str::to_owned))),
        name: name.to_owned(),
        who: *who,
        print: r.print.to_owned(),
    });
    out
}

/// A change of guardians asked for by someone this person guards.
#[allow(clippy::too_many_arguments)]
pub fn change_shown(
    (name, who): (&str, &[u8; 32]),
    in_effect: bool,
    guardians: u64,
    threshold: u64,
    wait: &str,
    confirmed_by_me: bool,
    confirmed: u64,
    confirm_from: Option<u64>,
    objected: bool,
    caution: Option<&str>,
    print: Option<&str>,
    now: u64,
) -> Vec<Shown> {
    if in_effect {
        return Vec::new();
    }
    let what = format!(
        "{name} asked to change their guardians: {guardians} guardians, any {threshold} of them \
         after {wait}."
    );
    let (state, act) = if confirmed_by_me {
        (format!("You confirmed; {confirmed} have."), false)
    } else {
        match confirm_from {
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
    let mut out = vec![Shown::Line(format!("{what} {state}"), &[])];
    if objected {
        out.push(Shown::Line(
            format!("One of {name}'s own devices objected, so the wait is twice as long."),
            &["warning"],
        ));
    }
    if act {
        out.push(Shown::ConfirmChange {
            name: name.to_owned(),
            who: *who,
            caution: caution.map(str::to_owned),
            print: print.map(str::to_owned),
        });
    }
    out
}

/// What is said under someone this person guards.
pub fn guarded_under(g: &iface::Guarded, now: u64) -> Vec<Shown> {
    let name = &g.name;
    let mut out = Vec::new();
    if g.account_copy {
        out.push(Shown::Line(
            format!(
                "You hold a sealed copy of {name}'s account, which you cannot read, to give \
                 back if they recover."
            ),
            &["dim-label", "small"],
        ));
    }
    for r in &g.recoveries {
        let r = Recovering {
            print: &r.fingerprint,
            in_effect: r.in_effect,
            endorsed: r.endorsed,
            confirmed: r.confirmed,
            confirm_from: r.confirm_from_ms,
            keeps_keys: r.keeps_keys == Some(true),
            confirmed_by_me: r.confirmed_by_me == Some(true),
            endorsed_by_me: r.endorsed_by_me == Some(true),
            pending: r.pending == Some(true),
            objected: r.objected,
            caution: r.caution.as_deref(),
        };
        out.extend(recovery_shown((name, &g.id), g.threshold, &r, now));
    }
    if let Some(w) = &g.warning {
        out.push(Shown::Line(w.clone(), &["warning"]));
    }
    for fp in &g.never {
        out.push(Shown::Line(
            format!("You said never to confirm the recovery “{fp}”."),
            &["dim-label", "small"],
        ));
    }
    for ch in &g.changes {
        out.extend(change_shown(
            (name, &g.id),
            ch.in_effect == Some(true),
            ch.guardians,
            ch.threshold,
            &ch.delay_text,
            ch.confirmed_by_me == Some(true),
            ch.confirmed,
            ch.confirm_from_ms,
            ch.objected,
            ch.caution.as_deref(),
            Some(&ch.fingerprint),
            now,
        ));
    }
    out
}

/// Those who asked this person to guard them, those they accepted, and the
/// people they guard, as of `now` (ms, the service's clock).
pub fn guarding_shown(t: &iface::GuardingReply, now: u64) -> Vec<Shown> {
    let accepted = accepted_guarding(&t.accepted, &t.named_in_change);
    // Those whose guardians no longer include this person: said until they
    // are guarded again, in the service's list.
    let gone: Vec<String> = t
        .no_longer_needed
        .iter()
        .map(|n| no_longer_needed(&n.name))
        .collect();
    let lost = lost_held_line(t);
    if t.asked.is_empty()
        && accepted.is_empty()
        && t.guarding.is_empty()
        && gone.is_empty()
        && lost.is_none()
    {
        return Vec::new();
    }
    let mut out = vec![Shown::Line("People you guard".to_owned(), &["heading"])];
    // After a loss, on the device that recovered or removed (D247, D259).
    out.extend(lost.map(|l| Shown::Line(l, &["warning"])));
    out.extend(asked_by(&t.asked, t.asked_ids.as_deref()));
    out.extend(accepted.into_iter().map(|w| Shown::Line(w, &["dim-label"])));
    for g in &t.guarding {
        out.push(Shown::Guards {
            name: g.name.clone(),
            who: g.id,
            line: guards_line(&g.name, g.guardians, g.threshold, &g.delay_text),
        });
        let under = guarded_under(g, now);
        if !under.is_empty() {
            out.push(Shown::Under(under));
        }
    }
    out.extend(gone.into_iter().map(|w| Shown::Line(w, &["dim-label"])));
    out
}

/// How far a recovery has come, as the new device shows it.
#[derive(Clone, Debug, PartialEq)]
pub struct Progress {
    pub fingerprint: String,
    /// Each step, whether it is done, and what is said of it.
    pub steps: Vec<(bool, String)>,
    pub in_effect: bool,
    /// How much of the person's the guardians gave back.
    pub held: u64,
}

/// The steps of a recovery, as numbers the service gives.
#[allow(clippy::too_many_arguments)]
pub fn progress_steps(
    met: u64,
    asked: bool,
    threshold: u64,
    endorsed: u64,
    confirmed: u64,
    in_effect: bool,
    held: u64,
) -> Vec<(bool, String)> {
    let of = |n: u64| match threshold {
        0 => format!("{n}"),
        t => format!("{n} of the {t} needed"),
    };
    vec![
        (
            met > 0,
            match met {
                0 => "No guardian is in touch yet. Their device may be away; it can take a \
                      moment."
                    .to_owned(),
                1 => "1 guardian is in touch.".to_owned(),
                m => format!("{m} guardians are in touch."),
            },
        ),
        (
            asked,
            if asked {
                "Asked: a guardian's device proposed your recovery.".to_owned()
            } else {
                "Waiting for a guardian's device to propose your recovery.".to_owned()
            },
        ),
        (
            threshold > 0 && endorsed >= threshold,
            format!("Agreed: {}.", of(endorsed)),
        ),
        (
            in_effect,
            format!("Confirmed, after the wait: {}.", of(confirmed)),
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
            held > 0,
            if held > 0 {
                "Your guardians gave back what they hold of yours, your account among it."
                    .to_owned()
            } else {
                "Your account comes back once a guardian who holds it and this device are in \
                 touch."
                    .to_owned()
            },
        ),
    ]
}

/// How far a recovery on this device has come (`recover`).
pub fn progress(r: &iface::RecoverReply) -> Progress {
    let n = |v: Option<u64>| v.unwrap_or(0);
    let in_effect = r.in_effect == Some(true);
    Progress {
        fingerprint: r.fingerprint.clone().unwrap_or_default(),
        steps: progress_steps(
            n(r.guardians),
            r.asked == Some(true),
            n(r.threshold),
            n(r.endorsed),
            n(r.confirmed),
            in_effect,
            n(r.held),
        ),
        in_effect,
        held: n(r.held),
    }
}

/// What a recovery finished shows: the new words, the devices to pair
/// again by name and the start of their key, and what was set aside.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct NewWords {
    pub words: Vec<String>,
    pub pair: Vec<(String, String)>,
    pub set_aside: Vec<String>,
}

/// [`NewWords`], from what `recover` or `recover-finish` says.
pub fn new_words(words: &str, pair: &[iface::PairAgain], lost: &[iface::LostDevice]) -> NewWords {
    NewWords {
        words: words.split_whitespace().map(str::to_owned).collect(),
        pair: pair
            .iter()
            .map(|p| {
                let name = p
                    .name
                    .as_deref()
                    .unwrap_or("A device whose name is not remembered");
                (name.to_owned(), crate::records::hex(&p.key))
            })
            .collect(),
        set_aside: lost
            .iter()
            .filter_map(|l| {
                let n = l.set_aside.unwrap_or(0);
                (n > 0).then(|| {
                    let name = match &l.name {
                        Some(name) => name.clone(),
                        None => "a device whose name is not remembered".to_owned(),
                    };
                    set_aside_line(n, &name)
                })
            })
            .collect(),
    }
}

/// [`NewWords`] of a recovery finished, as `recover` says it after.
pub fn recovered(r: &iface::RecoverReply) -> NewWords {
    new_words(
        r.words.as_deref().unwrap_or(""),
        r.pair_again.as_deref().unwrap_or_default(),
        r.lost_devices.as_deref().unwrap_or_default(),
    )
}

/// [`NewWords`], as `recover-finish` says them.
pub fn finished(r: &iface::RecoverFinishReply) -> NewWords {
    new_words(&r.words, &r.pair_again, &r.lost_devices)
}

/// What was set aside of a device a recovery removed: it waits for the
/// person's review (D212), shown marked until then.
pub fn set_aside_line(n: u64, name: &str) -> String {
    format!("{n} things written with {name} are set aside until you say they were yours.")
}

// After a loss: the review (clients.md, "Recovery, step by step", step 7;
// `spaces.md#after-a-loss-the-person-reviews-each-space`, D212, D243).

/// clients.md's step 7, the review's title.
pub const REVIEW_TITLE: &str = "Review your spaces";
/// clients.md: covers every entry of the removed keys in a space.
pub const KEEP_ALL: &str = "Keep all";
/// clients.md: leaves out an entry and what the removed key wrote after it;
/// beside each message awaiting review, in its conversation (D281).
pub const NOT_ME: &str = "Not me, from this one on";
/// Beside what a removed device wrote last in a place of the review: that
/// alone is left out. In a conversation it is a message; elsewhere what the
/// service says the device did, last thing first.
pub fn last_not_me(conversation: bool) -> &'static str {
    match conversation {
        true => "This wasn't me",
        false => "The last change wasn't me",
    }
}
/// Under that, with `lines` of them in the place: what is kept there, which
/// with more than one device's work is the others' too.
pub fn rest_kept(lines: usize) -> &'static str {
    match lines {
        0 | 1 => "Everything before it is kept.",
        _ => "Everything else is kept.",
    }
}
/// Above the spaces, where more than one waits here: all of them at once,
/// asked once more first (D374).
pub const KEEP_EVERYTHING: &str = "Keep everything";
pub fn everything_says(places: usize) -> String {
    format!("Says of all {places} places at once that it was you.")
}
pub const KEEP_EVERYTHING_TITLE: &str = "Keep everything?";
/// Before it is done: `marked` of them say of something that it was not them.
pub fn keep_everything_asks(places: usize, marked: usize) -> String {
    let mut says = format!(
        "This says that what waits in all {places} places was you. It cannot be taken back."
    );
    if marked > 0 {
        says.push_str(" What you marked as not you is left out.");
    }
    says
}
/// After it: how many were kept, and how many are left.
pub fn everything_kept_line(kept: usize, left: usize) -> String {
    let places = |n| {
        if n == 1 {
            "1 place".to_owned()
        } else {
            format!("{n} places")
        }
    };
    match (kept, left) {
        (_, 0) => format!("Kept what was yours in {}.", places(kept)),
        (0, _) => "Nothing could be kept. Each one says why.".to_owned(),
        _ => format!(
            "Kept what was yours in {}. {} could not be kept.",
            places(kept),
            places(left)
        ),
    }
}
/// Above the spaces, of each that could not be kept: why.
pub fn not_kept_line(name: &str, why: &str) -> String {
    format!("Not kept: {name}. {}", sentence(why.trim()))
}
/// Keep all, but what is marked not to be theirs and what came after.
pub const KEEP_THE_REST: &str = "Keep the rest";

/// How many of the person's spaces wait for their review, which a window
/// shows on every device until none are left (`reviews_waiting`, D243).
pub fn reviews_waiting_line(n: u64) -> Option<String> {
    match n {
        0 => None,
        1 => Some("1 of your spaces waits for your review.".to_owned()),
        n => Some(format!("{n} of your spaces wait for your review.")),
    }
}

/// What the review is, above it.
pub const REVIEW_WHY: &str = "A device of yours was removed. Here is each place where it wrote \
     something last, with nothing of yours from another device after it. That is set aside, here \
     and for the others there, until you say it was you; messages are shown, marked as not \
     confirmed. Nothing is lost.\n\nKeep all says it was you, and cannot be taken back. If the \
     last of it wasn't you, tick that: it alone is left out, and everything before it is kept.";

/// One space of the review, as it is shown: its name, what kind, the latest
/// of the removed keys' work there (each by its id, as `review-keep`'s
/// `not_me` takes it, with what it says), and a line where there is
/// something to say of it in place of those.
#[derive(Clone, Debug, PartialEq)]
pub struct ReviewShown {
    pub space: [u8; 32],
    pub name: String,
    /// The group changes the device made that wait here (D334), each by its
    /// id, as `not_me` takes it too, with what it did.
    pub changes: Vec<([u8; 32], String)>,
    pub latest: Vec<([u8; 16], String)>,
    /// Whether it can be kept here now: the space is on this device.
    pub held: bool,
    pub note: Option<String>,
}

/// What a person's old devices noted of people seen, in the journal, and
/// how far they had read (D258): the journal is one line in the review.
pub const JOURNAL_NOTE: &str =
    "The people your old devices noted, and how far you had read. Until \
     you keep them, the people only they noted are marked so.";

/// The id by which `review` lists an entry that wrote no message: that of
/// the first node it could make, the first 16 bytes of
/// `BLAKE3(entry id || 0)`, and not the start of the entry's own id.
fn first_made(entry: &[u8; 32]) -> [u8; 16] {
    let mut h = blake3::Hasher::new();
    h.update(entry).update(&[0]);
    let mut id = [0; 16];
    id.copy_from_slice(&h.finalize().as_bytes()[..16]);
    id
}

/// [`ReviewShown`] of one space `review` lists; `journal` where this device
/// knows it to be the person's journal.
pub fn review_shown(r: &iface::Review, journal: bool, now: &glib::DateTime) -> ReviewShown {
    let journal = journal || r.name == "Your journal";
    let waits = r.changes.as_ref().is_some_and(|c| !c.is_empty());
    let note = if !r.held {
        Some("Not on this device yet: it is reviewed here when it arrives.".to_owned())
    } else if journal {
        Some(JOURNAL_NOTE.to_owned())
    } else if r.latest.is_empty() && !waits {
        Some("Keep all keeps what the device wrote here.".to_owned())
    } else {
        None
    };
    let latest = if journal {
        Vec::new()
    } else {
        // A change that waits is above, with its own two answers: not here
        // once more, as what the device did last.
        let above = |id: &[u8; 16]| {
            let mut all = r.changes.iter().flatten().filter_map(|c| c.id);
            all.any(|c| first_made(&c) == *id)
        };
        r.latest
            .iter()
            .filter(|m| !above(&m.id))
            .map(|m| {
                let when = m.time.map(|t| when(t, now)).unwrap_or_default();
                let text = if m.text.trim().is_empty() {
                    "A file".to_owned()
                } else {
                    m.text.clone()
                };
                let line = if when.is_empty() {
                    text
                } else {
                    format!("{when}: {text}")
                };
                (m.id, line)
            })
            .collect()
    };
    let changes = r
        .changes
        .iter()
        .flatten()
        .filter_map(|c| {
            let line = format!(
                "{} {}, and the group waits for you to say so.",
                lost_device(c.device.as_deref()),
                Change::from(c).did(&r.name)
            );
            Some((c.id?, line))
        })
        .collect();
    ReviewShown {
        space: r.space,
        name: r.name.clone(),
        changes,
        latest,
        held: r.held,
        note,
    }
}

/// Beside a group change in the review: it was the person's own, or not.
pub const KEEP_CHANGE: &str = "Keep";
pub const NOT_ME_CHANGE: &str = "Not me";
/// Under those: what each does.
pub const CHANGE_SAYS: &str =
    "Keep makes it so, and keeps what that device wrote there before it. \
     Not me leaves the group as it was.";

/// The keep button's words: Keep all, or, with some marked, the rest.
pub fn keep_words(marked: usize) -> &'static str {
    if marked == 0 {
        KEEP_ALL
    } else {
        KEEP_THE_REST
    }
}

/// `review-keep` of `space`, leaving out each message marked, and each
/// group change the person says was not them (D334).
pub fn review_keep(
    space: &[u8; 32],
    not_me: &[[u8; 16]],
    changes: &[[u8; 32]],
) -> iface::ReviewKeepArgs {
    iface::ReviewKeepArgs {
        space: Some(crate::records::id(space)),
        not_me: Some(
            not_me
                .iter()
                .map(|m| iface::Bytes::copy_from_slice(m))
                .chain(changes.iter().map(|c| iface::Bytes::copy_from_slice(c)))
                .collect(),
        ),
    }
}

/// Whether a message is one of the person's own that awaits their review
/// (D281): written with a device of theirs since removed, not confirmed
/// yet, and not said already not to be theirs. Each such message offers
/// [`NOT_ME`] where the conversation shows it.
pub fn awaits_review(m: &Message) -> bool {
    m.mine && m.unconfirmed == Some(true) && m.not_theirs != Some(true)
}

/// Beside a space of the review: the conversation where each message that
/// awaits review is shown, with [`NOT_ME`] on every one (D281).
pub const REVIEW_SEE_ALL: &str = "See them in the conversation";

/// The conversation a space of the review is, by the window's key: a
/// group's by its id; a person's by `who`, the start of the contact's
/// identity (D300); for a service that does not say it, by a message
/// awaiting review the window has seen in it (`seen`, a message's id to
/// its conversation's key), or else by its name, where one conversation
/// with a person has it. None where the window cannot tell.
pub fn review_chat(
    r: &iface::Review,
    seen: &std::collections::HashMap<[u8; 16], String>,
    conversations: &[Conversation],
) -> Option<String> {
    if r.group {
        let key = ChatId::Group(r.space).key();
        return conversations.iter().any(|c| c.id == key).then_some(key);
    }
    if let Some(who) = r.who {
        let key = ChatId::Person(who).key();
        return conversations.iter().any(|c| c.id == key).then_some(key);
    }
    if let Some(key) = r.latest.iter().find_map(|m| seen.get(&m.id)) {
        return Some(key.clone());
    }
    let mut named = conversations
        .iter()
        .filter(|c| !c.is_group() && c.name == r.name);
    let one = named.next()?;
    named.next().is_none().then(|| one.id.clone())
}

/// What `review-keep` leaves out of a space: each message ticked in the
/// review, and each marked [`NOT_ME`] in its conversation (`chat`,
/// `marked` a message's id to its conversation's key), once each.
pub fn not_me_marked(
    chat: Option<&str>,
    marked: &std::collections::HashMap<[u8; 16], String>,
    ticked: &[[u8; 16]],
) -> Vec<[u8; 16]> {
    let mut out = ticked.to_vec();
    let mut more: Vec<[u8; 16]> = marked
        .iter()
        .filter(|(_, c)| Some(c.as_str()) == chat)
        .map(|(id, _)| *id)
        .filter(|id| !ticked.contains(id))
        .collect();
    more.sort();
    out.extend(more);
    out
}

/// In the review, of a space's messages marked in its conversation and
/// not among those shown.
pub fn marked_there_line(n: usize) -> String {
    match n {
        1 => "1 more marked as not you in the conversation.".to_owned(),
        n => format!("{n} more marked as not you in the conversation."),
    }
}

/// Said once a space is reviewed.
pub fn review_kept_line(name: &str, not_me: usize) -> String {
    if not_me == 0 {
        format!("Kept what was yours in {name}.")
    } else {
        format!("Kept what was yours in {name}, but for what you marked and what came after it.")
    }
}

/// What is said of someone, or a name they gave themselves, that only the
/// person's old devices noted, in a journal not reviewed yet (D258).
pub const OLD_DEVICES: &str = "noted by your old devices";

/// Under Your journal: each person, and each name someone gave themselves,
/// noted only by the person's old devices (`old_devices` on a *contact*
/// and a *past name*), marked, never hidden (D258).
pub fn journal_people(contacts: &[iface::Contact]) -> Vec<String> {
    let mut out = Vec::new();
    for c in contacts {
        if c.old_devices == Some(true) {
            out.push(format!("{}: {OLD_DEVICES}", c.name));
        }
        for p in c.heard.iter().flatten() {
            if p.old_devices == Some(true) {
                out.push(format!(
                    "{} called themselves \u{201c}{}\u{201d}: {OLD_DEVICES}",
                    c.name, p.name
                ));
            }
        }
    }
    out
}

/// A message of a removed key, shown marked in place, never hidden
/// (`spaces.md#authors`, D212, D230): not confirmed yet, or, after the
/// review, not theirs. `who` is who wrote it, and `recovered` whether they
/// were recovered by guardians, where that is known.
pub fn set_aside_mark(m: &Message, who: &str, recovered: Option<bool>) -> Option<String> {
    if m.not_theirs == Some(true) {
        return Some(if m.mine {
            "You said this wasn't you.".to_owned()
        } else {
            format!("{who} says they didn't write this.")
        });
    }
    if m.unconfirmed != Some(true) {
        return None;
    }
    Some(match (m.mine, recovered) {
        (true, _) => {
            "You haven't confirmed this yet: the device it came from was removed.".to_owned()
        }
        (false, Some(true)) => format!("{who} was recovered and hasn't confirmed this yet."),
        (false, Some(false)) => {
            format!("{who} lost the device this came from and hasn't confirmed it yet.")
        }
        (false, None) => {
            format!("{who} hasn't confirmed this yet: the device it came from was removed.")
        }
    })
}

/// Whom the person guards whose guardian keys a lost device held, on the
/// device that recovered or removed it (D247, D259): the service's words,
/// or, where it gives none, the same from its names.
pub fn lost_held_line(t: &iface::GuardingReply) -> Option<String> {
    if let Some(w) = said_text(t.lost_held_words.as_deref()) {
        return Some(sentence(&w));
    }
    let names = t.lost_held.as_deref().filter(|n| !n.is_empty())?;
    Some(format!(
        "Your lost device held what you need to guard {}. Tell them, so they can make you their \
         guardian again.",
        and_list(names)
    ))
}

// Removing one of the person's devices (`remove-device`).

/// Beside each of the person's other devices.
pub const REMOVE_DEVICE: &str = "Remove…";

/// How a device goes (`spaces.md#authors`, D374): no longer used; lost,
/// and nobody else could have used it, which the service removes the same
/// way; or lost, and somebody might have.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gone {
    Retired,
    Unused,
    MaybeUsed,
}

impl Gone {
    /// `remove-device`'s `lost`: whether what it wrote last is set aside.
    pub fn lost(self) -> bool {
        self == Gone::MaybeUsed
    }
}

/// The first question: each answer, with what follows under it.
pub const REMOVE_RETIRED: &str = "I no longer use it";
pub const RETIRED_SAYS: &str = "What it wrote is kept.";
pub const REMOVE_LOST: &str = "It was lost or stolen";
pub const LOST_SAYS: &str = "You are asked one thing more.";
/// The second, of a lost one (D374), and what counts as no.
pub const COULD_SOMEBODY: &str = "Could somebody else have used it?";
pub const USED_MEANS: &str =
    "If it was locked when it went missing, and nobody else can open it, nobody could have used it.";
pub const NOBODY: &str = "No, nobody else could have used it";
pub const NOBODY_SAYS: &str = "Everything it wrote is kept, for good. If something it wrote \
     arrives only later, you are asked about that.";
pub const SOMEBODY: &str = "Yes, or I'm not sure";
pub const SOMEBODY_SAYS: &str = "The last things it wrote, with nothing of yours from another \
     device after them, are set aside, here and for the people you share with, until you say it \
     was you. Nothing is lost.";
/// While the removal goes on: what the device wrote is fetched first, but
/// of one somebody might have used, of which nothing is.
pub fn removing_line(name: &str) -> String {
    format!("Removing {name}…")
}
pub fn removing_says(gone: Gone) -> &'static str {
    match gone.lost() {
        false => "What it wrote is fetched first. That can take a few seconds.",
        true => "That can take a few seconds.",
    }
}

/// After a lost device nobody else could have used was removed: whom the
/// person guards, whose guardian keys it held all the same (D247, D374).
/// The service notes them only of one somebody might have used, so they
/// are those the person guards now, or said yes to.
pub fn still_held_line(name: &str, t: &iface::GuardingReply) -> Option<String> {
    let mut names: Vec<String> = t.guarding.iter().map(|g| g.name.clone()).collect();
    for n in t.accepted.iter().chain(&t.named_in_change) {
        if !names.contains(n) {
            names.push(n.clone());
        }
    }
    (!names.is_empty()).then(|| {
        format!(
            "{name} held what you need to guard {}. If somebody ever gets into it, tell them, so \
             they can make you their guardian again.",
            and_list(&names)
        )
    })
}
/// After error 5, with the person's words.
pub const REMOVE: &str = "Remove";

pub fn remove_device_title(name: &str) -> String {
    format!("Remove {name}?")
}

pub fn remove_device_says(name: &str) -> String {
    format!(
        "{name} will no longer be one of your devices: from now on it can't read or change \
         anything of yours."
    )
}

/// What the dialog that asks first says: what removing it means, and,
/// from a preview of the removal (`remove-device` `preview`, D305), what
/// it added and what of its work a successor carried, which stay.
pub fn remove_device_body(name: &str, preview: Option<&iface::RemoveDeviceReply>) -> String {
    let mut said = vec![remove_device_says(name)];
    said.extend(preview.iter().flat_map(|r| removal_shown(name, r)));
    said.join("\n\n")
}

/// The service says only the recovery words can (error 5): its words, and
/// what to do.
pub fn remove_words_says(why: &str) -> String {
    format!(
        "{} Type your 24 recovery words to remove it.",
        sentence(why.trim())
    )
}

/// What removing a device says, from `remove-device`'s reply: what it
/// added that stays, which software MUST show (`identity.md`), what
/// became of what it wrote, and what of it a successor carried, which
/// stays there unless the person deletes it (D295).
pub fn removed_lines(
    r: &iface::RemoveDeviceReply,
    lost: bool,
    list: &[Conversation],
) -> Vec<String> {
    let name = &r.name;
    let mut out = vec![if lost {
        format!(
            "Removed {name}. The last things it wrote, and whatever of its still arrives, are set \
             aside, here and for the people you share with, until you say it was you. Nothing is \
             lost."
        )
    } else {
        format!(
            "Removed {name}. Everything it wrote that has arrived is kept. If something it wrote \
             arrives only later, you are asked about that."
        )
    }];
    out.extend(removal_shown(name, r));
    out.extend(changes_after(r, list));
    out
}

/// What the person calls the group a change was made in: as the service
/// names it, or else the one listed here that it left, or moved to.
fn group_of_change(c: &iface::GroupChange, list: &[Conversation]) -> String {
    if let Some(name) = c.name.as_ref().filter(|n| !n.trim().is_empty()) {
        return name.clone();
    }
    list.iter()
        .find(|g| {
            let is = |id: Option<[u8; 32]>| id.is_some() && (g.group == id || g.was == id);
            is(c.group) || is(c.to)
        })
        .map_or("a group".to_owned(), |g| g.name.clone())
}

/// Before a device is removed: what it changed in the person's groups, and
/// what becomes of each if somebody might have used it (D334, D374). What
/// was no doing of a thief's stays as it is.
pub fn changes_before(
    name: &str,
    r: &iface::RemoveDeviceReply,
    list: &[Conversation],
) -> Vec<String> {
    let mut out: Vec<String> = r
        .kept_changes
        .iter()
        .flatten()
        .map(|k| {
            let then = if kept_undoable(k) {
                "That stays so; if somebody might have used it, you can undo it after."
            } else {
                "That stays so."
            };
            format!("{name} {}. {then}", kept_did(k))
        })
        .collect();
    out.extend(r.waiting_changes.iter().flatten().map(|c| {
        let group = group_of_change(c, list);
        let then = if c.handed_to.is_some() {
            "If somebody might have used it, that is undone, unless you say it was you."
        } else {
            "If somebody might have used it, the group waits for you to say whether that was you."
        };
        format!("{name} {}. {then}", Change::from(c).did(&group))
    }));
    out
}

/// After a lost device was removed: what it changed in the person's groups
/// and whom it added, each with where to undo it or say it was them.
fn changes_after(r: &iface::RemoveDeviceReply, list: &[Conversation]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for k in r.kept_changes.iter().flatten() {
        let then = if kept_undoable(k) {
            "You can undo it, if this wasn't you."
        } else {
            &k.undo
        };
        out.push(format!("{} {then}", kept_change_line(k)));
    }
    for c in r.waiting_changes.iter().flatten() {
        let group = group_of_change(c, list);
        let did = format!(
            "{} {}",
            lost_device(c.device.as_deref().or(Some(&r.name))),
            Change::from(c).did(&group)
        );
        out.push(if c.handed_to.is_some() {
            format!("{did}. That was undone. If it was you, say so in {group}.")
        } else {
            format!("{did}, and the group waits for you to say so, in your review.")
        });
    }
    for k in r.kept_members.iter().flatten() {
        out.push(kept_member_line(k, true));
    }
    let kept = r.kept_changes.as_deref().unwrap_or_default().len()
        + r.kept_members.as_deref().unwrap_or_default().len();
    if kept > 0 {
        out.push("You find these at the top of the window, until you press OK there.".to_owned());
    }
    out
}

/// What a removal of the device `name` leaves, as `remove-device` says it,
/// done or previewed: the devices and members it added, which stay, and
/// what of its work a successor carried.
fn removal_shown(name: &str, r: &iface::RemoveDeviceReply) -> Vec<String> {
    let mut out = Vec::new();
    if let Some(keys) = r.keys_added.as_deref().filter(|k| !k.is_empty()) {
        out.push(format!(
            "{name} added {}, which stay your devices until you remove them too.",
            and_list(keys)
        ));
    }
    for m in r.members_added.iter().flatten() {
        // Those who stay only because this removal kept them are said by
        // themselves, with who can take them out (D338).
        let kept = r.kept_members.as_deref().unwrap_or_default();
        let said = |who: &String| kept.iter().any(|k| k.space == m.space && k.member == *who);
        let left: Vec<String> = m.members.iter().filter(|w| !said(w)).cloned().collect();
        if !left.is_empty() {
            out.push(format!(
                "{name} added {} to {}; they stay until its owner takes them out.",
                and_list(&left),
                m.name
            ));
        }
    }
    out.extend(carried_lines(
        name,
        r.carried.as_deref().unwrap_or_default(),
    ));
    out
}

/// A wait, as the service says a guardians' delay: "3 days", "1 hour".
pub fn delay_text(secs: u64) -> String {
    let (n, unit) = match secs {
        s if s % 86_400 == 0 && s > 0 => (s / 86_400, "day"),
        s if s % 3600 == 0 && s > 0 => (s / 3600, "hour"),
        s if s % 60 == 0 && s > 0 => (s / 60, "minute"),
        s => (s, "second"),
    };
    format!("{n} {unit}{}", if n == 1 { "" } else { "s" })
}

/// A day, as `2026-11-21`, in this person's own time.
pub fn local_day(ms: u64) -> Option<String> {
    let t = glib::DateTime::from_unix_local((ms / 1000) as i64).ok()?;
    t.format("%Y-%m-%d").ok().map(|s| s.to_string())
}

/// Under the name of someone their guardians recovered: the wait from the
/// guardians' delay (`recovered_delay`) and the day from when this device
/// first saw those guardians (`recovered_seen`), in local time. Without
/// the delay (an older service) the service's own words (`recovered`).
pub fn recovered_line(
    name: &str,
    text: Option<&str>,
    seen: Option<u64>,
    delay: Option<u64>,
) -> Option<String> {
    let text = text?;
    let Some(delay) = delay else {
        return Some(format!("{name} {text}"));
    };
    let wait = delay_text(delay);
    Some(match seen.and_then(local_day) {
        Some(day) => format!(
            "{name} was recovered by guardians they had chosen by {day}, after {wait}. If in \
             doubt, check with them in person."
        ),
        None => format!(
            "{name} was recovered by guardians, after {wait}. These guardians were new to this \
             device when the recovery came. Check with {name} another way."
        ),
    })
}

/// A sentence the service gave, read by name: kept for the proofs that
/// read the old way (`same_reading`).
#[cfg(test)]
pub fn said(v: &api::Value) -> Option<String> {
    said_text(v.as_str())
}

/// A sentence the service gave, if it gave one: that a device speaks a
/// Cardinal this one cannot read (`unreadable`), which clears once they
/// sync.
pub fn said_text(v: Option<&str>) -> Option<String> {
    let t = v?.trim();
    (!t.is_empty()).then(|| t.to_owned())
}

/// Beside a member this device knows to be contested or frozen: which of
/// the two, in the list's words (D276), then what the service says.
pub fn member_untrusted_lines(m: &iface::Member) -> Vec<String> {
    let mark = match (m.frozen == Some(true), m.contested == Some(true)) {
        (true, _) => Some("Can no longer be trusted"),
        (false, true) => Some("Contested"),
        _ => None,
    };
    mark.map(str::to_owned)
        .into_iter()
        .chain(said_text(m.untrusted.as_deref()))
        .collect()
}

/// What is said beneath a group's members of those who have left it, or
/// nothing if nobody has.
pub fn left_line(members: &[iface::Member]) -> Option<String> {
    let names: Vec<&str> = members
        .iter()
        .filter(|m| m.left)
        .map(|m| &*m.name)
        .collect();
    (!names.is_empty()).then(|| format!("Left the group: {}", names.join(", ")))
}

/// "1 thing" or "3 things".
fn things(n: u64) -> String {
    match n {
        1 => "1 thing".to_owned(),
        n => format!("{n} things"),
    }
}

impl Conversation {
    /// Whether this person can still write here: not in a group that has
    /// ended for them, which is kept only to read.
    pub fn open(&self) -> bool {
        self.ended.is_none()
    }

    /// A quiet note in a group that moved on and carries on here: who
    /// moved it, and what that changed, as the service says, until the
    /// person has seen it. A service that says only that it moved on
    /// (no `role`, no `moved`) gets a note that says only that.
    pub fn moved_line(&self) -> Option<String> {
        if !self.open() {
            return None;
        }
        if let Some(line) = self.confirm_line() {
            return Some(line);
        }
        if let Some(m) = &self.moved {
            let by = if m.by.is_empty() { "Its owner" } else { &m.by };
            if m.fresh {
                return Some(format!(
                    "{by} started {}. {FRESH_LEFT}",
                    fresh_name(&self.name)
                ));
            }
            if let Some(to) = m.handed_to.as_deref().filter(|h| !h.is_empty()) {
                return Some(format!(
                    "{by} handed {} to {}. It carries on here with what it had.",
                    self.name,
                    named(to)
                ));
            }
            let did = changes(&m.taken_out, &m.roles, &self.name, false);
            let what = if did.is_empty() {
                format!("{by} moved {} on.", self.name)
            } else if m.taken_out.is_empty() {
                format!("{by} {} in {}.", and_list(&did), self.name)
            } else {
                format!("{by} {}.", and_list(&did))
            };
            return Some(format!("{what} It carries on here with what it had."));
        }
        (self.was.is_some() && self.role.is_none()).then(|| {
            format!(
                "{} moved on: its owner took someone out of it, or changed what someone may do \
                 there. It carries on here with what it had.",
                self.name
            )
        })
    }

    /// Whether the group moved on to something this software cannot
    /// check (D112): closed here, not ended. The service says so in D132's
    /// words: "This app can't follow Garden club: it uses a format this app
    /// doesn't read".
    pub fn cannot_follow(&self) -> bool {
        self.ended
            .as_deref()
            .is_some_and(|e| e.trim().starts_with("This app can't follow "))
    }

    /// Why a group ended here, and that it stays to read. One this
    /// software cannot follow (D112) has not ended: the service's sentence,
    /// and that it stays as it was.
    pub fn ended_line(&self) -> Option<String> {
        let why = self.ended.as_deref()?.trim().trim_end_matches('.');
        if self.cannot_follow() {
            return Some(format!(
                "{why}. What was written here stays, to read, and nothing new can be written \
                 here."
            ));
        }
        Some(format!(
            "{} has ended: {why}. What was written here until then stays, to read. Nothing new \
             can be written here.",
            self.name
        ))
    }

    /// What this device wrote that the group's owner did not carry when
    /// it moved on (D106): nothing is sent again on its own, so the person
    /// may send it again, as new, or leave it.
    pub fn held_back_line(&self) -> Option<String> {
        let n = self.held_back;
        (n > 0 && self.open()).then(|| {
            let (was, it) = if n == 1 {
                ("was", "it")
            } else {
                ("were", "them")
            };
            format!(
                "{} you wrote {was} not carried into {}. Send {it} again, and everyone in it \
                 will see {it}.",
                things(n),
                self.name
            )
        })
    }

    /// What this device wrote that was not carried when the group moved
    /// on, and that cannot be sent again: their role there no longer lets
    /// them, or it changed what the group does not have and is not theirs.
    pub fn not_posted_line(&self) -> Option<String> {
        let n = self.not_posted;
        (n > 0 && self.open()).then(|| {
            let (was, it) = if n == 1 {
                ("was", "it")
            } else {
                ("were", "them")
            };
            let why = if self.role.is_none() || self.reader() {
                format!("your role there no longer lets you send {it} again")
            } else if n == 1 {
                "can't be sent again: it changed something of somebody else's that isn't there"
                    .to_owned()
            } else {
                "can't be sent again: they changed things of somebody else's that aren't there"
                    .to_owned()
            };
            format!(
                "{} you wrote {was} not carried into {}, and {why}.",
                things(n),
                self.name
            )
        })
    }

    /// Whether the note of how the group moved on, as the service says
    /// it, waits for the person to say they have seen it.
    pub fn moved_note(&self) -> bool {
        self.moved.is_some() && self.open()
    }

    /// Whether the OK to the note is the person's word that a move another
    /// of their devices made stands (`group-confirm-move`), not only that
    /// they saw it (`group-moved-seen`).
    pub fn confirm_move(&self) -> bool {
        self.moved_note() && !self.moves_to_confirm().is_empty()
    }

    /// The moves the OK confirms, by the group each left: those
    /// `to_confirm` lists, as they are shown (a service without it: the
    /// `confirm` list). One that arrives after the note is drawn is not
    /// among them, and is asked about again.
    pub fn moves_to_confirm(&self) -> Vec<[u8; 32]> {
        if self.to_confirm.is_empty() {
            return self.confirm.clone();
        }
        let ids = self.to_confirm.iter().filter_map(|m| m.group);
        ids.collect()
    }

    /// Where each of those moves went, in the same order (`to`), as the
    /// service names a move by the group it left and the one it moved to;
    /// empty where the service does not say for every one of them, which
    /// it then takes from the groups alone.
    pub fn moves_confirmed_to(&self) -> Vec<[u8; 32]> {
        let shown: Vec<&Moved> = self
            .to_confirm
            .iter()
            .filter(|m| m.group.is_some())
            .collect();
        let to: Vec<[u8; 32]> = shown.iter().filter_map(|m| m.to).collect();
        if to.len() == shown.len() {
            to
        } else {
            Vec::new()
        }
    }

    /// The question while a move another of this person's devices made
    /// waits for their word, which only a group handed on does (D334):
    /// "Your phone handed Garden club to Cy. Was this you?"
    fn confirm_line(&self) -> Option<String> {
        if !self.confirm_move() {
            return None;
        }
        // every move awaiting the OK, the earliest first, as each was made
        let shown: Vec<&Moved> = if self.to_confirm.is_empty() {
            self.moved.iter().collect()
        } else {
            self.to_confirm
                .iter()
                .filter(|m| m.group.is_some())
                .rev()
                .collect()
        };
        let said: Vec<String> = shown.iter().map(|m| self.move_said(m)).collect();
        Some(format!("{} Was this you?", said.join(" ")))
    }

    /// One move another of this person's devices made: "Your phone removed
    /// Cy from Garden club."
    fn move_said(&self, m: &Moved) -> String {
        let by = match m.device.as_deref().map(str::trim) {
            Some(d) if !d.is_empty() => format!("Your {d}"),
            _ => "Another of your devices".to_owned(),
        };
        let roles: Vec<(&str, &str)> = m.roles.iter().map(|r| (&*r.name, &*r.to)).collect();
        let did = did_to(&self.name, &m.taken_out, &roles, m.handed_to.as_deref());
        let what = if m.fresh && did.is_empty() {
            format!(
                "started {}, leaving behind what was deleted",
                fresh_name(&self.name)
            )
        } else if did.is_empty() {
            format!("moved {} on", self.name)
        } else {
            and_list(&did)
        };
        format!("{by} {what}.")
    }

    /// Whether the service says this person reads here and cannot write.
    pub fn reader(&self) -> bool {
        self.role.as_deref() == Some("reader")
    }

    /// Each change this person made to the group that did not take, one
    /// line each, where the service says what they were; otherwise
    /// [`Conversation::did_not_stand_line`]. One made by a device of theirs
    /// that `gone` says is no longer theirs fell with its removal, and is
    /// said as D260 says it: "Your lost phone removed Cy from Garden club.
    /// That was undone."; or, where it waits for the person's review, that
    /// it does (D334).
    pub fn did_not_stand_lines(&self, gone: &dyn Fn(&str) -> bool) -> Vec<String> {
        if self.did_not_stand_changes.is_empty() {
            return self.did_not_stand_line().into_iter().collect();
        }
        self.did_not_stand_changes
            .iter()
            .filter(|c| !c.hand_on_fell())
            .map(|c| {
                // The service says so (D282); before it did, the window
                // looked for the device among the person's.
                if let Some(device) = c.device.as_deref().filter(|d| c.lost || gone(d)) {
                    return fell_line(device, c, &self.name);
                }
                let doing = changes(&c.taken_out, &c.roles, &self.name, true);
                if doing.is_empty() {
                    format!(
                        "A change you made to who is in {} did not take: another change was \
                         made at the same time, and that one stands. Look at who is in it now, \
                         and make it again if you still want to.",
                        self.name
                    )
                } else {
                    let mut what = and_list(&doing);
                    if !c.taken_out.is_empty() && c.roles.is_empty() {
                        // "taking Bo out of Choir" names the group already
                    } else if c.taken_out.is_empty() {
                        what = format!("{what} in {}", self.name);
                    }
                    format!(
                        "A change you made did not take: {what}. Another change was made at \
                         the same time, and that one stands. Make yours again if you still \
                         want it."
                    )
                }
            })
            .collect()
    }

    /// Changes this person made to the group that did not take, since
    /// another was made at the same time and stands instead.
    pub fn did_not_stand_line(&self) -> Option<String> {
        let n = self.did_not_stand.len();
        (n > 0).then(|| {
            let (what, it) = if n == 1 {
                ("A change you made".to_owned(), "it")
            } else {
                (format!("{n} changes you made"), "them")
            };
            format!(
                "{what} to who is in {} did not take: another change was made at the same \
                 time, and that one stands. Look at who is in it now, and make {it} again if \
                 you still want to.",
                self.name
            )
        })
    }
}

/// A succession a lost device of the person's made, which fell with its
/// removal (D252, D260), or waits for the person's review (D334).
fn fell_line(device: &str, c: &Change, group: &str) -> String {
    let did = c.did(group);
    if c.waits {
        format!(
            "{} {did}, and the group waits for you to say so.",
            lost_device(Some(device))
        )
    } else {
        format!("{} {did}. That was undone.", lost_device(Some(device)))
    }
}

/// A group a lost device of the person's handed on, which was undone with
/// it, until they say it was them (D334): the line, and what the yes
/// names, the group it left and the one it moved to.
#[derive(Clone, Debug, PartialEq)]
pub struct HandOnFell {
    pub line: String,
    pub to: [u8; 32],
}

impl Change {
    /// Whether it handed the group on, and fell with the lost device that
    /// did: its person may still say it was them.
    fn hand_on_fell(&self) -> bool {
        self.lost
            && !self.waits
            && self.to.or(self.group).is_some()
            && self.handed_to.as_deref().is_some_and(|h| !h.is_empty())
    }
}

impl Conversation {
    /// Each hand-on that fell with a lost device, to be asked about.
    pub fn hand_ons_fell(&self) -> Vec<HandOnFell> {
        self.did_not_stand_changes
            .iter()
            .filter(|c| c.hand_on_fell())
            .filter_map(|c| {
                Some(HandOnFell {
                    line: format!(
                        "{} {}. That was undone. Was it you?",
                        lost_device(c.device.as_deref()),
                        c.did(&self.name)
                    ),
                    to: c.to.or(c.group)?,
                })
            })
            .collect()
    }

    /// Whether a change here waits for the person's review.
    pub fn change_waits(&self) -> bool {
        self.did_not_stand_changes.iter().any(|c| c.waits)
    }
}

/// The answers where a group was handed on by another device.
pub const WAS_ME: &str = "Yes, it was me";
pub const WAS_NOT_ME: &str = "No";
/// Beside a change that waits for the review: the way to it.
pub const REVIEW_IT: &str = "Review";

/// After No: what it means, and what undoes it.
pub fn not_me_handed_says(device: Option<&str>) -> String {
    let (it, this) = match device.map(str::trim).filter(|d| !d.is_empty()) {
        Some(d) => (format!("your {d}"), format!("your {d}")),
        None => (
            "that device".to_owned(),
            "the device that did it".to_owned(),
        ),
    };
    format!(
        "Then someone else may be using {it}. Under Your devices, remove {this}, say it was lost \
         or stolen, and that somebody else could have used it: the group comes back to you."
    )
}

/// The id under which a conversation is listed now, where `id` is a
/// group's old one that it moved on from and is no longer listed; nothing
/// where it is listed as it is, or is gone.
pub fn moved_to(list: &[Conversation], id: &str) -> Option<String> {
    if list.iter().any(|c| c.id == id) {
        return None;
    }
    // Each successor names only the one before it: one that moved on
    // twice while the window was away is not found, and the window shows
    // nobody, as for a group that is gone. By the window's key for the
    // one it was.
    let was = |c: &&Conversation| c.was.is_some_and(|w| ChatId::Group(w).key() == id);
    let next = list.iter().find(was)?;
    Some(next.id.clone())
}

/// Says the note of how a group moved on was seen (`group-moved-seen`).
pub const MOVED_SEEN: &str = "OK";

/// Sends again what was not carried ([`Conversation::held_back_line`]).
pub const SEND_AGAIN: &str = "Send again";

/// The roles in a group, as the service names them, with what each is
/// called and what it may do.
pub const ROLES: [(&str, &str, &str); 3] = [
    ("reader", "Reader", "Can read, and cannot write"),
    ("member", "Member", "Can read and write"),
    ("admin", "Admin", "Can also add people and rename the group"),
];

/// What a role is called, from the service's name for it.
pub fn role_name(role: &str) -> &'static str {
    match role {
        "owner" => "Owner",
        "admin" => "Admin",
        "reader" => "Reader",
        _ => "Member",
    }
}

/// The roles this person may give a member, from this person's role and
/// theirs: the owner any, an admin only a higher one than they have; the
/// owner's own, nobody. Empty: there is nothing to change.
pub fn roles_offered(mine: &str, theirs: &str) -> Vec<&'static str> {
    let rank = |r: &str| match r {
        "owner" => 3,
        "admin" => 2,
        "reader" => 0,
        _ => 1,
    };
    if theirs == "owner" {
        return Vec::new();
    }
    let offered: Vec<&'static str> = match mine {
        "owner" => ROLES.iter().map(|r| r.0).collect(),
        "admin" => ROLES
            .iter()
            .map(|r| r.0)
            .filter(|r| rank(r) > rank(theirs))
            .collect(),
        _ => Vec::new(),
    };
    // Only another role than theirs is a change.
    if offered.iter().all(|r| *r == theirs) {
        return Vec::new();
    }
    offered
}

/// Whether this person may take someone out of a group: its owner alone,
/// and not themselves, nor the owner.
pub fn may_take_out(mine: &str, theirs: &str, them_you: bool) -> bool {
    mine == "owner" && theirs != "owner" && !them_you
}

/// Above taking someone out of a group.
pub fn take_out_title(who: &str, group: &str) -> String {
    format!("Take {who} out of {group}?")
}

/// What taking someone out of a group does, said before it is done.
pub fn take_out_says(who: &str, group: &str) -> String {
    format!(
        "{group} carries on without {who}, for everyone else. {who} keeps what they already \
         have from it, and will not see anything new. They are told the group ended for them. \
         {}",
        replaces_line(group)
    )
}

/// The answer that takes them out.
pub const TAKE_OUT: &str = "Take out";

/// Said once they are out.
pub fn taken_out_line(who: &str, group: &str) -> String {
    format!("{who} is out of {group}. It carries on without them.")
}

/// Whether the owner may ask a member to take the group on (D293): only
/// its owner, of someone else still in it whom this device does not know
/// to be frozen.
pub fn may_hand_on(mine: &str, m: &iface::Member) -> bool {
    mine == "owner" && !m.you && m.role != "owner" && still_in(m) && m.frozen != Some(true)
}

/// Beside a member, to the owner: ask them to take the group on.
pub const HAND_ON: &str = "Hand the group on…";
/// Beside a member asked already: take the ask back.
pub const WITHDRAW_ASK: &str = "Withdraw the ask";

/// Above asking someone to take a group on.
pub fn hand_on_title(who: &str, group: &str) -> String {
    format!("Hand {group} on to {who}?")
}

/// What asking someone to take a group on does, said before it is asked
/// (D293, D298: the group sees the ask).
pub fn hand_on_says(who: &str, group: &str) -> String {
    format!(
        "{who} is asked whether to take {group} on. If they say yes, they own it and look \
         after it, and you stay in it as an admin. Everyone in {group} can see that you asked."
    )
}

/// The answer that asks.
pub const HAND_ON_ASK: &str = "Ask";

/// Said once the ask is sent, or taken back.
pub fn hand_on_asked_line(who: &str, group: &str, ask: bool) -> String {
    if ask {
        format!("Asked {who} to take {group} on.")
    } else {
        format!("You no longer ask {who} to take {group} on.")
    }
}

/// To the owner, of each member asked who has not taken it on (D293).
pub fn asked_take_on_line(who: &str) -> String {
    format!("{who} hasn't taken it on yet.")
}

/// Beside that line.
pub const WITHDRAW: &str = "Withdraw";

/// To the member asked: what taking it on means (spaces.md, Handed on).
pub fn take_on_says(owner: &str, group: &str) -> String {
    format!("{owner} wants to hand {group} to you. You would look after it. Take it on?")
}

/// The member's yes.
pub const TAKE_IT_ON: &str = "Take it on";

/// Said once the member answered.
pub fn took_on_line(group: &str, yes: bool) -> String {
    if yes {
        format!("You are taking {group} on. Everyone in it is asked to stay in it with you.")
    } else {
        format!("You said no to taking {group} on.")
    }
}

/// The members of a group this person owns whom they asked to take it on,
/// by name and id, in the order the service gives them.
pub fn asked_take_on(c: &Conversation) -> Vec<(String, [u8; 8])> {
    c.asked_take_on
        .iter()
        .cloned()
        .zip(c.asked_take_on_ids.iter().copied())
        .collect()
}

/// Whether `id` was asked to take the group on and has not answered yes.
pub fn was_asked_take_on(c: &Conversation, id: &[u8; 8]) -> bool {
    c.asked_take_on_ids.contains(id)
}

/// To the owner, in About the group: start it fresh (D294).
pub const START_FRESH: &str = "Start fresh…";

/// Above starting a group fresh.
pub fn start_fresh_title(group: &str) -> String {
    format!("Start {group} fresh?")
}

/// What a fresh start does, said before it is done (D294): deleted things
/// are left behind.
pub fn start_fresh_says(group: &str) -> String {
    format!(
        "Everyone in {group} goes on in a fresh start of it, with the same roles and what is \
         there now. Messages and files that were deleted are left behind, and can't be brought \
         back there. Whoever you add afterwards sees only what is there from then on."
    )
}

/// The answer that starts it fresh.
pub const START_FRESH_ANSWER: &str = "Start fresh";

/// "Barn fresh": what a fresh start did to a group.
fn fresh_name(group: &str) -> String {
    format!("{group} fresh")
}

/// To the members a fresh start moved (D305), after who started it.
pub const FRESH_LEFT: &str =
    "Messages and files that were deleted were left behind, and can't be brought back here.";

/// Said once it is done.
pub fn started_fresh_line(group: &str) -> String {
    format!("Started {group} fresh. What was deleted was left behind.")
}

/// To whoever added them, of a group that moved on: whom they added after
/// the cut, whom the group now does not hold (D295), to add again or not.
pub fn not_added_line(names: &[String], group: &str) -> Option<String> {
    (!names.is_empty()).then(|| {
        format!(
            "You added {} to {group} just as it moved on, so they aren't in it now. Add them \
             again, or leave them out.",
            and_list(names)
        )
    })
}

/// Beside the note: puts it aside (`group-not-added-seen`, D305).
pub const NOT_ADDED_SEEN: &str = "OK";

/// Beside one of them.
pub fn add_again(name: &str) -> String {
    format!("Add {name} again")
}

/// Whom a group does not hold that this person added, by name and id.
pub fn not_added(c: &Conversation) -> Vec<(String, [u8; 8])> {
    c.not_added
        .iter()
        .cloned()
        .zip(c.not_added_ids.iter().copied())
        .collect()
}

/// What a removed device wrote that a successor carried, which stays
/// valid there (D295, `spaces.md#work-a-successor-already-carried`), one
/// line for each group, said where the removal is: `device` is its name.
pub fn carried_lines(device: &str, carried: &[iface::CarriedWork]) -> Vec<String> {
    carried
        .iter()
        .filter(|w| !w.messages.is_empty() || w.other > 0)
        .map(|w| {
            let mut what = Vec::new();
            match w.messages.len() {
                0 => {}
                1 => what.push("1 message".to_owned()),
                n => what.push(format!("{n} messages")),
            }
            match w.other {
                0 => {}
                1 => what.push("1 other thing".to_owned()),
                n => what.push(format!("{n} other things")),
            }
            format!(
                "What {device} wrote in {} before the group moved on stays there: {}.",
                w.name,
                and_list(&what)
            )
        })
        .collect()
}

/// Under those lines, where any message can be deleted.
pub const DELETE_CARRIED: &str = "Delete its messages";

/// Said once they are deleted.
pub fn carried_deleted_line(n: usize) -> String {
    match n {
        1 => "Deleted 1 message.".to_owned(),
        n => format!("Deleted {n} messages."),
    }
}

/// A recovery of this person's that their guardians endorsed and that is
/// not in effect (`pending`, D292, D298), or a change of their guardians
/// another of their devices made (D305): what every device of theirs
/// shows, above the chats, until it is in effect or something else of the
/// same policy is, and the fingerprint to object with, none once objected.
#[derive(Clone, Debug, PartialEq)]
pub struct RecoveryAlert {
    pub lines: Vec<String>,
    pub object: Option<String>,
}

/// The alert's first line, identity.md's words.
pub const RECOVERY_ALERT: &str = "A recovery of you is under way. If this isn't you, object.";

/// The answer: `guardians-object`.
pub const OBJECT: &str = "Object";

/// In place of Object on a device that is not an admin, which the service
/// refuses ("only an admin device may object", identity.md).
pub const OBJECT_ELSEWHERE: &str = "Only your admin devices can object. Object from one of them.";

/// Said once the objection is sent.
pub const OBJECTED_SAID: &str = "Your guardians now wait twice as long. Tell them it is not you.";

/// Each recovery of this person's under way that the guardians endorsed,
/// then each change of their guardians another device of theirs made, from
/// `guardians`, as of `now` (ms, this computer's clock); with Object where
/// this device `may_object` (an admin's).
pub fn recovery_alerts(
    m: &iface::GuardiansReply,
    now: u64,
    may_object: bool,
) -> Vec<RecoveryAlert> {
    let recoveries = m
        .recoveries
        .iter()
        .filter(|r| r.pending == Some(true) && !r.in_effect)
        .map(|r| {
            let lines = vec![
                RECOVERY_ALERT.to_owned(),
                format!(
                    "Someone asked your guardians to recover who you are, on a new device that \
                     shows “{}”: {} of them agreed, {} confirmed.",
                    r.fingerprint, r.endorsed, r.confirmed
                ),
            ];
            alert(lines, r.objected, &r.fingerprint, may_object)
        });
    // A change of their guardians that another of their devices made
    // (`device`, D305), on every device but that one, in clients.md's words
    // and the guardians page's own sentence, with Object until objected.
    let changes = m
        .changes
        .iter()
        .filter(|c| c.in_effect != Some(true))
        .filter_map(|c| {
            let device = c
                .device
                .as_deref()
                .map(str::trim)
                .filter(|d| !d.is_empty())?;
            let mut lines = vec![change_alert(device)];
            let shown = own_change(
                c.names.as_deref().unwrap_or_default(),
                c.threshold,
                c.confirmed,
                c.needed.unwrap_or(0),
                c.waits_until_ms,
                c.objected,
                &c.fingerprint,
                now,
            );
            if let Some(Shown::Line(line, _)) = shown.first() {
                lines.push(line.clone());
            }
            Some(alert(lines, c.objected, &c.fingerprint, may_object))
        });
    recoveries.chain(changes).collect()
}

/// An alert's card: once objected, that it was, without Object; on a
/// device that cannot object, where to object from.
fn alert(mut lines: Vec<String>, objected: bool, print: &str, may_object: bool) -> RecoveryAlert {
    if objected {
        lines.push(OBJECTED.to_owned());
    } else if !may_object {
        lines.push(OBJECT_ELSEWHERE.to_owned());
    }
    RecoveryAlert {
        lines,
        object: (!objected && may_object).then(|| print.to_owned()),
    }
}

/// The alert's first line for a change of guardians, clients.md's words:
/// "Your phone asked to change your guardians. If this isn't you, object."
pub fn change_alert(device: &str) -> String {
    format!("Your {device} asked to change your guardians. If this isn't you, object.")
}

/// Above changing someone's role in a group.
pub fn role_title(who: &str, group: &str) -> String {
    format!("{who}'s role in {group}")
}

/// Under the roles: what a lower one does.
pub const LOWER_ROLE_SAYS: &str = "A lower role moves the group on, as taking someone out does: \
    everyone's devices follow by themselves, and the group carries on as it was.";

/// In place of the field, for a reader.
pub fn reader_line(group: &str) -> String {
    format!("You can read {group}, and not write in it.")
}

/// The answer that changes it.
pub const CHANGE_ROLE: &str = "Change";

/// Said once a role is changed.
pub fn role_changed_line(who: &str, role: &str, group: &str) -> String {
    format!("{who} is now {} in {group}.", a_role(role))
}

pub(crate) fn a_role(role: &str) -> String {
    match role {
        "admin" => "an admin".to_owned(),
        "owner" => "the owner".to_owned(),
        r => format!("a {}", role_name(r).to_lowercase()),
    }
}

/// What is said beneath a group's members of those taken out of it, or
/// nothing if nobody was.
pub fn taken_out_members_line(members: &[iface::Member]) -> Option<String> {
    let names: Vec<&str> = members
        .iter()
        .filter(|m| taken_out(m))
        .map(|m| &*m.name)
        .collect();
    (!names.is_empty()).then(|| format!("Taken out of the group: {}", names.join(", ")))
}

/// What is said of data an earlier version of Cardinal wrote.
pub const OLD_DATA: &str =
    "Cardinal Contact's data on this device was written by an earlier version, \
    and this version cannot read it. Nothing was changed. Keep using the earlier version, or \
    copy out the files you want with it and then start again here.";
/// And of data a later version wrote.
pub const LATER_DATA: &str = "Cardinal Contact's data on this device was written by a later version, \
    and this version cannot read it. Nothing was changed. Update Cardinal Contact on this device to \
    use it.";
/// And where it cannot be told which.
pub const OTHER_DATA: &str =
    "Cardinal Contact's data on this device was written by another version, \
    and this version cannot read it. Nothing was changed.";

/// And of data whose marker is there and cannot be read.
pub const UNREADABLE_DATA: &str =
    "Cardinal Contact cannot tell what its data on this device is, so it \
    has not started. Nothing was changed.";

/// What to say when the service will not start on the data it finds, from
/// what its program said when asked (`cardinal store`). Nothing, if the
/// data is this version's or there is none: then the service is only not
/// running.
pub fn refusal(said: &iface::StoreReply) -> Option<&'static str> {
    match (&*said.store, said.written_by.as_deref().unwrap_or("")) {
        ("unreadable", _) => Some(UNREADABLE_DATA),
        ("other", "earlier") => Some(OLD_DATA),
        ("other", "later") => Some(LATER_DATA),
        ("other", _) => Some(OTHER_DATA),
        _ => None,
    }
}

/// What the id of a group's conversation starts with, to tell it from a
/// person's.
pub const GROUP_ID: &str = "g:";

/// The colour of someone's initial, the same in every client (design
/// language §7): the first 4 bytes of their id, big-endian, mod 8, into
/// AdwAvatar's eight colours. A group's id is read without its mark.
pub fn avatar_colour(id: &str) -> usize {
    let hex = id.strip_prefix(GROUP_ID).unwrap_or(id);
    let first: String = hex.chars().take(8).collect();
    u32::from_str_radix(&first, 16).map_or(0, |n| (n % 8) as usize)
}

/// The eight colours, in order: blue, cyan, green, yellow, orange, red,
/// purple, brown; with dark text (#1e1e1e) on each.
pub const AVATAR_COLOURS: [&str; 8] = [
    "#83b6ec", "#7ad9f1", "#8de6b1", "#f8e359", "#ffcb62", "#f78773", "#e973ab", "#cb9361",
];

/// What a chat's row in Chats shows, besides the name: the time of the
/// last message, the preview, and how many are unread. A live offer is the
/// row's preview and counts as unread (design language §2).
pub fn row_preview(c: &Conversation, offer: Option<(&str, u64)>) -> (String, u64) {
    match offer {
        Some((says, n)) => (says.to_owned(), c.unread + n),
        None => (c.preview(), c.unread),
    }
}

/// The unread badge's name: "4 unread".
pub fn unread_words(n: u64) -> String {
    format!("{n} unread")
}

impl Conversation {
    /// A group, as the list of people shows it.
    /// A group read by name: the old way, kept for the tests.
    #[cfg(test)]
    pub fn of_group(mut g: Conversation) -> Conversation {
        g.chat = g.group.map_or(ChatId::None, ChatId::Group);
        g.id = format!(
            "{GROUP_ID}{}",
            g.group.map(|g| crate::records::hex(&g)).unwrap_or_default()
        );
        g.trusted = true;
        g
    }

    pub fn is_group(&self) -> bool {
        self.group.is_some()
    }

    /// Whether the name shown is what this person calls them, and not
    /// the name they gave themselves.
    pub fn is_own(&self) -> bool {
        self.own != Some(false)
    }

    /// What a person's picture shows until they have one.
    pub fn initial(&self) -> String {
        let first = self.name.chars().next().unwrap_or('?');
        first.to_uppercase().collect()
    }

    /// The line under a name: presence for a person ("Online", "Not
    /// connected"), how many for a group. How they are reached is said one
    /// level down, in Details › Connection ([`Conversation::connection`]).
    pub fn standing(&self) -> String {
        if self.cannot_follow() {
            "This app can't follow it".to_owned()
        } else if self.ended.is_some() {
            "Ended".to_owned()
        } else if self.is_group() {
            people(self.members)
        } else if self.connected {
            "Online".to_owned()
        } else {
            "Not connected".to_owned()
        }
    }

    /// How this device is in touch with them right now, for Details ›
    /// Connection.
    pub fn connection(&self) -> &'static str {
        match (self.connected, self.relayed) {
            (true, false) if self.nearby => "Connected nearby, on this network", // technical: Connection
            (true, false) => "Connected directly", // technical: Connection
            (true, true) => "Connected through an always-on device",
            (false, _) => "Not connected right now",
        }
    }

    /// The last thing said, on one line, for the list of people.
    pub fn preview(&self) -> String {
        let one_line = |text: &str| text.split_whitespace().collect::<Vec<_>>().join(" ");
        match &self.last {
            Some(l) if l.mine => format!("You: {}", one_line(&l.text)),
            Some(l) => match &l.from {
                Some(from) if self.is_group() => format!("{from}: {}", one_line(&l.text)),
                _ => one_line(&l.text),
            },
            None => "No messages yet".to_owned(),
        }
    }
}

/// How many are in a group, as a person says it.
pub fn people(n: u64) -> String {
    match n {
        1 => "1 person".to_owned(),
        n => format!("{n} people"),
    }
}

/// A group someone added this person to.
#[derive(Clone, Debug, Default, PartialEq)]
#[cfg_attr(test, derive(Deserialize), serde(default))]
pub struct Offer {
    #[cfg_attr(test, serde(deserialize_with = "crate::same_reading::ids::one"))]
    pub group: [u8; 32],
    pub name: String,
    pub from: String,
    pub reach: Reach,
    /// How many are in it.
    pub members: u64,
    /// A group made for a call: listed with calls (D92).
    pub for_call: bool,
    /// The last call in it that ended on this device.
    pub last_call: Option<CallEnded>,
    /// Where it is offered in place of a group the person is in, handed on
    /// or moved by an owner who can no longer be trusted: what the service
    /// says of it, as it is.
    pub handed_on: Option<String>,
    /// And the group it takes the place of.
    #[cfg_attr(test, serde(deserialize_with = "crate::same_reading::ids::opt"))]
    pub was: Option<[u8; 32]>,
}

impl Offer {
    /// What the offer says: who added the person, or, for one in place of
    /// a group they are in, the service's words of how it was handed on
    /// (clients.md: *name* handed *group* to *name*).
    pub fn line(&self) -> String {
        match said_text(self.handed_on.as_deref()) {
            Some(h) => sentence(&h),
            None => format!("{} added you to {}.", self.from, self.name),
        }
    }

    /// clients.md's yes: to a group handed on, Stay in it; to any other,
    /// Join.
    pub fn yes(&self) -> &'static str {
        if self.was.is_some() || said_text(self.handed_on.as_deref()).is_some() {
            STAY_IN_IT
        } else {
            "Join"
        }
    }
}

// ---- Names (D141, D143, D148, clients.md "Names"): every name shown says
// ---- whose it is, by its words and its typography, never by colour.

/// Whose a name is, which says how it is drawn: the person's own plain, a
/// name someone gives themselves in quotation marks, and a name someone
/// else gives them in italics, with who gave it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Whose {
    /// The person's own: their petname for someone, what they introduce
    /// them as, or a group's name.
    Own,
    /// The name someone gives themselves.
    Theirs,
    /// A name someone else gives them: a group, an introducer, someone
    /// asking to meet them. Empty where the window cannot say whose.
    Others(String),
}

/// A name, with whose it is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Named {
    pub name: String,
    pub whose: Whose,
}

impl Named {
    pub fn own(name: &str) -> Named {
        Named {
            name: name.to_owned(),
            whose: Whose::Own,
        }
    }

    pub fn theirs(name: &str) -> Named {
        Named {
            name: name.to_owned(),
            whose: Whose::Theirs,
        }
    }

    pub fn others(name: &str, by: &str) -> Named {
        Named {
            name: name.to_owned(),
            whose: Whose::Others(by.to_owned()),
        }
    }

    /// As words alone: the name someone gives themselves in quotation
    /// marks (“Bob”), any other as it is.
    pub fn text(&self) -> String {
        match self.whose {
            Whose::Theirs => format!("“{}”", self.name),
            _ => self.name.clone(),
        }
    }

    /// As Pango markup: [`Named::text`], and a name someone else gives in
    /// italics.
    pub fn markup(&self) -> String {
        let n = glib::markup_escape_text(&self.name);
        match self.whose {
            Whose::Own => n.to_string(),
            Whose::Theirs => format!("“{n}”"),
            Whose::Others(_) => format!("<i>{n}</i>"),
        }
    }

    /// Said whole, with who gave it where it is someone else's: "Garden
    /// club calls them Robert H." (clients.md: *name* calls them…).
    pub fn whole(&self) -> String {
        match &self.whose {
            Whose::Others(by) if !by.is_empty() => format!("{by} calls them {}", self.name),
            _ => self.text(),
        }
    }

    /// [`Named::whole`], as markup, the name in italics.
    pub fn whole_markup(&self) -> String {
        match &self.whose {
            Whose::Others(by) if !by.is_empty() => format!(
                "{} calls them {}",
                glib::markup_escape_text(by),
                self.markup()
            ),
            _ => self.markup(),
        }
    }
}

/// Beside a contact's name wherever people are listed: the person's own
/// contacts carry a check mark, a glyph and not a colour (D141,
/// contact.md).
pub const CONTACT_MARK: &str = "✓";
/// What the mark is called, to a screen reader and on hover.
pub const CONTACT_MARK_SAYS: &str = "Your contact";

fn trimmed(s: Option<&str>) -> Option<&str> {
    s.map(str::trim).filter(|s| !s.is_empty())
}

fn same_text(a: &str, b: &str) -> bool {
    a.trim().to_lowercase() == b.trim().to_lowercase()
}

/// Which name leads for someone in the list of people (clients.md): the
/// person's own name for them; where they have given none, the name they
/// give themselves, in quotation marks. A group leads with its name.
pub fn list_lead(c: &Conversation) -> Named {
    if c.is_group() || c.is_own() {
        Named::own(&c.name)
    } else {
        Named::theirs(trimmed(c.suggested.as_deref()).unwrap_or(&c.name))
    }
}

/// Beneath the leading name in the list: the name they give themselves,
/// where the person calls them something else.
pub fn list_beneath(c: &Conversation) -> Option<String> {
    if c.is_group() || !c.is_own() {
        return None;
    }
    let theirs = trimmed(c.suggested.as_deref())?;
    (!same_text(theirs, &c.name)).then(|| format!("Calls themselves “{theirs}”"))
}

/// A member of a group as the group shows them (clients.md): who leads,
/// what is beneath, and the same-name warning.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MemberNamed {
    pub lead: Named,
    /// The name the group gives them, with whose it is, where it is not
    /// the one that leads; of one whose name this device never heard, the
    /// start of their id ([`unheard`]).
    pub beneath: Option<Named>,
    /// The name they give themselves, where another leads: a message's
    /// first in a run has it beneath.
    pub self_given: Option<Named>,
    /// "Same name as …", where a warning stands.
    pub same: Option<String>,
    pub contact: bool,
    /// Their name was never heard here ([`unheard`]).
    pub unheard: bool,
}

impl MemberNamed {
    /// How a sentence names them: the name that leads, and of one whose
    /// name was never heard, the start of their id with it, so that two
    /// are told apart there too: "someone in Deck (id 3fa2 91c0)".
    pub fn said(&self) -> String {
        match (&self.beneath, self.unheard) {
            (Some(id), true) => format!("{} ({})", self.lead.name, id.name),
            _ => self.lead.name.clone(),
        }
    }
}

/// In a group a contact leads with the name the person introduces them
/// as, where there is one, since that is the name the person stands behind
/// there, and otherwise with their own name for them; anyone else with the
/// name they give themselves, in quotation marks. Beneath, the group's
/// name for them, with whose it is. `group-members` gives the name each
/// member gives themselves (`suggested`) of every member, contact or not
/// (D283), so nothing more is asked. One whose name this device has never
/// heard, nor the group given, leads as someone in it ([`unheard`]).
pub fn in_group(
    m: &iface::Member,
    group: &str,
    by: &dyn Fn(&iface::SameName) -> Option<String>,
) -> MemberNamed {
    let theirs = trimmed(m.suggested.as_deref());
    let shown = trimmed(m.shown.as_deref());
    let lead = if m.you {
        Named::own(&m.name)
    } else if m.contact {
        match trimmed(m.public_name.as_deref()) {
            Some(p) => Named::own(p),
            None if m.own != Some(false) => Named::own(&m.name),
            None => Named::theirs(theirs.unwrap_or(&m.name)),
        }
    } else {
        match (theirs, shown) {
            (Some(t), _) => Named::theirs(t),
            (None, Some(s)) => Named::others(s, group),
            (None, None) => {
                let (lead, id) = unheard(m, group);
                return MemberNamed {
                    lead,
                    beneath: Some(id),
                    self_given: None,
                    same: same_name_line(m.same_name.as_deref().unwrap_or_default(), by),
                    contact: false,
                    unheard: true,
                };
            }
        }
    };
    let beneath = shown
        .filter(|s| !m.you && !same_text(s, &lead.name))
        .map(|s| Named::others(s, group));
    let self_given = theirs
        .filter(|t| !m.you && lead.whose != Whose::Theirs && !same_text(t, &lead.name))
        .map(Named::theirs);
    MemberNamed {
        lead,
        beneath,
        self_given,
        same: same_name_line(m.same_name.as_deref().unwrap_or_default(), by),
        contact: m.contact && !m.you,
        unheard: false,
    }
}

/// A member who is not a contact, and whose name this device has never
/// heard: no name they gave themselves, and none the space gives them (an
/// application's space gives none). The service calls them "Someone"; the
/// window says where they are, "someone in Deck", and beneath, the start of
/// their id, so that two such members are told apart. The service does
/// not say who added a member, so "someone Ana added" cannot be said yet.
pub fn unheard(m: &iface::Member, space: &str) -> (Named, Named) {
    let space = space.trim();
    let lead = if space.is_empty() {
        "someone".to_owned()
    } else {
        format!("someone in {space}")
    };
    let id = hex::encode(&m.id[..4]);
    (
        Named::own(&lead),
        Named::own(&format!("id {} {}", &id[..4], &id[4..])),
    )
}

/// Who wrote a message in a group, by the member it came from: by its
/// `author`, the start of the writer's identity (D283), so that two members
/// shown by one name are told apart. Where a service gives no author, by
/// the name it shows them by (`from`), as `group-members` gives `name`:
/// the one member of that name, but for the person. None where it names
/// no one, or more than one.
pub fn writer<'a>(
    author: Option<&[u8; 8]>,
    from: &str,
    members: &'a [iface::Member],
) -> Option<&'a iface::Member> {
    if let Some(a) = author {
        return members.iter().find(|m| !m.you && m.id == *a);
    }
    let mut found = members
        .iter()
        .filter(|m| !m.you && m.taken_out != Some(true) && m.name == from);
    let one = found.next()?;
    found.next().is_none().then_some(one)
}

/// The leading name of a message's writer, with the same-name warning
/// beside it, in brackets (clients.md: on every message).
pub fn writer_line(n: &MemberNamed) -> String {
    match &n.same {
        Some(s) => format!("{} ({s})", n.lead.markup()),
        None => n.lead.markup(),
    }
}

/// The same-name warning (interface.md, "Same names"): "Same name as
/// *name*", each other identity once, by the first of its names as the
/// service lists them, each with whose it is. `by` names the group, the
/// introducer or the asker a name is from, where the window knows them.
pub fn same_name_line(
    same: &[iface::SameName],
    by: &dyn Fn(&iface::SameName) -> Option<String>,
) -> Option<String> {
    let mut seen: Vec<[u8; 8]> = Vec::new();
    let mut said = Vec::new();
    for s in same {
        if seen.contains(&s.identity) {
            continue;
        }
        seen.push(s.identity);
        let whose = by(s);
        let of = |what: &str| match &whose {
            Some(w) => format!("{}, as {w} {what}", s.name),
            None => s.name.clone(),
        };
        said.push(match &*s.source {
            "self-given" => format!("“{}”", s.name),
            "past-self-given" => format!("“{}”, as they called themselves before", s.name),
            "group" => of("calls them"),
            "introducer" => of("calls them"),
            "passed-on" => match &whose {
                Some(w) => format!("“{}”, as {w} passed it on", s.name),
                None => format!("“{}”", s.name),
            },
            "asker" => of("called them, asking to meet them"),
            _ => s.name.clone(),
        });
    }
    (!said.is_empty()).then(|| format!("Same name as {}", and_list(&said)))
}

/// What a reply or an event that names someone warns of, as a sentence
/// after what it says: "Same name as “Bo”." None where nothing matches.
pub fn same_name_said(same: Option<&[iface::SameName]>) -> Option<String> {
    same_name_line(same.unwrap_or_default(), &|_| None).map(|s| format!("{s}."))
}

/// Whose a matching name is, for the same-name warning, where the list
/// says it: a group's name for them by the group, an introducer's or an
/// asker's by what this person calls them.
pub fn same_by(list: &[Conversation]) -> impl Fn(&iface::SameName) -> Option<String> + '_ {
    move |s: &iface::SameName| {
        if let Some(g) = s.group {
            return list
                .iter()
                .find(|c| c.group == Some(g))
                .map(|c| c.name.clone());
        }
        let id = s.introducer.or(s.asker)?;
        list.iter()
            .find(|c| c.chat == ChatId::Person(id))
            .map(|c| list_lead(c).text())
    }
}

/// What Introduce as is now, once set (D143): the name the person gives
/// them to others; or, cleared, that introductions carry only the name
/// they give themselves.
pub fn public_name_line(public: Option<&str>) -> String {
    match trimmed(public) {
        Some(p) => format!("You introduce them as {p}."),
        None => "You introduce them by the name they give themselves.".to_owned(),
    }
}

/// `line`, and after it the same-name warning, where one stands and
/// `line` does not say it already.
pub fn with_same(line: String, same: &[iface::SameName]) -> String {
    match same_name_said(Some(same)) {
        Some(s) if !line.contains(&s) => format!("{line} {s}"),
        _ => line,
    }
}

/// A day, short, as a person says it: 20 Nov.
pub fn short_day(ms: u64) -> String {
    glib::DateTime::from_unix_local((ms / 1000) as i64)
        .ok()
        .and_then(|t| t.format("%-d %b").ok())
        .map(|s| s.to_string())
        .unwrap_or_default()
}

/// A line of the names sheet: what it is, and the name, as markup.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NameLine {
    pub what: String,
    pub markup: String,
    /// Noted only by the person's old devices, before their review (D258).
    pub old_devices: bool,
}

fn name_line(what: &str, markup: String) -> NameLine {
    NameLine {
        what: what.to_owned(),
        markup,
        old_devices: false,
    }
}

/// Marked beside what only the person's old devices noted, never hidden
/// (D258).
pub const OLD_DEVICES_MARK: &str = "Noted by your old devices";

/// The names sheet, on tapping someone's picture (clients.md, `names`):
/// Saved as, Introduce as, Calls themselves, each name others give with
/// who, the names they gave themselves before, the groups they have been
/// seen in, and how the two met. Each with whose it is, none merged into
/// another.
pub fn names_lines(n: &iface::NamesReply) -> Vec<NameLine> {
    let esc = |s: &str| glib::markup_escape_text(s).to_string();
    let mut out = Vec::new();
    if let Some(p) = trimmed(n.petname.as_deref()) {
        out.push(name_line("Saved as", esc(p)));
    }
    if let Some(p) = trimmed(n.public_name.as_deref()) {
        out.push(name_line("Introduce as", esc(p)));
    }
    if let Some(s) = trimmed(n.self_given.as_deref()) {
        out.push(name_line("Calls themselves", Named::theirs(s).markup()));
    }
    // The names they gave themselves before, each until the next came:
    // the one they give now is among them, and is not said again.
    let past = &n.past_names;
    for (i, p) in past.iter().enumerate() {
        let now = i + 1 == past.len()
            && n.self_given
                .as_deref()
                .is_some_and(|s| same_text(s, &p.name));
        if now {
            continue;
        }
        let until = past.get(i + 1).map(|next| short_day(next.first_seen));
        let said = match until.filter(|u| !u.is_empty()) {
            Some(u) => format!(
                "Called themselves {} until {u}",
                Named::theirs(&p.name).markup()
            ),
            None => format!("Called themselves {}", Named::theirs(&p.name).markup()),
        };
        out.push(NameLine {
            old_devices: p.old_devices == Some(true),
            ..name_line("Before", said)
        });
    }
    for c in &n.introduced_as {
        out.push(name_line(
            "Introduced as",
            Named::others(&c.name, &c.by).whole_markup(),
        ));
    }
    for c in &n.passed_on {
        out.push(name_line(
            "Passed on",
            format!(
                "{}, as {} passed it on",
                Named::theirs(&c.name).markup(),
                esc(&c.by)
            ),
        ));
    }
    for c in &n.asked_as {
        out.push(name_line(
            "Asked for as",
            format!(
                "{}, asking to meet them, called them {}",
                esc(&c.by),
                Named::others(&c.name, &c.by).markup()
            ),
        ));
    }
    for g in &n.groups {
        let said = match trimmed(g.name.as_deref()) {
            Some(name) => Named::others(name, &g.group_name).whole_markup(),
            None => format!("In {}", esc(&g.group_name)),
        };
        out.push(name_line("Seen in", said));
    }
    if let Some(m) = &n.met {
        let met = Met {
            how: m.how.to_string(),
            by: m.by.clone(),
            group: m.group.clone(),
        };
        out.push(name_line("How you met", esc(&met.line())));
    }
    out
}

/// What someone's picture is called where tapping it opens their names.
pub fn names_of(lead: &Named) -> String {
    format!("Names of {}", lead.text())
}

/// Introducing someone: the name the person introduces them as (D143).
pub const INTRODUCE_AS: &str = "Introduce as";
/// Beneath it.
pub const INTRODUCE_AS_SAYS: &str =
    "What you call them yourself stays yours. This name goes with the introduction, beside the \
     name they give themselves.";

/// The list of everyone seen (D148), and what it is for.
pub const PEOPLE_SEEN: &str = "People you have seen";
pub const PEOPLE_SEEN_SAYS: &str =
    "Everyone your devices have seen: your contacts, marked, and the people in your groups and \
     introductions, with where you saw them. It helps tell who is who.";

/// The names sheet's title.
pub const NAMES_TITLE: &str = "Names";

/// Whether someone is the person's contact, said beneath their names.
pub fn contact_line(contact: bool) -> &'static str {
    if contact {
        "Your contact"
    } else {
        "Not your contact"
    }
}

/// The leading name of the names sheet: as `names` shows them, with whose
/// it is.
pub fn names_lead(n: &iface::NamesReply) -> Named {
    if n.contact && trimmed(n.petname.as_deref()).is_some() {
        Named::own(&n.name)
    } else if trimmed(n.self_given.as_deref()).is_some_and(|s| same_text(s, &n.name)) {
        Named::theirs(&n.name)
    } else if let Some(g) = n
        .groups
        .iter()
        .find(|g| trimmed(g.name.as_deref()).is_some_and(|x| same_text(x, &n.name)))
    {
        Named::others(&n.name, &g.group_name)
    } else {
        Named::own(&n.name)
    }
}

/// Someone in the list of people seen (`contacts` with `seen`, D148):
/// the person's contacts, marked, and everyone else seen, with where.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SeenShown {
    pub lead: Named,
    pub contact: bool,
    pub lines: Vec<String>,
    pub same: Option<String>,
    /// Noted only by the person's old devices, before their review (D258).
    pub old_devices: bool,
    pub identity: [u8; 8],
}

/// One listed by `contacts` with `seen`: a contact by the name the person
/// sees for them; anyone else by a name others give them or they give
/// themselves, never as their own: the first group's name for them, else
/// the last name they gave themselves, else one passed on or claimed
/// (D180). Beneath, where they were seen: in which groups, as what; who
/// introduced them; and each name they gave themselves, and when.
pub fn seen_shown(c: &iface::Contact) -> SeenShown {
    let contact = c.not_contact != Some(true);
    let seen_in = c.seen_in.as_deref().unwrap_or_default();
    let heard = c.heard.as_deref().unwrap_or_default();
    let lead = if contact {
        if c.own {
            Named::own(&c.name)
        } else {
            Named::theirs(&c.name)
        }
    } else if let Some(g) = seen_in
        .first()
        .filter(|g| g.name.as_deref().is_some_and(|n| same_text(n, &c.name)))
    {
        Named::others(&c.name, &g.group_name)
    } else if heard.last().is_some_and(|h| same_text(&h.name, &c.name)) {
        Named::theirs(&c.name)
    } else if c.name == "Someone" {
        Named::own(&c.name)
    } else {
        Named::others(&c.name, "")
    };
    let mut lines = Vec::new();
    if contact {
        if let Some(s) = trimmed(c.suggested.as_deref()).filter(|s| c.own && !same_text(s, &c.name))
        {
            lines.push(format!("Calls themselves “{s}”"));
        }
    }
    for g in seen_in {
        lines.push(match trimmed(g.name.as_deref()) {
            Some(n) => format!("In {}, as {n}", g.group_name),
            None => format!("In {}", g.group_name),
        });
    }
    for m in c.introduced.as_deref().unwrap_or_default() {
        lines.push(match (m.by.as_deref(), m.group.as_deref()) {
            (Some(by), Some(g)) => format!("{by} introduced them, in {g}"),
            (Some(by), None) => format!("{by} introduced them"),
            _ => "Introduced to you".to_owned(),
        });
    }
    for h in heard {
        let how = match &*h.heard {
            "invitation" => "in an invitation",
            "journal" => "noted by another of your devices",
            "card" => "when they changed their name",
            _ => "when you met",
        };
        let day = short_day(h.first_seen);
        lines.push(if day.is_empty() {
            format!("Called themselves “{}”, {how}", h.name)
        } else {
            format!("Called themselves “{}”, {how}, {day}", h.name)
        });
    }
    SeenShown {
        lead,
        contact,
        lines,
        same: same_name_line(c.same_name.as_deref().unwrap_or_default(), &|_| None),
        old_devices: c.old_devices == Some(true),
        identity: c.identity,
    }
}

/// What the person is told after a reply that named someone, as
/// `accept` and `introduction-accept` answer (interface.md): the name the
/// contact is shown by, theirs where the person gave none, and the
/// same-name warning.
pub fn named_after(
    name: &str,
    own: bool,
    suggested: Option<&str>,
    same: Option<&[iface::SameName]>,
) -> Vec<String> {
    let mut out = Vec::new();
    let theirs = trimmed(suggested);
    if !own {
        out.push(format!(
            "They call themselves “{}”.",
            theirs.unwrap_or(name)
        ));
    } else if let Some(t) = theirs.filter(|t| !same_text(t, name)) {
        out.push(format!("Saved as {name}. They call themselves “{t}”."));
    }
    out.extend(same_name_said(same));
    out
}

/// Whom an introduction names, with whose each name is (D143): the
/// introducer's own claim, theirs, where they gave one; and the name the
/// one introduced gives themselves, as the introducer last heard it.
pub fn introduced_names(i: &iface::Introduction) -> (Option<Named>, Option<Named>) {
    let claim = trimmed(Some(&i.name)).map(|n| Named::others(n, &i.from));
    let theirs = trimmed(i.self_given.as_deref())
        .filter(|s| claim.as_ref().is_none_or(|c| !same_text(s, &c.name)))
        .map(Named::theirs);
    (claim, theirs)
}

/// What an introduction waiting for this person says (`introductions`):
/// whom they are asked to meet (`meet`), or that someone they were
/// introduced to said yes (`introduced`), by the introducer's claim and
/// the name they give themselves, each as whose it is: the claim in
/// italics as markup, the name they give themselves in quotation marks.
pub fn introduction_says(i: &iface::Introduction, markup: bool) -> String {
    let show = |n: &Named| if markup { n.markup() } else { n.text() };
    let from = if markup {
        glib::markup_escape_text(&i.from).to_string()
    } else {
        i.from.clone()
    };
    let (claim, theirs) = introduced_names(i);
    let whom = match (&claim, &theirs) {
        (Some(c), Some(t)) => format!("{}, who calls themselves {}", show(c), show(t)),
        (Some(c), None) => show(c),
        (None, Some(t)) => show(t),
        (None, None) => "someone".to_owned(),
    };
    if i.kind == "meet" {
        format!("{from} would like you to meet {whom}.")
    } else if theirs.is_some() && claim.is_some() {
        format!("{from} introduced you to {whom}, and they said yes.")
    } else {
        format!("{from} introduced you to {whom}, who said yes.")
    }
}

/// [`introduction_says`], as words alone.
#[cfg(test)]
pub fn introduction_line(i: &iface::Introduction) -> String {
    introduction_says(i, false)
}

/// What saying yes to it is called.
pub fn introduction_yes(i: &iface::Introduction) -> &'static str {
    if i.kind == "meet" && i.contact == Some(true) {
        "Meet again"
    } else if i.kind == "meet" {
        "Meet"
    } else {
        "Connect"
    }
}

/// An introduction of someone who is this person's contact already, as
/// after their recovery (D244, D257): "Carol says Ana wants to reach you
/// again." The record names them only by the introducer's claim (or the
/// name they give themselves), not by this person's own name for them, so
/// the second sentence says they are a contact without naming them.
pub fn reintroduction_line(i: &iface::Introduction) -> Option<String> {
    // Only a `meet`: one already answered both ways and taken up may be
    // listed a moment longer, of someone just made a contact by it.
    if i.contact != Some(true) || i.kind != "meet" {
        return None;
    }
    let name = if i.name.trim().is_empty() {
        i.self_given
            .as_deref()
            .map_or_else(|| "Someone".to_owned(), |s| format!("“{s}”"))
    } else {
        i.name.clone()
    };
    // D257's sentence whole, where the service says what this person calls
    // them (D282): their own name for them plain, else theirs, quoted.
    let contact = match i
        .contact_name
        .as_deref()
        .map(str::trim)
        .filter(|n| !n.is_empty())
    {
        Some(n) if i.contact_own == Some(false) => format!("This is your contact “{n}”."),
        Some(n) => format!("This is your contact {n}."),
        None => "They are your contact already.".to_owned(),
    };
    Some(format!(
        "{} says {name} wants to reach you again. {contact}",
        i.from
    ))
}

/// A request waiting for this person to introduce someone (`introductions`'
/// `requests`): who asks, whom they think they mean, in their own words,
/// and beside it whom the request names, by this person's own name for
/// them (contact.md: "Ana asks to meet *Mom*. That is your contact Jane
/// Smith."). With no group it asks to be put back in touch with someone
/// who is their contact already (D244). Where whom it names is not this
/// person's contact, they cannot introduce them, and that is said.
pub fn request_lines(r: &iface::IntroductionRequest) -> Vec<String> {
    let meant = if r.asked_for.trim().is_empty() {
        "someone".to_owned()
    } else {
        r.asked_for.clone()
    };
    let first = match r.group.as_deref() {
        Some(g) => format!("{} asks to meet {meant}, in {g}.", r.from),
        None => format!(
            "{} asks you to put them back in touch with {meant}.",
            r.from
        ),
    };
    let named = if r.own {
        r.name.clone()
    } else {
        format!("“{}”", r.name)
    };
    let second = if r.contact {
        format!("That is your contact {named}.")
    } else {
        format!("That is {named}, who is not your contact, so you cannot introduce them.")
    };
    let mut lines = vec![first, second];
    // Whose names match the one the asker gave (D141), as a warning.
    lines.extend(same_name_said(r.same_name.as_deref()));
    if let Some(note) = r.note.as_deref().map(str::trim).filter(|n| !n.is_empty()) {
        lines.push(format!("“{note}”"));
    }
    lines
}

/// The yes to a request: the request's own yes (`introduction-accept` of
/// its id), which introduces the asker to whom it names (D284), offered
/// only where that one is a contact.
pub const INTRODUCE_THEM: &str = "Introduce them";

/// How a request stands, as the service says it: this person introduced
/// them and the other has not answered (`introduced`), the other said no
/// (`refused`, D286), or it waits for this person.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RequestStands {
    Open,
    Introduced,
    Refused,
}

pub fn request_stands(r: &iface::IntroductionRequest) -> RequestStands {
    if r.refused == Some(true) {
        RequestStands::Refused
    } else if r.introduced == Some(true) {
        RequestStands::Introduced
    } else {
        RequestStands::Open
    }
}

/// Said of a request this person has answered with an introduction, while
/// the other has not said yes yet: the service lists it until they do.
pub fn request_introduced_line(r: &iface::IntroductionRequest) -> String {
    format!(
        "You asked {} whether to meet {}. This waits for their answer.",
        request_named(r),
        r.from
    )
}

/// Said of a request whose introduction the one it names said no to
/// (D286): it is not offered again, and the asker is not told.
pub fn request_refused_line(r: &iface::IntroductionRequest) -> String {
    format!("{} said no.", request_named(r))
}

/// Whom a request names, as this person calls them: their own name plain,
/// one the other gives themselves quoted (D141).
fn request_named(r: &iface::IntroductionRequest) -> String {
    if r.own {
        r.name.clone()
    } else {
        format!("“{}”", r.name)
    }
}

/// Whether a member of a group was taken out of it when it moved on:
/// listed by the name the others saw, not having left.
pub fn taken_out(m: &iface::Member) -> bool {
    m.taken_out == Some(true)
}

/// Whether a member of a group is in it still: not one who left, nor one
/// taken out when it moved on.
pub fn still_in(m: &iface::Member) -> bool {
    !m.left && !taken_out(m)
}

/// How this person reaches a member of a group, in words, in the members
/// list (D89), as `group-members` says it (`reach`: `contact`, `host`,
/// `through` another member, or `none`). Nothing for this person, for
/// whoever is not in it, or where the service cannot say.
pub fn reach_words(m: &iface::Member) -> Option<String> {
    if m.you || !still_in(m) {
        return None;
    }
    Some(match m.reach.as_deref()? {
        "contact" => "Contact".to_owned(),
        // D89's own words (profiles.md, Group): the glossary has none yet
        // technical: for a host named in a group.
        "host" => "Through their host".to_owned(),
        "through" => match m.through.as_deref() {
            Some(t) if !t.is_empty() => format!("Through {t}"),
            _ => "Through someone in the group".to_owned(),
        },
        "none" => "Can't reach".to_owned(),
        _ => return None,
    })
}

/// Above the field in a group's conversation, where this person's device
/// finds that nothing carries what they write to someone in it, or what
/// someone writes to them (D89). It is certain, so it is said plainly.
pub fn no_route_line(group: &str, members: &[iface::Member]) -> Option<String> {
    let here = || members.iter().filter(|m| !m.you && still_in(m));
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

/// What leaving a group would leave behind, asked before it is left
/// (D89), as `group-leaving` says it: by the name the window shows it by.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Leaving {
    pub name: String,
    /// The others who look after it.
    pub admins: Vec<String>,
    /// Whether the person must choose someone to look after it first.
    pub choose_admin: bool,
    /// Two others each, whom this person's devices have been passing
    /// messages between.
    pub relayed_for: Vec<iface::RelayedFor>,
}

impl From<iface::GroupLeavingReply> for Leaving {
    fn from(l: iface::GroupLeavingReply) -> Self {
        Leaving {
            name: l.name,
            admins: l.admins,
            choose_admin: l.choose_admin,
            relayed_for: l.relayed_for,
        }
    }
}

impl Leaving {
    /// "Who looks after Test Group?"
    pub fn who_looks_after(&self) -> String {
        format!("Who looks after {}?", self.name)
    }

    /// Whom this person's devices have been passing messages between, by
    /// name, with "may": a leaver cannot know whether two others are each
    /// other's contacts, only what their devices did.
    pub fn relayed_warning(&self) -> Option<String> {
        let pairs: Vec<String> = self
            .relayed_for
            .iter()
            .map(|p| format!("{} and {}", p.a, p.b))
            .collect();
        match pairs.as_slice() {
            [] => None,
            [one] => Some(format!(
                // technical: D89's own words (profiles.md, Group), as above.
                "Your devices have been passing messages between {one}, and neither has \
                 named a host in {}. They may not reach each other once you leave.",
                self.name
            )),
            many => Some(format!(
                // technical: as above.
                "Your devices have been passing messages between {}, and none of them has \
                 named a host in {}. They may not reach each other once you leave.",
                many.join("; between "),
                self.name
            )),
        }
    }

    /// The introductions that can be made first: each pair whose two are
    /// both this person's contacts and introduced by the group, by id.
    pub fn introductions(&self, members: &[iface::Member]) -> Vec<([u8; 8], [u8; 8])> {
        let introduces = |id: &[u8; 8]| {
            members
                .iter()
                .any(|m| m.id == *id && m.contact && m.introduce && !m.left)
        };
        self.relayed_for
            .iter()
            .filter(|p| introduces(&p.a_id) && introduces(&p.b_id))
            .map(|p| (p.a_id, p.b_id))
            .collect()
    }
}

/// Said once introductions are asked for before leaving.
pub fn introduced_first_line(pairs: &[String]) -> String {
    format!(
        "Introduced {}. Leave once they have met.",
        pairs.join(", and ")
    )
}

/// Said once a group is left with someone made to look after it.
pub fn admins_made_line(made: &[String]) -> Option<String> {
    let looks = if made.len() == 1 { "looks" } else { "look" };
    (!made.is_empty()).then(|| format!("You left. {} {looks} after it now.", and_list(made)))
}

/// A group this person left and may add themselves back to, as `groups`
/// lists it in `rejoin` (D89).
#[derive(Clone, Debug, Default, PartialEq)]
#[cfg_attr(test, derive(Deserialize), serde(default))]
pub struct Rejoin {
    #[cfg_attr(test, serde(deserialize_with = "crate::same_reading::ids::one"))]
    pub group: [u8; 32],
    pub name: String,
    pub members: u64,
}

impl Rejoin {
    pub fn line(&self) -> String {
        match self.members {
            1 => "1 person in it".to_owned(),
            n => format!("{n} people in it"),
        }
    }
}

/// How two people met, as the service keeps it.
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
pub struct Met {
    pub how: String,
    #[serde(default)]
    pub by: Option<String>,
    #[serde(default)]
    pub group: Option<String>,
}

impl Met {
    pub fn line(&self) -> String {
        match (self.how.as_str(), &self.by, &self.group) {
            ("their invitation", ..) => "You used their invitation".to_owned(),
            ("your invitation", ..) => "They used your invitation".to_owned(),
            ("introduced", Some(by), Some(g)) => format!("{by} introduced you in {g}"),
            ("introduced", Some(by), None) => format!("{by} introduced you"),
            _ => "They came to your front door".to_owned(),
        }
    }
}

/// One message, as the service says it: the interface's own record, its
/// id and the id it replies to as bytes.
pub use iface::Message;
/// One reaction to a message, with how many gave it.
pub use iface::Reaction as Reactions;

/// The reactions a window offers.
pub const REACTIONS: [&str; 6] = ["👍", "❤️", "😂", "😮", "😢", "🙏"];

/// The action on someone else's message, for the owner of its group (D335).
pub const TAKE_DOWN: &str = "Remove for everyone";
/// And what puts it back, where it stood.
pub const PUT_BACK: &str = "Put back";

/// Asked before a message of `from`'s is taken down, in clients.md's words.
pub fn take_down_says(group: &str, from: &str) -> String {
    format!(
        "Nobody will see this in {group} any more, and {from} will see that you removed it. \
         Anyone who has already seen it may have kept it."
    )
}

/// Whether the group's owner has taken a message down: nothing of it is
/// left to show but whose it was.
pub fn is_taken_down(m: &Message) -> bool {
    m.taken_down == Some(true)
}

/// Whether a message can be taken down by this person: another's, in a
/// group they own.
pub fn may_take_down(m: &Message, c: &Conversation) -> bool {
    c.is_group() && c.open() && c.role.as_deref() == Some("owner") && !m.mine && !is_taken_down(m)
}

/// Where a message taken down stood: that the group's owner removed it, and
/// whose it was, `from` them, or nothing where it was this person's own.
/// The service does not say who the owner was then, and a group can change
/// hands: so no name is given, and "You" only where `you`
/// ([`took_it_down`]).
pub fn taken_down_line(you: bool, from: Option<&str>) -> String {
    let by = if you { "You" } else { "The group's owner" };
    format!("{by} removed a message from {}", from.unwrap_or("you"))
}

/// Whether what was taken down in a group was for certain taken down by
/// this person: they own it, and it never moved on, since what moved may
/// have been another's.
pub fn took_it_down(c: &Conversation) -> bool {
    c.role.as_deref() == Some("owner") && c.was.is_none()
}

/// What a reply says of the message it answers.
pub fn replying_to(original: Option<&Message>, name: &str) -> String {
    match original {
        Some(m) if is_taken_down(m) => "Replying to a message that was removed".to_owned(),
        Some(m) => {
            let who = if m.mine { "you" } else { name };
            let mut text: String = m.text.chars().take(60).collect();
            if m.text.chars().count() > 60 {
                text.push('…');
            }
            format!("Replying to {who}: {text}")
        }
        None => "Replying to a message that was deleted".to_owned(),
    }
}

/// One name in a folder, as the service says it: the interface's own
/// record (`category`, whose folder it is, `who` or `group`, as bytes).
pub use iface::File as FileEntry;

/// What a folder is sorted by. Folders come first whatever it is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Sort {
    #[default]
    Name,
    /// Newest first.
    Modified,
    /// Largest first.
    Size,
}

impl Sort {
    pub fn word(self) -> &'static str {
        match self {
            Sort::Name => "Name",
            Sort::Modified => "Modified",
            Sort::Size => "Size",
        }
    }
}

/// What of a folder is shown: whose names hold `search`, ignoring case,
/// folders first, then in the order chosen, by name where that is the same.
pub fn shown_files(entries: &[FileEntry], sort: Sort, search: &str) -> Vec<FileEntry> {
    let search = search.trim().to_lowercase();
    let mut v: Vec<FileEntry> = entries
        .iter()
        .filter(|e| search.is_empty() || e.name.to_lowercase().contains(&search))
        .cloned()
        .collect();
    let by_name = |a: &FileEntry, b: &FileEntry| {
        a.name
            .to_lowercase()
            .cmp(&b.name.to_lowercase())
            .then_with(|| a.name.cmp(&b.name))
    };
    v.sort_by(|a, b| {
        b.folder.cmp(&a.folder).then_with(|| match sort {
            Sort::Name => by_name(a, b),
            Sort::Modified => b.time.cmp(&a.time).then_with(|| by_name(a, b)),
            Sort::Size => b.size.cmp(&a.size).then_with(|| by_name(a, b)),
        })
    });
    v
}

/// Where a file or folder can be moved by dragging it onto a folder: not
/// into itself or below itself, and not where it already is.
pub fn can_move(from: &str, to_folder: &str) -> bool {
    let parent = from.rsplit_once('/').map(|(p, _)| p).unwrap_or("");
    !from.is_empty()
        && to_folder != parent
        && to_folder != from
        && !to_folder.starts_with(&format!("{from}/"))
}

/// What a folder of the Cardinal folder is, as the service says.
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
pub struct Place {
    #[serde(default)]
    pub kind: String,
    /// Whose folder it is, for one shared with someone: the start of
    /// their id, as the service gives it.
    #[serde(skip)]
    pub who: Option<[u8; 8]>,
    /// The group's id, for a group's folder or something in one.
    #[serde(skip)]
    pub group: Option<[u8; 32]>,
    #[serde(default)]
    pub name: Option<String>,
}

impl Place {
    /// A folder shared with someone or a group, or something in one.
    pub fn shared(&self) -> bool {
        self.kind == "shared"
    }

    /// The conversation of those it is shared with: the person's, or the
    /// group's.
    pub fn chat(&self) -> Option<String> {
        match (self.group, self.who) {
            (Some(g), _) => Some(ChatId::Group(g).key()),
            (None, who) => who.map(|w| ChatId::Person(w).key()),
        }
    }

    /// A folder of people, which holds nothing else.
    pub fn category(&self) -> bool {
        self.kind == "category"
    }

    /// The page's title, and the line under it, in the folder named
    /// `folder` ([`folder_name`]).
    pub fn heading(&self, path: &str, folder: &str) -> (String, String) {
        let last = path.rsplit('/').next().filter(|l| !l.is_empty());
        match (self.kind.as_str(), last) {
            (_, None) => ("Files".to_owned(), folder_line(folder)),
            ("category", Some(l)) if path == GROUPS => {
                (l.to_owned(), "A folder for each group you're in".to_owned())
            }
            ("category", Some(l)) => (
                l.to_owned(),
                "A folder for each person you know, shared with them".to_owned(),
            ),
            ("shared", Some(l)) if self.group.is_some() => (
                l.to_owned(),
                format!(
                    "Shared with everyone in {}",
                    self.name.as_deref().unwrap_or(l)
                ),
            ),
            ("shared", Some(l)) => (
                l.to_owned(),
                format!(
                    "Shared with {}: you both see what is here",
                    self.name.as_deref().unwrap_or(l)
                ),
            ),
            (_, Some(l)) => (l.to_owned(), path.to_owned()),
        }
    }
}

/// The one folder's category of groups' folders (D88).
pub const GROUPS: &str = "Groups";

/// A path in a folder.
pub fn joined(folder: &str, name: &str) -> String {
    if folder.is_empty() {
        name.to_owned()
    } else {
        format!("{folder}/{name}")
    }
}

/// What a message's state is called, with the person's name where it helps.
pub fn state_word(state: &str, name: &str) -> String {
    match state {
        "waiting" => format!("Waiting for {name}"),
        "read" => "Read".to_owned(),
        _ => "Sent".to_owned(),
    }
}

/// The most recent conversation first, by the later of its last message and
/// when it came to be here (`since`); one with neither comes last. When a
/// message was written is its writer's clock, and one ahead of this device's
/// counts as now, as the service counts it: a clock years ahead does not
/// hold its conversation at the top.
pub fn newest_first(list: &mut [Conversation], now: u64) {
    list.sort_by_key(|c| {
        let said = c.last.as_ref().and_then(|l| l.time);
        std::cmp::Reverse(said.max(c.since).map(|t| t.min(now)))
    });
}

/// A message that was not sent, put back before whatever was written in its
/// conversation since.
pub fn put_back(text: &str, since: &str) -> String {
    match (text.is_empty(), since.is_empty()) {
        (_, true) => text.to_owned(),
        (true, _) => since.to_owned(),
        _ => format!("{text}\n{since}"),
    }
}

/// The clock time of a moment: "10:42 AM".
pub fn clock(ms: u64) -> String {
    glib::DateTime::from_unix_local((ms / 1000) as i64)
        .ok()
        .and_then(|t| t.format("%-l:%M %p").ok())
        .map(|s| s.trim().to_owned())
        .unwrap_or_default()
}

/// Whether two moments fall on the same day, here.
pub fn same_day(a: u64, b: u64) -> bool {
    let day = |ms: u64| {
        glib::DateTime::from_unix_local((ms / 1000) as i64)
            .ok()
            .map(|t| (t.year(), t.day_of_year()))
    };
    day(a) == day(b)
}

/// A day separator in a conversation: "Today", "Yesterday", "Tuesday",
/// "12 November", "12 November 2025".
pub fn day_line(ms: u64, now: &glib::DateTime) -> String {
    let Ok(t) = glib::DateTime::from_unix_local((ms / 1000) as i64) else {
        return String::new();
    };
    let f = |pattern: &str| {
        t.format(pattern)
            .map(|s| s.trim().to_owned())
            .unwrap_or_default()
    };
    if t.year() != now.year() {
        return f("%-e %B %Y");
    }
    match now.day_of_year() - t.day_of_year() {
        i32::MIN..=0 => "Today".to_owned(),
        1 => "Yesterday".to_owned(),
        2..=6 => f("%A"),
        _ => f("%-e %B"),
    }
}

/// The status of one's own message, inside its bubble: a mark, and its
/// words for a screen reader. Waiting stays in words: "Waiting for Sam".
pub fn status_mark(m: &Message, name: &str) -> (Option<String>, String) {
    match (m.mine, m.state.as_deref()) {
        (true, Some("waiting")) => {
            let w = state_word("waiting", name);
            (Some(w.clone()), w)
        }
        (true, Some("read")) => (Some("✓✓".to_owned()), "Read".to_owned()),
        (true, Some(_)) => (Some("✓".to_owned()), "Sent".to_owned()),
        _ => (None, String::new()),
    }
}

/// The icon of a file in a conversation, by its kind.
pub fn file_icon(kind: &str) -> &'static str {
    match kind.split('/').next().unwrap_or_default() {
        "image" => "image-x-generic-symbolic",
        "video" => "video-x-generic-symbolic",
        "audio" => "audio-x-generic-symbolic",
        _ if kind == "application/pdf" => "x-office-document-symbolic",
        _ => "text-x-generic-symbolic",
    }
}

/// A reaction's name for a screen reader: "👍, 2, yours among them".
pub fn reaction_words(r: &Reactions) -> String {
    match (r.count, r.mine) {
        (n, true) if n > 1 => format!("{}, {n}, yours among them", r.text),
        (_, true) => format!("{}, yours", r.text),
        (n, false) => format!("{}, {n}", r.text),
    }
}

/// The conversation text size's stops, in percent of the system's
/// (design language §6).
pub const TEXT_SIZES: [u32; 6] = [85, 100, 115, 130, 160, 200];

/// The next stop up (`step` 1) or down (-1) from `now`.
pub fn text_size_step(now: u32, step: i32) -> u32 {
    match step.signum() {
        1 => TEXT_SIZES
            .iter()
            .copied()
            .find(|s| *s > now)
            .unwrap_or(TEXT_SIZES[5]),
        -1 => TEXT_SIZES
            .iter()
            .rev()
            .copied()
            .find(|s| *s < now)
            .unwrap_or(TEXT_SIZES[0]),
        _ => 100,
    }
}

/// When something happened, as a person says it.
pub fn when(ms: u64, now: &glib::DateTime) -> String {
    let Ok(t) = glib::DateTime::from_unix_local((ms / 1000) as i64) else {
        return String::new();
    };
    let f = |pattern: &str| t.format(pattern).map(|s| s.trim().to_owned());
    let clock = f("%-l:%M %p").unwrap_or_default();
    let days = match t.year() == now.year() {
        true => now.day_of_year() - t.day_of_year(),
        false => i32::MAX,
    };
    match days {
        0 => clock,
        1 => format!("Yesterday {clock}"),
        2..=6 => format!("{} {clock}", f("%A").unwrap_or_default()),
        _ => format!("{} {clock}", f("%b %-e").unwrap_or_default()),
    }
}

/// Above what lost devices did in the person's groups that stands, after a
/// recovery or after one was removed as lost (D84, D334, D338).
pub const KEPT_HEADING: &str =
    "Your lost devices did this in your groups before you removed them. \
     Look for anything that wasn't you.";
/// The person has seen those shown.
pub const KEPT_SEEN: &str = "OK";

/// What a kept group change did, in words that follow the device.
fn kept_did(k: &iface::KeptChange) -> String {
    let roles: Vec<(&str, &str)> = k.roles.iter().map(|r| (&*r.name, &*r.to)).collect();
    let did = did_to(&k.name, &k.taken_out, &roles, k.handed_to.as_deref());
    if did.is_empty() {
        format!("moved {} on", k.name)
    } else {
        and_list(&did)
    }
}

/// What a group change kept after a loss changed (`kept_changes`): "Your
/// lost phone removed Cy from Garden club."
pub fn kept_change_line(k: &iface::KeptChange) -> String {
    format!("{} {}.", lost_device(k.device.as_deref()), kept_did(k))
}

/// Someone a lost device added who stays (*kept member*, D338): who, where
/// and as what, and who can take them out where that is not this person.
/// `group` is whether it is a group, which this window takes people out of;
/// an application's space is its application's.
pub fn kept_member_line(k: &iface::KeptMember, group: bool) -> String {
    let role = match &*k.role {
        "admin" | "owner" => format!(", as {}", a_role(&k.role)),
        _ => String::new(),
    };
    let then = match (k.mine, k.owner.as_deref().filter(|o| !o.is_empty())) {
        (true, _) if group => "Take them out, if this wasn't you.".to_owned(),
        (true, _) => format!(
            "If this wasn't you, take them out in the app {} belongs to.",
            k.name
        ),
        (false, Some(o)) => format!("If this wasn't you, ask {o} to take them out."),
        (false, None) => "Nobody owns it, so nobody can take them out.".to_owned(),
    };
    format!(
        "{} added {} to {}{role}. {then}",
        lost_device(k.device.as_deref()),
        named(&k.member),
        k.name
    )
}

/// A kept member as `recover-kept-seen` names one.
pub fn kept_member_seen(k: &iface::KeptMember) -> iface::KeptMemberSeen {
    iface::KeptMemberSeen {
        space: k.space,
        who: k.who,
    }
}

/// Whether a kept change can be undone now: the service says so, and it
/// is not undone already.
pub fn kept_undoable(k: &iface::KeptChange) -> bool {
    k.can_undo && k.undone.is_none()
}

/// The kept changes a `recover` reply lists (none from a service before
/// they were listed).
pub fn kept_changes(r: &iface::RecoverReply) -> Vec<iface::KeptChange> {
    r.kept_changes.clone().unwrap_or_default()
}

/// Those a lost device added who stay, as a `recover` reply lists them.
pub fn kept_members(r: &iface::RecoverReply) -> Vec<iface::KeptMember> {
    r.kept_members.clone().unwrap_or_default()
}

/// The answer to new recovery words this device can no longer read, once
/// the person has them on paper.
pub const WORDS_WRITTEN: &str = "I wrote them down";

/// What this device holds of one space (`space-usage`).
#[derive(Clone, Debug, Default, PartialEq)]
#[cfg_attr(test, derive(Deserialize), serde(default))]
pub struct SpaceUsage {
    #[cfg_attr(test, serde(deserialize_with = "crate::same_reading::ids::one"))]
    pub space: [u8; 32],
    pub name: String,
    pub live_bytes: u64,
    pub history_bytes: u64,
    pub log_bytes: u64,
    pub full: bool,
    pub retention: String,
    pub history_days: Option<u64>,
    /// Its kind, as `status`' *space* gives it (D291).
    pub kind: Option<String>,
}

impl SpaceUsage {
    /// "Files 2.4 MB, history 120.0 kB, log 3.1 kB".
    pub fn line(&self) -> String {
        format!(
            "Files {}, history {}, log {}",
            size(self.live_bytes),
            size(self.history_bytes),
            size(self.log_bytes)
        )
    }
}

/// What Storage calls a space this device holds: the person's own by
/// their kind, as `status`' `spaces` says it (`account`, `journal`,
/// `files`), the journal named as such (D235); any other by what the
/// service calls it, or by the start of its id.
pub fn storage_name(u: &SpaceUsage, kind: Option<&str>) -> String {
    match (kind, u.name.trim()) {
        (Some("journal"), _) => "Your journal".to_owned(),
        (Some("account"), _) | (_, "account") => "Your account".to_owned(),
        (Some("files"), _) | (_, "files") => "Your files".to_owned(),
        (_, "") => format!("A space ({})", crate::records::hex(&u.space[..4])),
        (_, n) => n.to_owned(),
    }
}

/// A space's kind in Storage: as `space-usage` gives it (D291), or, from
/// a service that does not, as `status`' `spaces` says it of the space
/// whose id `u`'s begins with.
pub fn usage_kind<'a>(u: &'a SpaceUsage, from_status: Option<&'a str>) -> Option<&'a str> {
    u.kind.as_deref().or(from_status)
}

/// What the journal is, beneath its name in Storage (D235, D237).
pub const JOURNAL_WHY: &str =
    "What your devices note for you alone: whom you have seen, and how far you have read.";

/// Starting the journal again (`journal-replace`, D249): the button, and
/// what is said once it is done.
pub const JOURNAL_AFRESH: &str = "Start afresh";
pub const JOURNAL_AFRESH_WHY: &str =
    "Start your journal afresh: it keeps what it notes now, and drops how it got there.";
pub const JOURNAL_AFRESH_DONE: &str =
    "Your journal started afresh. It keeps what it noted, in less room.";

/// Whether this device starts before anyone signs in (`starts-at-boot`,
/// D147): the switch, and why it matters to the secrets.
pub const STARTS_AT_BOOT: &str = "Starts before anyone signs in";
pub const STARTS_AT_BOOT_WHY: &str = if cfg!(target_os = "linux") {
    "For a computer that stays on. Cardinal starts with it, and goes on when you log \
     out. No keyring is open before you sign in, so this device's secrets are kept in files only \
     your account can read."
} else {
    "Turn this on where this computer starts Cardinal Contact when it \
     starts, before anyone signs in. No keyring is open then, so this device's secrets are kept \
     in files only your account can read."
};

/// A computer set to stay on whose service stops when its person logs out
/// (`status`'s `stops_at_logout`, D376): what is said, the button that puts
/// it right (`starts-at-boot`), and what is asked first where that would
/// move this device's secrets into files.
pub const STOPS_AT_LOGOUT: &str = "Cardinal stops when you log out";
pub const STOPS_AT_LOGOUT_WHY: &str =
    "This computer is set to stay on for you, so Cardinal should go on running here.";
pub const KEEP_RUNNING: &str = "Keep it running";
pub const KEEP_RUNNING_TITLE: &str = "Keep Cardinal running when you log out?";
pub const KEEP_RUNNING_SAYS: &str =
    "It then starts with this computer too, before anyone signs in. No keyring is open then, so \
     this device's secrets are kept in files only your account can read. If the disk is not \
     encrypted, encrypting it protects them.";

/// Beneath the switch: whether it goes on once its person logs out, where
/// the service can tell, and how this device's secrets are kept, always.
pub fn starts_at_boot_line(r: &iface::StartsAtBootReply) -> Option<String> {
    let goes_on = (r.on && r.stays_on == Some(true))
        .then(|| "Cardinal goes on here when you log out.".to_owned());
    let secrets = secrets_line(r.secrets.as_ref()).map(|(says, _)| says);
    let all: Vec<String> = [goes_on, secrets].into_iter().flatten().collect();
    (!all.is_empty()).then(|| all.join(" "))
}

/// The spaces a `space-usage` reply lists, the largest first, as it gives them.
pub fn usage(r: &iface::SpaceUsageReply) -> Vec<SpaceUsage> {
    r.spaces.iter().map(Into::into).collect()
}

/// What this device holds in all, as one line.
pub fn usage_total(all: &[SpaceUsage]) -> SpaceUsage {
    let mut t = SpaceUsage::default();
    for u in all {
        t.live_bytes += u.live_bytes;
        t.history_bytes += u.history_bytes;
        t.log_bytes += u.log_bytes;
    }
    t
}

/// How long this device keeps history, as the service says it.
pub fn retention_line(u: &SpaceUsage) -> String {
    match (u.retention.as_str(), u.history_days) {
        ("on-demand", _) => "This device keeps files as they are opened, and no history".to_owned(),
        ("history", _) => "History is kept forever".to_owned(),
        ("full", _) => "Files are kept in full, with no history".to_owned(),
        (_, Some(1)) => "History is kept for 1 day".to_owned(),
        (_, Some(n)) => format!("History is kept for {n} days"),
        _ => "History is kept as the service decides".to_owned(),
    }
}

/// The days of history this window suggests where the service keeps none
/// counted: 30, for files. A default of this window's only.
pub const SUGGESTED_HISTORY_DAYS: u64 = 30;

/// What "Empty now" did, from `history-empty`: what it freed on this
/// device. (What it leaves, `left`, counts other spaces' history too.)
pub fn emptied_line(r: &iface::HistoryEmptyReply) -> String {
    match r.bytes {
        0 => "No history to empty on this device.".to_owned(),
        b => format!("Emptied {} of history on this device.", size(b)),
    }
}

/// A size, as a person says it.
pub fn size(bytes: u64) -> String {
    const UNITS: [&str; 4] = ["kB", "MB", "GB", "TB"];
    if bytes < 1000 {
        return format!("{bytes} bytes");
    }
    let mut v = bytes as f64 / 1000.0;
    let mut unit = 0;
    while v >= 1000.0 && unit < UNITS.len() - 1 {
        v /= 1000.0;
        unit += 1;
    }
    format!("{v:.1} {}", UNITS[unit])
}

/// What is said of a folder dropped on Files: Add files adds files, so a
/// folder is left out, and the person can add what is in it.
pub fn folder_not_added(name: &str) -> String {
    format!("{name} is a folder: open it and add the files in it")
}

/// The line under a name during a call.
pub fn call_line(state: &str, seconds: u64) -> String {
    match state {
        "calling" => "Ringing".to_owned(),
        "ringing" => "Is calling you".to_owned(),
        _ => format!("{}:{:02}", seconds / 60, seconds % 60),
    }
}

/// Whether the other side of a call between two takes video (`call`'s
/// `they_take`), and so is sent this person's camera. A service from before
/// `they_take` sends what the answer took (`taken`).
pub fn they_take_video(call: &iface::Call) -> bool {
    let video = crate::call::draft_format_bytes(crate::call::VIDEO_FORMAT);
    let list = call.they_take.as_ref().or(call.taken.as_ref());
    list.is_some_and(|l| l.iter().any(|f| f[..] == video[..]))
}

/// What an answer takes on a call between two: voice alone, or with Show
/// video voice and video (`basics/video.md`, Turning it off).
pub fn taking(video: bool) -> Vec<&'static str> {
    if video {
        vec![crate::call::VOICE_FORMAT, crate::call::VIDEO_FORMAT]
    } else {
        vec![crate::call::VOICE_FORMAT]
    }
}

/// The quiet line over a call between two while its video is not shown:
/// nothing of theirs comes until Show video, so whether they share is not
/// known here.
pub fn hidden_video_line(name: &str) -> String {
    format!("Video from {name} is hidden.")
}

/// Another's camera on a call: their voice (none between two), the name
/// they are shown by, and whether it is on.
pub type Camera = (Vec<u8>, String, bool);

/// Whose cameras are on, of the others on a call (`basics/video.md#cameras`):
/// by voice in a group, as `voices` says each one's `camera`; between two,
/// one, the other side's, as `camera` says, named `name`. None from a
/// service from before cameras, which says no `camera`: then the window
/// asks from the start of a call, as before. In a group with nobody heard
/// yet, none is on.
pub fn call_cameras(call: &iface::Call, name: &str) -> Option<Vec<Camera>> {
    if call.group.is_none() {
        return call
            .camera
            .map(|on| vec![(Vec::new(), name.to_owned(), on)]);
    }
    // A service from before `voices` says nobody's.
    let voices = call.voices.as_deref().unwrap_or_default();
    let camera = |v: &iface::Voice| {
        let name = Some(v.name.as_str())
            .filter(|n| !n.is_empty())
            .unwrap_or("Someone")
            .to_owned();
        (v.voice.to_vec(), name, v.camera)
    };
    Some(voices.iter().map(camera).collect())
}

/// What the quiet line over a call's video asks, if anything, and its
/// button (`basics/video.md#cameras`): nothing while others' video shows;
/// from a service from before cameras (`cameras` none), from the start, as
/// before; otherwise only once someone's camera is on, "Ana is sharing
/// video. Show?", and never while this person's own camera is on, since
/// having one's camera on is taking the others' video.
pub fn video_ask(
    shows: bool,
    own_camera: bool,
    cameras: Option<&[Camera]>,
    group: bool,
    name: &str,
) -> Option<(String, &'static str)> {
    if shows {
        return None;
    }
    let Some(cameras) = cameras else {
        let line = if group {
            "Video from others is hidden.".to_owned()
        } else {
            hidden_video_line(name)
        };
        return Some((line, "Show video"));
    };
    if own_camera {
        return None;
    }
    let (_, who, _) = cameras.iter().find(|c| c.2)?;
    Some((format!("{who} is sharing video. Show?"), "Show"))
}

/// Whether others' video shows without asking: this person's own camera is
/// on and someone else's is too, and they have not said Hide video since
/// turning theirs on (`basics/video.md#cameras`). Never from a service from
/// before cameras.
pub fn shows_unasked(own_camera: bool, hid: bool, cameras: Option<&[Camera]>) -> bool {
    own_camera && !hid && cameras.is_some_and(|c| c.iter().any(|c| c.2))
}

/// Who a voice heard on a group call is, as `call` says in `voices`: the
/// name this person knows them by, their picture where this person set
/// one, and whether it is a device of this person's own.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CallVoice {
    pub name: String,
    pub picture: Option<String>,
    pub you: bool,
}

/// The voices `call` names on a group call (its `voices`), by the bytes a
/// frame's `from` gives. A voice the service cannot name is not there, and
/// a service before `voices` names none.
pub fn call_voices(call: &iface::Call) -> std::collections::HashMap<Vec<u8>, CallVoice> {
    call.voices
        .iter()
        .flatten()
        .filter(|v| !v.name.is_empty())
        .map(|v| {
            let picture = v.picture.clone().filter(|p| !p.is_empty());
            let voice = CallVoice {
                name: v.name.clone(),
                picture,
                you: v.you,
            };
            (v.voice.to_vec(), voice)
        })
        .collect()
}

/// What the service is doing, for the foot of the list of people: the
/// files it is fetching (`progress`'s `files_pending`), or whether it is
/// saving changes (`pending_changes`).
pub fn sync_line(files: u64, pending_changes: bool) -> String {
    if files == 1 {
        "Fetching 1 file".to_owned()
    } else if files > 1 {
        format!("Fetching {files} files")
    } else if pending_changes {
        "Saving your changes".to_owned()
    } else {
        "Up to date".to_owned()
    }
}

/// The path in the Cardinal folder of a file on this computer's disk, if
/// it is in the folder mounted at `mount`: `People/Ana/beach.jpg`.
pub fn in_folder(mount: &std::path::Path, file: &std::path::Path) -> Option<String> {
    let rest = file.strip_prefix(mount).ok()?;
    let parts: Vec<&str> = rest
        .components()
        .map(|c| match c {
            std::path::Component::Normal(n) => n.to_str(),
            _ => None,
        })
        .collect::<Option<_>>()?;
    (!parts.is_empty()).then(|| parts.join("/"))
}

// ---- Hosting a trusted contact (D87) ----

/// One hosting, as `hosting` lists it: whom this person hosts (`mine`), or
/// who hosts them, offered or accepted.
#[derive(Clone, Debug, Default, PartialEq)]
#[cfg_attr(test, derive(Deserialize), serde(default))]
pub struct Hosting {
    pub accepted: bool,
    /// The devices of this person's that host them, by name; only for one
    /// this person hosts.
    pub devices: Vec<String>,
    pub ended: bool,
    /// Envelopes that may wait, and be left a day, for them.
    pub envelopes: Option<u64>,
    /// This person hosts them; otherwise they host this person.
    pub mine: bool,
    pub name: String,
    /// What may be relayed for them a day.
    pub relay_bytes: Option<u64>,
    /// What the host's devices see, in the service's words.
    pub sees: String,
    /// Envelopes waiting for them on this device, where it is one that
    /// hosts them.
    pub waiting: Option<u64>,
    /// Their identity, as the list of people names them.
    pub who: String,
    /// Each device that hosts them, with what it gives.
    pub serving: Vec<Hostable>,
    /// When it was offered, accepted and ended, in milliseconds, by the
    /// author's clock (node 0.1.24); none from an older service.
    pub offered_at: Option<u64>,
    pub accepted_at: Option<u64>,
    pub ended_at: Option<u64>,
    /// The message the offer comes just after, as `messages` orders them;
    /// none where it comes before every one.
    pub after: Option<String>,
    /// Whose end counts, and whether the person offered declined it.
    pub ended_by: Option<String>,
    pub declined: bool,
}

/// A device that can host someone, or hosts them, as `hosting` and
/// `host-offer` give it: whether it can be reached from outside its
/// network, the services it gives, and what it sees (D87).
#[derive(Clone, Debug, Default, PartialEq)]
#[cfg_attr(test, derive(Deserialize), serde(default))]
pub struct Hostable {
    pub name: String,
    pub outside: bool,
    pub sees: String,
    pub services: Vec<String>,
}

impl Hostable {
    /// "Reachable from outside", or "Only through its own sessions".
    pub fn reach_line(&self) -> &'static str {
        if self.outside {
            HOST_OUTSIDE
        } else {
            HOST_SESSIONS_ONLY
        }
    }

    /// "Gives a mailbox, introductions and relay."
    pub fn services_line(&self) -> Option<String> {
        let named: Vec<String> = self
            .services
            .iter()
            .map(|s| match s.as_str() {
                "mailbox" => "a mailbox".to_owned(), // technical: Technical details
                "rendezvous" => "introductions".to_owned(), // technical: Technical details
                other => other.to_owned(),
            })
            .collect();
        (!named.is_empty()).then(|| format!("Gives {}.", list_and(&named)))
    }

    /// In a line, for the Hosting list: "Den: only through its own
    /// sessions; gives introductions and relay."
    pub fn line(&self) -> String {
        let reach = self.reach_line().to_lowercase();
        match self.services_line() {
            Some(gives) => format!("{}: {reach}; {}", self.name, lower_first(&gives)),
            None => format!("{}: {reach}.", self.name),
        }
    }
}

fn lower_first(s: &str) -> String {
    let mut c = s.chars();
    c.next()
        .map_or_else(String::new, |f| f.to_lowercase().chain(c).collect())
}

pub const HOST_OUTSIDE: &str = "Reachable from outside";
pub const HOST_SESSIONS_ONLY: &str = "Only through its own sessions";

/// What `hosting` says: this person's devices that can host someone now,
/// each with what it can give, or why none can, and every hosting with its
/// offer.
#[derive(Clone, Debug, Default, PartialEq)]
#[cfg_attr(test, derive(Deserialize), serde(default))]
pub struct HostingList {
    pub can: Vec<String>,
    pub devices: Vec<Hostable>,
    pub hosting: Vec<Hosting>,
    pub why_not: Option<String>,
}

/// The envelopes and relay a host gives a person it hosts, unless the host
/// says otherwise (the service's own).
pub const HOST_ENVELOPES: u64 = 256;
pub const HOST_RELAY_MB: u64 = 50;

impl HostingList {
    /// This person hosts `who` (as the list of people names them: the
    /// start of their id), or offered to.
    pub fn hosts(&self, who: &str) -> Option<&Hosting> {
        self.hosting
            .iter()
            .find(|h| h.mine && !h.ended && h.is(who))
    }

    /// `who` hosts this person, or offered to.
    pub fn hosted_by(&self, who: &str) -> Option<&Hosting> {
        self.hosting
            .iter()
            .find(|h| !h.mine && !h.ended && h.is(who))
    }

    /// Why this person cannot host anyone now, where none of their devices
    /// can give anything; the service's words, or ours where it gives none.
    pub fn cannot(&self) -> Option<String> {
        if !self.devices.is_empty() {
            return None;
        }
        let theirs = self
            .why_not
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty());
        Some(theirs.map_or_else(
            || "None of your devices can keep messages for others now.".to_owned(),
            str::to_owned,
        ))
    }
}

/// The button on a trusted contact's page.
pub fn host_button(name: &str) -> String {
    format!("Offer to keep {name}'s messages…")
}

/// Said to the host's person before they offer (D328): the contact's
/// network learns where the serving devices are, which is more than their
/// contacts: everyone in a space where they say yes to it.
pub fn host_tells(name: &str) -> String {
    format!(
        "{name}'s network will learn where these devices are: {name}'s trusted contacts, and \
         the people in any group or space where {name} says yes to it."
    )
}

impl HostingList {
    /// The contacts who keep this person's messages now, each with how
    /// many of their devices keep them: what a yes by hand in a space
    /// names besides the person's own always-on devices (D328). A device
    /// that keeps no mail is named nowhere. The service gives another's
    /// devices by the start of a key, not by name, so they are counted.
    pub fn named_with_mine(&self) -> Vec<(String, usize)> {
        self.hosting
            .iter()
            .filter(|h| !h.mine && h.accepted && !h.ended)
            .map(|h| {
                let mail = h
                    .serving
                    .iter()
                    .filter(|d| d.services.iter().any(|s| s == "mailbox"))
                    .count();
                (h.name.trim().to_owned(), mail)
            })
            .filter(|(_, n)| *n > 0)
            .collect()
    }
}

/// Beside a yes by hand in `space` to sharing the always-on device, where
/// a contact keeps the person's messages: whose devices the yes names too,
/// so the person knows it points to a friend's home (D328).
pub fn friends_named_line(named: &[(String, usize)], space: &str) -> Option<String> {
    let devices: usize = named.iter().map(|(_, n)| n).sum();
    let whose: Vec<String> = named.iter().map(|(who, _)| format!("{who}'s")).collect();
    match devices {
        0 => None,
        1 => Some(format!(
            "Sharing also names {} device that keeps your messages: the people in {space} will \
             see where it is.",
            whose[0]
        )),
        _ => Some(format!(
            "Sharing also names {} devices that keep your messages: the people in {space} will \
             see where they are.",
            list_and(&whose)
        )),
    }
}

impl Hosting {
    /// Whether it is with `who`: their whole id, or its start, as the list
    /// of people gives it.
    pub fn is(&self, who: &str) -> bool {
        !who.is_empty()
            && !self.who.is_empty()
            && (self.who.starts_with(who) || who.starts_with(&self.who))
    }

    /// What it is, in a line: "You host Grandma on Saint Joseph."
    pub fn line(&self) -> String {
        let on = if self.devices.is_empty() {
            String::new()
        } else {
            format!(" on {}", list_and(&self.devices))
        };
        match (self.mine, self.accepted) {
            (true, true) => format!("You keep {}'s messages{on}.", self.name),
            (true, false) => format!(
                "You offered to keep {}'s messages{on}. Waiting for an answer.",
                self.name
            ),
            (false, true) => format!("{} keeps your messages while you're offline.", self.name),
            (false, false) => format!(
                "{} offers to keep your messages while you're offline.",
                self.name
            ),
        }
    }

    /// The quota: "Up to 256 waiting messages, and 50 MB passed on a day."
    pub fn quota_line(&self) -> Option<String> {
        let envelopes = self
            .envelopes
            .map(|n| format!("{n} waiting message{}", if n == 1 { "" } else { "s" }));
        let relay = self
            .relay_bytes
            .map(|b| format!("{} passed on a day", megabytes(b)));
        match (envelopes, relay) {
            (Some(e), Some(r)) => Some(format!("Up to {e}, and {r}.")),
            (Some(e), None) => Some(format!("Up to {e}.")),
            (None, Some(r)) => Some(format!("Up to {r}.")),
            (None, None) => None,
        }
    }

    /// What waits for them on this device, where it hosts them.
    pub fn waiting_line(&self) -> Option<String> {
        let n = self.waiting?;
        Some(match n {
            0 => format!("Nothing waits for {} on this device.", self.name),
            1 => format!("1 message waits for {} on this device.", self.name),
            n => format!("{n} messages wait for {} on this device.", self.name),
        })
    }

    /// The envelopes and megabytes relayed a day to offer again with:
    /// what stands, or the service's own.
    pub fn quota_or_default(&self) -> (u64, u64) {
        (
            self.envelopes.unwrap_or(HOST_ENVELOPES),
            self.relay_bytes
                .map_or(HOST_RELAY_MB, |b| b.div_ceil(1_000_000)),
        )
    }
}

/// "50 MB", "1.5 GB".
fn megabytes(bytes: u64) -> String {
    let mb = bytes as f64 / 1_000_000.0;
    if mb >= 1000.0 {
        format!("{:.1} GB", mb / 1000.0).replace(".0 GB", " GB")
    } else {
        format!("{} MB", mb.round() as u64)
    }
}

/// "Ana, Bo and Cy".
pub fn list_and(names: &[String]) -> String {
    match names {
        [] => String::new(),
        [one] => one.clone(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
    }
}

/// A number the person typed for a quota, if it is one above nothing.
pub fn quota_typed(text: &str) -> Option<u64> {
    text.trim().parse::<u64>().ok().filter(|n| *n > 0)
}

/// Under Hosting in Settings.
pub const HOSTING_WHY: &str = "When your always-on device keeps someone's messages, what \
     others write to them waits there while all their devices are off.";
pub const HOSTING_NONE: &str = "You keep nobody's messages, and nobody keeps yours.";
pub const HOST_ACCEPT: &str = "Accept";
pub const HOST_DECLINE: &str = "Decline";
pub const HOST_CHANGE: &str = "Change…";
pub const HOST_END: &str = "End hosting"; // technical: Connection and Helping others
pub const HOST_OFFER: &str = "Offer";
pub const HOST_SAVE: &str = "Save";
pub const HOST_ENVELOPES_FIELD: &str = "Waiting messages, at most";
pub const HOST_RELAY_FIELD: &str = "MB passed on a day, at most";
pub const HOST_NUMBERS: &str = "Give both as whole numbers above 0.";
pub const HOST_PICK_ONE: &str = "Choose at least one device.";

/// Above the devices in the dialog.
pub fn host_on(name: &str) -> String {
    format!("Which of your devices keep {name}'s messages:")
}

/// Said once an offer is made: what the person offered is told the
/// devices see, in the service's words.
pub fn host_offered_sees(name: &str, sees: &str) -> String {
    format!("{name} is told: {sees}")
}

/// Settings, under the list: the devices that can host someone now.
pub fn can_host_line(can: &[String]) -> String {
    match can {
        [one] => format!("{one} can keep messages for others now."),
        _ => format!("{} can keep messages for others now.", list_and(can)),
    }
}

/// Said once an offer is made, or changed.
pub fn host_offered(name: &str, on: &[String], changing: bool) -> String {
    let on = if on.is_empty() {
        String::new()
    } else {
        format!(" on {}", list_and(on))
    };
    if changing {
        format!("Keeping {name}'s messages{on}, as changed.")
    } else {
        format!("Offered to keep {name}'s messages{on}.")
    }
}

pub fn host_accepted(name: &str) -> String {
    format!("{name} keeps your messages now.")
}

pub fn host_declined(name: &str) -> String {
    format!("Declined {name}'s offer.")
}

pub fn host_ended(name: &str, mine: bool) -> String {
    if mine {
        format!("You no longer keep {name}'s messages.")
    } else {
        format!("{name} no longer keeps your messages.")
    }
}

/// Asked before End.
pub fn host_end_title(h: &Hosting) -> String {
    if h.mine {
        format!("Stop keeping {}'s messages?", h.name)
    } else {
        format!("Stop {} keeping your messages?", h.name)
    }
}

pub fn host_end_says(h: &Hosting) -> String {
    if h.mine {
        format!(
            "Your devices stop keeping messages for {0} and passing them on. What waits for {0} \
             stays a week. To keep them again, you offer again.",
            h.name
        )
    } else {
        format!(
            "{0}'s devices stop keeping messages for you and passing them on. For them to keep \
             your messages again, they offer again.",
            h.name
        )
    }
}

// ---- A hosting as a card in the conversation ----

/// Where a hosting a card shows stands, as this device last saw it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, Deserialize)]
pub enum CardState {
    #[default]
    Offered,
    Accepted,
    Declined,
    Ended,
}

/// An offer to host, or to be hosted, as a card in the conversation with
/// the other person, where it came: in time order, when this device first
/// saw it. The service lists only what stands, and says nothing of when an
/// offer came or how one ended, so the window keeps what it saw.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, Deserialize)]
#[serde(default)]
pub struct HostCard {
    /// The other person's id, as `hosting` gives it.
    pub who: String,
    pub name: String,
    /// This person offered to host them.
    pub mine: bool,
    /// When this device first saw the offer, in milliseconds.
    pub at: u64,
    pub state: CardState,
    /// The host's devices keep mail for the person hosted (a mailbox);
    /// otherwise they only pass messages on.
    pub mail: bool,
    /// This device ended it, or declined it.
    pub ended_here: bool,
    /// It was accepted at some point: an end is of what stood, not of an
    /// offer.
    pub was_accepted: bool,
    /// When it came to stand as it does (accepted, declined or ended), where
    /// the service says; a line says that time.
    pub state_at: Option<u64>,
    /// Placed by the service (0.1.24): just after this message, or before
    /// every one where `after` is none.
    pub placed: bool,
    pub after: Option<String>,
    /// It is of keeping a copy of all their things (D331), not of keeping
    /// messages: what the offer says of it.
    pub things: Option<Things>,
}

/// What an offer to keep a copy of someone's things says: how much at most
/// on each device, on how many, and what the one stored for is told, in
/// the service's words.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, Deserialize)]
#[serde(default)]
pub struct Things {
    pub offer: String,
    pub sees: String,
}

impl HostCard {
    /// Whether it is with `who`, as the list of people names them.
    pub fn is(&self, who: &str) -> bool {
        Hosting {
            who: self.who.clone(),
            ..Default::default()
        }
        .is(who)
    }

    pub fn stands(&self) -> bool {
        matches!(self.state, CardState::Offered | CardState::Accepted)
    }

    /// The same thing offered by the same side.
    fn same_way(&self, other: &HostCard) -> bool {
        self.mine == other.mine && self.things.is_some() == other.things.is_some()
    }

    /// What the notification of the offer says, and the person's row in
    /// Chats while it waits for an answer.
    pub fn told(&self) -> String {
        match self.things {
            Some(_) => format!("{} offers to keep a copy of your things", self.name),
            None => host_offer_told(&self.name, self.mail),
        }
    }

    fn preview(&self) -> &'static str {
        match self.things {
            Some(_) => "Offers to keep a copy of your things",
            None => "Offers to keep your messages",
        }
    }

    /// What the card says, short and plain (design language §2).
    pub fn line(&self) -> String {
        let n = &self.name;
        if let Some(t) = &self.things {
            return self.things_line(t);
        }
        match (self.mine, self.state, self.mail) {
            (false, CardState::Offered, true) => {
                format!("{n} offers to keep your messages while you're offline.")
            }
            (false, CardState::Offered, false) => {
                format!("{n} offers to pass your messages on while you're offline.")
            }
            (false, CardState::Accepted, true) => format!("✓ {n} keeps your messages"),
            (false, CardState::Accepted, false) => format!("✓ {n} passes your messages on"),
            (false, CardState::Declined, _) => format!("You declined {n}'s offer"),
            (false, CardState::Ended, _) if !self.was_accepted => format!("{n}'s offer ended"),
            (true, CardState::Ended, _) if !self.was_accepted => {
                format!("Your offer to {n} ended")
            }
            (false, CardState::Ended, _) if self.ended_here => {
                format!("You stopped {n} keeping your messages")
            }
            // Ended elsewhere: by them, or on another device of this
            // person's, which the window cannot tell apart.
            (false, CardState::Ended, _) => format!("{n} no longer keeps your messages"),
            (true, CardState::Offered, true) => format!("You offered to keep {n}'s messages"),
            (true, CardState::Offered, false) => {
                format!("You offered to pass {n}'s messages on")
            }
            (true, CardState::Accepted, _) => format!("{n} accepted"),
            (true, CardState::Declined, _) => format!("{n} declined"),
            (true, CardState::Ended, _) if self.ended_here => {
                format!("You stopped keeping {n}'s messages")
            }
            (true, CardState::Ended, _) => format!("You no longer keep {n}'s messages"),
        }
    }

    /// [`line`](Self::line), of keeping a copy of all their things.
    fn things_line(&self, t: &Things) -> String {
        let n = &self.name;
        match (self.mine, self.state) {
            (false, CardState::Offered) => t.offer.clone(),
            (true, CardState::Offered) => {
                format!("You offered to keep a copy of {n}'s things")
            }
            (false, CardState::Accepted) => format!("✓ {n} keeps a copy of your things"),
            (true, CardState::Accepted) => format!("✓ You keep a copy of {n}'s things"),
            (false, CardState::Declined) => {
                format!("You declined {n}'s offer to keep a copy of your things")
            }
            (true, CardState::Declined) => {
                format!("{n} declined your offer to keep a copy of their things")
            }
            (false, CardState::Ended) if !self.was_accepted => format!("{n}'s offer ended"),
            (true, CardState::Ended) if !self.was_accepted => format!("Your offer to {n} ended"),
            (false, CardState::Ended) if self.ended_here => {
                format!("You stopped {n} keeping a copy of your things")
            }
            (false, CardState::Ended) => format!("{n} no longer keeps a copy of your things"),
            (true, CardState::Ended) if self.ended_here => {
                format!("You stopped keeping a copy of {n}'s things")
            }
            (true, CardState::Ended) => format!("You no longer keep a copy of {n}'s things"),
        }
    }

    /// The card as a line among the messages, with when it happened:
    /// "✓ Sam keeps your messages · 10:42". The host's own offer, still
    /// unanswered, says "Waiting" instead.
    pub fn line_at(&self, now: &glib::DateTime) -> String {
        if self.mine && self.state == CardState::Offered {
            return format!("{} · Waiting", self.line());
        }
        let at = short_when(self.state_at.unwrap_or(self.at), now);
        if at.is_empty() {
            self.line()
        } else {
            format!("{} · {at}", self.line())
        }
    }

    /// Accept and Decline are on it.
    pub fn asks(&self) -> bool {
        !self.mine && self.state == CardState::Offered
    }
}

/// Whether the host's devices keep mail: one of them gives a mailbox, or
/// the service does not say what they give.
fn keeps_mail(h: &Hosting) -> bool {
    h.serving.is_empty()
        || h.serving
            .iter()
            .any(|d| d.services.iter().any(|s| s == "mailbox"))
}

/// The cards, with what `hosting` lists now folded in: a hosting new to
/// this device is a card from `now`; one that stands takes its state; one
/// gone ended (declined, where it was never accepted: by this person here
/// when it was offered to them, by the other when this person offered it).
/// Also gives the offers to this person new here, to be told of.
pub fn fold_host_cards(
    known: &[HostCard],
    list: &HostingList,
    now: u64,
) -> (Vec<HostCard>, Vec<HostCard>) {
    let mut cards: Vec<HostCard> = known.to_vec();
    let mut new_offers = Vec::new();
    let standing: Vec<&Hosting> = list.hosting.iter().filter(|h| !h.ended).collect();
    let mut matched = vec![false; cards.len()];
    for h in &standing {
        let at = cards
            .iter()
            .position(|c| c.stands() && c.mine == h.mine && c.is(&h.who));
        let state = if h.accepted {
            CardState::Accepted
        } else {
            CardState::Offered
        };
        match at {
            Some(i) => {
                let c = &mut cards[i];
                c.state = state;
                c.was_accepted |= h.accepted;
                c.name.clone_from(&h.name);
                c.mail = keeps_mail(h);
                matched[i] = true;
            }
            None => {
                let c = HostCard {
                    who: h.who.clone(),
                    name: h.name.clone(),
                    mine: h.mine,
                    // Placed by the service's time where it gives one.
                    at: h.offered_at.unwrap_or(now),
                    state,
                    mail: keeps_mail(h),
                    ended_here: false,
                    was_accepted: h.accepted,
                    ..Default::default()
                };
                if c.asks() {
                    new_offers.push(c.clone());
                }
                cards.push(c);
                matched.push(true);
            }
        }
    }
    for (c, seen) in cards.iter_mut().zip(matched) {
        if seen || !c.stands() {
            continue;
        }
        c.state = match (c.state, c.mine, c.ended_here) {
            (CardState::Offered, false, true) | (CardState::Offered, true, false) => {
                CardState::Declined
            }
            _ => CardState::Ended,
        };
    }
    (cards, new_offers)
}

/// The cards as the service gives them (node 0.1.24): every hosting, ended
/// and declined ones too, each with its times and its place among the
/// messages, the same on every device. `me` is this person's identity, to
/// tell an end of their own. None from an older service, which gives no
/// times: then the window keeps what it saw ([`fold_host_cards`]).
pub fn cards_from_service(list: &HostingList, me: &str) -> Option<Vec<HostCard>> {
    if list.hosting.is_empty() || list.hosting.iter().any(|h| h.offered_at.is_none()) {
        return None;
    }
    let same =
        |a: &str, b: &str| !a.is_empty() && !b.is_empty() && (a.starts_with(b) || b.starts_with(a));
    Some(
        list.hosting
            .iter()
            .map(|h| {
                let state = match (h.ended, h.declined, h.accepted) {
                    (true, true, _) => CardState::Declined,
                    (true, false, _) => CardState::Ended,
                    (false, _, true) => CardState::Accepted,
                    (false, _, false) => CardState::Offered,
                };
                let was_accepted = h.accepted_at.is_some() || (h.accepted && !h.ended);
                HostCard {
                    who: h.who.clone(),
                    name: h.name.clone(),
                    mine: h.mine,
                    at: h.offered_at.unwrap_or(0),
                    state,
                    mail: keeps_mail(h),
                    ended_here: h.ended_by.as_deref().is_some_and(|b| same(b, me)),
                    was_accepted,
                    state_at: match state {
                        CardState::Accepted => h.accepted_at,
                        CardState::Declined | CardState::Ended => h.ended_at,
                        CardState::Offered => None,
                    },
                    placed: true,
                    after: h.after.clone(),
                    things: None,
                }
            })
            .collect(),
    )
}

/// The cards of keeping a copy of someone's things, as `storing` gives
/// them: each with its times and its place, as [`cards_from_service`]'s.
pub fn cards_from_storing(list: &iface::StoringReply, me: &str) -> Vec<HostCard> {
    let card = |s: &iface::Storing| {
        let state = match (s.ended, s.declined, s.accepted) {
            (true, true, _) => CardState::Declined,
            (true, false, _) => CardState::Ended,
            (false, _, true) => CardState::Accepted,
            (false, _, false) => CardState::Offered,
        };
        HostCard {
            who: crate::records::hex(&s.who),
            name: s.name.clone(),
            mine: s.mine,
            at: s.offered_at.unwrap_or(0),
            state,
            mail: false,
            ended_here: s
                .ended_by
                .is_some_and(|b| !me.is_empty() && crate::records::hex(&b).starts_with(me)),
            was_accepted: s.accepted_at.is_some() || (s.accepted && !s.ended),
            state_at: match state {
                CardState::Accepted => s.accepted_at,
                CardState::Declined | CardState::Ended => s.ended_at,
                CardState::Offered => None,
            },
            placed: true,
            after: s.after.map(|a| crate::records::hex(&a)),
            // What stands is said as it is now; the rest is not told again.
            things: Some(match state {
                CardState::Offered => Things {
                    offer: crate::storing::line(s),
                    sees: s.sees.to_string(),
                },
                _ => Things::default(),
            }),
        }
    };
    list.storing.iter().map(card).collect()
}

/// The offers to this person in `now` that `known` did not have: told of,
/// as a message is.
pub fn new_offers(known: &[HostCard], now: &[HostCard]) -> Vec<HostCard> {
    now.iter()
        .filter(|c| {
            c.asks()
                && !known
                    .iter()
                    .any(|k| k.same_way(c) && k.at == c.at && k.is(&c.who))
        })
        .cloned()
        .collect()
}

/// Where a card goes among the messages shown: just after the message the
/// service names; before every one where it names none; else by time.
pub fn card_place_of(said: &[Message], card: &HostCard) -> usize {
    if !card.placed {
        return card_place(said, card.at);
    }
    match &card.after {
        None => 0,
        Some(id) => said
            .iter()
            .position(|m| {
                // `hosting` still gives the id as hex.
                let m = crate::records::hex(&m.id);
                !m.is_empty() && (m.starts_with(id.as_str()) || id.starts_with(&m))
            })
            .map_or_else(|| card_place(said, card.at), |i| i + 1),
    }
}

/// The cards of the conversation with `who`, oldest first.
pub fn host_cards_of<'a>(cards: &'a [HostCard], who: &str) -> Vec<&'a HostCard> {
    let mut of: Vec<&HostCard> = cards.iter().filter(|c| c.is(who)).collect();
    of.sort_by_key(|c| c.at);
    of
}

/// Whether a card is drawn live, with its buttons: only the newest of its
/// relationship (who offered whom), and only while it waits for an answer.
/// Every other card is a one-line system entry with its time.
pub fn card_live(cards: &[&HostCard], i: usize) -> bool {
    let c = cards[i];
    let newest = !cards[i + 1..].iter().any(|o| o.same_way(c));
    newest && c.state == CardState::Offered
}

/// The live offers of `who` to this person: what the row's preview says of
/// the newest, and how many.
pub fn live_offer(cards: &[HostCard], who: &str) -> Option<(&'static str, u64)> {
    let of = host_cards_of(cards, who);
    let live: Vec<&&HostCard> = (0..of.len())
        .filter(|i| of[*i].asks() && card_live(&of, *i))
        .map(|i| &of[i])
        .collect();
    live.last().map(|c| (c.preview(), live.len() as u64))
}

/// When something happened, short, for a line in a conversation or the
/// list of chats: "10:42 AM", "Yesterday", "Tue", "12 Nov".
pub fn short_when(ms: u64, now: &glib::DateTime) -> String {
    let Ok(t) = glib::DateTime::from_unix_local((ms / 1000) as i64) else {
        return String::new();
    };
    let f = |pattern: &str| t.format(pattern).map(|s| s.trim().to_owned());
    let days = match t.year() == now.year() {
        true => now.day_of_year() - t.day_of_year(),
        false => i32::MAX,
    };
    match days {
        i32::MIN..=0 => f("%-l:%M %p").unwrap_or_default(),
        1 => "Yesterday".to_owned(),
        2..=6 => f("%a").unwrap_or_default(),
        _ => f("%-e %b").unwrap_or_default(),
    }
}

/// Where a card goes among the messages shown: before the first that came
/// after it.
pub fn card_place(said: &[Message], at: u64) -> usize {
    said.iter()
        .position(|m| m.time.is_some_and(|t| t > at))
        .unwrap_or(said.len())
}

pub fn read_host_cards(text: &str) -> Vec<HostCard> {
    serde_json::from_str(text).unwrap_or_default()
}

pub fn write_host_cards(cards: &[HostCard]) -> String {
    serde_json::to_string_pretty(cards).unwrap_or_default()
}

/// The notification of an offer new here.
pub fn host_offer_told(name: &str, mail: bool) -> String {
    if mail {
        format!("{name} offers to keep your messages")
    } else {
        format!("{name} offers to pass your messages on")
    }
}

pub const HOST_MORE: &str = "More info";

/// What is said when an invitation put this person back in touch with
/// someone they had as a contact (D109): nothing new was made.
pub fn reached_again(name: &str) -> String {
    format!("Reached {name} again.")
}

/// What is said when an invitation made someone a contact (D110): where
/// it was meant for someone and the name they give themselves differs,
/// both, so that the person sees whom they expected beside whom they
/// reached; otherwise nothing, since the new contact is in the list.
pub fn new_contact_line(meant_for: Option<&str>, suggested: Option<&str>) -> Option<String> {
    let meant = meant_for.map(str::trim).filter(|m| !m.is_empty())?;
    let theirs = suggested.map(str::trim).filter(|s| !s.is_empty())?;
    (meant != theirs).then(|| format!("You meant this for {meant}. They call themselves {theirs}."))
}

/// Under Invite someone: whom this invitation is for, as the person calls
/// them, kept with it and offered as their name when it is used (D110).
pub const MEANT_FOR: &str = "Who is it for? (optional)";

/// What Invite someone says once the invitation is made, of whom it is for
/// where the person said.
pub fn invitation_ready(meant_for: Option<&str>) -> String {
    match meant_for.map(str::trim).filter(|m| !m.is_empty()) {
        Some(m) => format!(
            "Your invitation for {m} is ready. Send it the way you would send a house key: \
             whoever uses it becomes your contact."
        ),
        None => "Your invitation is ready. Send it the way you would send a house key: whoever \
                 uses it becomes your contact."
            .to_owned(),
    }
}

/// Under an invitation, or a code to help someone come back, that works
/// only where the two are near.
pub const NEARBY_ONLY: &str = "This works while you are near each other, or on the same network.";
/// The answer that has a friend's always-on device pass them on.
pub const FROM_ANYWHERE: &str = "Make it work from anywhere";

/// Under an invitation once it is made: from where it works, and what a
/// friend's device could do for it (D348).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct InviteReach {
    pub line: Option<String>,
    /// What the yes gives, and who sees what for it; asked for each
    /// invitation, never remembered.
    pub offer: Option<String>,
}

/// [`InviteReach`] of the reply; `asked` where the person said yes to it
/// already, and the friend's device was not there to be asked. Nothing is
/// said where a device of the person's own can be reached.
pub fn invite_reach(r: &iface::InviteReply, asked: bool) -> InviteReach {
    let friend = |f: &Option<String>| f.clone().filter(|f| !f.trim().is_empty());
    if let Some(friend) = friend(&r.through) {
        return InviteReach {
            line: Some(from_anywhere(&friend)),
            offer: None,
        };
    }
    let near = r.nearby == Some(true);
    let could = friend(&r.could_pass_on);
    InviteReach {
        line: match (&could, asked) {
            (Some(friend), true) => Some(format!(
                "{friend}'s always-on device could not be reached just now. {}",
                if near {
                    NEARBY_ONLY
                } else {
                    "Try again later."
                }
            )),
            _ => near.then(|| NEARBY_ONLY.to_owned()),
        },
        offer: could.map(|friend| {
            format!(
                "{friend}'s always-on device can bring them to you from anywhere. Whoever you \
                 send this to can see its address."
            )
        }),
    }
}

/// That what is shown works from far away, by whose device.
pub fn from_anywhere(friend: &str) -> String {
    format!("This works from anywhere, through {friend}'s always-on device.")
}

pub fn help_back_title(name: &str) -> String {
    format!("Help {name} come back")
}

/// Before a code to help `name` come back is shown (D341).
pub fn help_back_says(name: &str) -> String {
    format!(
        "Do this only if you are sure it is {name}, in person or by voice. Whoever uses this \
         code with {name}'s 24 words becomes {name} here."
    )
}

/// Above the code: what they do with it.
pub const HELP_BACK_HOW: &str =
    "On their new device they choose “I lost my devices”, then “I have \
     my 24 words”, and scan or paste this code.";

/// And from where it works, and until when.
pub fn help_back_reach(name: &str, through: Option<&str>) -> String {
    match through.map(str::trim).filter(|t| !t.is_empty()) {
        // A device of the person's own, by its name, or a friend's, by theirs.
        Some(host) => {
            format!("This works from anywhere, through {host}. It ends when you close this.")
        }
        None => format!(
            "{NEARBY_ONLY} If {name} is far away, someone else they know may be able to help. It \
             ends when you close this."
        ),
    }
}

/// While nobody at the other end is on (error 7): not a failure.
pub const NOBODY_ON: &str = "Nobody at the other end is on right now. Keep this open, and it goes \
     on trying.";
pub const STOP_WAITING: &str = "Stop";
/// How long until it is asked again.
pub const LOOK_AGAIN: std::time::Duration = std::time::Duration::from_secs(20);
/// Once it has waited, how many failures of another kind in a row end it:
/// a network that comes and goes is no reason to stop.
const FAILED_LOOKS: u32 = 5;

/// Waiting for someone who is not on, as the command does: whether to ask
/// again after each error.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Waiting {
    waited: bool,
    failed: u32,
}

impl Waiting {
    /// An error came, by its number: whether to wait and ask again.
    pub fn again(&mut self, status: u64) -> bool {
        if status == iface::status::NOBODY_ON {
            self.waited = true;
            self.failed = 0;
            return true;
        }
        self.failed += 1;
        // What the person has to answer is not waited out.
        let theirs = [iface::status::NEEDS_WORDS, iface::status::NEEDS_FOR].contains(&status);
        self.waited && !theirs && self.failed < FAILED_LOOKS
    }
}

/// What a program asks of the person (`app-questions`), as a card shows
/// it: the service's sentence, then which program asks, by the name it
/// gave itself (G34).
pub fn app_question_lines(q: &iface::AppQuestion) -> (String, String) {
    (q.what.trim().to_owned(), crate::programs::asked_by(q))
}

/// The answers to a program's question.
pub const APP_ALLOW: &str = "Allow";
pub const APP_SHARE: &str = "Share";
pub const APP_NO: &str = "Don't allow";
/// Above the spaces a program may be allowed to see, one to pick (D105).
pub const APP_WHICH: &str = "Which one?";
/// Above the people a program's space may be shared with.
pub const APP_WITH: &str = "Share with:";
/// What those it is shared with may do, as a program's question offers it.
pub const APP_ROLES: [(&str, &str); 2] = [
    ("reader", "They can see it"),
    ("writer", "They can see and change it"),
];

/// The role offered first for a share: the program's, or else to see it.
pub fn app_role_at(role: Option<&str>) -> u32 {
    APP_ROLES
        .iter()
        .position(|(r, _)| Some(*r) == role)
        .unwrap_or(0) as u32
}

/// Whether a program's question can be answered yes with what is picked:
/// a space question, or a message proposed (D318), names one of the
/// spaces it lists (none listed, none can be picked), anything else needs
/// nothing.
pub fn app_yes_ready(q: &iface::AppQuestion, space: Option<&[u8; 32]>) -> bool {
    match &*q.asks {
        "space" | "propose" => {
            let listed = q.spaces.as_deref().unwrap_or_default();
            space.is_some_and(|s| listed.iter().any(|l| &l.space == s))
        }
        _ => true,
    }
}

/// The space picked for a space question: the person's pick where it is
/// still listed, or the only one listed. Where a message proposed goes is
/// always the person's pick, even of one (D318).
pub fn app_space_picked(q: &iface::AppQuestion, picked: Option<[u8; 32]>) -> Option<[u8; 32]> {
    let listed = q.spaces.as_deref().unwrap_or_default();
    match picked {
        Some(p) if listed.iter().any(|l| l.space == p) => Some(p),
        _ if listed.len() == 1 && &*q.asks != "propose" => Some(listed[0].space),
        _ => None,
    }
}

/// Where a program is, of the person's devices.
pub fn on_device(this_device: bool, device: Option<&str>) -> String {
    match device.filter(|d| !d.is_empty()) {
        _ if this_device => "on this device".to_owned(),
        Some(d) => format!("on {d}"),
        None => "on another of your devices".to_owned(),
    }
}

/// What Use an invitation says when it fails: a sentence that says what to
/// do (design language §1), the same in all three clients. The service's
/// "that is not an invitation" becomes ours; anything else is said as the
/// service says it.
pub fn invitation_error(why: &str) -> String {
    if why.to_lowercase().contains("not an invitation") {
        "This isn't a Cardinal invitation. Ask them to send it again.".to_owned()
    } else {
        why.to_owned()
    }
}

/// More info, in a plain sentence: what keeping someone's messages gives.
pub fn host_gives(h: &Hosting) -> String {
    if h.mine {
        format!(
            "Messages sent to {0} while {0}'s devices are off wait on yours until they're back.",
            h.name
        )
    } else {
        format!(
            "Messages sent to you while your devices are off wait on {}'s devices until you're back.",
            h.name
        )
    }
}

/// A device's name, unless it is only the start of its id: a name the
/// person never gave it is not shown outside Technical details.
fn device_name(name: &str) -> Option<&str> {
    let id_like = name.len() >= 8 && name.chars().all(|c| c.is_ascii_hexdigit());
    (!name.trim().is_empty() && !id_like).then_some(name)
}

/// More info: which of the other person's devices keep this person's
/// messages, by name ("Kept on Saint Joseph."). The host's own are in its
/// first line already.
pub fn host_devices_line(h: &Hosting) -> Option<String> {
    if h.mine || h.serving.is_empty() {
        return None;
    }
    let named: Vec<String> = h
        .serving
        .iter()
        .filter_map(|d| device_name(&d.name))
        .map(str::to_owned)
        .collect();
    Some(if named.is_empty() {
        if h.serving.len() == 1 {
            format!("Kept on one of {}'s devices.", h.name)
        } else {
            format!("Kept on {} of {}'s devices.", h.serving.len(), h.name)
        }
    } else {
        format!("Kept on {}.", list_and(&named))
    })
}

/// More info's "What Sam can see", folded until opened.
pub fn host_sees_title(h: &Hosting) -> String {
    if h.mine {
        "What you can see".to_owned()
    } else {
        format!("What {} can see", h.name)
    }
}

/// What the devices that keep the messages see, in plain words; the
/// service's own are under Technical details.
pub fn host_sees(h: &Hosting) -> String {
    if h.mine {
        format!(
            "Your devices can see who sends {0} messages, when, and how big they are, and \
             while {0}'s devices are online, where they connect from. They never see what \
             anything says.",
            h.name
        )
    } else {
        format!(
            "{}'s devices can see who sends you messages, when, and how big they are, and \
             while your devices are online, where they connect from. They never see what \
             anything says.",
            h.name
        )
    }
}

// ---- Whether a contact can be reached now (D86) ----

/// In About a person: whether their devices can be reached now, as
/// `contact-status` says, plainly. Reachable now where a session is open;
/// otherwise whether this device is looking for them, and when a path to
/// them last worked (`hosts.md#known-paths`).
pub fn reach_now_line(devices: &[iface::SessionDevice], looking: bool) -> String {
    let online: Vec<&iface::SessionDevice> = devices.iter().filter(|d| d.online).collect();
    if !online.is_empty() {
        return if online.iter().any(|d| d.route.as_deref() != Some("relay")) {
            "Reachable now".to_owned()
        } else {
            "Reachable now, through an always-on device".to_owned()
        };
    }
    let paths: Vec<&iface::KnownPath> = devices.iter().filter_map(|d| d.path.as_ref()).collect();
    let seen = paths.iter().filter_map(|p| p.confirmed_s_ago).min();
    let looking = looking || paths.iter().any(|p| p.checking);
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

/// Under it, where one of their devices is one this device keeps in touch
/// with so that news travels (`sync.md#neighbours`).
pub fn neighbour_line(devices: &[iface::SessionDevice], name: &str) -> Option<String> {
    let any = devices.iter().any(|d| d.neighbour);
    any.then(|| format!("This device keeps in touch with {name}'s, so that news reaches you both."))
}

/// "just now", "5 minutes ago".
fn ago(secs: u64) -> String {
    let (n, unit) = match secs {
        0..=59 => return "just now".to_owned(),
        60..=3599 => (secs / 60, "minute"),
        3600..=86_399 => (secs / 3600, "hour"),
        _ => (secs / 86_400, "day"),
    };
    format!("{n} {unit}{} ago", if n == 1 { "" } else { "s" })
}

/// What Details' Shared files row says under its title: whose folder it
/// is, in Files (D88).
pub fn shared_files_line(c: &Conversation) -> String {
    if c.is_group() {
        format!("The folder everyone in {} shares", c.name)
    } else {
        format!("The folder you and {} share", c.name)
    }
}

/// The name a file that came with a message is opened under: its own,
/// as one name, never a path; "File" if it has none.
pub fn attachment_name(name: &str) -> String {
    let last = name.rsplit(['/', '\\']).next().unwrap_or_default().trim();
    match last {
        "" | "." | ".." => "File".to_owned(),
        n => n.to_owned(),
    }
}

/// Where a file that came with a message is kept to be opened: under its
/// own name, in a folder of its conversation, one folder for each file of
/// each message, so that two files of one name are never the same file.
pub fn attachment_file(
    cache: &std::path::Path,
    who: &str,
    message: &str,
    index: usize,
    name: &str,
) -> std::path::PathBuf {
    cache
        .join(safe(who))
        .join(format!("{}-{index}", safe(message)))
        .join(attachment_name(name))
}

/// A part of a path in this window's cache made of an id or a name: its
/// letters, digits and dashes, and `_` for anything else.
pub fn safe(s: &str) -> String {
    s.chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' {
                c
            } else {
                '_'
            }
        })
        .collect()
}

/// Where an earlier version of a file is kept to be opened, without
/// bringing it back: under its own name, in this window's cache (`cache`),
/// in the folder of the conversation of those it is shared with (`chat`)
/// as its messages' files are, or else with the person's own files opened,
/// one folder for each version of each file, so that it is never another
/// file, nor another version of this one.
pub fn version_file(
    cache: &std::path::Path,
    chat: Option<&str>,
    path: &str,
    version: u64,
    name: &str,
) -> std::path::PathBuf {
    // The path's hash names its folder: a path can be longer than a name
    // may be.
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in path.bytes() {
        h = (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3);
    }
    let folder = match chat {
        Some(c) => cache.join("conversations").join(safe(c)),
        None => cache.join("open"),
    };
    folder
        .join(format!("version-{h:016x}-{version}"))
        .join(attachment_name(name))
}

/// One earlier or current version of a file, as `history` lists it.
#[derive(Clone, Debug, Default, PartialEq)]
#[cfg_attr(test, derive(Deserialize))]
pub struct FileVersion {
    pub version: u64,
    #[cfg_attr(test, serde(default))]
    pub time: Option<u64>,
    /// The name of the device it was written on.
    #[cfg_attr(test, serde(default))]
    pub device: String,
    #[cfg_attr(test, serde(default))]
    pub size: Option<u64>,
    #[cfg_attr(test, serde(default))]
    pub current: bool,
    /// Whether its content is on this device.
    #[cfg_attr(test, serde(default = "yes"))]
    pub here: bool,
    /// Who wrote it, where that was someone else: this person's name for
    /// them, or the group's.
    #[cfg_attr(test, serde(default))]
    pub by: Option<String>,
}

#[cfg(test)]
fn yes() -> bool {
    true
}

impl FileVersion {
    /// A version as `history` lists it (`iface::Version`): one current only
    /// where it says so, its content here unless it says otherwise. None
    /// where it has no number, which no version Versions shows lacks.
    pub fn of(v: &iface::Version) -> Option<FileVersion> {
        Some(FileVersion {
            version: v.version?,
            time: v.time,
            device: v.device.clone(),
            size: v.size,
            current: v.current == Some(true),
            here: v.here.unwrap_or(true),
            by: v.by.clone(),
        })
    }
}

/// The versions of a file as Versions lists them: none, where one of them
/// has no number (as the way by name read them).
pub fn versions_of(versions: &[iface::Version]) -> Vec<FileVersion> {
    versions
        .iter()
        .map(FileVersion::of)
        .collect::<Option<_>>()
        .unwrap_or_default()
}

/// A version's line in Versions: when, newest first in the list.
pub fn version_title(v: &FileVersion, now: &glib::DateTime) -> String {
    let when = v.time.map(|t| when(t, now)).unwrap_or_default();
    match (v.current, when.is_empty()) {
        (true, true) => "Now".to_owned(),
        (true, false) => format!("{when} · Now"),
        (false, true) => format!("Version {}", v.version),
        (false, false) => when,
    }
}

/// Under it: who wrote it, where that was someone else, or else on which
/// of the person's devices, and how large. Someone, or a device, known
/// only by an id is never shown by it.
pub fn version_line(v: &FileVersion) -> String {
    let by = match (v.by.as_deref(), device_name(&v.device)) {
        (Some(who), _) => match device_name(who) {
            Some(who) => format!("By {who}"),
            None => "By someone else".to_owned(),
        },
        (None, Some(n)) => format!("From {n}"),
        (None, None) => "From one of your devices".to_owned(),
    };
    let mut parts = vec![by];
    if let Some(n) = v.size {
        parts.push(size(n));
    }
    if !v.here {
        parts.push("Not on this device".to_owned());
    }
    parts.join(" · ")
}

/// The versions newest first, as Versions shows them.
pub fn versions_shown(mut v: Vec<FileVersion>) -> Vec<FileVersion> {
    v.sort_by_key(|v| std::cmp::Reverse(v.version));
    v
}

/// Whether Versions is offered for something in Files: a file, in the
/// person's own files or in a folder shared with someone or a group.
pub fn offers_versions(e: &FileEntry, place: &Place) -> bool {
    !e.folder && e.category != Some(true) && !place.category()
}

/// Something deleted from a folder, as `deleted` lists it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DeletedFile {
    /// Its id, by which `undelete` names one of two of a name.
    pub id: [u8; 16],
    pub name: String,
    pub folder: bool,
    /// When it was deleted.
    pub time: Option<u64>,
    /// The device it was deleted on, where it was this person, and else
    /// who deleted it.
    pub by: Option<String>,
    pub mine: bool,
    pub size: Option<u64>,
}

impl From<&iface::DeletedFile> for DeletedFile {
    fn from(d: &iface::DeletedFile) -> Self {
        DeletedFile {
            id: d.id,
            name: d.name.clone(),
            folder: d.folder,
            time: d.time,
            by: d.by.clone(),
            mine: d.mine == Some(true),
            size: d.size,
        }
    }
}

/// Under its name in Recently deleted: when, by whom, and how large. A
/// device or someone known only by an id is never shown by it.
pub fn deleted_line(d: &DeletedFile, now: &glib::DateTime) -> String {
    let when = d.time.map(|t| when(t, now)).filter(|w| !w.is_empty());
    let by = match (d.mine, d.by.as_deref().and_then(device_name)) {
        (true, Some(device)) => format!("by you, on {device}"),
        (true, None) => "by you".to_owned(),
        (false, Some(who)) => format!("by {who}"),
        (false, None) => "by someone else".to_owned(),
    };
    let mut parts = vec![match when {
        Some(w) => format!("Deleted {w} {by}"),
        None => format!("Deleted {by}"),
    }];
    if d.folder {
        parts.push("Folder".to_owned());
    } else if let Some(n) = d.size {
        parts.push(size(n));
    }
    parts.join(" · ")
}

/// Whether `undelete` must be told which of `name` to bring back: more than
/// one of that name was deleted from the folder.
pub fn undelete_needs_id(listed: &[DeletedFile], name: &str) -> bool {
    listed.iter().filter(|d| d.name == name).count() > 1
}

/// What a restore of something deleted says: where it is now, where that
/// is not the name it had, because another of its name is there.
pub fn undeleted_note(name: &str, now_at: &str) -> String {
    let shown = now_at.rsplit('/').next().unwrap_or(now_at);
    if shown.is_empty() || shown == name {
        format!("Restored {name}")
    } else {
        format!("Restored as {shown}")
    }
}

// Calls with several people (D92 to D94): a call with more than two people
// is a call in a group, one made for the call where no group holds just the
// people wanted (`profiles.md#a-group-made-for-a-call`).

/// The heading the groups made for a call are listed under.
pub const CALLS: &str = "Calls";
/// Where calls and conversations are started.
pub const NEW_GROUP_CALL: &str = "New group call";
/// On a call's page, and in Details of a group made for a call.
pub const ADD_PEOPLE: &str = "Add people";
/// Beside someone in a group who is not on its call.
pub const RING: &str = "Ring";
/// Beside someone in a group who is on its call.
pub const ON_THE_CALL: &str = "On the call";
/// On a group call, the one button to who is in the group: Ring and Add
/// people are in the list it opens (Daniel, 2026-11-25, as on Android).
pub const WHO_IS_IN_IT: &str = "Who is in it";
/// In Details of a group made for a call.
pub const KEEP_GROUP: &str = "Keep this group";
/// On a call group's row under Calls.
pub const REMOVE_FROM_CALLS: &str = "Remove from calls";
/// Beside a member who could be made an admin.
pub const MAKE_ADMIN: &str = "Make admin";
/// Above the lines of a ring in a group.
pub const GROUP_CALL: &str = "Group call";
/// The answers to a ring that joins a group whose people would see the
/// always-on device (`clients.md`, a ring that joins a group).
pub const ANSWER_SHARING: &str = "Answer and share it";
pub const ANSWER_NOT_SHARING: &str = "Answer without sharing it";

/// The name a group made for a call is made with: the names its people
/// suggest for themselves, the person's own first, joined with ", "; with
/// more than four, the first three and how many others. Never a petname:
/// the name is the group's, and everyone in it sees it.
pub fn call_group_name(names: &[String]) -> String {
    if names.len() > 4 {
        format!("{} and {} others", names[..3].join(", "), names.len() - 3)
    } else {
        names.join(", ")
    }
}

/// How a group made for a call is shown to this person: its other people,
/// by what this person calls them, as [`call_group_name`] would have them
/// with this person first, leaving this person out ("Bo, Cy", "Bo, Cy and
/// 2 others"). None with nobody else in it.
pub fn call_group_shown(others: &[String]) -> Option<String> {
    match others.len() {
        0 => None,
        n if n + 1 > 4 => Some(format!("{} and {} others", others[..2].join(", "), n - 2)),
        _ => Some(others.join(", ")),
    }
}

/// The others in a group, by what this person calls them (their own name
/// for a contact, or else the group's, as `group-members` names them):
/// nobody who left or was taken out.
pub fn others_in(members: &[iface::Member]) -> Vec<String> {
    members
        .iter()
        .filter(|m| !m.you && still_in(m))
        .map(|m| m.name.clone())
        .collect()
}

/// The ids of the others still in a group.
fn ids_in(members: &[iface::Member]) -> std::collections::BTreeSet<[u8; 8]> {
    members
        .iter()
        .filter(|m| !m.you && still_in(m))
        .map(|m| m.id)
        .collect()
}

/// The group made for a call whose people are exactly `wanted` (contacts'
/// ids) and this person, among the groups this person is in, with who is in
/// each: one this person has not left, that has not ended for them, and is
/// still one made for a call. By the group's id.
pub fn find_call_group(
    groups: &[(Conversation, Vec<iface::Member>)],
    wanted: &[[u8; 8]],
) -> Option<[u8; 32]> {
    let wanted: std::collections::BTreeSet<[u8; 8]> = wanted.iter().copied().collect();
    groups
        .iter()
        .find(|(c, members)| {
            c.for_call
                && c.open()
                && members.iter().any(|m| m.you && still_in(m))
                && ids_in(members) == wanted
        })
        .and_then(|(c, _)| c.group)
}

/// What is listed under Calls: a group made for a call, or one offered.
#[derive(Clone, Debug, PartialEq)]
pub enum CallItem {
    // Both boxed: each is large, and a conversation several times an
    // offer's size.
    Group(Box<Conversation>),
    Offer(Box<Offer>),
}

impl CallItem {
    pub fn last_call(&self) -> Option<&CallEnded> {
        match self {
            CallItem::Group(c) => c.last_call.as_ref(),
            CallItem::Offer(o) => o.last_call.as_ref(),
        }
    }
}

/// Under Calls, the groups made for a call and those offered, the most
/// recent call on this device first; those with none here last, in the
/// order the service gave them.
pub fn calls_listed(groups: &[Conversation], offers: &[Offer]) -> Vec<CallItem> {
    let mut all: Vec<CallItem> = groups
        .iter()
        .filter(|c| c.for_call)
        .cloned()
        .map(|c| CallItem::Group(Box::new(c)))
        .chain(
            offers
                .iter()
                .filter(|o| o.for_call)
                .cloned()
                .map(|o| CallItem::Offer(Box::new(o))),
        )
        .collect();
    all.sort_by_key(|i| std::cmp::Reverse(i.last_call().and_then(|l| l.at)));
    all
}

/// How a call ended, in a word or two, as `call` says it (`ended`, `how`).
pub fn ended_how(how: &str) -> &'static str {
    match how {
        "missed" => "Missed",
        "answered_elsewhere" => "Answered on another device",
        "declined_elsewhere" => "Declined on another device",
        "declined" => "Declined",
        "not_answered" => "No answer",
        "they_declined" => "They declined",
        "busy" => "Busy",
        "cancelled" => "Cancelled",
        _ => "Ended",
    }
}

/// The line under a call group's name under Calls: how its last call here
/// ended, and when.
pub fn call_row_line(last: Option<&CallEnded>, now: &glib::DateTime) -> String {
    match last {
        Some(l) => match l.at {
            Some(at) => format!("{} · {}", ended_how(&l.how), short_when(at, now)),
            None => ended_how(&l.how).to_owned(),
        },
        None => "No calls on this device".to_owned(),
    }
}

/// What an offered group made for a call says under Calls: a call missed
/// from whoever added this person, or that they were added.
pub fn offered_call_line(o: &Offer, shown: &str) -> String {
    match &o.last_call {
        Some(l) if l.how == "missed" => format!("Missed group call from {}", o.from),
        _ => format!("{} added you to {shown}.", o.from),
    }
}

/// What a ring in a group says under its heading, the same on every
/// client: "Group call with Bo and Cy" (the others, leaving out this
/// person and whoever calls), or "Group call" with nobody else; who looks
/// after it, always; that answering adds this person to it, where it does;
/// and the always-on device's question, where it must be asked.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GroupRing {
    pub with: String,
    pub admins: Option<String>,
    pub joins: Option<String>,
    pub ask: Option<String>,
}

impl GroupRing {
    /// Its lines, in the order shown.
    pub fn lines(&self) -> Vec<String> {
        std::iter::once(&Some(self.with.clone()))
            .chain([&self.admins, &self.joins, &self.ask])
            .flatten()
            .cloned()
            .collect()
    }
}

/// A name in a sentence: "you" for this person.
fn member_named(m: &iface::Member) -> Option<String> {
    if m.you {
        return Some("you".to_owned());
    }
    Some(m.name.clone()).filter(|n| !n.is_empty())
}

/// Who is calling, as the service says it (`caller`): only where a ring
/// came from one of their own devices, and never this person. None means
/// the heading is the group, not a guess.
pub fn ring_caller(call: &iface::Call) -> Option<String> {
    let c = call.caller.as_ref()?;
    if c.you {
        return None;
    }
    member_named(c)
}

/// The lines of a ring in a group, from `call` and who is in the group, as
/// `group-members` says.
pub fn group_ring(call: &iface::Call, members: &[iface::Member]) -> GroupRing {
    let caller_id = ring_caller(call).and(call.caller.as_ref().map(|c| c.id));
    let others: Vec<String> = members
        .iter()
        .filter(|m| !m.you && still_in(m))
        .filter(|m| Some(m.id) != caller_id)
        .map(|m| m.name.clone())
        .collect();
    let with = if others.is_empty() {
        GROUP_CALL.to_owned()
    } else {
        format!("{GROUP_CALL} with {}", and_list(&others))
    };
    let admins: Vec<String> = call
        .admins
        .iter()
        .flatten()
        .filter_map(member_named)
        .collect();
    let admins = (!admins.is_empty()).then(|| format!("Looked after by {}", and_list(&admins)));
    let joins = call.joins == Some(true);
    let reach: Reach = call.reach.as_ref().map(Into::into).unwrap_or_default();
    GroupRing {
        with,
        admins,
        joins: joins.then(|| "Answering adds you to this group.".to_owned()),
        ask: (joins && reach.ask).then(|| reach.question("this group")),
    }
}

/// Whether answering a ring must say whether to share the always-on
/// device: the window asks, and sends neither answer unasked.
pub fn ring_asks(call: &iface::Call) -> bool {
    call.joins == Some(true) && call.reach.as_ref().is_some_and(|r| r.ask)
}

/// Whether this person may add people to a group, and so to its call:
/// its owner and its admins.
pub fn may_add_people(role: &str) -> bool {
    matches!(role, "owner" | "admin")
}

/// The call's button to its people: on a group call "Who is in it", which
/// opens the list of who is in the group; between two, "Add people". Its
/// full name, the short word the compact row over video shows, and its icon.
pub fn call_people_button(in_group: bool) -> (&'static str, &'static str, &'static str) {
    if in_group {
        (WHO_IS_IN_IT, "Who", "system-users-symbolic")
    } else {
        (ADD_PEOPLE, "Add", "list-add-symbolic")
    }
}

/// What stands beside a member in the list of who is in a group call:
/// "On the call"; for a contact who is not, Ring; for anyone else, nothing.
#[derive(Debug, PartialEq, Eq)]
pub enum OnCall {
    On,
    Ring,
    Nothing,
}

pub fn on_call(on: bool, contact: bool) -> OnCall {
    match (on, contact) {
        (true, _) => OnCall::On,
        (false, true) => OnCall::Ring,
        (false, false) => OnCall::Nothing,
    }
}

/// A member's name with their role mark, as the group's details show it:
/// "Bo · Owner"; a member who writes, just the name.
pub fn member_line(name: &str, role: &str) -> String {
    match role_label(role) {
        Some(r) => format!("{name} · {r}"),
        None => name.to_owned(),
    }
}

/// Under Add people, where this person may not: who may.
pub fn who_adds_line(admins: &[String]) -> String {
    if admins.is_empty() {
        "Only the people who look after this group can add people.".to_owned()
    } else {
        format!("Only {} can add people.", and_list(admins))
    }
}

/// Before a call between two becomes a group call: what will happen.
pub fn widen_title() -> &'static str {
    "Start a group call?"
}

pub fn widen_says(other: &str, added: &[String]) -> String {
    let mut all = vec![other.to_owned()];
    all.extend(added.iter().cloned());
    format!(
        "A group call with {} is started, and this call ends. Everyone, {other} included, is \
         rung and joins by answering.",
        and_list(&all)
    )
}

pub const WIDEN: &str = "Start group call";

/// Before people are added to a group whose call is under way.
pub fn add_to_call_title(group: &str) -> String {
    format!("Add people to {group}?")
}

pub fn add_to_call_says(added: &[String], group: &str) -> String {
    format!(
        "{} They are rung into this call.",
        history_note(added, group, false)
    )
}

pub const ADD_AND_RING: &str = "Add and ring";

/// Keep this group, asked first: it is for everyone, for good.
pub const KEEP_TITLE: &str = "Keep this group?";
/// Its answer.
pub const KEEP: &str = "Keep";
pub const KEEP_SAYS: &str = "It is listed with groups from now on, for everyone in it, and is no \
    longer a call's. This cannot be undone.";

/// Said once it is kept.
pub fn kept_line(name: &str) -> String {
    format!("{name} is kept as a group.")
}

/// Make admin, asked first.
pub fn make_admin_title(who: &str) -> String {
    format!("Make {who} an admin?")
}

pub fn make_admin_says(who: &str, group: &str) -> String {
    format!(
        "An admin can add people to {group}, and so to its calls. {who} stays an admin unless \
         the group is replaced: this cannot be taken back otherwise."
    )
}

/// What lowering a role or taking someone out does to a group and its call.
pub fn replaces_line(group: &str) -> String {
    format!("This replaces {group} for everyone, and a call under way in it ends.")
}

/// Said before leaving a group made for a call that holds messages or files.
pub fn leaving_call_group_line(messages: bool, files: bool) -> Option<String> {
    let what = match (messages, files) {
        (true, true) => "Its messages and files go",
        (true, false) => "Its messages go",
        (false, true) => "Its files go",
        (false, false) => return None,
    };
    Some(format!("{what} with it, on all your devices."))
}

/// What a member's role is shown as beside their name: the owner and the
/// admins, and readers; nothing for a member who writes.
pub fn role_label(role: &str) -> Option<&'static str> {
    match role {
        "owner" => Some("Owner"),
        "admin" => Some("Admin"),
        "reader" => Some("Reader"),
        _ => None,
    }
}

/// The name a contact suggests for themselves, for the name of a group
/// everyone in it sees: never what this person calls them, which is
/// theirs alone. "Someone" where they have suggested none.
pub fn suggested_name(c: &Conversation) -> String {
    c.suggested
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
        .or_else(|| (!c.is_own()).then(|| c.name.clone()))
        .unwrap_or_else(|| "Someone".to_owned())
}

/// Whether Make admin is offered for a member: by the owner or an admin,
/// for anyone who is not yet one, not themselves.
pub fn may_make_admin(mine: &str, theirs: &str, them_you: bool) -> bool {
    may_add_people(mine) && !them_you && !matches!(theirs, "owner" | "admin")
}

// ---- What a window MUST tell: trust, reading, and what was refused ----
//
// clients.md's words where it gives them; where it gives none, plain words
// in the same voice, with none of experience.md's "never" words (key,
// epoch, identity, session) but in a sentence the spec or the service
// gives whole.

/// A member of a group this device knows to be frozen (`groups`' `frozen`):
/// the start of their identity, what this person calls them, whether they
/// own the group, and whom their additions brought in.
#[derive(Clone, Debug, Default, PartialEq)]
#[cfg_attr(test, derive(Deserialize), serde(default))]
pub struct FrozenShown {
    #[cfg_attr(test, serde(deserialize_with = "crate::same_reading::ids::one"))]
    pub id: [u8; 8],
    pub name: String,
    pub owner: bool,
    pub added: Vec<String>,
}

/// clients.md: someone in a group who can no longer be trusted, beside
/// their name.
pub fn no_longer_trusted(name: &str) -> String {
    format!("{name} can no longer be trusted")
}

/// clients.md's answer, to the owner, for a member who can no longer be
/// trusted.
pub const TAKE_THEM_OUT: &str = "Take them out";

/// What a group says of one of its frozen members (clients.md): that they
/// can no longer be trusted; where they own it, that nobody can take them
/// out and any member can start again; beneath, whom they added. Whether
/// Take them out is offered is [`offers_take_them_out`].
pub fn frozen_lines(f: &FrozenShown) -> Vec<String> {
    let mut out = vec![if f.owner {
        format!(
            "{}. Nobody can take them out. Any of you can start again in a new group.",
            no_longer_trusted(&f.name)
        )
    } else {
        format!("{}.", no_longer_trusted(&f.name))
    }];
    if !f.added.is_empty() {
        out.push(format!("They added {}.", and_list(&f.added)));
    }
    out
}

/// Take them out is offered to the group's owner, for a frozen member who
/// does not own it (`groups`, `group-remove`).
pub fn offers_take_them_out(my_role: Option<&str>, f: &FrozenShown) -> bool {
    my_role == Some("owner") && !f.owner
}

/// clients.md: people the person refused in a group, counted, never named.
pub fn refused_line(n: u64, group: &str) -> Option<String> {
    match n {
        0 => None,
        1 => Some(format!("1 person you refused is in {group}.")),
        n => Some(format!("{n} people you refused are in {group}.")),
    }
}

/// Says the person has been told someone they refused was added
/// (`group-refused-seen`).
pub const REFUSED_SEEN: &str = "OK";

/// clients.md: what a group held before the person came, that their
/// devices could not check, on each message and file it carried.
pub fn carried_line(by: Option<&str>) -> String {
    let by = by
        .map(str::trim)
        .filter(|b| !b.is_empty())
        .unwrap_or("someone");
    format!("Put here by {by}; your devices could not check it")
}

impl Conversation {
    /// clients.md: a group moved here by an owner who can no longer be
    /// trusted, by who moved it as the service says, or its owner.
    pub fn moved_by_frozen_line(&self) -> Option<String> {
        if !self.moved_by_frozen || !self.open() {
            return None;
        }
        let by = self
            .moved
            .as_ref()
            .map(|m| m.by.trim())
            .filter(|b| !b.is_empty())
            .unwrap_or("Its owner");
        Some(format!(
            "{by} moved {} here, and can no longer be trusted.",
            self.name
        ))
    }

    /// What a group held before the person came was put there by someone
    /// on a state their devices could not check (`carried_by`): said once
    /// for the group, and on each message and file it carried.
    pub fn carried_by_line(&self) -> Option<String> {
        let by = self
            .carried_by
            .as_deref()
            .map(str::trim)
            .filter(|b| !b.is_empty())?;
        Some(format!(
            "What {} held before you came was put here by {by}; your devices could not check it.",
            self.name
        ))
    }

    /// How many people this person refused are in the group, standing.
    pub fn refused_standing(&self) -> Option<String> {
        refused_line(self.refused, &self.name).filter(|_| self.open())
    }

    /// Someone this person refused was added since they last said they
    /// had seen it: a window MUST tell (D179), until `group-refused-seen`.
    pub fn refused_added_line(&self) -> Option<String> {
        self.refused_added?;
        refused_line(self.refused.max(1), &self.name)
    }

    /// Beneath a person's name in the list: that they can no longer be
    /// trusted (clients.md), or are contested (identity.md: "MUST display
    /// the identity as contested"), where `contacts` says which; otherwise
    /// nothing, and the conversation says what the service says.
    pub fn untrusted_mark(&self) -> Option<String> {
        if self.is_frozen {
            Some("Can no longer be trusted".to_owned())
        } else if self.contested {
            Some("Contested".to_owned())
        } else {
            None
        }
    }

    /// In the conversation with them: what the service says of someone it
    /// knows to be contested or frozen, as it is (`untrusted`).
    pub fn untrusted_line(&self) -> Option<String> {
        self.untrusted
            .as_deref()
            .and_then(|u| said_text(Some(u)))
            .map(|u| sentence(&u))
    }

    /// D199's sentence, where the device this person met them through was
    /// removed from who they are (`met_device_removed`).
    pub fn met_device_removed_line(&self) -> Option<String> {
        self.met_device_removed
            .then(|| met_device_removed_line(&self.name))
    }
}

/// D199 (interface.md, `contacts`, in D275's words): the device this
/// person met a contact through was removed.
pub fn met_device_removed_line(name: &str) -> String {
    format!("{name}'s devices say the one you met was removed. Meet {name} again to talk.")
}

/// A group offered in place of one the person is in, handed on or moved by
/// an owner who can no longer be trusted (`offer`'s `handed_on`): the
/// service's words, as they are. clients.md's answers.
pub const STAY_IN_IT: &str = "Stay in it";

/// While this person's own identity is contested or frozen: what they
/// write and offer waits (`status`'s `writes_wait`), as the service says it.
pub fn writes_wait_line(said: Option<&str>) -> Option<String> {
    said_text(said).map(|s| sentence(&s))
}

/// How this device keeps its secrets at rest (`status`'s `secrets`,
/// D147): under a key the platform keeps, or as files only the person's
/// account can read, why, and whether the disk is encrypted, which a window
/// tells its person. Whether it is a warning: a disk not known to be
/// encrypted.
pub fn secrets_line(s: Option<&iface::SecretsShown>) -> Option<(String, bool)> {
    let s = s?;
    if let Some(by) = s.key_in.as_deref().map(str::trim).filter(|k| !k.is_empty()) {
        return Some((
            format!("This device's secrets are kept safe by {by}."),
            false,
        ));
    }
    let why = match (s.why.as_deref(), s.why_words.as_deref().map(str::trim)) {
        (_, Some(w)) if !w.is_empty() => format!(": {w}"),
        (Some("chosen"), _) => ", as you chose".to_owned(),
        (Some("starts at boot"), _) => ", since it starts before anyone signs in".to_owned(),
        _ => String::new(),
    };
    let first = format!(
        "Cardinal Contact keeps this device's secrets in files only your account can read{why}."
    );
    let (disk, warn) = match s.disk.as_deref() {
        Some("encrypted") => ("The disk they are on is encrypted.", false),
        Some("not encrypted") => (
            "The disk they are on is not encrypted: encrypting it protects them.",
            true,
        ),
        _ => (
            "Whether the disk they are on is encrypted is not known: encrypting it protects them.",
            true,
        ),
    };
    Some((format!("{first} {disk}"), warn))
}

/// Whether `locked-out` has nothing to list: `status` counts no member's
/// notice (D276) and lists no space this device cannot read. A service
/// that does not count them is asked.
pub fn no_locked_out(notices: Option<u64>, locked_here: usize) -> bool {
    notices == Some(0) && locked_here == 0
}

/// A space this device cannot read what is new in (`status`' `spaces`:
/// `locked_out`, `locked_out_since`, `name`), which a window MUST tell its
/// person, with since when (D144).
pub fn locked_out_line(space: &str, since: Option<u64>, now: &glib::DateTime) -> String {
    let since = since.map(|t| when(t, now)).filter(|t| !t.is_empty());
    let since = since.map(|t| format!(" since {t}")).unwrap_or_default();
    format!(
        "You can't read what is new in {space}{since}: when someone last changed who can read \
         it, you were left out. The others in it are told, and any of them can let you in again."
    )
}

/// What the person may do where they are locked out themselves (D145):
/// let everyone in again, from what they can read, where they write there.
pub const LOCKED_OUT_YOURSELF: &str = "If you write there, you can let everyone in again from \
     here on, yourself too. What you could not read stays so.";

/// The answer to a space someone cannot read (`refresh`): only on the
/// person's word.
pub const LET_IN_AGAIN: &str = "Let everyone in again";

/// A member who says they cannot read a space (`locked-out`'s `notices`):
/// who and where, since when, who last changed who can read it, whether
/// that is still so here, why the person may not answer it, and what a new
/// one would do of someone contested or frozen. Whether it is answered is
/// `may_rotate`, alone.
pub fn locked_out_notice_lines(n: &iface::LockedOutNotice, now: &glib::DateTime) -> Vec<String> {
    let since = n.said_at.map(|t| when(t, now)).filter(|t| !t.is_empty());
    let since = since.map(|t| format!(", since {t}")).unwrap_or_default();
    let mut out = vec![format!(
        "{} can't read what is new in {}{since}.",
        n.name, n.space_name
    )];
    if let Some(by) = n
        .started_by_name
        .as_deref()
        .filter(|b| !b.trim().is_empty())
    {
        let at = n.started_at.map(|t| when(t, now)).filter(|t| !t.is_empty());
        let at = at.map(|t| format!(", {t}")).unwrap_or_default();
        out.push(format!("{by} last changed who can read it{at}."));
    }
    if !n.current {
        out.push("It has been changed again since.".to_owned());
    }
    if n.frozen {
        out.push(format!(
            "{}, so letting everyone in again would leave them out as well.",
            no_longer_trusted(&n.name)
        ));
    } else if n.contested {
        out.push(format!(
            "{} is contested: two people hold their recovery words. Letting everyone in again \
             would leave them out as well.",
            n.name
        ));
    }
    if !n.may_rotate {
        if let Some(why) = said_text(n.why_not.as_deref()) {
            out.push(sentence(&why));
        }
    }
    out
}

/// Said once everyone was let in again (`refresh`'s reply): whom it left
/// out, by what this person calls them.
pub fn let_in_line(space: &str, left_out: &[String]) -> String {
    if left_out.is_empty() {
        format!("Everyone in {space} can read it again.")
    } else {
        format!(
            "Everyone in {space} can read it again, but {}.",
            and_list(left_out)
        )
    }
}

/// Spaces this person owns with members who can no longer be trusted
/// (`status`' `succeed_without`): the person is told to take them out,
/// which alone stops what someone holding their devices could still write
/// there.
pub fn succeed_without_line(space: &str, who: &[String]) -> Option<String> {
    (!who.is_empty()).then(|| {
        format!(
            "{} can no longer be trusted, in {space}, which you own. Take them out: until then, \
             whoever holds their devices can still write there.",
            and_list(who)
        )
    })
}

/// Event 4, `renamed`: a contact renamed where no reply could say so, as
/// by renaming their folder (clients.md: Saved as).
pub fn renamed_line(name: &str) -> String {
    format!("Saved as {name}.")
}

/// Event 5, `invitation refused`: what the person is told, in the
/// service's words, as a sentence.
pub fn invitation_refused_line(text: &str) -> Option<String> {
    said_text(Some(text)).map(|t| sentence(&t))
}

/// Event 6, `space key refused`, which a window MUST tell.
pub fn space_key_refused_line(name: &str) -> String {
    format!(
        "One of {name}'s devices listed something this app refused, so what that device writes \
         in some of your conversations is not accepted here."
    )
}

/// Event 7, `moved at once`, which a window MUST tell (D219): nothing
/// changed, and either may move it again.
pub fn moved_at_once_line(name: &str) -> String {
    format!(
        "You and {name} both moved your conversation at once, in ways that don't fit together. \
         Nothing changed: either of you may move it again."
    )
}

/// A space suite, by the number of its document in `suites/` (D206), as
/// Details says it: its name, and what it holds against. Which mark a
/// suite earns is the window's (suites/space-2.md, "What a client shows").
pub fn suite_words(suite: u64) -> (String, Option<&'static str>) {
    let holds = match suite {
        1 => Some("Signed in a way that holds against today's computers."),
        2 => Some("Signed in a way that holds against quantum computers too."),
        _ => None,
    };
    (format!("Suite {suite}"), holds)
}

/// Whether Details offers "Move to a stronger suite…", and to which: only
/// where the service says a move is possible (`move_to`, D290), which it
/// decides from the suites this software has, whether every member's
/// devices list a key for it, and, of a group, whether this person owns
/// it. A move is sent only on the person's word, from the question
/// [`move_question`] asks.
pub fn move_offered(c: &Conversation) -> Option<u64> {
    c.move_to
}

/// What Details' button says, and the question it asks before a move:
/// its heading, its body and its answer.
pub const MOVE_TO_STRONGER: &str = "Move to a stronger suite…";

pub fn move_question(c: &Conversation, to: u64) -> (String, String, String) {
    let (suite, holds) = (format!("suite {to}"), suite_words(to).1);
    let holds = holds.map(|h| format!(" {h}")).unwrap_or_default();
    let body = if c.is_group() {
        format!(
            "{name} moves to {suite}.{holds} Everyone in it moves with it, as when a group moves \
             on; what was written before stays above a line, as it was.",
            name = c.name
        )
    } else {
        format!(
            "Your conversation with {name} moves to {suite}.{holds} {name}'s devices move with \
             it once they hear from yours, if their app has {suite}; otherwise nothing changes. \
             What you wrote before stays above a line, as it was.",
            name = c.name
        )
    };
    (
        format!("Move {} to {suite}?", c.name),
        body,
        "Move".to_owned(),
    )
}

/// What is said once a move is made: `sent`, of a person's, whether the
/// invitation went in the conversation, or waits to be sent.
pub fn moved_line(c: &Conversation, to: u64, sent: Option<bool>) -> String {
    let suite = format!("suite {to}");
    match (c.is_group(), sent) {
        (true, _) => format!("{} moved to {suite}.", c.name),
        (false, Some(false)) => format!(
            "Moved to {suite}. It is told to {} once your devices can reach theirs.",
            c.name
        ),
        (false, _) => format!(
            "Moved to {suite}. {}'s devices move too, on their own.",
            c.name
        ),
    }
}

/// Where a moved conversation's parts meet (D225): the line drawn above
/// `before`, the first message shown of a later part, or after the last
/// message where no later part has one yet; what changed, and the earlier
/// part's cut.
#[derive(Clone, Debug, PartialEq)]
pub struct PartDivider {
    pub before: Option<[u8; 16]>,
    pub title: String,
    pub cut: Option<String>,
}

/// The dividers of a conversation's `parts` (`messages`' `parts`,
/// oldest first): one where each part ends and the next begins, saying
/// the suite it moved to and when nothing more of the earlier part is
/// shown. A conversation that never moved has none.
pub fn part_dividers(parts: &[iface::ConversationPart], now: &glib::DateTime) -> Vec<PartDivider> {
    parts
        .windows(2)
        .enumerate()
        .map(|(i, w)| {
            let (old, new) = (&w[0], &w[1]);
            let title = match (old.suite, new.suite) {
                (Some(a), Some(b)) if a != b => format!("Moved from suite {a} to suite {b}"),
                (_, Some(b)) => format!("Moved to suite {b}"),
                _ => "Moved".to_owned(),
            };
            let holds = new.suite.and_then(|s| suite_words(s).1);
            let title = match holds {
                Some(h) => format!("{title}. {h}"),
                None => format!("{title}."),
            };
            let cut = old
                .cut
                .map(|t| when(t, now))
                .filter(|t| !t.is_empty())
                .map(|t| {
                    format!("Anything that reached the conversation above after {t} is not shown.")
                });
            PartDivider {
                before: parts[i + 1..].iter().find_map(|p| p.first),
                title,
                cut,
            }
        })
        .collect()
}

/// Says the person has read what an event told.
pub const TOLD_SEEN: &str = "OK";

#[cfg(test)]
mod tests {
    /// A group as `groups` lists it, by name, and with nothing to say.
    fn group_record(name: &str) -> iface::Group {
        let reach = iface::new!(iface::GroupReach {
            added: Vec::new(),
            ask: false,
            said_no: false,
            set: false,
            shared: false,
            waiting: false,
            what: Vec::new(),
            who: Vec::new()
        });
        iface::new!(iface::Group {
            admin: false,
            did_not_stand: Vec::new(),
            did_not_stand_changes: Vec::new(),
            group: [7; 32],
            held_back: 0,
            introductions: false,
            members: 4,
            name: name.into(),
            not_posted: 0,
            reach,
            unread: 0
        })
    }

    fn frozen_record(id: u8, name: &str, owner: bool, added: &[&str]) -> iface::FrozenMember {
        iface::new!(iface::FrozenMember {
            added: added.iter().map(|a| a.to_string()).collect(),
            id: [id; 8],
            name: name.into(),
            owner
        })
    }

    /// clients.md, "someone in a group who can no longer be trusted": the
    /// words beside their name, Take them out to the owner only, and
    /// where they own it, that nobody can and any of them can start again;
    /// beneath, whom they added.
    #[test]
    fn a_member_who_can_no_longer_be_trusted_is_said_as_clients_md_says() {
        let g = iface::Group {
            frozen: Some(vec![
                frozen_record(1, "Bo", false, &["Cy", "Dee"]),
                frozen_record(2, "Eve", true, &[]),
            ]),
            role: Some("owner".into()),
            ..group_record("Choir")
        };
        let c = Conversation::from(&g);
        assert_eq!(c.frozen.len(), 2);
        assert_eq!(c.frozen[0].id, [1; 8], "taken out by their id");
        assert_eq!(
            frozen_lines(&c.frozen[0]),
            ["Bo can no longer be trusted.", "They added Cy and Dee."]
        );
        assert_eq!(
            frozen_lines(&c.frozen[1]),
            ["Eve can no longer be trusted. Nobody can take them out. Any of you can start again \
              in a new group."]
        );
        assert_eq!(TAKE_THEM_OUT, "Take them out");
        assert!(offers_take_them_out(Some("owner"), &c.frozen[0]));
        assert!(
            !offers_take_them_out(Some("owner"), &c.frozen[1]),
            "nobody can take an owner out"
        );
        assert!(
            !offers_take_them_out(Some("admin"), &c.frozen[0]),
            "only the owner"
        );
        assert!(!offers_take_them_out(None, &c.frozen[0]));
        // None frozen: nothing said.
        assert!(Conversation::from(&group_record("Choir")).frozen.is_empty());
    }

    /// clients.md, "people the person refused in a group": counted, never
    /// named; told while `refused_added` stands, until `group-refused-seen`
    /// (D179), and the count stands on its own after.
    #[test]
    fn people_refused_in_a_group_are_counted_and_told_until_seen() {
        let g = iface::Group {
            refused: Some(2),
            refused_added: Some(1_765_000_000_000),
            ..group_record("Choir")
        };
        let c = Conversation::from(&g);
        assert_eq!(
            c.refused_added_line().as_deref(),
            Some("2 people you refused are in Choir.")
        );
        assert_eq!(c.refused_standing(), c.refused_added_line());
        let one = Conversation::from(&iface::Group {
            refused: Some(1),
            ..g.clone()
        });
        assert_eq!(
            one.refused_added_line().as_deref(),
            Some("1 person you refused is in Choir.")
        );
        // Seen: nothing more is told, and the count still stands.
        let seen = Conversation::from(&iface::Group {
            refused_added: None,
            ..g.clone()
        });
        assert_eq!(seen.refused_added_line(), None);
        assert_eq!(
            seen.refused_standing().as_deref(),
            Some("2 people you refused are in Choir.")
        );
        assert_eq!(
            Conversation::from(&group_record("Choir")).refused_standing(),
            None
        );
        assert_eq!(REFUSED_SEEN, "OK");
    }

    /// D241, D254: whoever is added sees the whole history, said in the
    /// step that adds, of those ticked so far: New group (of anyone added
    /// later too), Add people, a group's call, and a program's share.
    #[test]
    fn the_history_note_is_said_in_every_step_that_adds() {
        let names = |n: &[&str]| n.iter().map(|s| (*s).to_owned()).collect::<Vec<String>>();
        assert_eq!(
            history_note(&names(&["Susan"]), "Garden club", false),
            "Susan will see Garden club's whole history: its messages and files, current and \
             deleted."
        );
        assert_eq!(
            history_note(&[], "Garden club", false),
            "Whoever you add will see Garden club's whole history: its messages and files, \
             current and deleted."
        );
        assert_eq!(
            history_note(&names(&["Bo", "Cy"]), "the group", true),
            "Bo and Cy, and anyone added later, will see the group's whole history: its \
             messages and files, current and deleted."
        );
        assert_eq!(
            app_history_note(&names(&["Susan"]), None),
            "Susan will see its whole history, current and deleted."
        );
        assert_eq!(
            app_history_note(&[], Some(" ")),
            "Whoever you share it with will see its whole history, current and deleted."
        );
        // The person's name for the space, where the question gives it (D282).
        assert_eq!(
            app_history_note(&names(&["Susan"]), Some("Kitchen")),
            "Susan will see Kitchen's whole history, current and deleted."
        );
        // A note, never a question: nothing in it asks.
        for n in [
            history_note(&[], "Choir", true),
            app_history_note(&[], None),
            add_to_call_says(&names(&["Dee"]), "Choir"),
        ] {
            assert!(!n.contains('?'), "{n}");
        }
    }

    /// D166, D182: a creator with an always-on device is asked as they make
    /// the group, in a group offered's words, naming nobody; and a program's
    /// space offered asks the same where it is accepted. A yes that waits is
    /// said after; a plain yes or no needs nothing more.
    #[test]
    fn making_a_group_or_taking_up_a_space_asks_about_the_always_on_device() {
        let at = vec!["203.0.113.5:7171".to_owned()];
        assert_eq!(
            share_question("this group", &at),
            "Sharing your always-on device helps the people in this group reach you when your \
             other devices are off. They, and anyone added later, can see its address, \
             203.0.113.5:7171."
        );
        assert_eq!(SHARE_HERE, "Share my always-on device with this group");
        assert_eq!(
            shared_after("Garden", Some(true)).as_deref(),
            Some(
                "Your always-on device cannot be reached right now. It will be shared with \
                 Garden when it can."
            )
        );
        assert_eq!(shared_after("Garden", Some(false)), None);
        assert_eq!(shared_after("Garden", None), None);
        let mut o = iface::new!(iface::AppOffer {
            from: "Ben".into(),
            name: "Choir dates".into(),
            space: [3; 32]
        });
        assert_eq!(
            app_offer_lines(&o),
            ["Ben wants to share Choir dates with you."]
        );
        o.application = Some("Calendar".into());
        o.sentence = Some("  A calendar of the choir's dates. ".into());
        assert_eq!(
            app_offer_lines(&o),
            [
                "Ben wants to share Choir dates with you.",
                "Calendar: A calendar of the choir's dates."
            ]
        );
        // Named as its application is, it is said once.
        o.name = "calendar".into();
        assert_eq!(
            app_offer_lines(&o)[0],
            "Ben wants to share calendar with you."
        );
        assert_eq!(
            (JOIN_SHARING, JOIN_NOT_SHARING, APP_JOIN),
            ("Join and share it", "Join without sharing it", "Join")
        );
    }

    /// D278, D280: rejoining asks nothing, and the service says how the
    /// group stands for the always-on device, which is said with being
    /// back: a yes stands, "still shared", with Change beside it.
    #[test]
    fn rejoining_says_how_the_group_stands_for_the_always_on_device() {
        assert_eq!(rejoined_line("Choir", None, None), "You are back in Choir.");
        assert!(!rejoin_changes(None, None));
        assert_eq!(
            rejoined_line("Choir", Some(true), Some(false)),
            "You are back in Choir. Your always-on device is still shared with Choir."
        );
        assert!(rejoin_changes(Some(true), Some(false)));
        assert_eq!(REJOIN_CHANGE, "Change");
        assert_eq!(
            rejoined_line("Choir", Some(false), Some(false)),
            "You are back in Choir. Your always-on device is not shared with Choir."
        );
        assert!(rejoin_changes(Some(false), None));
        assert_eq!(
            rejoined_line("Choir", Some(false), Some(true)),
            "You are back in Choir. Your always-on device cannot be reached right now. It will \
             be shared with Choir when it can."
        );
    }

    /// D167: whether the admin's devices introduce unasked is theirs per
    /// group, said only to whoever looks after it.
    #[test]
    fn a_group_says_whether_its_admin_introduces_unasked() {
        let g = group_record("Choir");
        assert_eq!(Conversation::from(&g).introduce_unasked, None);
        let mine = iface::Group {
            introduce_unasked: Some(false),
            ..g.clone()
        };
        assert_eq!(Conversation::from(&mine).introduce_unasked, Some(false));
        assert_eq!(INTRODUCE_UNASKED, "Introduce people who ask to meet");
    }

    /// D244, D256, contact.md: a request shows whom the asker means beside
    /// whom it names, by this person's own name for them; a reintroduction
    /// asks to be put back in touch; one naming someone who is not a
    /// contact cannot be introduced from here, and says so.
    #[test]
    fn a_request_says_whom_the_asker_means_beside_whom_it_names() {
        let mut r = iface::new!(iface::IntroductionRequest {
            from: "Ana".into(),
            id: [9; 16],
            asked_for: "Mom".into(),
            identity: [4; 8],
            name: "Jane Smith".into(),
            own: true,
            contact: true
        });
        r.group = Some("Choir".into());
        assert_eq!(
            request_lines(&r),
            [
                "Ana asks to meet Mom, in Choir.",
                "That is your contact Jane Smith."
            ]
        );
        // A same-name warning follows, where one stands.
        r.same_name = Some(vec![group_named_same("Mom", 8)]);
        assert_eq!(request_lines(&r)[2], "Same name as Mom.");
        r.same_name = None;
        r.group = None;
        r.note = Some("we lost touch".into());
        assert_eq!(
            request_lines(&r),
            [
                "Ana asks you to put them back in touch with Mom.",
                "That is your contact Jane Smith.",
                "“we lost touch”"
            ]
        );
        let not = iface::IntroductionRequest {
            group: Some("Choir".into()),
            asked_for: String::new(),
            name: "Zed".into(),
            own: false,
            contact: false,
            note: None,
            ..r.clone()
        };
        assert_eq!(
            request_lines(&not),
            [
                "Ana asks to meet someone, in Choir.",
                "That is “Zed”, who is not your contact, so you cannot introduce them."
            ]
        );
        // How it stands is the service's (D284, D286).
        assert_eq!(request_stands(&r), RequestStands::Open);
        r.introduced = Some(true);
        assert_eq!(request_stands(&r), RequestStands::Introduced);
        assert_eq!(
            request_introduced_line(&r),
            "You asked Jane Smith whether to meet Ana. This waits for their answer."
        );
        r.introduced = None;
        r.refused = Some(true);
        assert_eq!(request_stands(&r), RequestStands::Refused);
        assert_eq!(request_refused_line(&r), "Jane Smith said no.");
        assert_eq!(request_refused_line(&not), "“Zed” said no.");
        r.introduced = Some(false);
        assert_eq!(request_stands(&r), RequestStands::Refused, "a no ends it");
        // The yes is the request's own, by its id (D284): it introduces the
        // asker to whom it names, not a namesake.
        let req = crate::ui::meet_through(&r.id);
        assert_eq!(req.id, Some(crate::records::id(&[9; 16])));
    }

    /// D257: an introduction of someone who is this person's contact
    /// already says they want to reach them again, and its yes is to meet
    /// again; any other is as before.
    #[test]
    fn an_introduction_of_a_contact_says_they_want_to_reach_you_again() {
        let mut i = iface::new!(iface::Introduction {
            from: "Carol".into(),
            id: [1; 16],
            kind: "meet".into(),
            name: "Ana".into()
        });
        assert_eq!(reintroduction_line(&i), None);
        i.contact = Some(true);
        assert_eq!(
            reintroduction_line(&i).as_deref(),
            Some("Carol says Ana wants to reach you again. They are your contact already.")
        );
        assert_eq!(introduction_yes(&i), "Meet again");
        // Once both said yes, the one taken up is no reintroduction.
        let taken = iface::Introduction {
            kind: "introduced".into(),
            ..i.clone()
        };
        assert_eq!(reintroduction_line(&taken), None);
        assert_eq!(introduction_yes(&taken), "Connect");
        i.name = String::new();
        i.self_given = Some("Annie".into());
        assert_eq!(
            reintroduction_line(&i).as_deref(),
            Some("Carol says “Annie” wants to reach you again. They are your contact already.")
        );
    }

    /// clients.md, "a group moved by an owner who can no longer be
    /// trusted" and "what a group held before the person came, that their
    /// devices could not check": by who moved it, and by whom the group
    /// says, on each message and file it carried.
    #[test]
    fn a_group_moved_by_someone_frozen_and_what_was_carried_are_said() {
        let moved = iface::GroupChange {
            by: Some("Bo".into()),
            ..iface::new!(iface::GroupChange {
                roles: Vec::new(),
                taken_out: Vec::new()
            })
        };
        let g = iface::Group {
            moved_by_frozen: Some(true),
            moved: Some(moved),
            carried_by: Some("Bo".into()),
            ..group_record("Choir")
        };
        let c = Conversation::from(&g);
        assert_eq!(
            c.moved_by_frozen_line().as_deref(),
            Some("Bo moved Choir here, and can no longer be trusted.")
        );
        assert_eq!(
            c.carried_by_line().as_deref(),
            Some(
                "What Choir held before you came was put here by Bo; your devices could not \
                  check it."
            )
        );
        assert_eq!(
            carried_line(c.carried_by.as_deref()),
            "Put here by Bo; your devices could not check it"
        );
        let plain = Conversation::from(&group_record("Choir"));
        assert_eq!(plain.moved_by_frozen_line(), None);
        assert_eq!(plain.carried_by_line(), None);
        // A message or file says so whatever the group says.
        let mut m = iface::new!(iface::Message {
            attachments: Vec::new(),
            edited: false,
            id: [1; 16],
            mine: false,
            reactions: Vec::new(),
            text: "hello".into()
        });
        m.carried = Some(true);
        assert_eq!(m.carried, Some(true));
        assert_eq!(
            carried_line(None),
            "Put here by someone; your devices could not check it"
        );
    }

    /// D335: a message the group's owner took down says who removed it and
    /// whose it was, to everyone, and is never an empty bubble's text.
    #[test]
    fn a_message_taken_down_says_who_removed_it() {
        assert_eq!(
            taken_down_line(false, Some("Ben")),
            "The group's owner removed a message from Ben"
        );
        assert_eq!(
            taken_down_line(true, Some("Ben")),
            "You removed a message from Ben"
        );
        assert_eq!(
            taken_down_line(false, None),
            "The group's owner removed a message from you"
        );
        let mut m = iface::new!(iface::Message {
            attachments: Vec::new(),
            edited: false,
            id: [1; 16],
            mine: false,
            reactions: Vec::new(),
            text: "hello".into()
        });
        let mut c = Conversation {
            chat: ChatId::Group([2; 32]),
            group: Some([2; 32]),
            role: Some("owner".into()),
            ..Conversation::from(&group_record("Choir"))
        };
        assert!(may_take_down(&m, &c));
        assert!(took_it_down(&c));
        c.was = Some([3; 32]);
        assert!(!took_it_down(&c), "it may have been another's then");
        c.was = None;
        c.role = Some("admin".into());
        assert!(!took_it_down(&c));
        assert!(!may_take_down(&m, &c), "the owner's alone");
        c.role = Some("owner".into());
        m.mine = true;
        assert!(!may_take_down(&m, &c), "one's own is deleted");
        m.mine = false;
        m.taken_down = Some(true);
        assert!(!may_take_down(&m, &c), "once");
        m.text = String::new();
        assert_eq!(
            replying_to(Some(&m), "Ben"),
            "Replying to a message that was removed"
        );
    }

    #[test]
    fn files_recovered_are_said_with_where_they_are() {
        assert_eq!(recovered_files_line(0, "Cardinal"), None);
        assert_eq!(
            recovered_files_line(1, "Cardinal").unwrap(),
            "1 file was being saved when Cardinal stopped. What it had of it is in your Cardinal \
             folder, with “(recovered)” in its name."
        );
        assert_eq!(
            recovered_files_line(3, "Home").unwrap(),
            "3 files were being saved when Cardinal stopped. What it had of them is in your Home \
             folder, with “(recovered)” in the name."
        );
    }

    /// clients.md, "a group handed on": the service's words, as they are,
    /// with Stay in it and No thanks; any other offer, who added them, and
    /// Join.
    #[test]
    fn a_group_handed_on_is_offered_in_the_services_words() {
        let reach = group_record("x").reach;
        let o = iface::new!(iface::Offer {
            from: "Ana".into(),
            group: [3; 32],
            members: 3,
            name: "Family".into(),
            reach
        });
        let plain = Offer::from(&o);
        assert_eq!(plain.line(), "Ana added you to Family.");
        assert_eq!(plain.yes(), "Join");
        let handed = Offer::from(&iface::Offer {
            handed_on: Some("Ana handed Family to Bo".into()),
            was: Some([4; 32]),
            ..o.clone()
        });
        assert_eq!(handed.line(), "Ana handed Family to Bo.");
        assert_eq!(handed.yes(), "Stay in it");
        assert_eq!(handed.was, Some([4; 32]));
    }

    /// interface.md, `conversations` and `contacts`: someone this device
    /// knows to be contested or frozen is marked in the list in a word
    /// (clients.md's for frozen, identity.md's for contested), and the
    /// service's words stand in the conversation; D199's sentence for a
    /// device met that was removed.
    #[test]
    fn someone_contested_or_frozen_is_marked_and_the_service_says_why() {
        let reach = iface::new!(iface::ContactReach {
            named: Vec::new(),
            said_no: false,
            shared: false,
            waiting: false
        });
        let said = "Bo can no longer be trusted: whoever holds their keys may not be them. The \
                    way on is a new identity of theirs, recognized in person";
        let rec = iface::Conversation {
            untrusted: Some(said.into()),
            ..iface::new!(iface::Conversation {
                connected: false,
                id: [1; 8],
                introductions: false,
                name: "Bo".into(),
                nearby: false,
                own: true,
                reach,
                relayed: false,
                trusted: false,
                unread: 0
            })
        };
        let mut c = Conversation::from(&rec);
        assert_eq!(c.untrusted_line().as_deref(), Some(&*format!("{said}.")));
        // Which it is, `contacts` says.
        assert_eq!(c.untrusted_mark(), None);
        c.is_frozen = true;
        assert_eq!(
            c.untrusted_mark().as_deref(),
            Some("Can no longer be trusted")
        );
        c.is_frozen = false;
        c.contested = true;
        assert_eq!(c.untrusted_mark().as_deref(), Some("Contested"));
        // `conversations` says which itself (D276).
        let frozen = Conversation::from(&iface::Conversation {
            frozen: Some(true),
            ..rec.clone()
        });
        assert_eq!(
            frozen.untrusted_mark().as_deref(),
            Some("Can no longer be trusted")
        );
        let contested = Conversation::from(&iface::Conversation {
            contested: Some(true),
            ..rec.clone()
        });
        assert_eq!(contested.untrusted_mark().as_deref(), Some("Contested"));
        assert_eq!(c.met_device_removed_line(), None);
        c.met_device_removed = true;
        assert_eq!(
            c.met_device_removed_line().as_deref(),
            Some("Bo's devices say the one you met was removed. Meet Bo again to talk.")
        );
        let plain = Conversation::from(&iface::Conversation {
            untrusted: None,
            ..rec
        });
        assert_eq!(plain.untrusted_line(), None);
        assert_eq!(plain.untrusted_mark(), None);
    }

    /// `status`: what the person writes waits, as the service says it
    /// (D146); and how this device keeps its secrets, said whatever the
    /// disk is, a warning where it is not known to be encrypted (D147).
    #[test]
    fn writes_waiting_and_secrets_on_a_disk_not_encrypted_are_told() {
        assert_eq!(writes_wait_line(None), None);
        assert_eq!(writes_wait_line(Some(" ")), None);
        assert_eq!(
            writes_wait_line(Some("Your identity is contested: what you write waits")).as_deref(),
            Some("Your identity is contested: what you write waits.")
        );
        let files = |why: &str, words: Option<&str>, disk: &str| iface::SecretsShown {
            why: Some(why.to_owned().into()),
            why_words: words.map(str::to_owned),
            disk: Some(disk.to_owned().into()),
            ..iface::new!(iface::SecretsShown {})
        };
        let s = files(
            "missing",
            Some("there is no Secret Service (desktop keyring) in this session"),
            "not encrypted",
        );
        assert_eq!(
            secrets_line(Some(&s)),
            Some((
                "Cardinal Contact keeps this device's secrets in files only your account can read: there \
                 is no Secret Service (desktop keyring) in this session. The disk they are on is \
                 not encrypted: encrypting it protects them."
                    .to_owned(),
                true
            ))
        );
        let (says, warn) = secrets_line(Some(&files("chosen", None, "encrypted"))).unwrap();
        assert!(!warn);
        assert!(
            says.contains("only your account can read, as you chose."),
            "{says}"
        );
        assert!(
            says.ends_with("The disk they are on is encrypted."),
            "{says}"
        );
        let (says, warn) = secrets_line(Some(&files("starts at boot", None, "unknown"))).unwrap();
        assert!(warn);
        assert!(
            says.contains("since it starts before anyone signs in"),
            "{says}"
        );
        assert!(
            says.contains("Whether the disk they are on is encrypted is not known"),
            "{says}"
        );
        // set to start before anyone signs in, going on at logout does not
        // hide that the secrets lie in files (D376)
        let boot = |stays_on| iface::StartsAtBootReply {
            on: true,
            secrets: Some(files("starts at boot", None, "not encrypted")),
            stays_on,
            note: None,
        };
        let says = starts_at_boot_line(&boot(Some(true))).unwrap();
        assert!(says.starts_with("Cardinal goes on here when you log out. "));
        for r in [boot(Some(true)), boot(Some(false)), boot(None)] {
            let says = starts_at_boot_line(&r).unwrap();
            assert!(
                says.contains("in files only your account can read"),
                "{says}"
            );
            assert!(says.contains("encrypting it protects them"), "{says}");
        }
        let kept = iface::SecretsShown {
            key_in: Some("the Secret Service (the desktop keyring)".into()),
            ..iface::new!(iface::SecretsShown {})
        };
        assert_eq!(
            secrets_line(Some(&kept)),
            Some((
                "This device's secrets are kept safe by the Secret Service (the desktop keyring)."
                    .to_owned(),
                false
            ))
        );
        assert_eq!(secrets_line(None), None);
    }

    /// D144, D145: a space this device cannot read what is new in, which
    /// space and since when; every member who says they cannot read one,
    /// to readers too, with who last changed who can read it, and the
    /// person's yes offered only where the service says they may give it.
    #[test]
    fn locked_out_is_asked_only_where_status_counts_some() {
        assert!(no_locked_out(Some(0), 0));
        assert!(!no_locked_out(Some(1), 0));
        assert!(!no_locked_out(Some(0), 1), "this device cannot read one");
        assert!(
            !no_locked_out(None, 0),
            "a service that does not count is asked"
        );
    }

    #[test]
    fn locked_out_spaces_and_notices_say_which_and_since_when() {
        let now = glib::DateTime::now_local().unwrap();
        let ms = |d: &glib::DateTime| d.to_unix() as u64 * 1000;
        let at = now.add_minutes(-5).unwrap();
        let line = locked_out_line("Choir", Some(ms(&at)), &now);
        assert!(
            line.starts_with(&format!(
                "You can't read what is new in Choir since {}:",
                when(ms(&at), &now)
            )),
            "{line}"
        );
        assert!(
            line.ends_with("any of them can let you in again."),
            "{line}"
        );
        assert!(locked_out_line("Choir", None, &now)
            .starts_with("You can't read what is new in Choir: "));
        let n = iface::new!(iface::LockedOutNotice {
            contested: false,
            current: true,
            epoch: [1; 16],
            frozen: false,
            identity: [2; 32],
            may_rotate: true,
            name: "Bo".into(),
            owner: true,
            space: [3; 32],
            space_name: "Choir".into()
        });
        assert_eq!(
            locked_out_notice_lines(&n, &now),
            ["Bo can't read what is new in Choir."]
        );
        let full = iface::LockedOutNotice {
            said_at: Some(ms(&at)),
            started_by_name: Some("Cy".into()),
            started_at: Some(ms(&at)),
            current: false,
            frozen: true,
            may_rotate: false,
            why_not: Some("only a writer may do that".into()),
            ..n.clone()
        };
        let t = when(ms(&at), &now);
        assert_eq!(
            locked_out_notice_lines(&full, &now),
            [
                format!("Bo can't read what is new in Choir, since {t}."),
                format!("Cy last changed who can read it, {t}."),
                "It has been changed again since.".to_owned(),
                "Bo can no longer be trusted, so letting everyone in again would leave them out \
                 as well."
                    .to_owned(),
                "Only a writer may do that.".to_owned(),
            ]
        );
        let contested = iface::LockedOutNotice {
            contested: true,
            ..n.clone()
        };
        assert!(locked_out_notice_lines(&contested, &now)[1].starts_with("Bo is contested"));
        assert_eq!(LET_IN_AGAIN, "Let everyone in again");
        assert_eq!(
            let_in_line("Choir", &[]),
            "Everyone in Choir can read it again."
        );
        assert_eq!(
            let_in_line("Choir", &["Bo".into()]),
            "Everyone in Choir can read it again, but Bo."
        );
        assert_eq!(succeed_without_line("Choir", &[]), None);
        assert!(succeed_without_line("Choir", &["Bo".into()])
            .unwrap()
            .starts_with("Bo can no longer be trusted, in Choir, which you own. Take them out"));
    }

    /// `watch` events 4, 6 and 7: Saved as (clients.md), a key refused,
    /// and two moves at once, which say nothing changed and either may move
    /// it again (D219).
    #[test]
    fn what_watch_tells_is_said_in_plain_words() {
        assert_eq!(renamed_line("Robert"), "Saved as Robert.");
        assert_eq!(
            invitation_refused_line("“Zed” used your invitation: nothing was made").as_deref(),
            Some("“Zed” used your invitation: nothing was made.")
        );
        assert_eq!(invitation_refused_line(" "), None);
        let refused = space_key_refused_line("Ana");
        assert!(refused.starts_with("One of Ana's devices listed something this app refused"));
        assert_eq!(
            moved_at_once_line("Bo"),
            "You and Bo both moved your conversation at once, in ways that don't fit together. \
             Nothing changed: either of you may move it again."
        );
        for said in [refused, moved_at_once_line("Bo"), renamed_line("Bo")] {
            for never in ["key", "epoch", "session", "suite"] {
                assert!(!said.to_lowercase().contains(never), "{never} in {said}");
            }
        }
    }
    /// A conversation in front is marked read once for what is unread in
    /// it, and again only once something new comes or the count changes:
    /// never again and again for a count the service keeps (node 984613c
    /// counts one message of a group unread after `mark-read`).
    #[test]
    fn a_conversation_is_marked_read_once_for_the_same_unread() {
        let last = |t: u64| {
            Some(Last {
                mine: false,
                text: "cy was here".into(),
                time: Some(t),
                from: Some("Cy".into()),
            })
        };
        let at = |unread, l| MarkedAt { unread, last: l };
        assert!(mark_again(None, &at(2, last(1))));
        assert!(!mark_again(None, &at(0, last(1))));
        // Marked, and the service still counts one: not asked again.
        assert!(!mark_again(Some(&at(1, last(1))), &at(1, last(1))));
        // Something new, or another count: asked.
        assert!(mark_again(Some(&at(1, last(1))), &at(1, last(2))));
        assert!(mark_again(Some(&at(1, last(1))), &at(2, last(1))));
    }

    /// The same members, listed in another order, are the same drawing;
    /// one changed, added or gone, or another role or conversation, is not.
    #[test]
    fn the_same_members_in_another_order_are_not_drawn_again() {
        let d = |id: &str, open, role: &str, m: &[&str]| {
            (
                id.to_owned(),
                open,
                role.to_owned(),
                m.iter().map(|s| s.to_string()).collect::<Vec<_>>(),
            )
        };
        let was = d("g", true, "owner", &["You", "Cy", "Bo"]);
        assert!(same_people(
            &was,
            &d("g", true, "owner", &["Cy", "You", "Bo"])
        ));
        assert!(!same_people(&was, &d("g", true, "owner", &["You", "Cy"])));
        assert!(!same_people(
            &was,
            &d("g", true, "owner", &["You", "Cy", "Bo", "Dee"])
        ));
        assert!(!same_people(
            &was,
            &d("g", true, "owner", &["You", "Cy", "Cy"])
        ));
        assert!(!same_people(
            &was,
            &d("g", false, "owner", &["You", "Cy", "Bo"])
        ));
        assert!(!same_people(
            &was,
            &d("g", true, "admin", &["You", "Cy", "Bo"])
        ));
        assert!(!same_people(
            &was,
            &d("h", true, "owner", &["You", "Cy", "Bo"])
        ));
    }

    /// One with nothing said is as new as it is here, and one that does not
    /// say since when comes last.
    #[test]
    fn a_conversation_with_nothing_said_is_as_new_as_it_is_here() {
        let of = |name: &str, time: Option<u64>, since: Option<u64>| Conversation {
            name: name.into(),
            last: time.map(|t| Last {
                mine: false,
                text: "hi".into(),
                time: Some(t),
                from: None,
            }),
            since,
            ..Conversation::default()
        };
        let mut list = vec![
            of("Quiet", None, None),
            of("Bo", Some(500), Some(100)),
            of("Joined", None, Some(700)),
            of("Ana", Some(800), Some(100)),
            of("Far", None, Some((1 << 60) - 1)),
        ];
        newest_first(&mut list, 1000);
        let names: Vec<&str> = list.iter().map(|c| c.name.as_str()).collect();
        assert_eq!(names, ["Far", "Ana", "Joined", "Bo", "Quiet"]);
    }

    /// A clock years ahead counts as now: its conversation is not held at
    /// the top, above one written since.
    #[test]
    fn a_clock_ahead_does_not_hold_a_conversation_at_the_top() {
        let of = |name: &str, time: u64| Conversation {
            name: name.into(),
            last: Some(Last {
                mine: false,
                text: "hi".into(),
                time: Some(time),
                from: None,
            }),
            ..Conversation::default()
        };
        let mut list = vec![
            of("Bo", 900),
            of("Ana", 1000),
            of("Far", (1 << 60) - 1),
            of("Cy", 10),
        ];
        newest_first(&mut list, 1000);
        let names: Vec<&str> = list.iter().map(|c| c.name.as_str()).collect();
        assert_eq!(names, ["Ana", "Far", "Bo", "Cy"]);
        assert_eq!(
            clock((1 << 60) - 1),
            "",
            "past the calendar, nothing is said, and nothing stops"
        );
    }

    /// What was not sent goes back before what was written since.
    #[test]
    fn what_was_not_sent_is_put_back() {
        assert_eq!(put_back("hi", ""), "hi");
        assert_eq!(put_back("", "since"), "since");
        assert_eq!(put_back("hi", "since"), "hi\nsince");
    }

    #[test]
    fn shared_files_says_whose_folder() {
        let mut c = Conversation {
            name: "Bo".into(),
            ..Conversation::default()
        };
        assert_eq!(shared_files_line(&c), "The folder you and Bo share");
        c.group = Some([0xab; 32]);
        c.name = "Trip".into();
        assert_eq!(shared_files_line(&c), "The folder everyone in Trip shares");
    }

    #[test]
    fn an_attachment_opens_under_its_own_name() {
        let cache = std::path::Path::new("/c");
        let a = attachment_file(cache, "ce12f4", "9a7b", 0, "photo.jpg");
        assert_eq!(a.file_name().unwrap(), "photo.jpg");
        assert_eq!(a.extension().unwrap(), "jpg");
        // two of one name, in two messages or one, are two files
        let b = attachment_file(cache, "ce12f4", "1c2d", 0, "photo.jpg");
        let c = attachment_file(cache, "ce12f4", "9a7b", 1, "photo.jpg");
        assert!(a != b && a != c && b != c);
        // in a folder of the conversation
        assert!(a.starts_with("/c/ce12f4"));
        assert!(attachment_file(cache, "g:ab", "m", 0, "x").starts_with("/c/g_ab"));
        // a name is a name, never a way out of the folder
        assert_eq!(attachment_name("../../etc/passwd"), "passwd");
        assert_eq!(attachment_name(".."), "File");
        assert_eq!(attachment_name(""), "File");
        assert_eq!(attachment_name("a\\b.txt"), "b.txt");
    }

    #[test]
    fn versions_name_devices_never_ids() {
        let v = FileVersion {
            version: 1,
            device: "Laptop".into(),
            size: Some(2048),
            here: true,
            ..FileVersion::default()
        };
        assert_eq!(version_line(&v), format!("From Laptop · {}", size(2048)));
        let gone = FileVersion {
            device: "3e7bc4e7".into(),
            size: None,
            here: false,
            ..v.clone()
        };
        assert_eq!(
            version_line(&gone),
            "From one of your devices · Not on this device"
        );
        let now = glib::DateTime::now_local().unwrap();
        let cur = FileVersion {
            current: true,
            time: None,
            ..v.clone()
        };
        assert_eq!(version_title(&cur, &now), "Now");
        assert_eq!(version_title(&v, &now), "Version 1");
        let listed: Vec<FileVersion> = vec![
            v.clone(),
            FileVersion {
                version: 2,
                ..v.clone()
            },
        ];
        let shown: Vec<u64> = versions_shown(listed).iter().map(|v| v.version).collect();
        assert_eq!(shown, [2, 1]);
    }

    #[test]
    fn versions_are_offered_for_files_not_people() {
        let file = FileEntry {
            name: "a.txt".into(),
            ..crate::records::test::file()
        };
        let mine = Place::default();
        assert!(offers_versions(&file, &mine));
        let folder = FileEntry {
            folder: true,
            ..file.clone()
        };
        assert!(!offers_versions(&folder, &mine));
        let shared = Place {
            kind: "shared".into(),
            ..Place::default()
        };
        assert!(offers_versions(&file, &shared));
        let people = Place {
            kind: "category".into(),
            ..Place::default()
        };
        assert!(!offers_versions(&file, &people));
    }

    #[test]
    fn versions_by_someone_else_name_them() {
        let v = FileVersion {
            version: 2,
            device: "9f3c2a1b".into(),
            by: Some("Bo".into()),
            size: Some(10),
            here: true,
            ..FileVersion::default()
        };
        assert_eq!(version_line(&v), "By Bo · 10 bytes");
        let unknown = FileVersion {
            by: Some("9f3c2a1b".into()),
            ..v.clone()
        };
        assert_eq!(version_line(&unknown), "By someone else · 10 bytes");
        let v: FileVersion = serde_json::from_value(serde_json::json!(
            {"version": 1, "device": "Laptop", "by": "Bo", "current": true}))
        .unwrap();
        assert_eq!(v.by.as_deref(), Some("Bo"));
    }

    #[test]
    fn an_earlier_version_opens_under_its_own_name() {
        let cache = std::path::Path::new("/c");
        let a = version_file(cache, None, "plan.txt", 1, "plan.txt");
        assert_eq!(a.file_name().unwrap(), "plan.txt");
        assert!(a.starts_with("/c/open"));
        // another version, or another file of that name, is another file
        assert!(a != version_file(cache, None, "plan.txt", 2, "plan.txt"));
        assert!(a != version_file(cache, None, "trip/plan.txt", 1, "plan.txt"));
        // in a shared folder, in its conversation's folder
        let g = version_file(cache, Some("g:ab"), "Groups/Family/plan.txt", 1, "plan.txt");
        assert!(g.starts_with("/c/conversations/g_ab"));
        assert_eq!(
            version_file(cache, None, "x", 1, "../../x")
                .file_name()
                .unwrap(),
            "x"
        );
    }

    #[test]
    fn recently_deleted_says_when_by_whom_and_how_large() {
        let now = glib::DateTime::now_local().unwrap();
        let mine = DeletedFile {
            id: [0xab; 16],
            name: "a.txt".into(),
            by: Some("Laptop".into()),
            mine: true,
            size: Some(2048),
            ..DeletedFile::default()
        };
        assert_eq!(
            deleted_line(&mine, &now),
            format!("Deleted by you, on Laptop · {}", size(2048))
        );
        let theirs = DeletedFile {
            by: Some("Bo".into()),
            mine: false,
            folder: true,
            size: None,
            ..mine.clone()
        };
        assert_eq!(deleted_line(&theirs, &now), "Deleted by Bo · Folder");
        let unknown = DeletedFile {
            by: Some("0123abcd".into()),
            ..theirs.clone()
        };
        assert_eq!(
            deleted_line(&unknown, &now),
            "Deleted by someone else · Folder"
        );
        let t = (now.to_unix() as u64) * 1000;
        let timed = DeletedFile {
            time: Some(t),
            ..theirs.clone()
        };
        assert!(deleted_line(&timed, &now).starts_with("Deleted "));
        assert!(deleted_line(&timed, &now).contains(" by Bo"));
    }

    #[test]
    fn two_deleted_of_one_name_need_an_id() {
        let one = DeletedFile {
            id: [0xaa; 16],
            name: "a.txt".into(),
            ..DeletedFile::default()
        };
        let other = DeletedFile {
            id: [0xbb; 16],
            name: "b.txt".into(),
            ..one.clone()
        };
        assert!(!undelete_needs_id(&[one.clone(), other.clone()], "a.txt"));
        let again = DeletedFile {
            id: [0xcc; 16],
            ..one.clone()
        };
        assert!(undelete_needs_id(&[one, other, again], "a.txt"));
    }

    #[test]
    fn a_restore_beside_another_of_its_name_says_where() {
        assert_eq!(undeleted_note("a.txt", "trip/a.txt"), "Restored a.txt");
        assert_eq!(
            undeleted_note("a.txt", "a (2).txt"),
            "Restored as a (2).txt"
        );
        assert_eq!(
            undeleted_note("a.txt", "People/Bo/a (2).txt"),
            "Restored as a (2).txt"
        );
    }

    #[test]
    fn a_bad_invitation_says_what_to_do() {
        assert_eq!(
            invitation_error("that is not an invitation"),
            "This isn't a Cardinal invitation. Ask them to send it again."
        );
        assert_eq!(invitation_error("it has expired"), "it has expired");
    }

    #[test]
    fn more_info_names_devices_never_their_ids() {
        let mut h = Hosting {
            name: "Daniel".into(),
            serving: vec![Hostable {
                name: "3e7bc4e7".into(),
                ..Hostable::default()
            }],
            ..Hosting::default()
        };
        assert_eq!(
            host_devices_line(&h).as_deref(),
            Some("Kept on one of Daniel's devices.")
        );
        h.serving[0].name = "Saint Joseph".into();
        assert_eq!(
            host_devices_line(&h).as_deref(),
            Some("Kept on Saint Joseph.")
        );
        assert_eq!(host_sees_title(&h), "What Daniel can see");
        for said in [host_gives(&h), host_sees(&h)] {
            for word in ["mailbox", "relay", "envelope", "host", "introductions"] {
                assert!(!said.to_lowercase().contains(word), "{said}");
            }
        }
        h.mine = true;
        assert_eq!(host_devices_line(&h), None);
    }

    #[test]
    fn unreadable_is_said_as_the_service_says_it() {
        let says = "alpha speaks a Cardinal this one (0.1.19) cannot read: it runs another \
                    release. Update the older of the two to sync.";
        let d = crate::named!({"unreadable": {"says": says, "theirs": true}});
        assert_eq!(super::said(&d["unreadable"]["says"]).as_deref(), Some(says));
        let c = crate::named!({"unreadable": says});
        assert_eq!(super::said(&c["unreadable"]).as_deref(), Some(says));
        // Cleared once they sync, or from a service before 0.1.19: nothing.
        assert_eq!(super::said(&crate::named!({})["unreadable"]["says"]), None);
        assert_eq!(
            super::said(&crate::named!({"unreadable": ""})["unreadable"]),
            None
        );
    }

    fn entry(name: &str, folder: bool, size: u64, time: u64) -> super::FileEntry {
        super::FileEntry {
            name: name.into(),
            folder,
            size: (!folder).then_some(size),
            time: (!folder).then_some(time),
            ..crate::records::test::file()
        }
    }

    #[test]
    fn a_folder_is_sorted_with_folders_first_and_searched_by_name() {
        use super::{shown_files, Sort};
        let all = [
            entry("b.txt", false, 10, 300),
            entry("Trip", true, 0, 0),
            entry("a.jpg", false, 500, 100),
            entry("C.pdf", false, 50, 200),
            entry("archive", true, 0, 0),
        ];
        let names = |v: Vec<super::FileEntry>| v.into_iter().map(|e| e.name).collect::<Vec<_>>();
        assert_eq!(
            names(shown_files(&all, Sort::Name, "")),
            ["archive", "Trip", "a.jpg", "b.txt", "C.pdf"]
        );
        assert_eq!(
            names(shown_files(&all, Sort::Modified, "")),
            ["archive", "Trip", "b.txt", "C.pdf", "a.jpg"]
        );
        assert_eq!(
            names(shown_files(&all, Sort::Size, "")),
            ["archive", "Trip", "a.jpg", "C.pdf", "b.txt"]
        );
        assert_eq!(
            names(shown_files(&all, Sort::Name, " c")),
            ["archive", "C.pdf"]
        );
        assert!(shown_files(&all, Sort::Name, "zzz").is_empty());
    }

    #[test]
    fn a_thing_moves_only_somewhere_else() {
        use super::can_move;
        assert!(can_move("plan.txt", "Trip"));
        assert!(can_move("Trip/plan.txt", ""));
        assert!(can_move("Trip/plan.txt", "People/Bo"));
        assert!(!can_move("Trip/plan.txt", "Trip"));
        assert!(!can_move("plan.txt", ""));
        assert!(!can_move("Trip", "Trip"));
        assert!(!can_move("Trip", "Trip/inner"));
        assert!(can_move("Trip", "Trips"));
    }

    #[test]
    fn a_groups_folder_is_shared_with_everyone_in_it_and_opens_its_conversation() {
        use super::Place;
        let place = |kind: &'static str, name: &str, who, group| -> Place {
            let p = iface::Place {
                name: Some(name.into()),
                who,
                group,
                ..iface::new!(iface::Place { kind: kind.into() })
            };
            Place::from(&p)
        };
        let ab = crate::records::test::id(0xab, 32);
        let ana_id = crate::records::test::id(0x01, 8);
        let groups = place("category", "Groups", None, None);
        assert_eq!(
            groups.heading("Groups", FOLDER),
            ("Groups".into(), "A folder for each group you're in".into())
        );
        let people = place("category", "People", None, None);
        assert_eq!(
            people.heading("People", FOLDER).1,
            "A folder for each person you know, shared with them"
        );
        let family = place("shared", "Family", None, Some([0xab; 32]));
        assert_eq!(
            family.heading("Groups/Family", FOLDER),
            ("Family".into(), "Shared with everyone in Family".into())
        );
        assert_eq!(
            family.heading("Groups/Family/Trip", FOLDER).1,
            "Shared with everyone in Family"
        );
        assert_eq!(family.chat(), Some(format!("g:{ab}")));
        let ana = place("shared", "Ana", Some([0x01; 8]), None);
        assert_eq!(
            ana.heading("People/Ana", FOLDER).1,
            "Shared with Ana: you both see what is here"
        );
        assert_eq!(ana.chat(), Some(ana_id));
    }

    /// The window names the folder by its own name, from where the service
    /// says it is mounted, and by the service's usual name where nothing
    /// is.
    #[test]
    fn the_folder_is_named_by_its_own_name() {
        assert_eq!(folder_name(Some("/home/a/Cardinal Dev")), "Cardinal Dev");
        assert_eq!(folder_name(Some("/home/a/Stuff/")), "Stuff");
        assert_eq!(folder_name(None), "Cardinal Dev");
        assert_eq!(folder_name(Some("/")), "Cardinal Dev");
        let top = Place::from(&iface::new!(iface::Place {
            kind: "folder".into()
        }));
        assert_eq!(
            top.heading("", "Stuff"),
            (
                "Files".into(),
                "Your Stuff folder, the same on every device you own".into()
            )
        );
        assert_eq!(
            not_saved_line(1, 0, "Stuff").as_deref(),
            Some("1 change in your Stuff folder could not be saved. It is still on this device.")
        );
    }

    use super::*;

    /// A group's id, of one byte 32 times, as the old way held one: in hex.
    fn gid(b: u8) -> String {
        crate::records::test::id(b, 32)
    }

    /// A member of a group as `group-members` gives one: of id `b`, with
    /// what a test says of them.
    fn named_member(b: u8, name: &str) -> iface::Member {
        crate::records::test::member([b; 8], name)
    }

    #[test]
    fn a_member_says_whether_contested_or_frozen() {
        let plain = named_member(2, "Bo");
        assert!(member_untrusted_lines(&plain).is_empty());
        let said = "Bo can no longer be trusted: whoever holds their keys may not be them";
        let frozen = iface::Member {
            frozen: Some(true),
            untrusted: Some(said.into()),
            ..plain.clone()
        };
        assert_eq!(
            member_untrusted_lines(&frozen),
            ["Can no longer be trusted", said]
        );
        let contested = iface::Member {
            contested: Some(true),
            ..plain.clone()
        };
        assert_eq!(member_untrusted_lines(&contested), ["Contested"]);
    }

    #[test]
    fn a_file_in_the_mounted_folder_is_named_as_the_folder_names_it() {
        use std::path::Path;
        let m = Path::new("/home/a/Cardinal");
        assert_eq!(
            in_folder(m, Path::new("/home/a/Cardinal/People/Ana/b.jpg")).as_deref(),
            Some("People/Ana/b.jpg")
        );
        assert_eq!(
            in_folder(m, Path::new("/home/a/Cardinal")),
            None,
            "the folder itself"
        );
        assert_eq!(in_folder(m, Path::new("/home/a/CardinalX/b.jpg")), None);
        assert_eq!(in_folder(m, Path::new("/home/a/Documents/b.jpg")), None);
    }
    use crate::named;

    #[test]
    fn a_guardian_no_longer_needed_is_told_so() {
        assert_eq!(
            no_longer_needed("Ana"),
            "Ana no longer needs you as a guardian. The sealed copy of their account you held \
             is gone from your devices."
        );
    }

    fn at(y: i32, mo: i32, d: i32, h: i32, mi: i32) -> glib::DateTime {
        glib::DateTime::from_local(y, mo, d, h, mi, 0.0).unwrap()
    }

    fn ms(t: &glib::DateTime) -> u64 {
        t.to_unix() as u64 * 1000
    }

    #[test]
    fn times_read_as_a_person_says_them() {
        let now = at(2026, 11, 5, 12, 0);
        assert_eq!(when(ms(&at(2026, 11, 5, 9, 3)), &now), "9:03 AM");
        assert_eq!(
            when(ms(&at(2026, 11, 4, 18, 12)), &now),
            "Yesterday 6:12 PM"
        );
        assert_eq!(when(ms(&at(2026, 11, 2, 8, 5)), &now), "Monday 8:05 AM");
        assert_eq!(when(ms(&at(2026, 10, 1, 8, 5)), &now), "Oct 1 8:05 AM");
        assert_eq!(when(ms(&at(2025, 11, 5, 8, 5)), &now), "Nov 5 8:05 AM");
    }

    #[test]
    fn a_message_says_what_is_known_of_it() {
        let now = at(2026, 11, 5, 12, 0);
        let t = ms(&at(2026, 11, 5, 9, 3));
        assert_eq!(clock(t), "9:03 AM");
        assert_eq!(day_line(t, &now), "Today");
        assert_eq!(day_line(ms(&at(2026, 11, 4, 9, 3)), &now), "Yesterday");
        assert_eq!(day_line(ms(&at(2026, 10, 1, 9, 3)), &now), "1 October");
        assert_eq!(day_line(ms(&at(2025, 10, 1, 9, 3)), &now), "1 October 2025");
        assert!(same_day(t, ms(&at(2026, 11, 5, 23, 0))));
        assert!(!same_day(t, ms(&at(2026, 11, 6, 0, 1))));
        assert_eq!(short_when(t, &now), "9:03 AM");
        assert_eq!(short_when(ms(&at(2026, 11, 4, 9, 3)), &now), "Yesterday");
        assert_eq!(short_when(ms(&at(2026, 10, 1, 9, 3)), &now), "1 Oct");
    }

    #[test]
    fn a_person_says_how_they_are_reached() {
        let mut c = Conversation::default();
        assert_eq!(c.connection(), "Not connected right now");
        c.connected = true;
        assert_eq!(c.connection(), "Connected directly");
        c.relayed = true;
        assert_eq!(c.connection(), "Connected through an always-on device");
        for word in ["host", "relay", "session"] {
            assert!(!c.connection().to_lowercase().contains(word));
        }
    }

    #[test]
    fn nearby_is_said_where_they_are_reached() {
        let c = Conversation {
            connected: true,
            nearby: true,
            ..Conversation::default()
        };
        assert_eq!(c.connection(), "Connected nearby, on this network");
        let relayed = Conversation {
            relayed: true,
            ..c.clone()
        };
        assert_eq!(
            relayed.connection(),
            "Connected through an always-on device"
        );
        let gone = Conversation {
            connected: false,
            ..c
        };
        assert_eq!(gone.connection(), "Not connected right now");
        let o: Conversation = api::from_value(named!({"name": "Sam", "id": "ab",
            "connected": true, "nearby": true,
            "reach": {"shared": true, "said_no": false, "named": ["Saint Joseph"]}}))
        .unwrap();
        assert!(o.nearby && o.reach.shared && o.reach.named == ["Saint Joseph"]);
        let old: Conversation = api::from_value(named!({"name": "Sam", "id": "ab"})).unwrap();
        assert!(!old.nearby && !old.reach.said_no && old.reach.named.is_empty());
    }

    #[test]
    fn what_is_said_of_always_on_devices_for_a_person() {
        for named in [
            "named",
            "waiting",
            "no host",
            "none",
            "taken out",
            "not named",
        ] {
            let s = named_line(named, "Sam", Some("Attic")).unwrap();
            for word in ["host", "key", "session", "token", "identity", "router"] {
                assert!(!s.to_lowercase().contains(word), "{s}");
            }
        }
        assert_eq!(
            named_line("taken out", "Sam", Some("Attic")).unwrap(),
            "Attic is no longer named for Sam, and stays out until you say yes again."
        );
        assert_eq!(named_line("something new", "Sam", None), None);
        assert_eq!(
            tell_where("Sam"),
            "Tell Sam where your always-on devices are"
        );
        assert!(!SAID_NO.contains("host") && !TELL_WHERE_WHY.contains("host"));
    }

    #[test]
    fn the_network_is_said_as_the_service_says_it() {
        let n: Network = api::from_value(named!({"known": true, "router": "aa:bb:cc:dd:ee:ff",
            "name": null, "answered": false, "mine": false, "ask": true, "routers": true}))
        .unwrap();
        assert!(n.ask);
        assert_eq!(
            n.line(),
            "The network this computer is on: you have not said whether it is yours."
        );
        let home = Network {
            answered: true,
            mine: true,
            name: Some("Home".into()),
            ..n.clone()
        };
        assert_eq!(home.line(), "Home is yours.");
        let away = Network {
            answered: true,
            ..n.clone()
        };
        assert_eq!(away.line(), "The network this computer is on is not yours.");
        let none: Network = api::from_value(named!({"known": false, "mine": false,
            "ask": false, "routers": true}))
        .unwrap();
        assert!(!none.ask && none.line().starts_with("This computer cannot tell"));
        let r: Routers = api::from_value(named!({"on": false, "this_device": false,
            "everywhere": true, "named": []}))
        .unwrap();
        assert!(!r.on && !r.this_device && r.everywhere);
        for s in [
            NETWORK_WHY,
            READ_MARKERS_OFF,
            ASK_ROUTERS_WHY,
            MY_NETWORK_WHY,
        ] {
            for word in ["host", "key", "session", "token", "identity", "marker"] {
                assert!(!s.to_lowercase().contains(word), "{s}");
            }
        }
    }

    #[test]
    fn a_reply_says_what_it_answers() {
        let long = Message {
            text: "x".repeat(70),
            ..crate::records::test::message()
        };
        assert_eq!(
            replying_to(Some(&long), "Ben"),
            format!("Replying to Ben: {}…", "x".repeat(60))
        );
        let mine = Message {
            mine: true,
            text: "lunch?".into(),
            ..crate::records::test::message()
        };
        assert_eq!(replying_to(Some(&mine), "Ben"), "Replying to you: lunch?");
        assert_eq!(
            replying_to(None, "Ben"),
            "Replying to a message that was deleted"
        );
    }

    #[test]
    fn text_size_steps_by_its_stops() {
        assert_eq!(text_size_step(100, 1), 115);
        assert_eq!(text_size_step(100, -1), 85);
        assert_eq!(text_size_step(85, -1), 85);
        assert_eq!(text_size_step(200, 1), 200);
        assert_eq!(text_size_step(120, 1), 130);
        assert_eq!(text_size_step(120, -1), 115);
    }

    #[test]
    fn status_is_a_mark_with_words() {
        let mut m = Message {
            mine: true,
            state: Some("read".into()),
            ..crate::records::test::message()
        };
        assert_eq!(status_mark(&m, "Sam"), (Some("✓✓".into()), "Read".into()));
        m.state = Some("waiting".into());
        assert_eq!(status_mark(&m, "Sam").1, "Waiting for Sam");
        m.mine = false;
        assert_eq!(status_mark(&m, "Sam"), (None, String::new()));
    }

    #[test]
    fn avatar_colours_are_the_same_in_every_client() {
        assert_eq!(avatar_colour("00000000ffff"), 0);
        assert_eq!(avatar_colour("0000000a"), 2);
        assert_eq!(avatar_colour("ffffffff"), 7);
        assert_eq!(avatar_colour("g:00000003ab"), 3);
        assert_eq!(avatar_colour("zz"), 0);
        let c = Conversation {
            unread: 2,
            ..Default::default()
        };
        assert_eq!(
            row_preview(&c, Some(("Offers to keep your messages", 1))),
            ("Offers to keep your messages".to_owned(), 3)
        );
        assert_eq!(unread_words(4), "4 unread");
    }

    #[test]
    fn nobody_is_told_a_technical_word() {
        let c = Conversation::default();
        assert_eq!(c.standing(), "Not connected");
        for word in ["host", "key", "session", "token", "identity"] {
            assert!(!c.standing().to_lowercase().contains(word));
            for s in ["waiting", "sent", "read"] {
                assert!(!state_word(s, "Ana").to_lowercase().contains(word));
            }
        }
    }

    #[test]
    fn a_group_reads_as_the_service_gives_it() {
        let g: Conversation = api::from_value(named!({
            "group": gid(0xab), "name": "Family", "members": 3, "admin": true,
            "introductions": true, "unread": 1,
            "last": {"mine": false, "from": "Bo", "text": "hi", "time": 5}
        }))
        .unwrap();
        assert_eq!(g.members, 3);
        assert_eq!(g.last.unwrap().from.as_deref(), Some("Bo"));
        let members = vec![
            iface::Member {
                shown: Some("Bo".into()),
                contact: true,
                left: true,
                ..named_member(1, "Bo")
            },
            iface::Member {
                you: true,
                role: "owner".into(),
                ..named_member(0, "You")
            },
        ];
        assert!(members[0].left && !members[1].left);
        assert_eq!(left_line(&members).as_deref(), Some("Left the group: Bo"));
        assert_eq!(left_line(&members[1..]), None);
    }

    /// D89: how each member is reached, in words; a line where nothing
    /// connects someone, and none from a service that cannot say.
    #[test]
    fn each_member_says_how_they_are_reached() {
        let reached = |b: u8, name: &str, reach: &str, back: bool| iface::Member {
            reach: Some(reach.into()),
            reaches_you: Some(back),
            ..named_member(b, name)
        };
        let members = vec![
            iface::Member {
                you: true,
                role: "owner".into(),
                ..named_member(0, "You")
            },
            iface::Member {
                contact: true,
                ..reached(1, "Ana", "contact", true)
            },
            reached(2, "Bo", "host", true),
            iface::Member {
                through: Some("Ana".into()),
                ..reached(3, "Cy", "through", true)
            },
            reached(4, "Kids", "none", false),
            iface::Member {
                left: true,
                ..named_member(5, "Dee")
            },
        ];
        let words: Vec<Option<String>> = members.iter().map(reach_words).collect();
        assert_eq!(
            words,
            [
                None,
                Some("Contact".into()),
                Some("Through their host".into()),
                Some("Through Ana".into()),
                Some("Can't reach".into()),
                None
            ]
        );
        assert_eq!(
            no_route_line("Test Group", &members).as_deref(),
            Some("You can't reach Kids right now: nobody in Test Group connects you.")
        );
        // Reached, but nothing carries what they write back.
        let mut back = members.clone();
        back[4].reach = Some("contact".into());
        back[2].reaches_you = Some(false);
        assert_eq!(
            no_route_line("Test Group", &back).as_deref(),
            Some("Bo and Kids can't reach you right now: nobody in Test Group connects you.")
        );
        // Silence where the service says nothing of reach.
        let old = vec![
            named_member(1, "Ana"),
            iface::Member {
                contact: true,
                ..named_member(2, "Bo")
            },
        ];
        assert_eq!(no_route_line("Test Group", &old), None);
        assert!(old.iter().all(|m| reach_words(m).is_none()));
    }

    /// D89: leaving asks who looks after the group, and names whom this
    /// person's devices have been passing messages between, with "may".
    #[test]
    fn leaving_says_what_it_leaves_behind() {
        let l = Leaving::from(iface::new!(iface::GroupLeavingReply {
            admins: Vec::new(),
            choose_admin: true,
            group: [0xab; 32],
            name: "Test Group".into(),
            relayed_for: vec![iface::RelayedFor {
                a: "Kids".into(),
                a_id: [1; 8],
                b: "Claude".into(),
                b_id: [2; 8]
            }]
        }));
        assert!(l.choose_admin);
        assert_eq!(l.who_looks_after(), "Who looks after Test Group?");
        assert_eq!(
            l.relayed_warning().as_deref(),
            Some(
                "Your devices have been passing messages between Kids and Claude, and neither \
                 has named a host in Test Group. They may not reach each other once you leave."
            )
        );
        // Introduced first only where both are contacts the group introduces.
        let m = |id: u8, contact: bool, introduce: bool| iface::Member {
            contact,
            introduce,
            ..named_member(id, "")
        };
        assert_eq!(
            l.introductions(&[m(1, true, true), m(2, true, true)]),
            [([1; 8], [2; 8])]
        );
        assert!(l
            .introductions(&[m(1, true, true), m(2, false, true)])
            .is_empty());
        assert!(l
            .introductions(&[m(1, true, false), m(2, true, true)])
            .is_empty());
        let none = Leaving {
            name: "Test Group".into(),
            ..Leaving::default()
        };
        assert_eq!(none.relayed_warning(), None);
        assert!(!none.choose_admin);
        let r: Vec<Rejoin> = api::from_value(named!([
            {"group": gid(0xcd), "name": "Test Group", "members": 2}
        ]))
        .unwrap();
        assert_eq!(r[0].line(), "2 people in it");
        assert_eq!(
            admins_made_line(&["Kids".into()]).as_deref(),
            Some("You left. Kids looks after it now.")
        );
        assert_eq!(
            admins_made_line(&["Kids".into(), "Bo".into()]).as_deref(),
            Some("You left. Kids and Bo look after it now.")
        );
        assert_eq!(admins_made_line(&[]), None);
    }

    #[test]
    fn groups_and_introductions_say_what_they_are() {
        let g = Conversation::of_group(Conversation {
            name: "Family".into(),
            group: Some([0xab; 32]),
            members: 3,
            last: Some(Last {
                text: "hi".into(),
                from: Some("Bo".into()),
                ..Last::default()
            }),
            ..Conversation::default()
        });
        assert_eq!(g.id, format!("g:{}", gid(0xab)));
        assert_eq!(g.chat, ChatId::Group([0xab; 32]));
        assert_eq!(g.standing(), "3 people");
        assert_eq!(g.preview(), "Bo: hi");
        let mut lines = g.clone();
        lines.last.as_mut().unwrap().text = "one\ntwo\n\nthree".into();
        assert_eq!(lines.preview(), "Bo: one two three");
        let o = Offer {
            group: [0xab; 32],
            name: "Family".into(),
            from: "Ana".into(),
            ..Offer::default()
        };
        assert_eq!(o.line(), "Ana added you to Family.");
        let mut i = iface::new!(iface::Introduction {
            from: "Carol".into(),
            id: [1; 16],
            kind: "meet".into(),
            name: "Ben".into()
        });
        assert_eq!(introduction_line(&i), "Carol would like you to meet Ben.");
        assert_eq!(introduction_yes(&i), "Meet");
        i.kind = "introduced".into();
        assert_eq!(
            introduction_line(&i),
            "Carol introduced you to Ben, who said yes."
        );
        assert_eq!(introduction_yes(&i), "Connect");
        let met = Met {
            how: "introduced".into(),
            by: Some("Carol".into()),
            group: Some("Garden".into()),
        };
        assert_eq!(met.line(), "Carol introduced you in Garden");
        for word in ["host", "key", "session", "token", "identity"] {
            for s in [g.standing(), o.line(), introduction_line(&i), met.line()] {
                assert!(!s.to_lowercase().contains(word));
            }
        }
    }

    #[test]
    fn a_group_asks_before_it_shows_where_the_always_on_device_is() {
        let all = named!({
            "groups": [{
                "group": gid(0xcd), "name": "Choir", "members": 3,
                "reach": {"shared": true, "ask": false, "who": ["Cy"],
                          "what": ["203.0.113.9:7171"], "added": ["Cy"]}
            }],
            "offers": [{
                "group": gid(0xab), "name": "Club", "from": "Ana", "members": 3,
                "reach": {"shared": false, "ask": true, "who": ["Bo", "Dee"],
                          "what": ["203.0.113.9:7171"], "added": []}
            }]
        });
        let offers: Vec<Offer> = api::from_value(all["offers"].clone()).unwrap();
        let o = &offers[0];
        assert!(o.reach.ask);
        assert_eq!(
            o.reach.question(&o.name),
            "You have not connected with Bo, Dee. Sharing your always-on device helps the \
             people in Club reach you when your other devices are off. They, and anyone added \
             later, can see its address, 203.0.113.9:7171."
        );
        let everyone_known = Reach {
            what: vec!["203.0.113.9:7171".into()],
            ..Reach::default()
        };
        assert_eq!(
            everyone_known.question("Club"),
            "Sharing your always-on device helps the people in Club reach you when your other \
             devices are off. They, and anyone added later, can see its address, \
             203.0.113.9:7171."
        );
        // D280: what sharing is for, never that a no is safer, nor what a
        // no costs, which depends on who else is in it.
        for q in [o.reach.question(&o.name), everyone_known.question("Club")] {
            for not in ["safer", "safe", "only while", "cannot reach you", "risk"] {
                assert!(!q.contains(not), "{q}");
            }
        }
        let groups: Vec<Conversation> = api::from_value(all["groups"].clone()).unwrap();
        let g = &groups[0];
        assert!(g.reach.shared && !g.reach.ask);
        assert_eq!(
            g.reach.told(&g.name),
            [
                "Cy was added to Choir, and you are not connected with them. They can see \
                 your always-on device's address."
            ]
        );
        // The choice in About the group is there only with something to share.
        assert!(g.reach.can_share() && !Reach::default().can_share());
        let two = Reach {
            added: vec!["Cy".into(), "Dee".into()],
            ..Reach::default()
        };
        assert_eq!(two.told("Choir").len(), 2);
        assert!(two.told("Choir")[1].starts_with("Dee was added to Choir, and you are not"));
        // A yes that waits for the always-on device says so.
        let waits: Reach = api::from_value(named!({"shared": false, "waiting": true})).unwrap();
        assert_eq!(
            waits.waits("Choir").as_deref(),
            Some(
                "Your always-on device cannot be reached right now. It will be shared with \
                 Choir when it can."
            )
        );
        assert_eq!(g.reach.waits("Choir"), None);
        // Refusing someone answers with the groups where they still see it.
        let seen = |g: u8, name: &str| iface::GroupShown {
            group: [g; 32],
            name: name.into(),
            what: vec!["203.0.113.9:7171".into()],
        };
        let refused = vec![seen(0xcd, "Choir"), seen(0xef, "Club")];
        assert_eq!(
            still_sees("Cy", &refused).as_deref(),
            Some("Cy is in Choir, Club and can still see your always-on device's address there.")
        );
        assert_eq!(still_sees("Cy", &[]), None);
        // An always-on device that is new is asked about once.
        let nuc = AlwaysOn {
            name: "nuc".into(),
            key: "k1".into(),
        };
        let now = [nuc.clone()];
        assert_eq!(new_always_on(None, &now), []);
        assert_eq!(new_always_on(Some(&[]), &now), [nuc]);
        assert_eq!(new_always_on(Some(&["k1".to_owned()]), &now), []);
        // A key noted as a sheet wrote it, before keys were bytes, is the
        // same device's as its hex now.
        let key = [0x5a; 32];
        let attic = AlwaysOn {
            name: "attic".into(),
            key: hex::encode(key),
        };
        let noted = format!("{}\n\nk1\n", sheet_written(&key));
        assert_eq!(seen_keys(&noted), [hex::encode(key), "k1".to_owned()]);
        let seen = seen_keys(&noted);
        assert_eq!(
            new_always_on(Some(&seen), &[attic.clone(), now[0].clone()]),
            []
        );
        assert_eq!(
            seen_key(&sheet_written(&key).to_uppercase()),
            hex::encode(key)
        );
        // One that does not check out is no device's.
        let mut wrong = sheet_written(&key);
        wrong.replace_range(0..1, if wrong.starts_with('a') { "b" } else { "a" });
        assert_eq!(seen_key(&wrong), wrong);
        // However it was noted: spaced, in capitals, an O for a 0.
        let typed = sheet_written(&key).replace('-', " ").to_uppercase();
        assert_eq!(read_sheet_key(&typed), Some(key));
        assert_eq!(read_sheet_key(&typed.replace('0', "O")), Some(key));
        assert_eq!(read_sheet_key(&wrong), None);
        assert_eq!(read_sheet_key("5a5a"), None);
        assert_eq!(
            new_always_on(Some(&[wrong]), std::slice::from_ref(&attic)),
            [attic]
        );
        assert_eq!(
            new_device_question("nuc"),
            "Share nuc with your groups? It helps the people in them reach you when your other \
             devices are off."
        );
        // A group already shared with comes ticked, and Share leaves it be.
        let shared = Reach {
            shared: true,
            ..Reach::default()
        };
        let not = Reach::default();
        assert!(device_ticked(None, &shared) && !device_ticked(None, &not));
        assert!(!device_ticked(Some(false), &shared) && device_ticked(Some(true), &not));
        assert_eq!(device_share(&shared, true), None);
        assert_eq!(device_share(&shared, false), Some(false));
        assert_eq!(device_share(&not, true), Some(true));
        assert_eq!(device_share(&not, false), None);
        // An older service says nothing of it, and nothing is asked.
        let old: Offer =
            api::from_value(named!({"group": gid(0xab), "name": "Club", "from": "Ana"})).unwrap();
        assert!(!old.reach.ask && old.reach.added.is_empty());
        let said = [
            o.reach.question(&o.name),
            g.reach.told(&g.name).concat(),
            OLD_DATA.to_owned(),
            LATER_DATA.to_owned(),
            OTHER_DATA.to_owned(),
            UNREADABLE_DATA.to_owned(),
            waiting_line("Choir"),
            still_sees("Cy", &refused).unwrap(),
            new_device_question("nuc"),
            not_saved_line(2, 0, FOLDER).unwrap(),
        ];
        let buttons = [
            JOIN_SHARING,
            JOIN_NOT_SHARING,
            KEEP_SHARING,
            STOP_SHARING,
            SHARE_HERE,
            STOP_SHARING_THERE,
            SHARE,
            NOT_NOW,
            NEW_DEVICE_SEEN,
        ];
        for s in said.iter().map(String::as_str).chain(buttons) {
            for word in ["host", "key", "session", "token", "identity", "space"] {
                assert!(!s.to_lowercase().contains(word), "{s}");
            }
        }
    }

    /// A key as a recovery sheet writes it (the service's `host::sheet_key`).
    fn sheet_written(key: &[u8; 32]) -> String {
        let mut bytes = key.to_vec();
        bytes.extend_from_slice(&blake3::hash(key).as_bytes()[..SHEET_CHECK]);
        let mut out = String::new();
        let (mut acc, mut bits) = (0u32, 0);
        for b in bytes {
            acc = (acc << 8) | b as u32;
            bits += 8;
            while bits >= 5 {
                bits -= 5;
                if !out.is_empty() && out.replace('-', "").len().is_multiple_of(4) {
                    out.push('-');
                }
                out.push(SHEET_LETTERS[((acc >> bits) & 31) as usize] as char);
            }
        }
        out
    }

    /// What `cardinal store` writes, as `cardinald --store` does: one
    /// record, numbered as a reply is (`apps.md`, What the program says).
    fn store_said(store: &str, written_by: Option<&str>) -> iface::StoreReply {
        use cardinal_encoding::Record;
        // What the data holds, every count said, as the program says it.
        let mut holds = Record::new().with(2, true).with(6, false);
        for n in [1u64, 3, 4, 5, 7, 8, 9] {
            holds = holds.with(n, 3u64);
        }
        let mut r = Record::new().with(0, 0u64).with(2, holds).with(4, store);
        if let Some(by) = written_by {
            r = r.with(3, "The Cardinal data in /x …").with(5, by);
        }
        crate::service::store_said(&r.encode()).unwrap()
    }

    #[test]
    fn data_from_another_version_is_refused_in_words() {
        let said = |by: &str| store_said("other", Some(by));
        assert_eq!(
            refusal(&said("earlier")),
            Some(
                "Cardinal Contact's data on this device was written by an earlier version, and this \
                 version cannot read it. Nothing was changed. Keep using the earlier version, \
                 or copy out the files you want with it and then start again here."
            )
        );
        assert_eq!(
            refusal(&said("later")),
            Some(
                "Cardinal Contact's data on this device was written by a later version, and this \
                 version cannot read it. Nothing was changed. Update Cardinal Contact on this device \
                 to use it."
            )
        );
        assert_eq!(
            refusal(&said("another")),
            Some(
                "Cardinal Contact's data on this device was written by another version, and this \
                 version cannot read it. Nothing was changed."
            )
        );
        // The service's own sentence names commands, and is never shown.
        for by in ["earlier", "later", "another"] {
            assert!(!refusal(&said(by)).unwrap().contains("The Cardinal data in"));
        }
        // A marker that is there and cannot be read says nothing of a version.
        assert_eq!(
            refusal(&store_said("unreadable", None)),
            Some(
                "Cardinal Contact cannot tell what its data on this device is, so it has not started. \
                 Nothing was changed."
            )
        );
        // Data this version reads, or none, is a service that is not running.
        assert_eq!(refusal(&store_said("current", None)), None);
        assert_eq!(refusal(&store_said("empty", None)), None);
        // What is not the record is not read as one: the window then says
        // only that nothing is running.
        for not in [
            &b"Error: the cardinal daemon is not running.\n"[..],
            b"",
            b"{\"store\": \"other\"}",
        ] {
            assert!(crate::service::store_said(not).is_none());
            assert!(api::decode_program("--store", not).is_err());
        }
        // Nor one that says it failed, nor one without what is always said.
        use cardinal_encoding::Record;
        let failed = Record::new().with(0, 1u64).with(1, "no");
        assert!(crate::service::store_said(&failed.encode()).is_none());
        let short = Record::new().with(0, 0u64).with(4, "other");
        assert!(crate::service::store_said(&short.encode()).is_none());
    }

    #[test]
    fn nothing_answering_is_said_for_what_it_is() {
        let current = &store_said("current", None);
        let later = &store_said("other", Some("later"));
        let starting = "Error: a Cardinal service is starting on /h/x, or listens somewhere \
            other than /h/x/s: it holds the data and does not answer here yet. Try again in a \
            moment. Nothing was changed.\n";
        // As `cardinal2` says it, its name before it.
        let cannot =
            "cardinal2: Cardinal cannot lock its data directory /h/x (No locks available), \
            which is how it keeps two services off the same data. Some file systems do not \
            allow it, network ones among them: keep the data on a local disk \
            (`CARDINAL2_HOME`). Nothing was changed.\n";
        let gone = "Error: the cardinal daemon is not running. Start it with `cardinal daemon`";
        assert_eq!(
            away_words(Some(current), Some(starting)),
            "Starting Cardinal Contact"
        );
        assert_eq!(away_words(Some(later), Some(starting)), LATER_DATA);
        assert!(away_words(Some(current), Some(cannot))
            .starts_with("Cardinal cannot lock its data directory /h/x"));
        assert!(away_words(Some(current), Some(cannot)).ends_with("Nothing was changed."));
        assert_eq!(away_words(Some(current), Some(gone)), NOT_RUNNING);
        assert_eq!(away_words(None, None), NOT_RUNNING);
    }

    #[test]
    fn a_folder_dropped_is_said_and_left_out() {
        assert_eq!(
            folder_not_added("Trip"),
            "Trip is a folder: open it and add the files in it"
        );
    }

    #[test]
    fn a_call_says_where_it_stands() {
        assert_eq!(call_line("calling", 0), "Ringing");
        assert_eq!(call_line("ringing", 0), "Is calling you");
        assert_eq!(call_line("live", 75), "1:15");
    }

    /// Between two, this person's camera goes out only while the other side
    /// takes video; answering takes voice, and Show video takes video too.
    #[test]
    fn the_camera_is_sent_only_to_one_taking_video() {
        let video = crate::call::draft_format(crate::call::VIDEO_FORMAT);
        let voice = crate::call::draft_format(crate::call::VOICE_FORMAT);
        let format = |f: &str| -> [u8; 32] { hex::decode(f).unwrap().try_into().unwrap() };
        let both = Some(vec![format(&voice), format(&video)]);
        let alone = Some(vec![format(&voice)]);
        let call = |they_take: Option<Vec<[u8; 32]>>, taken: Option<Vec<[u8; 32]>>| iface::Call {
            they_take,
            taken,
            ..crate::records::test::call()
        };
        assert!(they_take_video(&call(both.clone(), alone.clone())));
        assert!(!they_take_video(&call(alone.clone(), both.clone())));
        // A service from before they_take: what the answer took.
        assert!(they_take_video(&call(None, both)));
        assert!(!they_take_video(&call(None, alone)));
        assert!(!they_take_video(&call(None, None)));
        assert_eq!(taking(false), [crate::call::VOICE_FORMAT]);
        assert_eq!(
            taking(true),
            [crate::call::VOICE_FORMAT, crate::call::VIDEO_FORMAT]
        );
        assert_eq!(hidden_video_line("Ana"), "Video from Ana is hidden.");
    }

    /// Nobody is asked until a camera is on (`basics/video.md#cameras`).
    #[test]
    fn nobody_is_asked_until_a_camera_is_on() {
        // Between two: the other side's camera, as `camera` says.
        let call = |camera| iface::Call {
            camera,
            ..crate::records::test::call()
        };
        let off = call_cameras(&call(Some(false)), "Ana");
        let on = call_cameras(&call(Some(true)), "Ana");
        assert_eq!(off, Some(vec![(Vec::new(), "Ana".to_owned(), false)]));
        assert_eq!(on, Some(vec![(Vec::new(), "Ana".to_owned(), true)]));
        // At the start, cameras off: nothing asked.
        assert_eq!(video_ask(false, false, off.as_deref(), false, "Ana"), None);
        // Their camera comes on: asked, by name.
        assert_eq!(
            video_ask(false, false, on.as_deref(), false, "Ana"),
            Some(("Ana is sharing video. Show?".to_owned(), "Show"))
        );
        // Own camera on: never asked, and shown without asking.
        assert_eq!(video_ask(false, true, on.as_deref(), false, "Ana"), None);
        assert!(shows_unasked(true, false, on.as_deref()));
        assert!(!shows_unasked(true, false, off.as_deref()));
        assert!(!shows_unasked(false, false, on.as_deref()));
        // Hide video holds until their camera comes on again.
        assert!(!shows_unasked(true, true, on.as_deref()));
        // Shown: nothing to ask.
        assert_eq!(video_ask(true, false, on.as_deref(), false, "Ana"), None);
        // A service from before cameras: asked from the start, as before.
        let old = call_cameras(&call(None), "Ana");
        assert_eq!(old, None);
        assert_eq!(
            video_ask(false, false, None, false, "Ana"),
            Some(("Video from Ana is hidden.".to_owned(), "Show video"))
        );
        assert_eq!(
            video_ask(false, true, None, false, "Ana").map(|a| a.1),
            Some("Show video")
        );
        assert!(!shows_unasked(true, false, None));

        // In a group, each voice's camera.
        let voice = |v: u8, name: &str, camera: bool| iface::Voice {
            camera,
            ..crate::records::test::voice(v, name)
        };
        let in_group = |voices| iface::Call {
            group: Some([0xab; 32]),
            voices,
            ..crate::records::test::call()
        };
        let group = in_group(Some(vec![voice(1, "Bo", false), voice(2, "Cy", true)]));
        let cams = call_cameras(&group, "Family").unwrap();
        assert_eq!(cams.len(), 2);
        assert!(!cams[0].2 && cams[1].2 && cams[1].0 == vec![2; 8]);
        assert_eq!(
            video_ask(false, false, Some(&cams), true, "Family")
                .unwrap()
                .0,
            "Cy is sharing video. Show?"
        );
        // Nobody heard yet: none on, nothing asked.
        let empty = call_cameras(&in_group(None), "Family");
        assert_eq!(empty, Some(Vec::new()));
        assert_eq!(
            video_ask(false, false, empty.as_deref(), true, "Family"),
            None
        );
        // A service from before cameras, which named voices without one, is
        // older than any the typed records read (v0.1.27 has them); with no
        // cameras said, others' video is asked for from the start.
        assert_eq!(
            video_ask(false, false, None, true, "Family").unwrap().0,
            "Video from others is hidden."
        );
    }

    #[test]
    fn voices_on_a_group_call_are_named_as_call_names_them() {
        let voice = |v: [u8; 8], identity: u8, name: &str| iface::Voice {
            voice: v,
            ..crate::records::test::voice(identity, name)
        };
        let call = iface::Call {
            voices: Some(vec![
                iface::Voice {
                    contact: true,
                    picture: Some("/p/ana.png".into()),
                    ..voice([1, 2, 3, 4, 5, 6, 7, 8], 0xaa, "Ana")
                },
                voice([0x11, 0x12, 0x13, 0x14, 0x15, 0x16, 0x17, 0x18], 0xbb, "Bo"),
                iface::Voice {
                    you: true,
                    ..voice(
                        [0x21, 0x22, 0x23, 0x24, 0x25, 0x26, 0x27, 0x28],
                        0xcc,
                        "You",
                    )
                },
                // A voice the service cannot name is not there.
                voice([0x31, 0x32, 0x33, 0x34, 0x35, 0x36, 0x37, 0x38], 0xdd, ""),
            ]),
            ..crate::records::test::call()
        };
        let v = super::call_voices(&call);
        assert_eq!(v.len(), 3);
        let ana = &v[&vec![1, 2, 3, 4, 5, 6, 7, 8]];
        assert_eq!(ana.name, "Ana");
        assert_eq!(ana.picture.as_deref(), Some("/p/ana.png"));
        assert!(!ana.you);
        let bo = &v[&vec![0x11, 0x12, 0x13, 0x14, 0x15, 0x16, 0x17, 0x18]];
        assert_eq!((bo.name.as_str(), bo.picture.as_deref()), ("Bo", None));
        assert!(v[&vec![0x21, 0x22, 0x23, 0x24, 0x25, 0x26, 0x27, 0x28]].you);
        // A service before voices, or a call between two, names nobody.
        let between_two = crate::records::test::call();
        assert!(super::call_voices(&between_two).is_empty());
    }

    #[test]
    fn sizes() {
        assert_eq!(size(12), "12 bytes");
        assert_eq!(size(2_400_000), "2.4 MB");
        assert_eq!(size(6_203_355_136), "6.2 GB");
    }

    #[test]
    fn sync_says_what_is_going_on() {
        assert_eq!(sync_line(0, false), "Up to date");
        assert_eq!(sync_line(0, true), "Saving your changes");
        assert_eq!(sync_line(3, true), "Fetching 3 files");
        assert_eq!(sync_line(1, false), "Fetching 1 file");
        assert_eq!(not_saved_line(0, 0, FOLDER), None);
        // Deletions and choices between two versions are undone, and said apart.
        assert_eq!(
            not_saved_line(3, 2, FOLDER).as_deref(),
            Some(
                "1 change in your Cardinal Dev folder could not be saved. It is still on this device. \
                 2 deletions or choices between two versions could not be saved, and are undone: \
                 those files are as they were."
            )
        );
        assert_eq!(
            not_saved_line(1, 1, FOLDER).as_deref(),
            Some(
                "1 deletion or choice between two versions could not be saved, and is undone: \
                 that file is as it was."
            )
        );
        // Nothing undone.
        assert_eq!(
            not_saved_line(2, 0, FOLDER).as_deref(),
            Some("2 changes in your Cardinal Dev folder could not be saved. They are still on this device.")
        );
        // What each device that does not count is doing.
        let holder =
            |name: &str, state: &'static str, counted: bool, missed: u64, reason: Option<&str>| {
                iface::Holder {
                    reason: reason.map(str::to_owned),
                    ..iface::new!(iface::Holder {
                        checking: false,
                        counted,
                        key: [0; 8],
                        missed,
                        name: name.into(),
                        online: false,
                        state: state.into(),
                        this: name == "laptop"
                    })
                }
            };
        let copies = iface::new!(iface::Copies {
            blobs: 0,
            count: 1,
            eligible: 0,
            holders: vec![
                holder("laptop", "passed", true, 0, None),
                holder("nuc", "copying", false, 0, Some("not held: 3 of 4")),
                holder("phone", "missing", false, 0, Some("not held")),
                holder("old", "unconfirmed", false, 2, Some("did not answer (x)")),
                holder("quiet", "passed", true, 3, None),
                holder("away", "stale", false, 0, None),
                holder("new", "unchecked", false, 0, None),
            ],
            interval_ms: 0,
            now: 0,
            older_than_ms: 0
        });
        let copies = Some(&copies);
        assert_eq!(
            holder_lines(copies),
            [
                "nuc: still copying",
                "phone: missing pieces",
                "old: not heard from lately, so not counted until it answers"
            ]
        );
        assert_eq!(holder_lines(None), Vec::<String>::new());
        for l in holder_lines(copies) {
            for word in [
                "host", "key", "session", "token", "identity", "space", "chunk", "lost", "fail",
            ] {
                assert!(!l.to_lowercase().contains(word), "{l}");
            }
        }
        assert_eq!(not_saved_line(0, 3, FOLDER), None);
        assert_eq!(
            not_saved_line(3, 0, FOLDER).as_deref(),
            Some(
                "3 changes in your Cardinal Dev folder could not be saved. They are still on this \
                 device."
            )
        );
        assert_eq!(
            not_saved_line(1, 0, FOLDER).as_deref(),
            Some(
                "1 change in your Cardinal Dev folder could not be saved. It is still on this device."
            )
        );
    }

    #[test]
    fn a_name_gives_a_picture() {
        let c = |name: &str| Conversation {
            name: name.into(),
            ..Conversation::default()
        };
        assert_eq!(c("ana").initial(), "A");
        assert_eq!(c("").initial(), "?");
        assert_eq!(c("Élodie").initial(), "É");
    }

    /// The list of people leads with the person's own name for each, plain,
    /// and with the name they give themselves, in quotation marks, where
    /// the person has given none; beneath it, the name they give
    /// themselves, where it is another (clients.md, "Names").
    #[test]
    fn in_the_list_the_persons_own_name_leads_and_theirs_is_beneath() {
        let c = |name: &str, own: Option<bool>, suggested: Option<&str>| Conversation {
            name: name.into(),
            own,
            suggested: suggested.map(str::to_owned),
            ..Conversation::default()
        };
        let sis = c("Sis", Some(true), Some("Ana"));
        assert_eq!(list_lead(&sis), Named::own("Sis"));
        assert_eq!(list_lead(&sis).text(), "Sis");
        assert_eq!(
            list_beneath(&sis).as_deref(),
            Some("Calls themselves “Ana”")
        );
        // The same name, in another case, is not said twice.
        assert_eq!(list_beneath(&c("ana", Some(true), Some("Ana"))), None);
        assert_eq!(list_beneath(&c("Ana", None, None)), None);
        // No petname: the name they give themselves leads, as theirs.
        let theirs = c("Ana", Some(false), Some("Ana"));
        assert_eq!(list_lead(&theirs), Named::theirs("Ana"));
        assert_eq!(list_lead(&theirs).text(), "“Ana”");
        assert_eq!(list_lead(&theirs).markup(), "“Ana”");
        assert_eq!(list_beneath(&theirs), None);
        assert!(!c("Ana", Some(false), None).is_own());
        assert!(c("Ana", None, None).is_own());
        // A group leads with its name, plain, and has nothing beneath.
        let mut g = c("Choir", None, None);
        g.group = Some([1; 32]);
        assert_eq!(list_lead(&g), Named::own("Choir"));
        assert_eq!(list_beneath(&g), None);
        // Markup is escaped; a name someone else gives is in italics.
        assert_eq!(Named::own("Bo & Cy").markup(), "Bo &amp; Cy");
        assert_eq!(
            Named::others("Robert H.", "Garden club").markup(),
            "<i>Robert H.</i>"
        );
        assert_eq!(
            Named::others("Robert H.", "Garden club").whole(),
            "Garden club calls them Robert H."
        );
        assert_eq!(
            Named::others("Robert H.", "Garden club").whole_markup(),
            "Garden club calls them <i>Robert H.</i>"
        );
    }

    fn group_named_same(name: &str, id: u8) -> iface::SameName {
        iface::new!(iface::SameName {
            identity: [id; 8],
            name: name.into(),
            source: "asker".into()
        })
    }

    fn group_member(name: &str, id: u8, contact: bool) -> iface::Member {
        iface::new!(iface::Member {
            contact: contact,
            id: [id; 8],
            introduce: true,
            left: false,
            name: name.into(),
            role: "member".into(),
            you: false
        })
    }

    fn same(name: &str, id: u8, source: &'static str) -> iface::SameName {
        iface::new!(iface::SameName {
            identity: [id; 8],
            name: name.into(),
            source: source.into()
        })
    }

    /// In a group a contact leads with the name the person introduces them
    /// as, where there is one, and otherwise with their own name for them;
    /// anyone else with the name they give themselves, in quotation marks;
    /// beneath, the group's name for them, with whose it is (clients.md).
    #[test]
    fn in_a_group_the_name_the_person_stands_behind_leads() {
        let none = |_: &iface::SameName| None;
        // A contact with a public name: it leads, plain, as the person's.
        let mut bo = group_member("Bobby", 1, true);
        bo.own = Some(true);
        bo.suggested = Some("Bo Builder".into());
        bo.public_name = Some("Robert".into());
        bo.shown = Some("Robert".into());
        let n = in_group(&bo, "Garden club", &none);
        assert_eq!(n.lead, Named::own("Robert"));
        assert!(n.contact);
        // The group's name for him is the one that leads: not said twice.
        assert_eq!(n.beneath, None);
        assert_eq!(n.self_given, Some(Named::theirs("Bo Builder")));
        // Without one: the person's own name for him.
        bo.public_name = None;
        let n = in_group(&bo, "Garden club", &none);
        assert_eq!(n.lead, Named::own("Bobby"));
        assert_eq!(n.beneath, Some(Named::others("Robert", "Garden club")));
        assert_eq!(
            n.beneath.as_ref().unwrap().whole(),
            "Garden club calls them Robert"
        );
        // A contact the person has given no name: theirs, in quotation marks.
        bo.own = Some(false);
        bo.name = "Bo Builder".into();
        let n = in_group(&bo, "Garden club", &none);
        assert_eq!(n.lead, Named::theirs("Bo Builder"));
        assert_eq!(n.lead.text(), "“Bo Builder”");
        assert_eq!(n.self_given, None);
        // Anyone else: the name they give themselves, `suggested` of every
        // member (D283), in quotation marks, and beneath, the group's name
        // for them.
        let mut cy = group_member("Cy H.", 2, false);
        cy.shown = Some("Cy H.".into());
        cy.suggested = Some("Cyrus".into());
        let n = in_group(&cy, "Garden club", &none);
        assert_eq!(n.lead, Named::theirs("Cyrus"));
        assert!(!n.contact);
        assert_eq!(n.beneath, Some(Named::others("Cy H.", "Garden club")));
        assert_eq!(
            n.beneath.as_ref().unwrap().whole_markup(),
            "Garden club calls them <i>Cy H.</i>"
        );
        // Not yet known: the group's name, in italics, as the group's.
        cy.suggested = None;
        let n = in_group(&cy, "Garden club", &none);
        assert_eq!(n.lead, Named::others("Cy H.", "Garden club"));
        assert_eq!(n.lead.markup(), "<i>Cy H.</i>");
        assert_eq!(n.beneath, None);
        // The person: as the service says them, with nothing beneath.
        let mut you = group_member("You", 3, false);
        you.you = true;
        you.shown = Some("Ana".into());
        let n = in_group(&you, "Garden club", &none);
        assert_eq!(
            (n.lead, n.beneath, n.self_given, n.contact),
            (Named::own("You"), None, None, false)
        );
        // The same-name warning, by whose name it is.
        cy.same_name = Some(vec![same("Cyrus", 9, "group")]);
        cy.same_name.as_mut().unwrap()[0].group = Some([5; 32]);
        let by = |s: &iface::SameName| s.group.map(|_| "Choir".to_owned());
        cy.suggested = Some("Cyrus".into());
        let n = in_group(&cy, "Garden club", &by);
        assert_eq!(
            n.same.as_deref(),
            Some("Same name as Cyrus, as Choir calls them")
        );
    }

    /// Round 1220f: a member whose name this device has never heard (an
    /// application's space gives none) is "someone in Deck", told apart
    /// from another such member by the start of their id beneath.
    #[test]
    fn someone_never_heard_is_said_where_they_are_and_told_apart() {
        let none = |_: &iface::SameName| None;
        let mut wes = group_member("Someone", 0x3f, false);
        wes.id = [0x3f, 0xa2, 0x91, 0xc0, 1, 2, 3, 4];
        let mut uma = wes.clone();
        uma.id = [0x07, 0x00, 0xbe, 0xef, 1, 2, 3, 4];
        let (w, u) = (in_group(&wes, "Deck", &none), in_group(&uma, "Deck", &none));
        assert_eq!(w.lead, Named::own("someone in Deck"));
        assert_eq!(w.lead, u.lead);
        assert_eq!(w.beneath, Some(Named::own("id 3fa2 91c0")));
        assert_eq!(
            u.beneath.as_ref().map(Named::whole).as_deref(),
            Some("id 0700 beef")
        );
        assert_ne!(w.beneath, u.beneath, "told apart");
        assert!(!w.contact && w.self_given.is_none() && w.unheard);
        assert_eq!(w.said(), "someone in Deck (id 3fa2 91c0)");
        assert_eq!(unheard(&wes, " ").0, Named::own("someone"));
        // A name heard, or the space's for them: that leads, as before.
        wes.suggested = Some("Wes".into());
        let heard = in_group(&wes, "Deck", &none);
        assert_eq!(heard.lead, Named::theirs("Wes"));
        assert_eq!(heard.said(), "Wes");
        uma.shown = Some("Uma".into());
        assert_eq!(
            in_group(&uma, "Deck", &none).lead,
            Named::others("Uma", "Deck")
        );
        // The person, and a contact, never.
        let mut you = group_member("You", 3, false);
        you.you = true;
        assert_eq!(in_group(&you, "Deck", &none).lead, Named::own("You"));
        let mut bo = group_member("Bo", 1, true);
        bo.own = Some(true);
        assert_eq!(in_group(&bo, "Deck", &none).lead, Named::own("Bo"));
    }

    /// A message says who wrote it by that same leading name, with the
    /// same-name warning beside it in brackets; the writer is found by the
    /// name the service shows them by, and only where one member has it.
    #[test]
    fn a_message_says_who_wrote_it_by_the_name_that_leads_in_the_group() {
        let none = |_: &iface::SameName| None;
        let mut bo = group_member("Bobby", 1, true);
        bo.own = Some(true);
        bo.suggested = Some("Bo".into());
        bo.public_name = Some("Robert".into());
        let mut you = group_member("You", 3, false);
        you.you = true;
        let cy = group_member("Cy", 2, false);
        let all = vec![you.clone(), bo.clone(), cy.clone()];
        assert_eq!(writer(None, "Bobby", &all).map(|m| m.id), Some([1; 8]));
        assert_eq!(writer(None, "You", &all), None);
        assert_eq!(writer(None, "Dee", &all), None);
        // Two of one name: by name neither is said to be the writer; by
        // the message's `author` (D283), each is told apart.
        let twice = vec![bo.clone(), group_member("Bobby", 4, false)];
        assert_eq!(writer(None, "Bobby", &twice), None);
        assert_eq!(
            writer(Some(&[4; 8]), "Bobby", &twice).map(|m| m.id),
            Some([4; 8])
        );
        assert_eq!(
            writer(Some(&[1; 8]), "Bobby", &twice).map(|m| m.id),
            Some([1; 8])
        );
        assert_eq!(
            writer(Some(&[9; 8]), "Bobby", &twice),
            None,
            "nobody of that id"
        );
        assert_eq!(writer(Some(&[3; 8]), "You", &all), None, "never the person");
        let n = in_group(&bo, "Choir", &none);
        assert_eq!(writer_line(&n), "Robert");
        // The first of a run has the name they give themselves beneath.
        assert_eq!(n.self_given.map(|t| t.text()).as_deref(), Some("“Bo”"));
        bo.same_name = Some(vec![same("robert", 7, "self-given")]);
        let n = in_group(&bo, "Choir", &none);
        assert_eq!(writer_line(&n), "Robert (Same name as “robert”)");
        let mut cy = cy;
        cy.suggested = Some("Cy & Co".into());
        let n = in_group(&cy, "Choir", &none);
        assert_eq!(writer_line(&n), "“Cy &amp; Co”");
    }

    /// "Same name as *name*", each other identity once, each name with
    /// whose it is; a reply's and an event's said as a sentence.
    #[test]
    fn same_names_are_warned_of_with_whose_each_is() {
        let none = |_: &iface::SameName| None;
        assert_eq!(same_name_line(&[], &none), None);
        let mut by_group = same("Bo", 2, "group");
        by_group.group = Some([3; 32]);
        let mut claimed = same("Bo", 4, "introducer");
        claimed.introducer = Some([6; 8]);
        let list = vec![
            same("Bo", 1, "petname"),
            same("bo", 1, "self-given"),
            by_group,
            claimed,
            same("BO", 5, "past-self-given"),
        ];
        let by = |s: &iface::SameName| match (s.group, s.introducer) {
            (Some(_), _) => Some("Choir".to_owned()),
            (_, Some(_)) => Some("Carol".to_owned()),
            _ => None,
        };
        assert_eq!(
            same_name_line(&list, &by).as_deref(),
            Some(
                "Same name as Bo, Bo, as Choir calls them, Bo, as Carol calls them and “BO”, as \
                 they called themselves before"
            )
        );
        assert_eq!(
            same_name_said(Some(&[same("Bo", 1, "self-given")])).as_deref(),
            Some("Same name as “Bo”.")
        );
        assert_eq!(same_name_said(None), None);
        assert_eq!(
            with_same("Saved as Bo.".into(), &[same("Bo", 1, "public-name")]),
            "Saved as Bo. Same name as Bo."
        );
        assert_eq!(with_same("Saved as Bo.".into(), &[]), "Saved as Bo.");
        // The list's names say whose a group's or an introducer's is.
        let list = vec![Conversation {
            name: "Choir".into(),
            group: Some([3; 32]),
            ..Conversation::default()
        }];
        let mut g = same("Bo", 2, "group");
        g.group = Some([3; 32]);
        assert_eq!(same_by(&list)(&g).as_deref(), Some("Choir"));
        assert_eq!(same_by(&list)(&same("Bo", 1, "petname")), None);
    }

    /// What `accept` and `introduction-accept` answer is said: the name
    /// they are shown by, theirs where the person gave none, and the
    /// same-name warning.
    #[test]
    fn a_contact_made_is_said_by_whose_name_it_is() {
        assert_eq!(
            named_after("Bo", true, Some("Bo"), None),
            Vec::<String>::new()
        );
        assert_eq!(
            named_after("Bobby", true, Some("Bo Builder"), None),
            ["Saved as Bobby. They call themselves “Bo Builder”."]
        );
        assert_eq!(
            named_after(
                "Bo Builder",
                false,
                Some("Bo Builder"),
                Some(&[same("bo builder", 1, "petname")])
            ),
            [
                "They call themselves “Bo Builder”.",
                "Same name as bo builder."
            ]
        );
        assert_eq!(
            public_name_line(Some("Robert")),
            "You introduce them as Robert."
        );
        assert_eq!(
            public_name_line(Some("  ")),
            "You introduce them by the name they give themselves."
        );
    }

    /// An introduction carries claims, each with whose it is (D143): the
    /// introducer's in italics, the name they give themselves in quotation
    /// marks.
    #[test]
    fn an_introduction_says_each_name_with_whose_it_is() {
        let mut i = iface::new!(iface::Introduction {
            from: "Carol".into(),
            id: [1; 16],
            kind: "meet".into(),
            name: "Robert from accounting".into()
        });
        i.self_given = Some("Bob".into());
        assert_eq!(
            introduction_says(&i, false),
            "Carol would like you to meet Robert from accounting, who calls themselves “Bob”."
        );
        assert_eq!(
            introduction_says(&i, true),
            "Carol would like you to meet <i>Robert from accounting</i>, who calls themselves “Bob”."
        );
        // No claim: only the name they give themselves.
        i.name = String::new();
        assert_eq!(introduction_line(&i), "Carol would like you to meet “Bob”.");
        i.self_given = None;
        assert_eq!(
            introduction_line(&i),
            "Carol would like you to meet someone."
        );
        i.kind = "introduced".into();
        i.name = "Rob".into();
        i.self_given = Some("rob".into());
        assert_eq!(
            introduction_line(&i),
            "Carol introduced you to Rob, who said yes."
        );
        i.self_given = Some("Bob".into());
        assert_eq!(
            introduction_line(&i),
            "Carol introduced you to Rob, who calls themselves “Bob”, and they said yes."
        );
    }

    /// Tapping someone's picture opens every name they are known by, each
    /// with whose it is (clients.md, `names`).
    #[test]
    fn the_names_sheet_says_every_name_with_whose_it_is() {
        let mut n = iface::new!(iface::NamesReply {
            asked_as: vec![iface::Claim {
                by: "Dee".into(),
                by_id: [4; 8],
                name: "Mom".into()
            }],
            contact: true,
            groups: vec![iface::SeenIn {
                group: [1; 32],
                group_name: "Garden club".into(),
                name: Some("Robert H.".into())
            }],
            identity: [2; 8],
            introduced_as: vec![iface::Claim {
                by: "Carol".into(),
                by_id: [3; 8],
                name: "Robert from accounting".into()
            }],
            name: "Bobby".into(),
            passed_on: vec![],
            past_names: vec![
                iface::new!(iface::PastName {
                    first_seen: 1_000,
                    heard: "invitation".into(),
                    name: "Bobby B".into()
                }),
                iface::new!(iface::PastName {
                    first_seen: 2_000_000_000,
                    heard: "hello".into(),
                    name: "Bob".into()
                }),
            ],
            more: false
        });
        n.petname = Some("Bobby".into());
        n.public_name = Some("Robert".into());
        n.self_given = Some("Bob".into());
        n.past_names[0].old_devices = Some(true);
        assert_eq!(names_lead(&n), Named::own("Bobby"));
        let lines = names_lines(&n);
        let said: Vec<(&str, &str)> = lines.iter().map(|l| (&*l.what, &*l.markup)).collect();
        let until = short_day(2_000_000_000);
        assert!(!until.is_empty());
        let before = format!("Called themselves “Bobby B” until {until}");
        assert_eq!(
            said,
            [
                ("Saved as", "Bobby"),
                ("Introduce as", "Robert"),
                ("Calls themselves", "“Bob”"),
                ("Before", before.as_str()),
                (
                    "Introduced as",
                    "Carol calls them <i>Robert from accounting</i>"
                ),
                (
                    "Asked for as",
                    "Dee, asking to meet them, called them <i>Mom</i>"
                ),
                ("Seen in", "Garden club calls them <i>Robert H.</i>"),
            ]
        );
        // What only the old devices noted is marked, never hidden (D258).
        assert!(lines[3].old_devices);
        assert!(!lines[2].old_devices);
        assert_eq!(contact_line(true), "Your contact");
        // Someone only seen leads by a name others give them, or theirs.
        n.contact = false;
        n.petname = None;
        n.name = "Robert H.".into();
        assert_eq!(names_lead(&n), Named::others("Robert H.", "Garden club"));
        n.name = "Bob".into();
        assert_eq!(names_lead(&n), Named::theirs("Bob"));
    }

    /// The list of everyone seen (D148): contacts marked, everyone else by a
    /// name others give them or they give themselves, never as the person's
    /// own, with where each was seen; what only the old devices noted is
    /// marked (D258).
    #[test]
    fn people_seen_say_where_they_were_seen_and_whose_name_leads() {
        let mut c = iface::new!(iface::Contact {
            category: String::new(),
            connected: false,
            identity: [7; 8],
            introductions: true,
            name: "Robert H.".into(),
            nearby: false,
            own: false,
            refused: false,
            relayed: false,
            trusted: true
        });
        c.not_contact = Some(true);
        c.seen_in = Some(vec![iface::SeenIn {
            group: [1; 32],
            group_name: "Garden club".into(),
            name: Some("Robert H.".into()),
        }]);
        let mut met = iface::new!(iface::Met {
            how: "introduced".into()
        });
        met.by = Some("Carol".into());
        c.introduced = Some(vec![met]);
        c.heard = Some(vec![iface::new!(iface::PastName {
            first_seen: 0,
            heard: "hello".into(),
            name: "Bob".into()
        })]);
        let p = seen_shown(&c);
        assert_eq!(p.lead, Named::others("Robert H.", "Garden club"));
        assert!(!p.contact);
        assert_eq!(p.lines[0], "In Garden club, as Robert H.");
        assert_eq!(p.lines[1], "Carol introduced them");
        assert!(p.lines[2].starts_with("Called themselves “Bob”, when you met"));
        assert!(!p.old_devices);
        c.old_devices = Some(true);
        c.seen_in = None;
        c.name = "Bob".into();
        let p = seen_shown(&c);
        assert_eq!(p.lead, Named::theirs("Bob"));
        assert!(p.old_devices);
        // A contact: the person's own name, marked, theirs beneath.
        c.not_contact = None;
        c.own = true;
        c.name = "Bobby".into();
        c.suggested = Some("Bob".into());
        c.heard = None;
        c.introduced = None;
        let p = seen_shown(&c);
        assert_eq!(p.lead, Named::own("Bobby"));
        assert!(p.contact);
        assert_eq!(p.lines, ["Calls themselves “Bob”"]);
    }

    #[test]
    fn a_group_says_how_it_moved_on_ended_or_holds_back() {
        let all = named!({"groups": [
            {"group": gid(0xbb), "name": "Choir", "members": 2, "was": gid(0xaa), "ended": null,
             "held_back": 2, "not_posted": 1, "did_not_stand": [gid(0xcc)]},
            {"group": gid(0xdd), "name": "Club", "members": 3, "was": null,
             "ended": "you were left out of what took its place",
             "held_back": 0, "not_posted": 0, "did_not_stand": []},
            {"group": gid(0xee), "name": "Band", "members": 3}
        ]});
        let groups: Vec<Conversation> = api::from_value(all["groups"].clone()).unwrap();
        let list: Vec<Conversation> = groups.into_iter().map(Conversation::of_group).collect();
        let (choir, club, band) = (&list[0], &list[1], &list[2]);
        assert_eq!(choir.was, Some([0xaa; 32]));
        assert!(choir.open() && !club.open() && band.open());
        assert_eq!(
            choir.moved_line().unwrap(),
            "Choir moved on: its owner took someone out of it, or changed what someone may do \
             there. It carries on here with what it had."
        );
        assert_eq!(
            choir.held_back_line().unwrap(),
            "2 things you wrote were not carried into Choir. Send them again, and everyone in it \
             will see them."
        );
        assert_eq!(
            choir.not_posted_line().unwrap(),
            "1 thing you wrote was not carried into Choir, and your role there no longer lets \
             you send it again."
        );
        // One who may write there: it is what they changed that is missing.
        let writes = Conversation {
            role: Some("writer".into()),
            ..choir.clone()
        };
        assert_eq!(
            writes.not_posted_line().unwrap(),
            "1 thing you wrote was not carried into Choir, and can't be sent again: it changed \
             something of somebody else's that isn't there."
        );
        assert!(choir
            .did_not_stand_line()
            .unwrap()
            .starts_with("A change you made to who is"));
        assert_eq!(choir.standing(), "2 people");
        // Ended: why, in the service's words, and kept to read.
        assert_eq!(
            club.ended_line().unwrap(),
            "Club has ended: you were left out of what took its place. What was written here \
             until then stays, to read. Nothing new can be written here."
        );
        assert_eq!(club.standing(), "Ended");
        assert!(club.moved_line().is_none());
        // A successor this software cannot follow (D112): the service's
        // sentence (D132's words), said once, and not as an ending; nothing
        // of updating.
        let newer = Conversation {
            name: "Family".into(),
            ended: Some(
                "This app can't follow Family: it uses a format this app doesn't read".into(),
            ),
            ..club.clone()
        };
        assert_eq!(
            newer.ended_line().unwrap(),
            "This app can't follow Family: it uses a format this app doesn't read. What was \
             written here stays, to read, and nothing new can be written here."
        );
        assert_eq!(newer.standing(), "This app can't follow it");
        assert!(!newer.open());
        // A service that says none of it says nothing.
        for line in [
            band.moved_line(),
            band.ended_line(),
            band.held_back_line(),
            band.not_posted_line(),
            band.did_not_stand_line(),
        ] {
            assert!(line.is_none());
        }
        // A group that ended holds nothing back to post.
        let ended_holding = Conversation {
            held_back: 1,
            not_posted: 1,
            ..club.clone()
        };
        assert!(ended_holding.held_back_line().is_none());
        assert!(ended_holding.not_posted_line().is_none());
        let one = Conversation {
            held_back: 1,
            did_not_stand: vec![[0xa; 32], [0xb; 32]],
            ..band.clone()
        };
        assert_eq!(
            one.held_back_line().unwrap(),
            "1 thing you wrote was not carried into Band. Send it again, and everyone in it will \
             see it."
        );
        assert!(one
            .did_not_stand_line()
            .unwrap()
            .starts_with("2 changes you made to who is in Band"));
        for s in [
            choir.moved_line(),
            choir.held_back_line(),
            club.ended_line(),
        ] {
            for word in ["space", "succe", "key", "epoch", "identity"] {
                assert!(!s.clone().unwrap().to_lowercase().contains(word));
            }
        }
    }

    #[test]
    fn a_group_open_under_its_old_id_is_found_under_its_new_one() {
        let g = |id: u8, was: Option<u8>| {
            Conversation::of_group(Conversation {
                group: Some([id; 32]),
                was: was.map(|w| [w; 32]),
                ..Conversation::default()
            })
        };
        let list = vec![g(0xbb, Some(0xaa)), g(0xcc, None)];
        let key = |b: u8| format!("g:{}", gid(b));
        assert_eq!(moved_to(&list, &key(0xaa)), Some(key(0xbb)));
        assert_eq!(moved_to(&list, &key(0xbb)), None);
        assert_eq!(moved_to(&list, "g:zz"), None);
        assert_eq!(moved_to(&list, "someone"), None);
    }

    #[test]
    fn roles_offered_are_the_ones_this_person_may_give() {
        assert_eq!(
            roles_offered("owner", "member"),
            ["reader", "member", "admin"]
        );
        assert_eq!(
            roles_offered("owner", "admin"),
            ["reader", "member", "admin"]
        );
        assert!(roles_offered("owner", "owner").is_empty());
        assert_eq!(roles_offered("admin", "reader"), ["member", "admin"]);
        assert_eq!(roles_offered("admin", "member"), ["admin"]);
        assert!(roles_offered("admin", "admin").is_empty());
        assert!(roles_offered("member", "reader").is_empty());
        assert!(roles_offered("", "member").is_empty());
        assert!(may_take_out("owner", "admin", false));
        assert!(!may_take_out("owner", "owner", true));
        assert!(!may_take_out("admin", "member", false));
        assert_eq!(role_name("reader"), "Reader");
        assert_eq!(
            reader_line("Choir"),
            "You can read Choir, and not write in it."
        );
        assert_eq!(
            role_changed_line("Bo", "reader", "Choir"),
            "Bo is now a reader in Choir."
        );
        assert_eq!(
            role_changed_line("Bo", "admin", "Choir"),
            "Bo is now an admin in Choir."
        );
        assert_eq!(take_out_title("Bo", "Choir"), "Take Bo out of Choir?");
        assert_eq!(
            take_out_says("Bo", "Choir"),
            "Choir carries on without Bo, for everyone else. Bo keeps what they already have \
             from it, and will not see anything new. They are told the group ended for them. \
             This replaces Choir for everyone, and a call under way in it ends."
        );
    }

    #[test]
    fn bluetooth_two_switches_three_states_and_why_not_said_plainly() {
        assert_eq!(bluetooth_mode(false, false), "off");
        assert_eq!(bluetooth_mode(false, true), "off");
        assert_eq!(bluetooth_mode(true, false), "open");
        assert_eq!(bluetooth_mode(true, true), "always");
        for mode in ["off", "open", "always"] {
            let b = Bluetooth {
                mode: mode.into(),
                ..Bluetooth::default()
            };
            assert_eq!(bluetooth_mode(b.nearby(), b.closed_too()), mode);
        }
        // What the laptop says, with no radio: why, even while off.
        let none: Bluetooth = api::from_value(named!({"mode": "off", "on": false,
            "windows": 1, "radio": null, "available": false,
            "why_not": "no Bluetooth here: no adapter", "error": null, "psm": null}))
        .unwrap();
        assert_eq!(none.available, Some(false));
        assert_eq!(
            none.line().as_deref(),
            Some("Bluetooth can't be used now. No Bluetooth here: no adapter.")
        );
        let private: Bluetooth = api::from_value(named!({"mode": "open",
            "available": false, "why_not": "this computer's Bluetooth would send its fixed \
            address, by which anyone could follow it: set `Privacy = device` under [General] in \
            /etc/bluetooth/main.conf and restart Bluetooth (`systemctl restart bluetooth`)"}))
        .unwrap();
        let line = private.line().unwrap();
        assert!(
            line.starts_with("Bluetooth can't be used now. This computer's"),
            "{line}"
        );
        assert!(
            line.contains("Privacy = device") && line.ends_with(")."),
            "{line}"
        );
        let on: Bluetooth =
            api::from_value(named!({"mode": "always", "on": true, "available": true})).unwrap();
        assert!(on.nearby() && on.closed_too());
        assert_eq!(on.line().as_deref(), Some(BLUETOOTH_ON));
        let stopped: Bluetooth = api::from_value(named!({"mode": "open",
            "available": true, "error": "cannot scan: busy"}))
        .unwrap();
        assert_eq!(
            stopped.line().as_deref(),
            Some("Bluetooth stopped. Cannot scan: busy. It is tried again by itself.")
        );
        // Off, with nothing against it, and a service without Bluetooth: nothing said.
        let off: Bluetooth = api::from_value(named!({"mode": "off", "available": true})).unwrap();
        assert_eq!(off.line(), None);
        assert_eq!(Bluetooth::default().line(), None);
        assert!(!Bluetooth::default().nearby());
        // A radio too old for long advertisements: said in plain words in
        // place of the service's, and the switches stay off whatever the mode.
        let old: Bluetooth = api::from_value(named!({"mode": "always", "on": false,
            "available": false, "too_old": true,
            "why_not": "this device's Bluetooth cannot send the long (extended) advertisements"}))
        .unwrap();
        assert!(!old.nearby() && !old.closed_too());
        assert_eq!(old.line().as_deref(), Some(BLUETOOTH_TOO_OLD));
        for s in [BLUETOOTH_WHY, BLUETOOTH_CLOSED_WHY, BLUETOOTH_TOO_OLD] {
            for word in ["host", "key", "session", "token", "identity", "tag"] {
                assert!(!s.to_lowercase().contains(word), "{s}");
            }
        }
    }

    #[test]
    fn a_move_another_device_made_asks_for_an_ok() {
        let all = named!({"groups": [
            {"group": gid(0xbb), "name": "Garden club", "members": 2, "was": gid(0xaa), "role": "owner",
             "confirm": [gid(0xaa)],
             "moved": {"by": "You", "device": "phone", "taken_out": ["Cy"], "roles": []}},
            {"group": gid(0xdd), "name": "Choir", "members": 2, "was": gid(0xcc), "role": "owner",
             "confirm": [gid(0xcc)],
             "moved": {"by": "You", "device": null, "taken_out": [],
                       "roles": [{"name": "Bo", "from": "member", "to": "reader"}]}},
            {"group": gid(0xee), "name": "Band", "members": 2, "was": gid(0xff), "role": "owner",
             "confirm": [],
             "moved": {"by": "You", "device": "phone", "taken_out": ["Cy"], "roles": []}}
        ]});
        let list: Vec<Conversation> = api::from_value(all["groups"].clone()).unwrap();
        let (garden, choir, band) = (&list[0], &list[1], &list[2]);
        assert!(garden.confirm_move());
        assert_eq!(
            garden.moved_line().unwrap(),
            "Your phone removed Cy from Garden club. Was this you?"
        );
        assert_eq!(
            choir.moved_line().unwrap(),
            "Another of your devices made Bo a reader in Choir. Was this you?"
        );
        // Confirmed, or never to be: the OK only says it was seen.
        assert!(!band.confirm_move() && band.moved_note());
        assert_eq!(
            band.moved_line().unwrap(),
            "You took Cy out of Band. It carries on here with what it had."
        );
    }

    #[test]
    fn every_move_awaiting_an_ok_is_shown_and_only_those_are_sent() {
        let all = named!({"groups": [
            {"group": gid(0xcc), "name": "Garden club", "members": 2, "was": gid(0xbb), "role": "owner",
             "confirm": [gid(0xbb), gid(0xaa)],
             "moved": {"by": "You", "device": "laptop", "taken_out": [],
                       "roles": [{"name": "Bo", "from": "member", "to": "reader"}]},
             "to_confirm": [
                {"group": gid(0xbb), "to": gid(0xcc), "by": "You", "device": "laptop", "taken_out": [],
                 "roles": [{"name": "Bo", "from": "member", "to": "reader"}]},
                {"group": gid(0xaa), "to": gid(0xbb), "by": "You", "device": "phone",
                 "taken_out": ["Cy"], "roles": []}]}
        ]});
        let list: Vec<Conversation> = api::from_value(all["groups"].clone()).unwrap();
        let garden = &list[0];
        assert!(garden.confirm_move());
        assert_eq!(
            garden.moved_line().unwrap(),
            "Your phone removed Cy from Garden club. Your laptop made Bo a reader in Garden \
             club. Was this you?"
        );
        assert_eq!(garden.moves_to_confirm(), [[0xbb; 32], [0xaa; 32]]);
        // each named with where it went, in the same order
        assert_eq!(garden.moves_confirmed_to(), [[0xcc; 32], [0xbb; 32]]);
        // a service that does not say where one went: the groups alone
        let mut older = garden.clone();
        older.to_confirm[1].to = None;
        assert!(older.moves_confirmed_to().is_empty());
    }

    #[test]
    fn kept_changes_after_a_recovery_say_what_they_did_and_what_undo_does() {
        let kept = |group: u8, name: &str, can_undo: bool, undo: &str| {
            iface::new!(iface::KeptChange {
                by: "You".into(),
                can_undo,
                group: [group; 32],
                name: name.into(),
                roles: Vec::new(),
                taken_out: Vec::new(),
                to: [group + 1; 32],
                undo: undo.into(),
            })
        };
        let garden = iface::KeptChange {
            device: Some("phone".into()),
            taken_out: vec!["Cy".into()],
            ..kept(
                0xaa,
                "Garden club",
                true,
                "Undo moves Garden club on again: it adds back Cy.",
            )
        };
        let choir = iface::KeptChange {
            roles: vec![iface::RoleChange {
                name: "Bo".into(),
                from: "member".into(),
                to: "reader".into(),
            }],
            undone: Some([0xee; 32]),
            ..kept(0xcc, "Choir", true, "Undo moves Choir on again.")
        };
        let band = iface::KeptChange {
            device: Some("laptop".into()),
            handed_to: Some("Dee".into()),
            ..kept(
                0xf0,
                "Band",
                false,
                "Undo cannot take Band back: it was handed on to Dee, who holds it now. Only \
                 they can hand it back.",
            )
        };
        assert_eq!(
            kept_change_line(&garden),
            "Your lost phone removed Cy from Garden club."
        );
        assert!(kept_undoable(&garden));
        assert_eq!(
            kept_change_line(&choir),
            "One of your lost devices made Bo a reader in Choir."
        );
        assert!(!kept_undoable(&choir), "undone already");
        assert_eq!(
            kept_change_line(&band),
            "Your lost laptop handed Band to Dee."
        );
        assert!(!kept_undoable(&band), "handed on");
        // a service before they were listed lists none
        let r = iface::new!(iface::RecoverReply { under_way: false });
        assert!(kept_changes(&r).is_empty());
        let r = iface::RecoverReply {
            kept_changes: Some(vec![garden.clone()]),
            ..r
        };
        assert_eq!(kept_changes(&r), [garden]);
    }

    /// D348: where an invitation works from is said under it, and a
    /// friend's device is offered with who sees its address.
    #[test]
    fn an_invitation_says_from_where_it_works() {
        let r = |through: Option<&str>, could: Option<&str>, nearby: bool| iface::InviteReply {
            through: through.map(str::to_owned),
            could_pass_on: could.map(str::to_owned),
            nearby: nearby.then_some(true),
            ..iface::new!(iface::InviteReply { code: "x".into() })
        };
        assert_eq!(
            invite_reach(&r(None, None, false), false),
            InviteReach::default(),
            "their own device can be reached"
        );
        let near = invite_reach(&r(None, None, true), false);
        assert_eq!(near.line.as_deref(), Some(NEARBY_ONLY));
        assert_eq!(near.offer, None);
        let could = invite_reach(&r(None, Some("Ana"), true), false);
        assert_eq!(could.line.as_deref(), Some(NEARBY_ONLY));
        assert_eq!(
            could.offer.as_deref(),
            Some(
                "Ana's always-on device can bring them to you from anywhere. Whoever you send \
                 this to can see its address."
            )
        );
        let off = invite_reach(&r(None, Some("Ana"), true), true);
        assert!(off
            .line
            .unwrap()
            .starts_with("Ana's always-on device could not be reached"));
        assert!(off.offer.is_some(), "to try again");
        let through = invite_reach(&r(Some("Ana"), None, false), true);
        assert_eq!(
            through.line.as_deref(),
            Some("This works from anywhere, through Ana's always-on device.")
        );
        assert_eq!(through.offer, None);
    }

    #[test]
    fn a_code_to_come_back_with_says_from_where_and_until_when() {
        assert!(help_back_says("Ana").ends_with("with Ana's 24 words becomes Ana here."));
        assert_eq!(
            help_back_reach("Ana", Some("Ben")),
            "This works from anywhere, through Ben. It ends when you close this."
        );
        assert!(help_back_reach("Ana", None).starts_with(NEARBY_ONLY));
    }

    /// Error 7 waits; any other ends it, but for a few once it has waited.
    #[test]
    fn someone_not_on_is_waited_for() {
        use iface::status::{FAILED, NEEDS_FOR, NOBODY_ON as OFF};
        let mut w = Waiting::default();
        assert!(!w.again(FAILED), "nothing waited for yet");
        let mut w = Waiting::default();
        assert!(w.again(OFF));
        for _ in 1..FAILED_LOOKS {
            assert!(w.again(FAILED));
        }
        assert!(w.again(OFF), "on and off again starts the count afresh");
        assert!(!w.again(NEEDS_FOR), "a question is asked");
        let mut w = Waiting::default();
        assert!(w.again(OFF));
        assert_eq!((1..=5).map(|_| w.again(FAILED)).filter(|a| *a).count(), 4);
    }

    fn kept_member(role: &str, mine: bool, owner: Option<&str>) -> iface::KeptMember {
        iface::KeptMember {
            space: [1; 32],
            name: "Garden club".into(),
            who: [2; 32],
            member: "Eve".into(),
            role: role.to_owned().into(),
            mine,
            owner: owner.map(str::to_owned),
            device: Some("phone".into()),
        }
    }

    /// D338: whom a lost device added stays, and is shown with who can take
    /// them out: this person, the owner by name, the application the space
    /// is of, or nobody.
    #[test]
    fn whom_a_lost_device_added_is_said_with_who_can_take_them_out() {
        assert_eq!(
            kept_member_line(&kept_member("member", true, None), true),
            "Your lost phone added Eve to Garden club. Take them out, if this wasn't you."
        );
        assert_eq!(
            kept_member_line(&kept_member("admin", false, Some("Ana")), true),
            "Your lost phone added Eve to Garden club, as an admin. If this wasn't you, ask Ana \
             to take them out."
        );
        assert_eq!(
            kept_member_line(&kept_member("reader", false, None), true),
            "Your lost phone added Eve to Garden club. Nobody owns it, so nobody can take them \
             out."
        );
        assert_eq!(
            kept_member_line(&kept_member("member", true, None), false),
            "Your lost phone added Eve to Garden club. If this wasn't you, take them out in the \
             app Garden club belongs to."
        );
        let k = kept_member("member", true, None);
        let seen = kept_member_seen(&k);
        assert_eq!((seen.space, seen.who), (k.space, k.who));
    }

    fn waiting(id: u8, taken_out: &[&str], handed_to: Option<&str>) -> iface::GroupChange {
        iface::GroupChange {
            group: Some([0xaa; 32]),
            to: Some([id; 32]),
            id: Some([id; 32]),
            device: Some("phone".into()),
            lost: Some(true),
            waits: Some(handed_to.is_none()),
            handed_to: handed_to.map(str::to_owned),
            ..iface::new!(iface::GroupChange {
                roles: Vec::new(),
                taken_out: taken_out.iter().map(|n| n.to_string()).collect()
            })
        }
    }

    /// D334: removing a device says what it changed in the person's
    /// groups, before and after; a change that waits is not said to be
    /// undone; and a hand-on that fell asks whether it was them.
    #[test]
    fn a_lost_devices_group_changes_are_said_before_and_after() {
        let garden = Conversation {
            name: "Garden club".into(),
            group: Some([0xaa; 32]),
            ..Conversation::default()
        };
        let list = [garden.clone()];
        let r = iface::RemoveDeviceReply {
            dropped: 0,
            name: "phone".into(),
            keys_added: None,
            members_added: Some(vec![iface::MembersAdded {
                members: vec!["Eve".into(), "Fay".into()],
                name: "Garden club".into(),
                space: [1; 32],
            }]),
            carried: None,
            kept_changes: None,
            waiting_changes: Some(vec![waiting(1, &["Cy"], None), waiting(2, &[], Some("Bo"))]),
            kept_members: Some(vec![kept_member("member", true, None)]),
        };
        let before = changes_before("phone", &r, &list).join("\n");
        for line in [
            "phone removed Cy from Garden club. If somebody might have used it, the group waits \
             for you to say whether that was you.",
            "phone handed Garden club to Bo. If somebody might have used it, that is undone, \
             unless you say it was you.",
        ] {
            assert!(before.contains(line), "{before}");
        }
        let after = removed_lines(&r, true, &list);
        for line in [
            "phone added Fay to Garden club; they stay until its owner takes them out.",
            "Your lost phone removed Cy from Garden club, and the group waits for you to say so, \
             in your review.",
            "Your lost phone handed Garden club to Bo. That was undone. If it was you, say so in \
             Garden club.",
            "Your lost phone added Eve to Garden club. Take them out, if this wasn't you.",
        ] {
            assert!(after.iter().any(|l| l == line), "{line}\n{after:#?}");
        }
        // In the group itself.
        let there = Conversation {
            did_not_stand_changes: vec![
                Change::from(&waiting(1, &["Cy"], None)),
                Change::from(&waiting(2, &[], Some("Bo"))),
            ],
            ..garden
        };
        assert_eq!(
            there.did_not_stand_lines(&|_| false),
            ["Your lost phone removed Cy from Garden club, and the group waits for you to say so."]
        );
        assert!(there.change_waits());
        // Named by the service, it needs no list here.
        let named = iface::GroupChange {
            name: Some("Garden club".into()),
            ..waiting(1, &["Cy"], None)
        };
        assert_eq!(group_of_change(&named, &[]), "Garden club");
        assert_eq!(
            there.hand_ons_fell(),
            [HandOnFell {
                line: "Your lost phone handed Garden club to Bo. That was undone. Was it you?"
                    .into(),
                to: [2; 32],
            }]
        );
    }

    /// D334: the review shows the group changes that wait, each by its id,
    /// and Not me on one is sent beside the messages marked.
    #[test]
    fn a_group_change_waits_in_the_review() {
        let now = glib::DateTime::from_unix_utc(1_700_000_000).unwrap();
        let r = iface::Review {
            changes: Some(vec![waiting(1, &["Cy"], None)]),
            ..iface::new!(iface::Review {
                space: [0xaa; 32],
                name: "Garden club".into(),
                group: true,
                latest: Vec::new(),
                held: true
            })
        };
        let shown = review_shown(&r, false, &now);
        assert_eq!(
            shown.changes,
            [(
                [1; 32],
                "Your lost phone removed Cy from Garden club, and the group waits for you to say \
                 so."
                .to_owned()
            )]
        );
        assert_eq!(shown.note, None, "the change says what there is");
        // What the device did last is not said twice.
        let last = |id: [u8; 16], text: &str| iface::Message {
            id,
            ..review_message(1, text, true)
        };
        let r = iface::Review {
            latest: vec![
                last(first_made(&[1; 32]), "Moved it"),
                last([1; 16], "see you there"),
            ],
            ..r
        };
        let shown = review_shown(&r, false, &now);
        assert_eq!(shown.latest.len(), 1);
        assert!(shown.latest[0].1.ends_with("see you there"));
        let sent = review_keep(&r.space, &[[7; 16]], &[[1; 32]])
            .not_me
            .unwrap();
        assert_eq!(sent.len(), 2);
        assert_eq!((sent[0].len(), sent[1].len()), (16, 32));
    }

    #[test]
    fn what_a_space_costs_is_one_line() {
        let space =
            |space: u8, name: &str, live_bytes, history_bytes, log_bytes| iface::SpaceUsage {
                history_days: Some(30),
                ..iface::new!(iface::SpaceUsage {
                    full: true,
                    history_bytes,
                    live_bytes,
                    log_bytes,
                    name: name.into(),
                    retention: "history-days".into(),
                    space: [space; 32],
                })
            };
        let v = iface::new!(iface::SpaceUsageReply {
            spaces: vec![
                space(0xaa, "files", 2_400_000, 120_000, 3_100),
                space(0xbb, "Bo", 500, 0, 900)
            ],
            more: false,
        });
        let all = usage(&v);
        assert_eq!(all[0].line(), "Files 2.4 MB, history 120.0 kB, log 3.1 kB");
        assert_eq!(
            usage_total(&all).line(),
            "Files 2.4 MB, history 120.0 kB, log 4.0 kB"
        );
        assert_eq!(retention_line(&all[0]), "History is kept for 30 days");
        let forever = SpaceUsage {
            retention: "history".into(),
            ..all[0].clone()
        };
        assert_eq!(retention_line(&forever), "History is kept forever");
        let none = SpaceUsage {
            retention: "full".into(),
            history_days: None,
            ..all[0].clone()
        };
        assert_eq!(
            retention_line(&none),
            "Files are kept in full, with no history"
        );
        assert_eq!(
            emptied_line(&iface::HistoryEmptyReply {
                bytes: 614_400,
                left: 0,
                objects: 3
            }),
            "Emptied 614.4 kB of history on this device."
        );
        assert_eq!(
            emptied_line(&iface::HistoryEmptyReply {
                bytes: 0,
                left: 0,
                objects: 0
            }),
            "No history to empty on this device."
        );
    }

    #[test]
    fn a_recovery_says_its_wait_from_the_delay_and_its_day_locally() {
        let seen = glib::DateTime::from_local(2026, 11, 21, 23, 30, 0.0).unwrap();
        let ms = seen.to_unix() as u64 * 1000;
        assert_eq!(
            recovered_line(
                "Ana",
                Some("was recovered (UTC) ..."),
                Some(ms),
                Some(3 * 86_400)
            )
            .unwrap(),
            "Ana was recovered by guardians they had chosen by 2026-11-21, after 3 days. If in \
             doubt, check with them in person."
        );
        assert_eq!(
            recovered_line("Ana", Some("x"), None, Some(3600)).unwrap(),
            "Ana was recovered by guardians, after 1 hour. These guardians were new to this \
             device when the recovery came. Check with Ana another way."
        );
        assert_eq!(
            recovered_line("Ana", Some("was recovered."), None, None).unwrap(),
            "Ana was recovered."
        );
        assert_eq!(recovered_line("Ana", None, Some(ms), Some(60)), None);
        assert_eq!(delay_text(90), "90 seconds");
        assert_eq!(delay_text(120), "2 minutes");
    }

    #[test]
    fn the_new_device_says_the_power_it_joins_at() {
        assert_eq!(
            joining_line(Some("laptop"), Some("admin")),
            "Waiting for laptop. This device will join as an admin: it can manage your other \
             devices."
        );
        assert_eq!(
            joining_line(None, Some("device")),
            "Waiting for your other device. This device will join as one of your devices."
        );
        assert_eq!(joining_line(Some("laptop"), None), "Waiting for laptop");
        assert!(joined_line(Some("admin")).unwrap().contains("as an admin"));
        assert_eq!(joined_line(None), None);
    }

    /// Under Advanced where a code is shown: one line saying what the
    /// addresses are for, then each on its own line; none, said so.
    #[test]
    fn the_device_showing_a_code_says_its_addresses_one_to_a_line() {
        let given = [
            "192.168.1.20:41234".to_owned(),
            "[fd00::7]:41234".to_owned(),
        ];
        assert_eq!(
            pair_addrs_lines(&given),
            [
                "If your other device cannot find this one, give it one of these addresses.",
                "192.168.1.20:41234",
                "[fd00::7]:41234",
            ]
        );
        assert_eq!(pair_addrs_lines(&[]), [PAIR_NO_ADDRS]);
        assert!(!PAIR_NO_ADDRS.contains("cardinal2") && !PAIR_NO_ADDRS.contains("--"));
        assert_eq!(pair_addrs_lines(&[" ".to_owned()]), [PAIR_NO_ADDRS]);
        // Said truthfully: the device is on no local network, so it is not
        // told it may be found on one; Bluetooth, or a new code once it is
        // on a network (a code keeps the addresses it was shown with).
        assert!(PAIR_NO_ADDRS.starts_with("This device is on no local network or VPN"));
        assert!(!PAIR_NO_ADDRS.contains("same local network"));
        assert!(PAIR_NO_ADDRS.contains("over Bluetooth"));
        assert!(PAIR_NO_ADDRS.contains("Once this device is on a network"));
        assert!(PAIR_NO_ADDRS.contains("new code"));
    }

    /// An invitation refused is said on the page in full, as a sentence;
    /// "Advanced" is opened where no address was typed, since the refusal
    /// may be that this device has none to give (D316), and left as it is
    /// where one was.
    #[test]
    fn an_invitation_refused_is_said_whole_and_opens_where_the_address_goes() {
        const NONE_TO_OFFER: &str = "this device is on no local network or VPN another device \
             can reach it on, and without a host an invitation is only for someone on the same \
             local network or VPN as the device it names. Invite from a device that is on one, \
             make one of your devices a host, or give the address this device is reached at.";
        let (line, open) = invite_refused(NONE_TO_OFFER, " ");
        assert!(line.starts_with("This device is on no local network or VPN"));
        assert!(line.ends_with("give the address this device is reached at."));
        assert_eq!(line.len(), NONE_TO_OFFER.len());
        assert!(open);
        let (line, open) = invite_refused("203.0.113.9 is not an address", "203.0.113.9");
        assert_eq!(line, "203.0.113.9 is not an address.");
        assert!(!open);
        assert_eq!(invite_refused(" ", "").0, "No invitation was made.");
        // A recovery invitation's (node f902318): no address to give, which
        // a guardian cannot know; said whole, as the dialog says it.
        const NONE_TO_OFFER_RECOVERY: &str = "this device is on no local network or VPN another \
             device can reach it on, and without a host an invitation is only for someone on the \
             same local network or VPN as the device it names. Invite from a device that is on \
             one, or make one of your devices a host.";
        let (line, _) = invite_refused(NONE_TO_OFFER_RECOVERY, "");
        assert!(
            line.ends_with("or make one of your devices a host."),
            "{line}"
        );
        assert!(!line.contains("address this device is reached at"));
        assert_eq!(line.len(), NONE_TO_OFFER_RECOVERY.len());
        assert!(INVITE_AT_EMPTY.contains("VPN") && !INVITE_AT_EMPTY.contains("this network"));
    }

    /// Leaving the page with a code on show (D315): the page goes where
    /// the code was stopped or the service does not know `pair-stop`;
    /// where the device is being added, the service's refusal is said as a
    /// sentence and the page stays.
    #[test]
    fn leaving_a_code_goes_back_unless_the_device_is_being_added() {
        assert_eq!(pair_stop_stays(None), None);
        assert_eq!(
            pair_stop_stays(Some((
                api::UNKNOWN_REQUEST,
                "this service has no request 19"
            ))),
            None
        );
        let joining = "this device is being added to your devices by \"Ana's phone\"; it can no \
             longer be stopped here";
        assert_eq!(
            pair_stop_stays(Some((iface::status::FAILED, joining))).as_deref(),
            Some(
                "This device is being added to your devices by \"Ana's phone\"; it can no longer \
                 be stopped here."
            )
        );
        // The node's words since 5b64bbb: no command named.
        assert_eq!(
            pair_failed_line(Some("the code was typed wrong too often: show a new code")),
            "The code was typed wrong too often: show a new code."
        );
        assert_eq!(pair_failed_line(Some(" ")), "That did not work.");
        assert_eq!(pair_failed_line(None), "That did not work.");
    }

    /// Opened again while a code is on show (`status`'s `pairing`, D315):
    /// that code and its addresses, unless it is the one the person left.
    #[test]
    fn a_window_opened_again_takes_up_the_code_on_show() {
        let mut p = iface::Pairing {
            admin: None,
            code: Some("4-amber-harbor-quiet".to_owned()),
            error: None,
            state: "showing".into(),
            power: None,
            addrs: Some(vec!["127.0.0.1:41234".to_owned()]),
        };
        let shown = Some((
            "4-amber-harbor-quiet".to_owned(),
            vec!["127.0.0.1:41234".to_owned()],
        ));
        assert_eq!(pairing_on_show(Some(&p), None), shown);
        assert_eq!(pairing_on_show(Some(&p), Some("7-other-code-here")), shown);
        assert_eq!(
            pairing_on_show(Some(&p), Some("4-amber-harbor-quiet")),
            None
        );
        p.state = "joining".into();
        assert_eq!(pairing_on_show(Some(&p), None), shown);
        p.state = "failed".into();
        assert_eq!(pairing_on_show(Some(&p), None), None);
        // A service before D315 gives no addresses: none are shown.
        p.state = "showing".into();
        p.addrs = None;
        assert_eq!(
            pairing_on_show(Some(&p), None),
            Some(("4-amber-harbor-quiet".to_owned(), vec![]))
        );
        p.code = None;
        assert_eq!(pairing_on_show(Some(&p), None), None);
        assert_eq!(pairing_on_show(None, None), None);
    }

    #[test]
    fn a_group_says_who_moved_it_and_what_changed() {
        let all = named!({"groups": [
            {"group": gid(0xbb), "name": "Choir", "members": 2, "was": gid(0xaa), "role": "member",
             "moved": {"by": "Ana", "at": 1, "seen": 2, "taken_out": ["Bo"],
                       "roles": [{"name": "You", "from": "member", "to": "reader"}]},
             "did_not_stand": [gid(0xc1), gid(0xc2)],
             "did_not_stand_changes": [
                {"group": gid(0xc1), "taken_out": ["Dee"], "roles": []},
                {"group": gid(0xc2), "taken_out": [], "roles": [{"name": "Cy", "from": "admin", "to": "member"}]}
             ]},
            {"group": gid(0xdd), "name": "Club", "members": 2, "was": gid(0xcc), "role": "reader", "moved": null},
            {"group": gid(0xee), "name": "Band", "members": 2, "was": gid(0xff), "role": "owner",
             "moved": {"by": "You", "taken_out": ["Bo", "Cy", "Dee"], "roles": []}}
        ]});
        let list: Vec<Conversation> = api::from_value(all["groups"].clone()).unwrap();
        let (choir, club, band) = (&list[0], &list[1], &list[2]);
        assert_eq!(
            choir.moved_line().unwrap(),
            "Ana took Bo out of Choir and made you a reader. It carries on here with what it had."
        );
        assert!(choir.moved_note() && !choir.reader());
        assert_eq!(
            band.moved_line().unwrap(),
            "You took Bo, Cy and Dee out of Band. It carries on here with what it had."
        );
        let lowered = Conversation {
            moved: Some(Moved {
                by: "Ana".into(),
                roles: vec![RoleChange {
                    name: "You".into(),
                    from: "member".into(),
                    to: "reader".into(),
                }],
                ..Moved::default()
            }),
            ..club.clone()
        };
        assert_eq!(
            lowered.moved_line().unwrap(),
            "Ana made you a reader in Club. It carries on here with what it had."
        );
        // Seen, or a service that has the role: no note at all.
        assert!(club.moved_line().is_none() && !club.moved_note() && club.reader());
        assert_eq!(
            choir.did_not_stand_lines(&|_| false),
            [
                "A change you made did not take: taking Dee out of Choir. Another change was made \
                 at the same time, and that one stands. Make yours again if you still want it.",
                "A change you made did not take: making Cy a member in Choir. Another change was \
                 made at the same time, and that one stands. Make yours again if you still want it.",
            ]
        );
        // An older service: ids alone, one line for them all.
        let older = Conversation {
            did_not_stand_changes: Vec::new(),
            ..choir.clone()
        };
        assert_eq!(older.did_not_stand_lines(&|_| false).len(), 1);
        assert!(older.did_not_stand_lines(&|_| false)[0].starts_with("2 changes you made"));
        // Whoever was taken out is listed apart, not as having left.
        let members = vec![
            iface::Member {
                you: true,
                role: "owner".into(),
                ..named_member(0, "You")
            },
            iface::Member {
                role: "taken out".into(),
                taken_out: Some(true),
                ..named_member(2, "Bo")
            },
            iface::Member {
                left: true,
                ..named_member(3, "Cy")
            },
        ];
        assert_eq!(
            taken_out_members_line(&members).unwrap(),
            "Taken out of the group: Bo"
        );
        assert_eq!(left_line(&members).unwrap(), "Left the group: Cy");
    }

    /// D252, D260: a change a lost device made that fell with its removal
    /// is said as interface.md says it, by the device that made it; one
    /// made by a device still the person's is said as before.
    #[test]
    fn a_lost_devices_change_that_fell_is_said_by_the_device() {
        let all = named!({"groups": [
            {"group": gid(0xbb), "name": "Garden club", "members": 3, "role": "owner",
             "did_not_stand": [gid(0xc1), gid(0xc2), gid(0xc3)],
             "did_not_stand_changes": [
                {"group": gid(0xc1), "taken_out": ["Cy"], "roles": [], "device": "phone"},
                {"group": gid(0xc2), "taken_out": [],
                 "roles": [{"name": "Bo", "from": "member", "to": "admin"}], "device": "phone"},
                {"group": gid(0xc3), "taken_out": ["Dee"], "roles": [], "device": "laptop"}
             ]}
        ]});
        let list: Vec<Conversation> = api::from_value(all["groups"].clone()).unwrap();
        let gone = |d: &str| d == "phone";
        assert_eq!(
            list[0].did_not_stand_lines(&gone),
            [
                "Your lost phone removed Cy from Garden club. That was undone.",
                "Your lost phone made Bo an admin in Garden club. That was undone.",
                "A change you made did not take: taking Dee out of Garden club. Another change \
                 was made at the same time, and that one stands. Make yours again if you still \
                 want it.",
            ]
        );
        // Read typed, the device comes with it.
        let typed = iface::GroupChange {
            device: Some("phone".into()),
            taken_out: vec!["Cy".into()],
            ..iface::new!(iface::GroupChange {
                roles: Vec::new(),
                taken_out: Vec::new()
            })
        };
        assert_eq!(Change::from(&typed).device.as_deref(), Some("phone"));
    }

    fn review_message(id: u8, text: &str, mine: bool) -> Message {
        let mut m = iface::new!(iface::Message {
            attachments: Vec::new(),
            edited: false,
            id: [id; 16],
            mine,
            reactions: Vec::new(),
            text: text.into()
        });
        m.unconfirmed = Some(true);
        m
    }

    /// D281: every message of the person's awaiting review offers Not me
    /// from here in its conversation; the review leads there, and its
    /// Keep leaves out what was marked in either place.
    #[test]
    fn not_me_from_here_is_offered_on_every_message_awaiting_review() {
        let m = review_message(1, "hello", true);
        assert!(awaits_review(&m));
        assert!(!awaits_review(&review_message(2, "theirs", false)));
        let mut done = review_message(3, "said not", true);
        done.not_theirs = Some(true);
        assert!(!awaits_review(&done));
        done.not_theirs = None;
        done.unconfirmed = None;
        assert!(!awaits_review(&done), "confirmed");
        assert_eq!(REVIEW_SEE_ALL, "See them in the conversation");
        // Which conversation a space of the review is.
        let bo = Conversation {
            name: "Bo".into(),
            id: ChatId::Person([2; 8]).key(),
            chat: ChatId::Person([2; 8]),
            ..Conversation::default()
        };
        let other_bo = Conversation {
            id: ChatId::Person([3; 8]).key(),
            chat: ChatId::Person([3; 8]),
            ..bo.clone()
        };
        let choir = Conversation {
            name: "Choir".into(),
            id: ChatId::Group([7; 32]).key(),
            chat: ChatId::Group([7; 32]),
            group: Some([7; 32]),
            ..Conversation::default()
        };
        let r = |name: &str, group: bool, space: u8, latest: Vec<Message>| {
            iface::new!(iface::Review {
                space: [space; 32],
                name: name.into(),
                group: group,
                latest: latest,
                held: true
            })
        };
        let mut seen = std::collections::HashMap::new();
        let all = vec![bo.clone(), choir.clone()];
        assert_eq!(
            review_chat(&r("Choir", true, 7, vec![]), &seen, &all),
            Some(choir.id.clone())
        );
        assert_eq!(
            review_chat(&r("Bo", false, 5, vec![m.clone()]), &seen, &all),
            Some(bo.id.clone())
        );
        let two = vec![bo.clone(), other_bo.clone()];
        assert_eq!(
            review_chat(&r("Bo", false, 5, vec![m.clone()]), &seen, &two),
            None,
            "two Bos"
        );
        seen.insert([1; 16], other_bo.id.clone());
        assert_eq!(
            review_chat(&r("Bo", false, 5, vec![m.clone()]), &seen, &two),
            Some(other_bo.id.clone()),
            "the one its message was seen in"
        );
        // Marked in the conversation, and ticked in the review: each once.
        let mut marked = std::collections::HashMap::new();
        marked.insert([4; 16], bo.id.clone());
        marked.insert([1; 16], bo.id.clone());
        marked.insert([6; 16], choir.id.clone());
        assert_eq!(
            not_me_marked(Some(&bo.id), &marked, &[[1; 16]]),
            vec![[1; 16], [4; 16]]
        );
        assert_eq!(not_me_marked(None, &marked, &[[9; 16]]), vec![[9; 16]]);
        assert_eq!(
            marked_there_line(2),
            "2 more marked as not you in the conversation."
        );
    }

    /// D243, D212, D258: the count stays on show until none wait; each
    /// space is shown with the latest of the removed device's work, which
    /// [`NOT_ME`] marks and Keep all or Keep the rest sends; the
    /// journal is one line, with the people only the old devices noted
    /// marked; a space not here yet waits for it.
    #[test]
    fn the_review_is_shown_and_kept_in_clients_md_words() {
        assert_eq!(reviews_waiting_line(0), None);
        assert_eq!(
            reviews_waiting_line(1).as_deref(),
            Some("1 of your spaces waits for your review.")
        );
        assert_eq!(
            reviews_waiting_line(3).as_deref(),
            Some("3 of your spaces wait for your review.")
        );
        assert_eq!(REVIEW_TITLE, "Review your spaces");
        assert_eq!((KEEP_ALL, NOT_ME), ("Keep all", "Not me, from this one on"));
        assert_eq!(last_not_me(true), "This wasn't me");
        assert_eq!(last_not_me(false), "The last change wasn't me");
        assert_eq!(rest_kept(1), "Everything before it is kept.");
        assert_eq!(rest_kept(2), "Everything else is kept.");
        assert_eq!(
            keep_everything_asks(3, 0),
            "This says that what waits in all 3 places was you. It cannot be taken back."
        );
        assert!(keep_everything_asks(3, 1).ends_with("What you marked as not you is left out."));
        assert_eq!(
            everything_kept_line(2, 0),
            "Kept what was yours in 2 places."
        );
        assert_eq!(
            everything_kept_line(2, 1),
            "Kept what was yours in 2 places. 1 place could not be kept."
        );
        assert_eq!(
            not_kept_line("Shopping", "that space is not open yet"),
            "Not kept: Shopping. That space is not open yet."
        );
        let now = glib::DateTime::now_local().unwrap();
        let bo = iface::Review {
            space: [7; 32],
            changes: None,
            name: "Bo".into(),
            group: false,
            latest: vec![
                review_message(1, "mine", true),
                review_message(2, "not mine", true),
            ],
            held: true,
            who: None,
        };
        let shown = review_shown(&bo, false, &now);
        assert_eq!(shown.name, "Bo");
        assert_eq!(shown.note, None);
        assert_eq!(
            shown
                .latest
                .iter()
                .map(|(id, l)| (id[0], l.as_str()))
                .collect::<Vec<_>>(),
            [(1, "mine"), (2, "not mine")]
        );
        assert_eq!(keep_words(0), "Keep all");
        assert_eq!(keep_words(1), "Keep the rest");
        let keep = review_keep(&bo.space, &[[2; 16]], &[]);
        assert_eq!(keep.space, Some(crate::records::id(&[7; 32])));
        assert_eq!(keep.not_me.unwrap()[0].as_ref(), &[2; 16]);
        assert_eq!(review_keep(&bo.space, &[], &[]).not_me, Some(Vec::new()));
        assert_eq!(review_kept_line("Bo", 0), "Kept what was yours in Bo.");
        assert!(
            review_kept_line("Bo", 1).ends_with("but for what you marked and what came after it.")
        );
        // The journal is one line, whatever it holds.
        let journal = iface::Review {
            space: [8; 32],
            changes: None,
            name: "Your journal".into(),
            group: false,
            latest: vec![review_message(3, "Changed something", true)],
            held: true,
            who: None,
        };
        let j = review_shown(&journal, false, &now);
        assert!(j.latest.is_empty() && j.held);
        assert_eq!(j.note.as_deref(), Some(JOURNAL_NOTE));
        // Not here yet: reviewed when it arrives, with nothing to press.
        let away = iface::Review {
            held: false,
            latest: Vec::new(),
            ..bo.clone()
        };
        let a = review_shown(&away, false, &now);
        assert!(!a.held);
        assert_eq!(
            a.note.as_deref(),
            Some("Not on this device yet: it is reviewed here when it arrives.")
        );
        // Those only the old devices noted, marked, never hidden.
        let mut seen = iface::new!(iface::Contact {
            category: String::new(),
            connected: false,
            identity: [5; 8],
            introductions: false,
            name: "Eve".into(),
            nearby: false,
            own: false,
            refused: false,
            relayed: false,
            trusted: false
        });
        seen.old_devices = Some(true);
        let mut friend = seen.clone();
        friend.name = "Bo".into();
        friend.old_devices = None;
        let mut past = iface::new!(iface::PastName {
            first_seen: 1,
            heard: "journal".into(),
            name: "Bobby".into()
        });
        past.old_devices = Some(true);
        let mut now_name = past.clone();
        now_name.name = "Bo".into();
        now_name.old_devices = None;
        friend.heard = Some(vec![past, now_name]);
        assert_eq!(
            journal_people(&[seen, friend]),
            [
                "Eve: noted by your old devices",
                "Bo called themselves \u{201c}Bobby\u{201d}: noted by your old devices",
            ]
        );
    }

    /// `spaces.md#authors`, D212, D230: a removed key's message is marked
    /// in place in the spec's words: not confirmed yet, by a recovery or a
    /// lost device where that is known; not theirs after the review.
    #[test]
    fn messages_of_a_removed_device_are_marked_as_the_spec_says() {
        let theirs = review_message(1, "hi", false);
        assert_eq!(
            set_aside_mark(&theirs, "Ana", Some(true)).as_deref(),
            Some("Ana was recovered and hasn't confirmed this yet.")
        );
        assert_eq!(
            set_aside_mark(&theirs, "Ana", Some(false)).as_deref(),
            Some("Ana lost the device this came from and hasn't confirmed it yet.")
        );
        assert_eq!(
            set_aside_mark(&theirs, "Ana", None).as_deref(),
            Some("Ana hasn't confirmed this yet: the device it came from was removed.")
        );
        let mine = review_message(2, "hi", true);
        assert_eq!(
            set_aside_mark(&mine, "Ana", None).as_deref(),
            Some("You haven't confirmed this yet: the device it came from was removed.")
        );
        let mut not = theirs.clone();
        not.unconfirmed = None;
        not.not_theirs = Some(true);
        assert_eq!(
            set_aside_mark(&not, "Ana", Some(false)).as_deref(),
            Some("Ana says they didn't write this.")
        );
        not.mine = true;
        assert_eq!(
            set_aside_mark(&not, "Ana", None).as_deref(),
            Some("You said this wasn't you.")
        );
        let plain = iface::Message {
            unconfirmed: None,
            ..theirs
        };
        assert_eq!(set_aside_mark(&plain, "Ana", None), None);
    }

    /// D247, D259: whom the person guards whose keys the lost device held,
    /// in the service's words, first among the people they guard; and
    /// `remove-device` said: what it added that stays, MUST be shown.
    #[test]
    fn a_removal_says_whom_you_guard_and_what_stays() {
        let mut t = no_guarding();
        assert_eq!(lost_held_line(&t), None);
        assert!(guarding_shown(&t, 0).is_empty());
        t.lost_held = Some(vec!["Ana".into(), "Ben".into()]);
        let fallback = lost_held_line(&t).unwrap();
        t.lost_held_words = Some(
            "Your lost device held what you need to guard Ana and Ben. Tell them, so they can \
             make you their guardian again."
                .into(),
        );
        assert_eq!(lost_held_line(&t).unwrap(), fallback);
        let shown = guarding_shown(&t, 0);
        assert!(
            matches!(&shown[1], Shown::Line(l, _) if *l == fallback),
            "{shown:?}"
        );
        assert_eq!(remove_device_title("phone"), "Remove phone?");
        assert!(
            remove_device_says("phone").starts_with("phone will no longer be one of your devices")
        );
        assert_eq!(
            remove_words_says("phone is an admin device: no device can remove it"),
            "Phone is an admin device: no device can remove it. Type your 24 recovery words to \
             remove it."
        );
        let r = iface::RemoveDeviceReply {
            dropped: 2,
            name: "phone".into(),
            keys_added: Some(vec!["tablet".into()]),
            members_added: Some(vec![iface::MembersAdded {
                members: vec!["Eve".into(), "Fay".into()],
                name: "Garden club".into(),
                space: [1; 32],
            }]),
            carried: None,
            kept_changes: None,
            waiting_changes: None,
            kept_members: None,
        };
        let lines = removed_lines(&r, true, &[]);
        assert!(lines[0].starts_with("Removed phone.") && lines[0].ends_with("Nothing is lost."));
        assert_eq!(
            lines[1],
            "phone added tablet, which stay your devices until you remove them too."
        );
        assert_eq!(
            lines[2],
            "phone added Eve and Fay to Garden club; they stay until its owner takes them out."
        );
        let quiet = iface::RemoveDeviceReply {
            keys_added: None,
            members_added: None,
            ..r
        };
        let lines = removed_lines(&quiet, false, &[]);
        assert_eq!(lines.len(), 1);
        assert_eq!(
            lines[0],
            "Removed phone. Everything it wrote that has arrived is kept. If something it wrote \
             arrives only later, you are asked about that."
        );
        // Only of one somebody might have used is anything set aside (D374).
        assert!(Gone::MaybeUsed.lost());
        assert!(!Gone::Unused.lost() && !Gone::Retired.lost());
        // And of one nobody could have, whom the person guards is said too.
        assert_eq!(still_held_line("phone", &no_guarding()), None);
        let t = iface::GuardingReply {
            accepted: vec!["Lu".into(), "Mo".into()],
            named_in_change: vec!["Lu".into()],
            ..no_guarding()
        };
        assert_eq!(
            still_held_line("phone", &t).as_deref(),
            Some(
                "phone held what you need to guard Lu and Mo. If somebody ever gets into it, \
                 tell them, so they can make you their guardian again."
            )
        );
        assert_eq!(
            set_aside_line(3, "phone"),
            "3 things written with phone are set aside until you say they were yours."
        );
    }

    #[test]
    fn someone_who_named_this_person_in_a_change_is_said_so() {
        let lines = accepted_guarding(&["Bo".into(), "Cy".into()], &["Cy".into(), "Dee".into()]);
        assert_eq!(
            lines,
            [
                "You accepted guarding Bo. They have not chosen you yet.",
                "You accepted guarding Cy, and they named you in a change of their guardians, \
                 which waits for their guardians now to confirm it.",
                "You accepted guarding Dee, and they named you in a change of their guardians, \
                 which waits for their guardians now to confirm it.",
            ]
        );
    }

    #[test]
    fn hosting_is_read_and_said_each_way() {
        use crate::api::Value;
        let sees = "The host's devices see who leaves you envelopes, when, and how big, and \
                    whom you reach through them; never what anything says.";
        let v = named!({"can": ["Saint Joseph"], "devices": [
            {"name": "Saint Joseph", "outside": true, "sees": sees,
             "services": ["mailbox", "rendezvous", "relay"]}], "hosting": [
            {"accepted": true, "devices": ["Saint Joseph", "Den"], "ended": false,
             "envelopes": 256u64, "mine": true, "name": "Grandma",
             "relay_bytes": 50_000_000u64, "sees": sees, "waiting": 3u64,
             "who": Value::Hex("aa".into())},
            {"accepted": false, "devices": [], "ended": false, "envelopes": 100u64,
             "mine": false, "name": "Ben", "relay_bytes": 1_500_000_000u64, "sees": sees,
             "who": Value::Hex("bb".into())}]});
        let l: HostingList = api::from_value(v).unwrap();
        assert_eq!(l.cannot(), None);
        let g = l.hosts("aa").unwrap();
        assert_eq!(
            g.line(),
            "You keep Grandma's messages on Saint Joseph and Den."
        );
        assert_eq!(
            g.quota_line().as_deref(),
            Some("Up to 256 waiting messages, and 50 MB passed on a day.")
        );
        assert_eq!(
            g.waiting_line().as_deref(),
            Some("3 messages wait for Grandma on this device.")
        );
        assert_eq!(g.quota_or_default(), (256, 50));
        assert!(l.hosted_by("aa").is_none() && l.hosts("bb").is_none());
        // The list of people names them by the start of their id.
        let long = Hosting {
            who: format!("aa{}", "0".repeat(62)),
            ..g.clone()
        };
        assert!(long.is("aa00") && !long.is("ab") && !long.is(""));
        let b = l.hosted_by("bb").unwrap();
        assert_eq!(
            b.line(),
            "Ben offers to keep your messages while you're offline."
        );
        assert_eq!(
            b.quota_line().as_deref(),
            Some("Up to 100 waiting messages, and 1.5 GB passed on a day.")
        );
        assert_eq!(b.waiting_line(), None);
        assert_eq!(b.sees, sees);
        let accepted = Hosting {
            accepted: true,
            ..b.clone()
        };
        assert_eq!(
            accepted.line(),
            "Ben keeps your messages while you're offline."
        );
        let offered = Hosting {
            accepted: false,
            devices: vec!["Saint Joseph".into()],
            ..g.clone()
        };
        assert_eq!(
            offered.line(),
            "You offered to keep Grandma's messages on Saint Joseph. Waiting for an answer."
        );
        assert_eq!(host_end_title(g), "Stop keeping Grandma's messages?");
        assert_eq!(host_end_title(b), "Stop Ben keeping your messages?");
    }

    #[test]
    fn none_can_host_says_why_as_the_service_does() {
        let why = "None of your devices can be reached from outside its network now. At home, \
                   say this is your network, so that your router can open a port, or set up a host.";
        let l: HostingList =
            api::from_value(named!({"can": [], "hosting": [], "why_not": why})).unwrap();
        assert_eq!(l.cannot().as_deref(), Some(why));
        // One that gives no reason still says none can.
        let bare = HostingList::default();
        assert!(bare.cannot().unwrap().starts_with("None of your devices"));
        assert_eq!(host_button("Grandma"), "Offer to keep Grandma's messages…");
        assert_eq!(
            host_tells("Grandma"),
            "Grandma's network will learn where these devices are: Grandma's trusted \
             contacts, and the people in any group or space where Grandma says yes to it."
        );
        assert_eq!(
            can_host_line(&["Den".into()]),
            "Den can keep messages for others now."
        );
        assert_eq!(
            can_host_line(&["Den".into(), "Hall".into()]),
            "Den and Hall can keep messages for others now."
        );
    }

    #[test]
    fn each_device_says_what_it_can_give() {
        let sees = "It keeps no mail for you, and introduces and relays you only among those \
                    in touch with it.";
        let v = named!({"can": ["Saint Joseph", "Den"], "devices": [
            {"name": "Saint Joseph", "outside": true, "sees": "It keeps a mailbox for you.",
             "services": ["mailbox", "rendezvous", "relay"]},
            {"name": "Den", "outside": false, "sees": sees,
             "services": ["rendezvous", "relay"]}],
            "hosting": [{"accepted": true, "devices": ["Den"], "mine": true, "name": "Grandma",
                         "serving": [{"name": "Den", "outside": false, "sees": sees,
                                      "services": ["rendezvous", "relay"]}]}]});
        let l: HostingList = api::from_value(v).unwrap();
        assert_eq!(l.cannot(), None);
        let [out, den] = &l.devices[..] else {
            panic!("{:?}", l.devices)
        };
        assert_eq!(out.reach_line(), "Reachable from outside");
        assert_eq!(
            out.services_line().as_deref(),
            Some("Gives a mailbox, introductions and relay.")
        );
        assert_eq!(den.reach_line(), "Only through its own sessions");
        assert_eq!(
            den.services_line().as_deref(),
            Some("Gives introductions and relay.")
        );
        assert_eq!(den.sees, sees);
        let g = &l.hosting[0];
        assert_eq!(
            g.serving.iter().map(Hostable::line).collect::<Vec<_>>(),
            ["Den: only through its own sessions; gives introductions and relay."]
        );
        let bare = Hostable {
            name: "Hall".into(),
            ..Hostable::default()
        };
        assert_eq!(bare.line(), "Hall: only through its own sessions.");
        // Greyed only where no device can give anything: `can` alone does
        // not count.
        let none: HostingList =
            api::from_value(named!({"can": ["Den"], "devices": [], "why_not": "None."})).unwrap();
        assert_eq!(none.cannot().as_deref(), Some("None."));
        assert_eq!(
            host_offered_sees("Grandma", sees),
            format!("Grandma is told: {sees}")
        );
    }

    #[test]
    fn hosting_requests_go_by_the_table() {
        let who = api::id(&"ab".repeat(32));
        let offer = named!({"cmd": "host-offer", "who": who.clone(), "devices": ["Den"],
                            "envelopes": 300u64, "relay_mb": 50u64});
        for req in [
            offer,
            named!({"cmd": "host-accept", "who": who.clone()}),
            named!({"cmd": "host-end", "who": who}),
            named!({"cmd": "hosting"}),
        ] {
            let (spec, _) = api::encode_request(&req).unwrap();
            assert_eq!(Some(spec.name), req["cmd"].as_str());
        }
    }

    fn hosting(who: &str, mine: bool, accepted: bool, services: &[&str]) -> Hosting {
        Hosting {
            who: who.to_owned(),
            name: if mine { "Grandma" } else { "Daniel" }.to_owned(),
            mine,
            accepted,
            serving: vec![Hostable {
                name: "Den".into(),
                services: services.iter().map(|s| s.to_string()).collect(),
                ..Default::default()
            }],
            ..Default::default()
        }
    }

    fn listing(h: Vec<Hosting>) -> HostingList {
        HostingList {
            hosting: h,
            ..Default::default()
        }
    }

    /// D328: a yes by hand in a space names the devices of contacts that
    /// keep the person's messages, and the window says whose they are.
    #[test]
    fn a_yes_by_hand_says_whose_devices_it_names() {
        let who = "ab".repeat(32);
        let none = listing(vec![
            hosting(&who, false, false, &["mailbox"]),
            hosting(&who, true, true, &["mailbox"]),
            hosting(&who, false, true, &["relay"]),
        ]);
        assert!(
            none.named_with_mine().is_empty(),
            "offered only, the person's own hosting, or no mailbox: nothing named"
        );
        assert_eq!(friends_named_line(&[], "Club"), None);
        let one = listing(vec![hosting(&who, false, true, &["mailbox", "relay"])]);
        let named = one.named_with_mine();
        assert_eq!(named, [("Daniel".to_owned(), 1)]);
        assert_eq!(
            friends_named_line(&named, "Club").as_deref(),
            Some(
                "Sharing also names Daniel's device that keeps your messages: the people in \
                 Club will see where it is."
            )
        );
        let mut two = hosting(&who, false, true, &["mailbox"]);
        two.serving.push(Hostable {
            name: "1a2b3c4d".into(),
            services: vec!["mailbox".into()],
            ..Default::default()
        });
        let mut ended = hosting(&who, false, true, &["mailbox"]);
        ended.ended = true;
        let named = listing(vec![two, ended]).named_with_mine();
        assert_eq!(
            friends_named_line(&named, "Deck").as_deref(),
            Some(
                "Sharing also names Daniel's devices that keep your messages: the people in \
                 Deck will see where they are."
            )
        );
        let mut ana = hosting(&who, false, true, &["mailbox"]);
        ana.name = "Ana".into();
        assert_eq!(
            friends_named_line(
                &listing(vec![one.hosting[0].clone(), ana]).named_with_mine(),
                "Deck"
            )
            .as_deref(),
            Some(
                "Sharing also names Daniel's and Ana's devices that keep your messages: the \
                 people in Deck will see where they are."
            )
        );
    }

    #[test]
    fn an_offer_to_this_person_is_a_card_that_follows_it() {
        let who = "ab".repeat(32);
        let offered = listing(vec![hosting(&who, false, false, &["mailbox", "relay"])]);
        let (cards, new) = fold_host_cards(&[], &offered, 1000);
        assert_eq!(new.len(), 1, "a new offer is told of");
        assert_eq!(cards[0].at, 1000);
        assert!(cards[0].asks());
        assert_eq!(
            cards[0].line(),
            "Daniel offers to keep your messages while you're offline."
        );
        assert_eq!(
            host_offer_told("Daniel", true),
            "Daniel offers to keep your messages"
        );
        // Seen again: no news, and the card keeps its place.
        let (again, new) = fold_host_cards(&cards, &offered, 5000);
        assert!(new.is_empty());
        assert_eq!(again[0].at, 1000);
        // Accepted, on whichever device: no buttons.
        let accepted = listing(vec![hosting(&who, false, true, &["mailbox"])]);
        let (cards, _) = fold_host_cards(&again, &accepted, 6000);
        assert_eq!(cards[0].line(), "✓ Daniel keeps your messages");
        assert!(!cards[0].asks());
        // Gone once accepted: it ended.
        let (cards, _) = fold_host_cards(&cards, &listing(vec![]), 7000);
        assert_eq!(cards[0].line(), "Daniel no longer keeps your messages");
        // Offered again: a card of its own, from then.
        let (cards, new) = fold_host_cards(&cards, &offered, 8000);
        assert_eq!((cards.len(), new.len()), (2, 1));
        let of = host_cards_of(&cards, &who[..16]);
        assert_eq!(of.iter().map(|c| c.at).collect::<Vec<_>>(), [1000, 8000]);
    }

    #[test]
    fn a_declined_offer_says_so_on_each_side() {
        let who = "cd".repeat(32);
        let to_me = listing(vec![hosting(&who, false, false, &["mailbox"])]);
        let (mut cards, _) = fold_host_cards(&[], &to_me, 1);
        cards[0].ended_here = true;
        let (cards, _) = fold_host_cards(&cards, &listing(vec![]), 2);
        assert_eq!(cards[0].line(), "You declined Daniel's offer");
        // Declined elsewhere, or taken back by the host: it ended.
        let (cards, _) = fold_host_cards(&[], &to_me, 1);
        let (cards, _) = fold_host_cards(&cards, &listing(vec![]), 2);
        assert_eq!(cards[0].line(), "Daniel's offer ended");
        // The host's side.
        let mine = listing(vec![hosting(&who, true, false, &["mailbox"])]);
        let (cards, new) = fold_host_cards(&[], &mine, 1);
        assert!(new.is_empty(), "one's own offer is not news");
        assert_eq!(cards[0].line(), "You offered to keep Grandma's messages");
        assert!(!cards[0].asks());
        let (gone, _) = fold_host_cards(&cards, &listing(vec![]), 2);
        assert_eq!(gone[0].line(), "Grandma declined");
        let (yes, _) = fold_host_cards(
            &cards,
            &listing(vec![hosting(&who, true, true, &["mailbox"])]),
            2,
        );
        assert_eq!(yes[0].line(), "Grandma accepted");
        let mut taken_back = cards.clone();
        taken_back[0].ended_here = true;
        let (gone, _) = fold_host_cards(&taken_back, &listing(vec![]), 2);
        assert_eq!(gone[0].line(), "Your offer to Grandma ended");
    }

    #[test]
    fn devices_with_no_mailbox_keep_no_mail() {
        let who = "ef".repeat(32);
        let (cards, _) = fold_host_cards(
            &[],
            &listing(vec![hosting(&who, false, false, &["rendezvous", "relay"])]),
            1,
        );
        assert_eq!(
            cards[0].line(),
            "Daniel offers to pass your messages on while you're offline."
        );
        assert_eq!(
            host_offer_told("Daniel", false),
            "Daniel offers to pass your messages on"
        );
    }

    #[test]
    fn the_service_places_and_times_each_card() {
        let me = "aa".repeat(32);
        let who = "cd".repeat(32);
        let older = HostingList::default();
        assert!(
            cards_from_service(&older, &me).is_none(),
            "an older service gives no times"
        );
        let h = |accepted: bool, ended: bool, declined: bool, after: Option<&str>| Hosting {
            who: who.clone(),
            name: "Daniel".into(),
            accepted,
            ended,
            declined,
            offered_at: Some(1000),
            accepted_at: accepted.then_some(2000),
            ended_at: ended.then_some(3000),
            ended_by: ended.then(|| me.clone()),
            after: after.map(str::to_owned),
            ..Default::default()
        };
        let mut list = HostingList {
            hosting: vec![
                h(true, true, false, Some(&crate::records::test::id(1, 16))),
                h(false, true, true, None),
                h(false, false, false, Some(&crate::records::test::id(2, 16))),
            ],
            ..Default::default()
        };
        for (i, h) in list.hosting.iter_mut().enumerate() {
            h.offered_at = Some(1000 + i as u64);
        }
        let cards = cards_from_service(&list, &me).unwrap();
        assert_eq!(cards[0].state, CardState::Ended);
        assert!(cards[0].ended_here && cards[0].was_accepted);
        assert_eq!(cards[0].line(), "You stopped Daniel keeping your messages");
        assert_eq!(cards[0].state_at, Some(3000));
        assert_eq!(cards[1].state, CardState::Declined);
        assert!(cards[2].asks());
        let of: Vec<&HostCard> = cards.iter().collect();
        assert!(!card_live(&of, 0) && !card_live(&of, 1) && card_live(&of, 2));
        let said: Vec<Message> = [0u8, 1, 2]
            .iter()
            .map(|i| Message {
                id: [*i; 16],
                time: Some(5),
                ..crate::records::test::message()
            })
            .collect();
        assert_eq!(card_place_of(&said, &cards[0]), 2);
        assert_eq!(card_place_of(&said, &cards[1]), 0);
        assert_eq!(card_place_of(&said, &cards[2]), 3);
        assert_eq!(new_offers(&cards[..2], &cards).len(), 1);
        assert!(new_offers(&cards, &cards).is_empty());
    }

    #[test]
    fn a_card_goes_where_it_came_and_is_kept() {
        let said: Vec<Message> = [10u64, 20, 30]
            .iter()
            .map(|t| Message {
                id: [*t as u8; 16],
                time: Some(*t),
                ..crate::records::test::message()
            })
            .collect();
        assert_eq!(card_place(&said, 5), 0);
        assert_eq!(card_place(&said, 25), 2);
        assert_eq!(card_place(&said, 99), 3);
        let who = "ab".repeat(32);
        let (cards, _) = fold_host_cards(&[], &listing(vec![hosting(&who, false, false, &[])]), 7);
        assert_eq!(read_host_cards(&write_host_cards(&cards)), cards);
        assert!(read_host_cards("not json").is_empty());
    }

    #[test]
    fn quotas_typed_are_whole_numbers_above_nothing() {
        assert_eq!(quota_typed(" 300 "), Some(300));
        assert_eq!(quota_typed("0"), None);
        assert_eq!(quota_typed("-4"), None);
        assert_eq!(quota_typed("2.5"), None);
        assert_eq!(quota_typed(""), None);
    }

    #[test]
    fn whether_a_contact_can_be_reached_now_is_said_plainly() {
        let device =
            |online: bool, route: Option<&'static str>, neighbour: bool| iface::SessionDevice {
                route: route.map(Into::into),
                ..iface::new!(iface::SessionDevice {
                    kept_in_touch: false,
                    key: [1; 8],
                    online,
                    neighbour
                })
            };
        let path = |seen: Option<u64>, checking: bool| iface::KnownPath {
            confirmed_s_ago: seen,
            ..iface::new!(iface::KnownPath {
                addr: "203.0.113.9:7171".into(),
                checking,
                misses: 0,
                next_check_s: 0,
                probes: 0,
                wait_s: 0
            })
        };
        let away = |p| iface::SessionDevice {
            path: Some(p),
            ..device(false, None, false)
        };
        let direct = [device(true, Some("direct"), true)];
        assert_eq!(reach_now_line(&direct, false), "Reachable now");
        assert_eq!(
            neighbour_line(&direct, "Ana").as_deref(),
            Some("This device keeps in touch with Ana's, so that news reaches you both.")
        );
        let relayed = [device(true, Some("relay"), false)];
        assert_eq!(
            reach_now_line(&relayed, false),
            "Reachable now, through an always-on device"
        );
        assert_eq!(neighbour_line(&relayed, "Ana"), None);
        let looking = [away(path(Some(300), false))];
        assert_eq!(
            reach_now_line(&looking, true),
            "Looking for them now, last seen 5 minutes ago"
        );
        let seen = [away(path(Some(7200), false)), away(path(Some(30), false))];
        assert_eq!(reach_now_line(&seen, false), "Last seen just now");
        let checking = [away(path(None, true))];
        assert_eq!(reach_now_line(&checking, false), "Looking for them now");
        assert_eq!(
            reach_now_line(&[device(false, None, false)], false),
            "Not reachable now"
        );
        assert_eq!(reach_now_line(&[], false), "Not reached yet");
    }

    fn member(id: u8, name: &str, role: &str) -> iface::Member {
        iface::Member {
            role: role.to_owned().into(),
            contact: true,
            ..named_member(id, name)
        }
    }

    fn me() -> iface::Member {
        iface::Member {
            role: "owner".into(),
            you: true,
            ..named_member(0, "You")
        }
    }

    fn call_group(id: u8, at: Option<u64>) -> Conversation {
        Conversation {
            id: ChatId::Group([id; 32]).key(),
            group: Some([id; 32]),
            name: format!("{id:02x}"),
            for_call: true,
            last_call: at.map(|at| CallEnded {
                how: "over".into(),
                at: Some(at),
                ..CallEnded::default()
            }),
            ..Conversation::default()
        }
    }

    #[test]
    fn a_call_group_is_named_by_what_its_people_suggest_the_persons_own_first() {
        let n = |v: &[&str]| call_group_name(&v.iter().map(|s| s.to_string()).collect::<Vec<_>>());
        assert_eq!(n(&["Ana", "Bo", "Cy"]), "Ana, Bo, Cy");
        assert_eq!(n(&["Ana", "Bo", "Cy", "Dee"]), "Ana, Bo, Cy, Dee");
        assert_eq!(
            n(&["Ana", "Bo", "Cy", "Dee", "Eve"]),
            "Ana, Bo, Cy and 2 others"
        );
    }

    #[test]
    fn a_call_group_is_shown_by_its_other_people_as_this_person_names_them() {
        let s = |v: &[&str]| call_group_shown(&v.iter().map(|s| s.to_string()).collect::<Vec<_>>());
        assert_eq!(s(&["Bo", "Cy"]).as_deref(), Some("Bo, Cy"));
        assert_eq!(s(&["Bo", "Cy", "Dee"]).as_deref(), Some("Bo, Cy, Dee"));
        assert_eq!(
            s(&["Bo", "Cy", "Dee", "Eve"]).as_deref(),
            Some("Bo, Cy and 2 others")
        );
        assert_eq!(s(&[]), None);
        let mut left = member(3, "Dee", "member");
        left.left = true;
        let ms = vec![
            me(),
            member(1, "Bo", "admin"),
            member(2, "Cy", "member"),
            left,
        ];
        assert_eq!(others_in(&ms), vec!["Bo".to_owned(), "Cy".to_owned()]);
    }

    #[test]
    fn the_call_group_of_exactly_these_people_is_found() {
        let ms = vec![me(), member(1, "Bo", "member"), member(2, "Cy", "member")];
        let mut left = ms.clone();
        left[0].left = true;
        let mut bigger = ms.clone();
        bigger.push(member(3, "Dee", "member"));
        let mut gone_dee = bigger.clone();
        gone_dee[3].left = true;
        let mut ordinary = call_group(0xaa, None);
        ordinary.for_call = false;
        let mut ended = call_group(0xee, None);
        ended.ended = Some("gone".into());
        let groups = vec![
            (ordinary, ms.clone()),
            (ended, ms.clone()),
            (call_group(0xbb, None), left),
            (call_group(0xcc, None), bigger),
            (call_group(0xdd, None), gone_dee),
        ];
        let want = |v: &[u8]| v.iter().map(|b| [*b; 8]).collect::<Vec<_>>();
        // A kept group, one ended, one this person left and one with Dee
        // still in it are not it; the one Dee left is.
        assert_eq!(find_call_group(&groups, &want(&[2, 1])), Some([0xdd; 32]));
        assert_eq!(find_call_group(&groups, &want(&[1])), None);
        assert_eq!(
            find_call_group(&groups, &want(&[1, 2, 3])),
            Some([0xcc; 32])
        );
    }

    #[test]
    fn calls_are_listed_the_most_recent_first_and_those_with_none_last() {
        let mut kept = call_group(0x99, Some(9));
        kept.for_call = false;
        let groups = vec![
            call_group(0xaa, None),
            call_group(0xbb, Some(5)),
            kept,
            call_group(0xcc, Some(7)),
        ];
        let offers = vec![
            Offer {
                group: [0x00; 32],
                for_call: true,
                last_call: Some(CallEnded {
                    how: "missed".into(),
                    at: Some(6),
                    ..CallEnded::default()
                }),
                ..Offer::default()
            },
            Offer {
                group: [0x11; 32],
                ..Offer::default()
            },
        ];
        let order: Vec<u8> = calls_listed(&groups, &offers)
            .iter()
            .map(|i| match i {
                CallItem::Group(c) => c.group.unwrap()[0],
                CallItem::Offer(o) => o.group[0],
            })
            .collect();
        assert_eq!(order, [0xcc, 0x00, 0xbb, 0xaa]);
    }

    #[test]
    fn a_call_row_says_how_its_last_call_ended() {
        let now = glib::DateTime::now_local().unwrap();
        let ended = |how: &str| CallEnded {
            how: how.into(),
            at: None,
            ..CallEnded::default()
        };
        assert_eq!(call_row_line(Some(&ended("missed")), &now), "Missed");
        assert_eq!(
            call_row_line(Some(&ended("they_declined")), &now),
            "They declined"
        );
        assert_eq!(call_row_line(Some(&ended("over")), &now), "Ended");
        assert_eq!(call_row_line(None, &now), "No calls on this device");
        let at = (now.to_unix() as u64) * 1000;
        let line = call_row_line(
            Some(&CallEnded {
                how: "declined".into(),
                at: Some(at),
                ..CallEnded::default()
            }),
            &now,
        );
        assert!(line.starts_with("Declined · "), "{line}");
        let mut o = Offer {
            from: "Ana".into(),
            for_call: true,
            ..Offer::default()
        };
        assert_eq!(offered_call_line(&o, "Bo, Cy"), "Ana added you to Bo, Cy.");
        o.last_call = Some(ended("missed"));
        assert_eq!(
            offered_call_line(&o, "Bo, Cy"),
            "Missed group call from Ana"
        );
    }

    #[test]
    fn a_ring_in_a_group_says_who_calls_who_else_is_in_it_and_who_looks_after_it() {
        let ms = vec![
            me(),
            member(1, "Ana", "owner"),
            member(2, "Bo", "admin"),
            member(3, "Cy", "member"),
        ];
        // A member as `call` names one.
        let named = |b: u8, name: &str, you: bool| iface::Member {
            you,
            contact: !you,
            ..crate::records::test::member([b; 8], name)
        };
        let ringing = |caller, admins| iface::Call {
            state: "ringing".into(),
            group: Some([0xff; 32]),
            caller,
            admins: Some(admins),
            ..crate::records::test::call()
        };
        let call = iface::Call {
            name: "Ana, Bo, Cy, You".into(),
            for_call: Some(true),
            ..ringing(
                Some(named(1, "Ana", false)),
                vec![named(1, "Ana", false), named(2, "Bo", false)],
            )
        };
        assert_eq!(ring_caller(&call).as_deref(), Some("Ana"));
        let r = group_ring(&call, &ms);
        assert_eq!(r.with, "Group call with Bo and Cy");
        // Who looks after it is said even where that is the caller.
        assert_eq!(r.admins.as_deref(), Some("Looked after by Ana and Bo"));
        assert_eq!(r.joins, None);
        assert_eq!(r.ask, None);
        assert!(!ring_asks(&call));
        // No caller given: the heading is the group, and everyone else is
        // in the line.
        let passed_on = ringing(None, vec![named(1, "Ana", false)]);
        assert_eq!(ring_caller(&passed_on), None);
        let r = group_ring(&passed_on, &ms);
        assert_eq!(r.with, "Group call with Ana, Bo and Cy");
        // Nobody but the caller and this person: just "Group call".
        let two = vec![me(), member(1, "Ana", "owner")];
        assert_eq!(group_ring(&call, &two).with, "Group call");
        // Only offered: answering joins, and the question is asked there.
        let reach = iface::new!(iface::GroupReach {
            added: Vec::new(),
            ask: true,
            said_no: false,
            set: false,
            shared: false,
            waiting: false,
            what: vec!["203.0.113.5:7000".into()],
            who: vec!["Cy".into()]
        });
        let offered = iface::Call {
            joins: Some(true),
            reach: Some(reach),
            ..ringing(
                Some(named(1, "Ana", false)),
                vec![named(1, "Ana", false), named(0, "You", true)],
            )
        };
        let r = group_ring(&offered, &ms);
        assert_eq!(
            r.joins.as_deref(),
            Some("Answering adds you to this group.")
        );
        assert_eq!(r.admins.as_deref(), Some("Looked after by Ana and you"));
        assert!(r
            .ask
            .as_deref()
            .unwrap()
            .starts_with("You have not connected with Cy."));
        assert!(ring_asks(&offered));
        assert_eq!(r.lines().len(), 4);
    }

    #[test]
    fn only_the_owner_and_admins_add_people_or_make_admins() {
        assert!(may_add_people("owner"));
        assert!(may_add_people("admin"));
        assert!(!may_add_people("member"));
        assert!(!may_add_people("reader"));
        assert!(!may_add_people(""));
        assert_eq!(
            who_adds_line(&["Ana".to_owned(), "Bo".to_owned()]),
            "Only Ana and Bo can add people."
        );
        assert!(may_make_admin("owner", "member", false));
        assert!(may_make_admin("admin", "reader", false));
        assert!(!may_make_admin("admin", "admin", false));
        assert!(!may_make_admin("owner", "owner", false));
        assert!(!may_make_admin("member", "member", false));
        assert!(!may_make_admin("owner", "member", true));
        assert_eq!(role_label("owner"), Some("Owner"));
        assert_eq!(role_label("admin"), Some("Admin"));
        assert_eq!(role_label("member"), None);
    }

    #[test]
    fn a_group_call_has_one_button_to_its_people_and_a_call_between_two_add_people() {
        assert_eq!(
            call_people_button(true),
            ("Who is in it", "Who", "system-users-symbolic")
        );
        assert_eq!(
            call_people_button(false),
            ("Add people", "Add", "list-add-symbolic")
        );
        assert_eq!(on_call(true, true), OnCall::On);
        assert_eq!(on_call(true, false), OnCall::On);
        assert_eq!(on_call(false, true), OnCall::Ring);
        assert_eq!(on_call(false, false), OnCall::Nothing);
        assert_eq!(member_line("Bo", "owner"), "Bo · Owner");
        assert_eq!(member_line("Cy", "admin"), "Cy · Admin");
        assert_eq!(member_line("Dee", "reader"), "Dee · Reader");
        assert_eq!(member_line("Eve", "member"), "Eve");
        assert_eq!(
            who_adds_line(&["Ana".to_owned()]),
            "Only Ana can add people."
        );
    }

    #[test]
    fn what_is_said_before_a_call_widens_or_people_are_added() {
        assert_eq!(
            widen_says("Bo", &["Cy".to_owned(), "Dee".to_owned()]),
            "A group call with Bo, Cy and Dee is started, and this call ends. Everyone, Bo \
             included, is rung and joins by answering."
        );
        assert_eq!(
            add_to_call_says(&["Dee".to_owned()], "Bo, Cy"),
            "Dee will see Bo, Cy's whole history: its messages and files, current and deleted. \
             They are rung into this call."
        );
        assert_eq!(
            leaving_call_group_line(true, false).as_deref(),
            Some("Its messages go with it, on all your devices.")
        );
        assert_eq!(leaving_call_group_line(false, false), None);
    }

    #[test]
    fn a_call_group_is_named_by_what_people_suggest_never_by_a_petname() {
        let mut c = Conversation {
            name: "Mum".into(),
            suggested: Some("Ana".into()),
            own: Some(true),
            ..Conversation::default()
        };
        assert_eq!(suggested_name(&c), "Ana");
        c.suggested = None;
        assert_eq!(suggested_name(&c), "Someone");
        c.own = Some(false);
        c.name = "Ana B".into();
        assert_eq!(suggested_name(&c), "Ana B");
    }

    /// Node a715ea0 (D282, gtk2-6's rows): D257's sentence names the
    /// contact as this person calls them; a lost device's change that fell
    /// is said so by the service's word alone.
    #[test]
    fn what_node_a715ea0_says_is_read() {
        let mut i = iface::new!(iface::Introduction {
            from: "Carol".into(),
            id: [1; 16],
            kind: "meet".into(),
            name: "Ana".into()
        });
        i.contact = Some(true);
        i.contact_name = Some("Mum".into());
        i.contact_own = Some(true);
        assert_eq!(
            reintroduction_line(&i).as_deref(),
            Some("Carol says Ana wants to reach you again. This is your contact Mum.")
        );
        i.contact_own = Some(false);
        assert_eq!(
            reintroduction_line(&i).as_deref(),
            Some("Carol says Ana wants to reach you again. This is your contact “Mum”.")
        );
        let typed = iface::GroupChange {
            device: Some("phone".into()),
            lost: Some(true),
            taken_out: vec!["Cy".into()],
            ..iface::new!(iface::GroupChange {
                roles: Vec::new(),
                taken_out: Vec::new()
            })
        };
        let g = Conversation {
            name: "Garden club".into(),
            did_not_stand: vec![[0xc1; 32]],
            did_not_stand_changes: vec![(&typed).into()],
            ..Conversation::default()
        };
        assert_eq!(
            g.did_not_stand_lines(&|_| false),
            ["Your lost phone removed Cy from Garden club. That was undone."]
        );
    }

    /// D206, D225: a suite in Details, the move offered only where a suite
    /// replaces it and the person may move it, asked first; and where a
    /// moved conversation's parts meet, a divider with the suite it moved
    /// to and the earlier part's cut.
    #[test]
    fn suites_and_the_parts_of_a_moved_conversation_are_said() {
        assert_eq!(
            suite_words(2),
            (
                "Suite 2".to_owned(),
                Some("Signed in a way that holds against quantum computers too.")
            )
        );
        assert_eq!(suite_words(7), ("Suite 7".to_owned(), None));
        // Offered only where the service says a move goes (D290): never
        // from the window's own reading of the suites or the role.
        let bo = Conversation {
            name: "Bo".into(),
            chat: ChatId::Person([9; 8]),
            suite: Some(1),
            ..Conversation::default()
        };
        assert_eq!(move_offered(&bo), None, "suite 1, but no move_to");
        let bo = Conversation {
            move_to: Some(2),
            ..bo
        };
        assert_eq!(move_offered(&bo), Some(2));
        let owned = Conversation {
            name: "Choir".into(),
            chat: ChatId::Group([7; 32]),
            group: Some([7; 32]),
            suite: Some(1),
            role: Some("admin".into()),
            move_to: Some(2),
            ..Conversation::default()
        };
        assert_eq!(move_offered(&owned), Some(2), "as the service says");
        let (title, body, yes) = move_question(&bo, 2);
        assert_eq!(title, "Move Bo to suite 2?");
        assert!(
            body.starts_with("Your conversation with Bo moves to suite 2."),
            "{body}"
        );
        assert_eq!(yes, "Move");
        assert!(move_question(&owned, 2)
            .1
            .contains("Everyone in it moves with it"));
        assert_eq!(
            moved_line(&bo, 2, Some(false)),
            "Moved to suite 2. It is told to Bo once your devices can reach theirs."
        );
        assert_eq!(moved_line(&owned, 2, None), "Choir moved to suite 2.");

        let now = glib::DateTime::now_local().unwrap();
        let cut = now.add_minutes(-5).unwrap().to_unix() as u64 * 1000;
        let part =
            |space: u8, suite: u64, first: Option<u8>, cut: Option<u64>| iface::ConversationPart {
                space: [space; 32],
                suite: Some(suite),
                first: first.map(|f| [f; 16]),
                cut,
            };
        // Never moved: no divider.
        assert!(part_dividers(&[part(1, 1, Some(1), None)], &now).is_empty());
        // Moved once: above the first message of the new part.
        let once = part_dividers(
            &[part(1, 1, Some(1), Some(cut)), part(2, 2, Some(5), None)],
            &now,
        );
        assert_eq!(once.len(), 1);
        assert_eq!(once[0].before, Some([5; 16]));
        assert_eq!(
            once[0].title,
            "Moved from suite 1 to suite 2. Signed in a way that holds against quantum \
             computers too."
        );
        let said = once[0].cut.as_deref().unwrap();
        assert!(
            said.starts_with("Anything that reached the conversation above after "),
            "{said}"
        );
        assert!(said.ends_with(" is not shown."), "{said}");
        // Nothing said in the new part yet: after the last message.
        let none_yet = part_dividers(&[part(1, 1, Some(1), None), part(2, 2, None, None)], &now);
        assert_eq!(none_yet[0].before, None);
        assert_eq!(none_yet[0].cut, None);
        // Moved twice, nothing said between: both above the same message.
        let twice = part_dividers(
            &[
                part(1, 1, Some(1), Some(cut)),
                part(2, 2, None, Some(cut)),
                part(3, 3, Some(8), None),
            ],
            &now,
        );
        assert_eq!(
            twice.iter().map(|d| d.before).collect::<Vec<_>>(),
            [Some([8; 16]); 2]
        );
        assert_eq!(twice[1].title, "Moved from suite 2 to suite 3.");
    }

    /// Piece 8: Storage names the person's own spaces by their kind, the
    /// journal among them (D235); any other as the service names it.
    #[test]
    fn storage_names_the_journal_by_its_kind() {
        let u = |name: &str| SpaceUsage {
            space: [0xab; 32],
            name: name.into(),
            ..SpaceUsage::default()
        };
        assert_eq!(storage_name(&u(""), Some("journal")), "Your journal");
        assert_eq!(storage_name(&u("account"), None), "Your account");
        assert_eq!(storage_name(&u(""), Some("account")), "Your account");
        assert_eq!(storage_name(&u("files"), Some("files")), "Your files");
        assert_eq!(storage_name(&u("Choir"), Some("other")), "Choir");
        assert_eq!(storage_name(&u(" "), Some("other")), "A space (abababab)");
        // The kind `space-usage` gives (D291) is the one Storage goes by.
        let mine = SpaceUsage {
            kind: Some("journal".into()),
            ..u("")
        };
        assert_eq!(usage_kind(&mine, Some("other")), Some("journal"));
        assert_eq!(usage_kind(&u(""), Some("files")), Some("files"));
        assert_eq!(usage_kind(&u(""), None), None);
        assert!(STARTS_AT_BOOT_WHY.contains("secrets"));
    }

    /// D292, D298: a recovery of this person's that their guardians
    /// endorsed and that is not in effect is shown, in identity.md's words,
    /// with Object until they have; one not yet endorsed by enough, or in
    /// effect, is not (the guardians page says those).
    #[test]
    fn a_recovery_under_way_is_shown_with_object_until_in_effect() {
        let r = |pending: Option<bool>, in_effect: bool, objected: bool| iface::RecoveryShown {
            pending,
            ..iface::new!(iface::RecoveryShown {
                confirmed: 1,
                endorsed: 2,
                fingerprint: "oak river".into(),
                in_effect: in_effect,
                objected: objected
            })
        };
        let of = |rs: Vec<iface::RecoveryShown>| {
            recovery_alerts(
                &iface::GuardiansReply {
                    recoveries: rs,
                    ..no_guardians()
                },
                0,
                true,
            )
        };
        let a = of(vec![r(Some(true), false, false)]);
        assert_eq!(a.len(), 1);
        assert_eq!(
            a[0].lines[0],
            "A recovery of you is under way. If this isn't you, object."
        );
        assert_eq!(
            a[0].lines[1],
            "Someone asked your guardians to recover who you are, on a new device that shows \
             “oak river”: 2 of them agreed, 1 confirmed."
        );
        assert_eq!(a[0].object.as_deref(), Some("oak river"));
        assert_eq!(OBJECT, "Object");
        // Objected: still shown, without Object.
        let a = of(vec![r(Some(true), false, true)]);
        assert_eq!(a[0].object, None);
        assert_eq!(a[0].lines.last().map(String::as_str), Some(OBJECTED));
        // Not endorsed by enough, in effect, or a service that does not say.
        assert!(of(vec![r(None, false, false)]).is_empty());
        assert!(of(vec![r(Some(false), false, false)]).is_empty());
        assert!(of(vec![r(Some(true), true, false)]).is_empty());
        assert!(of(Vec::new()).is_empty());
    }

    /// D293, D298: the owner asks a member, any but themselves, the owner,
    /// one gone or frozen, and takes the ask back; the member is shown
    /// spaces.md's words; the owner sees whom they asked, by id.
    #[test]
    fn a_group_is_handed_on_to_a_member_who_agrees() {
        let bo = member(2, "Bo", "admin");
        let cy = member(3, "Cy", "reader");
        assert!(may_hand_on("owner", &bo) && may_hand_on("owner", &cy));
        assert!(!may_hand_on("admin", &cy), "only the owner");
        assert!(!may_hand_on("owner", &me()), "not themselves");
        assert!(!may_hand_on("owner", &member(4, "Al", "owner")));
        let left = iface::Member {
            left: true,
            ..bo.clone()
        };
        assert!(!may_hand_on("owner", &left));
        let frozen = iface::Member {
            frozen: Some(true),
            ..bo.clone()
        };
        assert!(!may_hand_on("owner", &frozen));
        assert_eq!(
            hand_on_title("Bo", "Garden club"),
            "Hand Garden club on to Bo?"
        );
        assert!(hand_on_says("Bo", "Garden club").contains("Everyone in Garden club can see"));
        assert_eq!(
            hand_on_asked_line("Bo", "Garden club", true),
            "Asked Bo to take Garden club on."
        );
        assert_eq!(
            take_on_says("Ana", "Garden club"),
            "Ana wants to hand Garden club to you. You would look after it. Take it on?"
        );
        assert_eq!(asked_take_on_line("Ben"), "Ben hasn't taken it on yet.");
        let g = Conversation::from(&iface::Group {
            role: Some("owner".into()),
            asked_take_on: Some(vec!["Bo".into()]),
            asked_take_on_ids: Some(vec![[2; 8]]),
            take_on: Some("Ana".into()),
            ..group_record("Garden club")
        });
        assert_eq!(asked_take_on(&g), vec![("Bo".to_owned(), [2; 8])]);
        assert!(was_asked_take_on(&g, &[2; 8]) && !was_asked_take_on(&g, &[3; 8]));
        assert_eq!(g.take_on.as_deref(), Some("Ana"));
    }

    /// D294, D295: a fresh start says deleted things are left behind;
    /// whom a move left out is offered again by id; what a successor
    /// carried of a removed device's is said with the removal, its
    /// messages offered for deletion.
    #[test]
    fn a_fresh_start_and_what_a_move_left_or_carried_are_said() {
        assert_eq!(start_fresh_title("Garden club"), "Start Garden club fresh?");
        let says = start_fresh_says("Garden club");
        assert!(says.contains("deleted are left behind") && says.contains("same roles"));
        assert_eq!(not_added_line(&[], "Garden club"), None);
        assert_eq!(
            not_added_line(&["Dee".into()], "Garden club").as_deref(),
            Some(
                "You added Dee to Garden club just as it moved on, so they aren't in it now. \
                 Add them again, or leave them out."
            )
        );
        let g = Conversation::from(&iface::Group {
            not_added: Some(vec!["Dee".into(), "Eve".into()]),
            not_added_ids: Some(vec![[4; 8], [5; 8]]),
            ..group_record("Garden club")
        });
        assert_eq!(
            not_added(&g),
            vec![("Dee".to_owned(), [4; 8]), ("Eve".to_owned(), [5; 8])]
        );
        assert_eq!(add_again("Dee"), "Add Dee again");
        let work = |messages: usize, other: u64| iface::CarriedWork {
            group: [7; 32],
            name: "Garden club".into(),
            messages: vec![[1; 16]; messages],
            other,
        };
        assert_eq!(
            carried_lines("phone", &[work(2, 1), work(0, 0), work(1, 0)]),
            vec![
                "What phone wrote in Garden club before the group moved on stays there: 2 \
                 messages and 1 other thing."
                    .to_owned(),
                "What phone wrote in Garden club before the group moved on stays there: 1 message."
                    .to_owned(),
            ]
        );
        let r = iface::RemoveDeviceReply {
            dropped: 0,
            name: "phone".into(),
            keys_added: None,
            members_added: None,
            carried: Some(vec![work(0, 3)]),
            kept_changes: None,
            waiting_changes: None,
            kept_members: None,
        };
        let lines = removed_lines(&r, true, &[]);
        assert_eq!(lines.len(), 2);
        assert_eq!(
            lines[1],
            "What phone wrote in Garden club before the group moved on stays there: 3 other things."
        );
        assert_eq!(carried_deleted_line(2), "Deleted 2 messages.");
    }

    /// D300: the review leads to the conversation with the contact it
    /// names by `who`, whatever their name or what was seen.
    #[test]
    fn the_review_leads_to_the_contact_it_names() {
        let bo = Conversation {
            name: "Bo".into(),
            id: ChatId::Person([2; 8]).key(),
            chat: ChatId::Person([2; 8]),
            ..Conversation::default()
        };
        let other_bo = Conversation {
            id: ChatId::Person([3; 8]).key(),
            chat: ChatId::Person([3; 8]),
            ..bo.clone()
        };
        let all = vec![bo.clone(), other_bo.clone()];
        let r = iface::Review {
            who: Some([3; 8]),
            ..iface::new!(iface::Review {
                space: [5; 32],
                name: "Bo".into(),
                group: false,
                latest: vec![review_message(1, "mine", true)],
                held: true
            })
        };
        let seen = std::collections::HashMap::new();
        assert_eq!(review_chat(&r, &seen, &all), Some(other_bo.id.clone()));
        // A contact no longer listed: none, rather than a namesake.
        let gone = iface::Review {
            who: Some([9; 8]),
            ..r
        };
        assert_eq!(review_chat(&gone, &seen, &all), None);
    }

    /// D305: the dialog that asks before removing a device says, from the
    /// service's preview, what it added and what a successor carried of
    /// it; with no preview (refused, or a service without one), only what
    /// removing means.
    #[test]
    fn a_removal_says_what_stays_before_it_is_confirmed() {
        let r = iface::RemoveDeviceReply {
            dropped: 0,
            name: "phone".into(),
            keys_added: Some(vec!["tablet".into()]),
            members_added: None,
            carried: Some(vec![iface::CarriedWork {
                group: [7; 32],
                name: "Garden club".into(),
                messages: vec![[1; 16]],
                other: 0,
            }]),
            kept_changes: None,
            waiting_changes: None,
            kept_members: None,
        };
        assert_eq!(
            remove_device_body("phone", None),
            remove_device_says("phone")
        );
        assert_eq!(
            remove_device_body("phone", Some(&r)),
            format!(
                "{}\n\nphone added tablet, which stay your devices until you remove them too.\
                 \n\nWhat phone wrote in Garden club before the group moved on stays there: 1 \
                 message.",
                remove_device_says("phone")
            )
        );
        // A preview with nothing to show says only what removing means.
        let quiet = iface::RemoveDeviceReply {
            keys_added: None,
            carried: None,
            ..r
        };
        assert_eq!(
            remove_device_body("phone", Some(&quiet)),
            remove_device_says("phone")
        );
    }

    /// D305: a move that was a fresh start says that what was deleted was
    /// left behind: to the members it moved, to the person's own device
    /// asked its OK, and of a lost device's that fell.
    #[test]
    fn a_fresh_start_says_what_was_deleted_was_left_behind() {
        let fresh = Moved {
            by: "Ana".into(),
            fresh: true,
            ..Moved::default()
        };
        let barn = Conversation {
            name: "Barn".into(),
            moved: Some(fresh.clone()),
            ..Conversation::default()
        };
        assert_eq!(
            barn.moved_line().as_deref(),
            Some(
                "Ana started Barn fresh. Messages and files that were deleted were left behind, \
                 and can't be brought back here."
            )
        );
        // Not a fresh start: as before.
        let moved = Conversation {
            moved: Some(Moved {
                fresh: false,
                ..fresh.clone()
            }),
            ..barn.clone()
        };
        assert_eq!(
            moved.moved_line().as_deref(),
            Some("Ana moved Barn on. It carries on here with what it had.")
        );
        // Made on another of the person's devices, to OK.
        let mine = Moved {
            device: Some("phone".into()),
            group: Some([1; 32]),
            to: Some([2; 32]),
            ..fresh.clone()
        };
        let asked = Conversation {
            moved: Some(mine.clone()),
            to_confirm: vec![mine],
            ..barn.clone()
        };
        assert_eq!(
            asked.moved_line().as_deref(),
            Some("Your phone started Barn fresh, leaving behind what was deleted. Was this you?")
        );
        // A lost device's fresh start that fell.
        let fell = Conversation {
            did_not_stand_changes: vec![Change {
                device: Some("phone".into()),
                lost: true,
                fresh: true,
                ..Change::default()
            }],
            ..barn.clone()
        };
        assert_eq!(
            fell.did_not_stand_lines(&|_| false),
            ["Your lost phone started Barn fresh. That was undone."]
        );
        // Read typed.
        let typed = iface::GroupChange {
            fresh: Some(true),
            ..iface::new!(iface::GroupChange {
                roles: Vec::new(),
                taken_out: Vec::new()
            })
        };
        assert!(Moved::from(&typed).fresh && Change::from(&typed).fresh);
        assert!(
            !Moved::from(&iface::GroupChange {
                fresh: None,
                ..typed
            })
            .fresh
        );
    }

    /// D305: a change of the person's guardians that another of their
    /// devices made is said above the chats, with Object, until objected;
    /// one this device made, or a service that does not say, is not.
    #[test]
    fn a_change_of_guardians_from_another_device_is_alerted() {
        let change = |device: Option<&str>, objected: bool| iface::GuardianChange {
            device: device.map(Into::into),
            names: Some(vec!["Ivy".into(), "Max".into()]),
            needed: Some(2),
            waits_until_ms: Some(10_000 + 3 * 86_400_000),
            ..iface::new!(iface::GuardianChange {
                confirm_delay: 0,
                confirm_delay_text: String::new(),
                confirmed: 0,
                delay: 0,
                delay_text: String::new(),
                fingerprint: "elm stone".into(),
                guardians: 2,
                id: Default::default(),
                objected: objected,
                threshold: 2
            })
        };
        let of = |cs: Vec<iface::GuardianChange>| {
            recovery_alerts(
                &iface::GuardiansReply {
                    changes: cs,
                    ..no_guardians()
                },
                10_000,
                true,
            )
        };
        let a = of(vec![change(Some("phone"), false)]);
        assert_eq!(a.len(), 1);
        assert_eq!(
            a[0].lines[0],
            "Your phone asked to change your guardians. If this isn't you, object."
        );
        assert_eq!(
            a[0].lines[1],
            "A change of your guardians to Ivy and Max, any 2 of them, waits for your guardians: \
             0 of the 2 needed confirmed. They can confirm it in about 3 days. Until then your \
             guardians stay as they are."
        );
        assert_eq!(a[0].object.as_deref(), Some("elm stone"));
        // Objected: still shown, without Object.
        let a = of(vec![change(Some("phone"), true)]);
        assert_eq!(a[0].object, None);
        assert_eq!(a[0].lines.last().map(String::as_str), Some(OBJECTED));
        // On a device that is not an admin, which cannot object: said, and
        // where to object from, without Object; a recovery the same.
        let not_admin = recovery_alerts(
            &iface::GuardiansReply {
                changes: vec![change(Some("phone"), false)],
                ..no_guardians()
            },
            10_000,
            false,
        );
        assert_eq!(not_admin[0].object, None);
        assert_eq!(
            not_admin[0].lines.last().map(String::as_str),
            Some(OBJECT_ELSEWHERE)
        );
        // Made on this device, or not said: the guardians page shows it.
        assert!(of(vec![change(None, false)]).is_empty());
        assert!(of(vec![change(Some(" "), false)]).is_empty());
    }
}
