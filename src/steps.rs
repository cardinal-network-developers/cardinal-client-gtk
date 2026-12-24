//! Recovery, step by step (clients.md): where a recovery has got to, as a
//! pure function of what the service says (`recover`, `status`,
//! `contacts`), the new words while it still gives them, and what this
//! window keeps of its own: the step looked at last, and whether the
//! person stepped out to their conversations. What the person sets aside
//! of steps 5 to 7, and the devices they no longer have or still have,
//! the service holds in their account (`recover-steps`, D296), where each
//! of their devices reads them; the window's notes stand in only for a
//! service that does not.
//!
//! The steps: Ask your guardians; Read the words to each guardian; Wait;
//! Write down your new words; Pair your devices again; Reach your people;
//! Review your spaces. The last three come in any order; the sequence ends
//! when each is done or set aside. The sheet's way (`restore-from-host`)
//! skips the first four.

use std::collections::BTreeMap;

use cardinal_interface as iface;
use serde::{Deserialize, Serialize};

use crate::records::hex;

/// What clients.md calls each step, by its number.
pub const TITLES: [&str; 7] = [
    "Ask your guardians",
    "Read the words to each guardian",
    "Wait",
    "Write down your new words",
    "Pair your devices again",
    "Reach your people",
    "Review your spaces",
];

/// The title of step `n` (1 to 7).
pub fn title(n: u8) -> &'static str {
    TITLES[usize::from(n.clamp(1, 7)) - 1]
}

/// Above each step's page: which of the seven it is.
pub fn step_of(n: u8) -> String {
    format!("Step {n} of 7")
}

/// What the window keeps of a recovery between runs, in its own folder,
/// for one identity: what the service does not hold.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Notes {
    /// Back by the recovery sheet (`restore-from-host`): steps 1 to 4 were
    /// skipped, and nothing was removed.
    pub sheet: bool,
    /// Of steps 5 to 7, those the person set aside.
    pub aside: Vec<u8>,
    /// The step of 5 to 7 the person last looked at.
    pub at: Option<u8>,
    /// The person went to their conversations with steps left: a line at
    /// the foot brings them back.
    pub away: bool,
    /// The devices to pair again the person said they no longer have (or,
    /// after the sheet, that they still have), by the start of their key.
    pub settled: Vec<String>,
    /// The names `recover` gave the devices to pair again, by the start of
    /// their key: once one is paired again, the service names it no more.
    pub names: BTreeMap<String, String>,
    /// The sequence ended: steps 5 to 7 are not shown again.
    pub over: bool,
    /// Back with a contact's help and a new account, as nobody had the old
    /// one (D341): the other devices were removed with it, and there is no
    /// list of contacts.
    pub started: bool,
}

/// The window's notes of every identity recovered on this device, by the
/// start of the identity in hex.
pub fn read_notes(text: &str) -> BTreeMap<String, Notes> {
    serde_json::from_str(text).unwrap_or_default()
}

pub fn write_notes(all: &BTreeMap<String, Notes>) -> String {
    serde_json::to_string_pretty(all).unwrap_or_default()
}

/// A contact to reach again after a recovery by guardians.
#[derive(Clone, Debug, PartialEq)]
pub struct Unreached {
    pub id: [u8; 8],
    pub name: String,
    /// The person's device that recorded them, by its name (D242, D261).
    pub added_by: Option<String>,
}

/// A device the account remembers, to pair again (`recover`'s
/// `pair_again`), or after the sheet one of the person's devices still
/// listed.
#[derive(Clone, Debug, PartialEq)]
pub struct Remembered {
    /// The start of its key, in hex.
    pub key: String,
    pub name: Option<String>,
    /// Paired again already, in place of this key, as the service says it
    /// (*pair again* `back`, D270).
    pub back: bool,
}

/// What the three replies say, as far as the steps go.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Seen {
    /// This device belongs to the person (`status`' `identity`).
    pub identity: bool,
    /// `recover`: a recovery under way here, and how far it has come.
    pub under_way: bool,
    /// The identity recovered is known: a guardian's invitation named it.
    pub known: bool,
    pub asked: bool,
    pub guardians: u64,
    pub threshold: u64,
    pub endorsed: u64,
    pub confirmed: u64,
    pub in_effect: bool,
    /// The new words, until written down (`recover`'s `words`).
    pub words: Option<String>,
    pub pair_again: Vec<Remembered>,
    /// The person's other devices, as `status` lists them.
    pub devices: Vec<Remembered>,
    /// This device's key was removed from the person's (D268).
    pub removed: bool,
    pub reviews: u64,
    /// `contacts`: those not reached yet, and those reached, whom the
    /// person may ask to put them back in touch (D244).
    pub unreached: Vec<Unreached>,
    pub reached: Vec<([u8; 8], String)>,
    /// What the account holds of steps 5 to 7 (D296), where the service
    /// says: those set aside, and the devices, by the start of their key
    /// in hex, the person no longer has, or after the sheet still has.
    pub set_aside: Option<Vec<u8>>,
    pub no_longer_had: Option<Vec<String>>,
    pub still_had: Option<Vec<String>>,
    /// The way back was the recovery sheet, on whichever device.
    pub restored: bool,
    /// Devices were removed as lost on the way back.
    pub lost: bool,
    /// Step 3: how long until the guardians may confirm, in ms, by this
    /// device's clock (`confirm_from_ms` less `now_ms`); none before
    /// enough endorsed.
    pub confirm_in: Option<u64>,
}

impl Seen {
    /// From the replies of `recover`, `status` and `contacts`; any the
    /// service did not answer is taken to say nothing.
    pub fn of(
        r: Option<&iface::RecoverReply>,
        status: &iface::StatusReply,
        contacts: &[iface::Contact],
    ) -> Seen {
        let n = |v: Option<u64>| v.unwrap_or(0);
        let mut s = Seen {
            identity: status.identity.is_some(),
            removed: status.removed,
            reviews: n(status.reviews_waiting),
            devices: status
                .devices
                .iter()
                .filter(|d| !d.this)
                .map(|d| Remembered {
                    key: hex(&d.key),
                    name: Some(d.name.clone()),
                    back: false,
                })
                .collect(),
            ..Seen::default()
        };
        if let Some(r) = r {
            s.under_way = r.under_way;
            s.known = r.identity.is_some();
            s.asked = r.asked == Some(true);
            s.guardians = n(r.guardians);
            s.threshold = n(r.threshold);
            s.endorsed = n(r.endorsed);
            s.confirmed = n(r.confirmed);
            s.in_effect = r.in_effect == Some(true);
            // Until written down (D199): after a recovery here, or a finish
            // cut short (node 1c40cff gives them for both, D296).
            s.words = r.words.clone().filter(|w| !w.trim().is_empty());
            s.pair_again = r
                .pair_again
                .iter()
                .flatten()
                .map(|p| Remembered {
                    key: hex(&p.key),
                    name: p.name.clone().filter(|n| !n.is_empty()),
                    back: p.back == Some(true),
                })
                .collect();
            s.set_aside = r
                .set_aside
                .as_ref()
                .map(|v| v.iter().filter_map(|n| u8::try_from(*n).ok()).collect());
            let keys =
                |v: &Option<Vec<[u8; 8]>>| v.as_ref().map(|v| v.iter().map(|k| hex(k)).collect());
            s.no_longer_had = keys(&r.no_longer_had);
            s.still_had = keys(&r.still_had);
            s.restored = r.restored == Some(true);
            s.lost = !r.lost_devices.as_deref().unwrap_or_default().is_empty();
            s.confirm_in = r
                .confirm_from_ms
                .zip(r.now_ms)
                .map(|(t, now)| t.saturating_sub(now));
        }
        for c in contacts.iter().filter(|c| !c.refused) {
            if c.unreached == Some(true) {
                s.unreached.push(Unreached {
                    id: c.identity,
                    name: c.name.clone(),
                    added_by: c.added_by.clone().filter(|n| !n.is_empty()),
                });
            } else {
                s.reached.push((c.identity, c.name.clone()));
            }
        }
        s
    }
}

/// The window's notes, with what the service holds in their place
/// (D296): the steps set aside and the devices settled, where it says
/// them, and the sheet's way, where any device of the person's came back
/// by it. What the window keeps of its own (the step looked at, being
/// away, the names noted, the end) stays.
pub fn held(notes: &Notes, s: &Seen) -> Notes {
    let mut n = notes.clone();
    n.sheet |= s.restored;
    // Only a new account removes them on the way back with the words: so it
    // was, though this window keeps no note of it.
    n.started |= !notes.sheet && s.restored && s.lost && s.devices.is_empty();
    if let Some(aside) = &s.set_aside {
        n.aside = aside.clone();
    }
    let settled = if n.sheet {
        &s.still_had
    } else {
        &s.no_longer_had
    };
    if let Some(keys) = settled {
        n.settled = keys.clone();
    }
    n
}

/// Step 3, while the guardians' delay runs: about how long is left, as
/// each guardian's wait runs from when they saw enough endorse.
pub fn wait_line(s: &Seen) -> Option<String> {
    Some(match s.confirm_in? {
        0 => "Your guardians can confirm it now.".to_owned(),
        ms => format!(
            "Your guardians can confirm it in about {}.",
            crate::model::wait_words(ms.div_ceil(1000))
        ),
    })
}

/// How much of one of steps 5 to 7 is left.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Left {
    Done,
    Aside,
    /// So many devices, people or spaces.
    Some(usize),
}

impl Left {
    pub fn open(self) -> bool {
        matches!(self, Left::Some(_))
    }
}

/// Steps 5 to 7, and the one shown.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct After {
    pub shown: u8,
    pub pair: Left,
    pub reach: Left,
    pub review: Left,
    /// The person went to their conversations meanwhile.
    pub away: bool,
}

impl After {
    pub fn left(&self, n: u8) -> Left {
        match n {
            5 => self.pair,
            6 => self.reach,
            _ => self.review,
        }
    }
}

/// Where the recovery has got to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Step {
    /// None under way, or the sequence is over.
    None,
    /// 1: no guardian is in touch yet.
    Ask,
    /// 2: guardians in touch, reading the words, agreeing.
    Read,
    /// 3: enough agreed, and their delay runs; `in_effect` once they
    /// confirmed, when Finish makes the device the person's.
    Wait { in_effect: bool },
    /// 4: the new words, until proved.
    Words,
    /// 5 to 7.
    After(After),
}

impl Step {
    /// Its number, 1 to 7; none for none.
    pub fn number(&self) -> Option<u8> {
        Some(match self {
            Step::None => return None,
            Step::Ask => 1,
            Step::Read => 2,
            Step::Wait { .. } => 3,
            Step::Words => 4,
            Step::After(a) => a.shown,
        })
    }
}

/// Whether a device to pair again is back: the service says so (`back`,
/// D270), or, where it does not, one of the person's devices now has its
/// name (a device paired again keeps its node's name).
fn back(d: &Remembered, notes: &Notes, devices: &[Remembered]) -> bool {
    if d.back {
        return true;
    }
    let name = d.name.as_ref().or_else(|| notes.names.get(&d.key));
    name.is_some_and(|n| devices.iter().any(|x| x.name.as_ref() == Some(n)))
}

/// The devices of step 5, each with whether it is still to do: after a
/// recovery by guardians, those the account remembers, less those back
/// and those the person no longer has; after the sheet, the person's
/// other devices, less those they said they still have.
pub fn to_pair<'a>(s: &'a Seen, notes: &Notes) -> Vec<(&'a Remembered, Pairing)> {
    let list = if notes.sheet {
        &s.devices
    } else {
        &s.pair_again
    };
    list.iter()
        .map(|d| {
            let state = if !notes.sheet && back(d, notes, &s.devices) {
                Pairing::Back
            } else if notes.settled.contains(&d.key) {
                Pairing::Settled
            } else {
                Pairing::Waiting
            };
            (d, state)
        })
        .collect()
}

/// How a device of step 5 stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pairing {
    Waiting,
    /// Paired again.
    Back,
    /// Left off (no longer had), or after the sheet still had.
    Settled,
}

/// Where the recovery has got to: `s` from the three replies, `words` the
/// new words as `recover-finish` last gave them on this device, `notes`
/// the window's own.
pub fn step(s: &Seen, words: Option<&str>, notes: &Notes) -> Step {
    if !s.identity {
        if !s.under_way {
            return Step::None;
        }
        if s.in_effect {
            return Step::Wait { in_effect: true };
        }
        if s.threshold > 0 && s.endorsed >= s.threshold {
            return Step::Wait { in_effect: false };
        }
        if s.known || s.asked || s.guardians > 0 {
            return Step::Read;
        }
        return Step::Ask;
    }
    if s.words.is_some() || words.is_some_and(|w| !w.trim().is_empty()) {
        return Step::Words;
    }
    let recovered = notes.sheet || !s.pair_again.is_empty() || !s.unreached.is_empty();
    if !recovered || notes.over {
        return Step::None;
    }
    let left = |n: u8, count: usize| {
        if count == 0 {
            Left::Done
        } else if notes.aside.contains(&n) {
            Left::Aside
        } else {
            Left::Some(count)
        }
    };
    let pairing = to_pair(s, notes)
        .iter()
        .filter(|(_, p)| *p == Pairing::Waiting)
        .count();
    // After the sheet, the account, which lists the person's devices,
    // comes from the always-on device, itself one of them: until it is
    // here, step 5 waits for it, and is not done.
    let arriving = notes.sheet && !notes.started && s.devices.is_empty();
    let a = After {
        shown: 5,
        pair: if arriving {
            Left::Some(0)
        } else {
            left(5, pairing)
        },
        // With no list of contacts, only the person knows when everyone is
        // back: until they set it aside.
        reach: if notes.started && !notes.aside.contains(&6) {
            Left::Some(s.unreached.len())
        } else {
            left(6, s.unreached.len())
        },
        review: left(7, s.reviews as usize),
        away: notes.away,
    };
    let open: Vec<u8> = (5..=7).filter(|n| a.left(*n).open()).collect();
    if open.is_empty() {
        return Step::None;
    }
    let shown = notes.at.filter(|n| (5..=7).contains(n)).unwrap_or(open[0]);
    Step::After(After { shown, ..a })
}

/// What is left of one of steps 5 to 7, in a few words.
pub fn left_words(n: u8, left: Left) -> String {
    match left {
        Left::Done => "Done".to_owned(),
        Left::Aside => "Set aside".to_owned(),
        Left::Some(k) => match (n, k) {
            (5, 0) => "Arriving".to_owned(),
            (5, 1) => "1 device left".to_owned(),
            (5, k) => format!("{k} devices left"),
            (6, 0) => "Whoever is missing".to_owned(),
            (6, 1) => "1 person left".to_owned(),
            (6, k) => format!("{k} people left"),
            (_, 1) => "1 space left".to_owned(),
            (_, k) => format!("{k} spaces left"),
        },
    }
}

/// At the foot of the main page while steps are left and the person is
/// away from them.
pub fn away_line(a: &After) -> String {
    let left: Vec<String> = (5..=7)
        .filter(|n| a.left(*n).open())
        .map(|n| format!("{} ({})", title(n), left_words(n, a.left(n)).to_lowercase()))
        .collect();
    format!("Getting back: {}.", left.join(", "))
}

/// Which two of the new words are asked back, the same each time for the
/// same words: proved as at first setup, two of them.
pub fn proof_at(words: &[String]) -> [usize; 2] {
    let n = words.len().max(2);
    let h = blake3::hash(words.join(" ").as_bytes());
    let b = h.as_bytes();
    let first = usize::from(u16::from_le_bytes([b[0], b[1]])) % n;
    let mut second = usize::from(u16::from_le_bytes([b[2], b[3]])) % (n - 1);
    if second >= first {
        second += 1;
    }
    let mut at = [first, second];
    at.sort();
    at
}

/// Whether the two words typed are those asked, however they are cased or
/// spaced.
pub fn proved(words: &[String], at: [usize; 2], typed: [&str; 2]) -> bool {
    at.iter().zip(typed).all(|(i, t)| {
        words
            .get(*i)
            .is_some_and(|w| w.eq_ignore_ascii_case(t.trim()))
    })
}

/// How a device to pair again is named.
pub fn device_name(d: &Remembered, notes: &Notes) -> String {
    d.name
        .clone()
        .or_else(|| notes.names.get(&d.key).cloned())
        .unwrap_or_else(|| "A device whose name is not remembered".to_owned())
}

/// Beneath a device of step 5, how it stands.
pub fn pairing_words(p: Pairing, sheet: bool) -> &'static str {
    match (p, sheet) {
        (Pairing::Back, _) => "Paired again.",
        (Pairing::Settled, false) => "Left off: you no longer have it.",
        (Pairing::Settled, true) => "You still have it.",
        (Pairing::Waiting, false) => {
            "On it, choose Pair again… under Your devices, then type the code it shows here."
        }
        (Pairing::Waiting, true) => {
            "Still one of your devices. Remove it if it was lost or stolen."
        }
    }
}

/// Step 5 after the sheet, before the account arrived.
pub const ARRIVING: &str = "Your devices are listed once your account arrives.";

/// Beneath a contact of step 6: the device that recorded them (D242).
pub fn recorded_by(u: &Unreached) -> String {
    match &u.added_by {
        Some(d) => format!("Recorded by your {d}"),
        None => "Recorded by a device of yours whose name is not known".to_owned(),
    }
}

/// Step 6, after asking a contact to put the person back in touch.
pub fn asked_via(via: &str, who: &str) -> String {
    format!("Asked {via} to put you back in touch with {who}.")
}

/// Wrong words at step 4.
pub fn not_proved(at: [usize; 2]) -> String {
    format!(
        "Those are not words {} and {}. Look again at what you wrote down.",
        at[0] + 1,
        at[1] + 1
    )
}

/// Pairing this device again where it has not heard it was removed: only
/// after a recovery, or a removal, of it.
pub const PAIR_AGAIN_SAYS: &str = "Only if this device was removed from your devices, as a \
     recovery by your guardians removes every old one: it starts again as a new device, keeps \
     what it holds, and shows a code to type on a device of yours that still is one. Until \
     then it is no device of yours.";

/// Step 3, while the guardians' delay runs.
pub const WAIT_SAYS: &str = "Enough of your guardians agreed. They wait the time they set before \
     confirming, so that you can object if this is not you. Nothing needs doing: you can close \
     this window and come back.";

/// Each step's own words, beneath its title.
pub fn says(n: u8, sheet: bool) -> &'static str {
    match (n, sheet) {
        (5, false) => {
            "Your recovery kept none of your old devices, always-on ones included, since \
             nobody could tell which of them someone else might hold. Each one you still have \
             comes back by pairing, as a new device does, and keeps what it holds. Leave off \
             any you no longer have."
        }
        (5, true) => {
            "Your other devices are still yours, and each goes on receiving everything. Remove \
             any that was lost or stolen: the last things it wrote are then set aside until you \
             say it was you. Nothing is lost."
        }
        (6, _) => {
            "Your contacts' devices don't know this one yet. Send each an invitation, by \
             whatever way you share, or ask someone already back in touch to put you back in \
             touch. Refuse anyone you don't know: a device of yours may have been in someone \
             else's hands."
        }
        _ => {
            "Each place your lost devices wrote in last. That is set aside, here and for the \
             people you share with, until you say it was you; messages are shown, marked as not \
             confirmed. Nothing is lost."
        }
    }
}

/// Each step's words where a new account was started (D341).
pub fn says_started(n: u8) -> &'static str {
    match n {
        5 => {
            "Your other devices were taken off as lost. One that turns up can be added again, \
             as a new device, under Your devices."
        }
        6 => {
            "Your list of people did not come back. Whoever you reach again brings back what \
             you said to each other, and the groups you are both in. Here are the groups that \
             came back, and who is in them; invite anyone else you knew."
        }
        _ => says(n, true),
    }
}

/// A group that came back after a new account was started: offered, or
/// joined, with those in it who are no contacts yet, by the start of their
/// id.
#[derive(Clone, Debug, PartialEq)]
pub struct CameBack {
    pub group: [u8; 32],
    pub name: String,
    pub offered: bool,
    pub people: Vec<([u8; 8], String)>,
}

/// Those of a group's members to reach: still in it, not the person, and no
/// contact of theirs.
pub fn not_contacts(
    members: &[iface::Member],
    contacts: &[iface::Contact],
) -> Vec<([u8; 8], String)> {
    members
        .iter()
        .filter(|m| !m.you && !m.left && !m.contact)
        .filter(|m| !contacts.iter().any(|c| c.identity == m.id))
        .map(|m| (m.id, m.name.clone()))
        .collect()
}

/// Coming back with a contact's help, on the page where the words are
/// typed.
pub const HELP_TITLE: &str = "Get help from someone you know";
pub const HELP_HOW: &str = "Ask them to open your name in Cardinal and choose “Help (your \
     name) come back…”. Then scan their code, or paste it here.";

/// How it went (`restore-with-help`).
#[derive(Clone, Debug, PartialEq)]
pub enum Helped {
    /// The account came back: on as from any always-on device.
    Account,
    /// This device is the person's, with a new account; and where the one
    /// who helped was not reached again, what to say of it.
    Started { why: Option<String> },
    /// Nobody who answered has the account, and nothing was changed.
    Nobody(Nobody),
}

/// What is said where nobody has the account, and the two answers: `still`
/// where the person had other devices.
#[derive(Clone, Debug, PartialEq)]
pub struct Nobody {
    pub says: String,
    pub others: String,
    pub still: Option<&'static str>,
    pub gone: &'static str,
}

pub fn helped(r: &iface::RestoreWithHelpReply) -> Helped {
    let name = r.name.as_deref().map(str::trim).filter(|n| !n.is_empty());
    if r.account {
        return Helped::Account;
    }
    // Asked again on a device that is the person's already, it says only
    // how reaching the one who helps went.
    if r.started || r.reached || r.why.is_some() {
        // What went wrong is the service's to log: here only what to do.
        let why = (!r.reached).then(|| {
            format!(
                "But this device could not reach {} again. Ask them for an ordinary \
                 invitation, and use it under New chat.",
                name.unwrap_or("the one who helped you")
            )
        });
        return Helped::Started { why };
    }
    let who = name.unwrap_or("the one who helps you");
    let says = format!(
        "{} device can bring back who you are, and what you and {who} share. Nobody who \
         answered has your own files or your list of people.",
        name.map_or("Their".to_owned(), |n| format!("{n}'s"))
    );
    Helped::Nobody(match r.others {
        0 => Nobody {
            says,
            others: String::new(),
            still: None,
            gone: "Start again without them",
        },
        1 => Nobody {
            says,
            others: "You had 1 other device. If it still works, add this device from it, and \
                     everything comes with it."
                .to_owned(),
            still: Some("It still works"),
            gone: "It is gone",
        },
        n => Nobody {
            says,
            others: format!(
                "You had {n} other devices. Do any of them still work? Then add this device \
                 from that one, and everything comes with it."
            ),
            still: Some("One of them still works"),
            gone: "All of them are gone",
        },
    })
}

/// Before every other device is removed and a new account started.
pub const ALL_GONE_SAYS: &str = "Your other devices are taken off as lost, and cannot come back \
     by themselves. Your own files and your list of people start empty.";

#[cfg(test)]
mod tests {
    use super::*;

    fn guardians_way() -> Seen {
        Seen {
            identity: true,
            pair_again: vec![Remembered {
                key: "0102030405060708".into(),
                name: Some("laptop".into()),
                back: false,
            }],
            reviews: 2,
            unreached: vec![Unreached {
                id: [9; 8],
                name: "Dee".into(),
                added_by: Some("laptop".into()),
            }],
            reached: vec![([2; 8], "Bo".into())],
            ..Seen::default()
        }
    }

    fn help(account: bool, started: bool, others: u64) -> iface::RestoreWithHelpReply {
        iface::RestoreWithHelpReply {
            account,
            from: None,
            others,
            started,
            name: Some("Ben".into()),
            reached: started,
            why: None,
        }
    }

    /// D341: every way coming back with a contact's code can go has its
    /// words, and only the person's word starts a new account.
    #[test]
    fn each_way_a_contacts_help_goes_has_its_screen() {
        assert_eq!(helped(&help(true, false, 2)), Helped::Account);
        assert_eq!(helped(&help(false, true, 2)), Helped::Started { why: None });
        let off = iface::RestoreWithHelpReply {
            reached: false,
            why: Some("their device is off".into()),
            ..help(false, true, 0)
        };
        let Helped::Started { why: Some(why) } = helped(&off) else {
            panic!("back, and Ben not reached")
        };
        assert!(why.contains("could not reach Ben again. Ask them"));
        // Asked again on the device it already made the person's.
        let again = iface::RestoreWithHelpReply {
            started: false,
            reached: true,
            ..help(false, false, 0)
        };
        assert_eq!(helped(&again), Helped::Started { why: None });
        let nobody = |n| match helped(&help(false, false, n)) {
            Helped::Nobody(n) => n,
            other => panic!("{other:?}"),
        };
        assert!(nobody(0)
            .says
            .starts_with("Ben's device can bring back who you are, and what you and Ben share."));
        assert_eq!((nobody(0).still, nobody(0).others), (None, String::new()));
        assert_eq!(nobody(1).gone, "It is gone");
        assert!(nobody(3).others.starts_with("You had 3 other devices."));
        assert_eq!(nobody(3).still, Some("One of them still works"));
    }

    /// With a new account there is nothing to wait for at step 5, and
    /// step 6 stays until the person sets it aside.
    #[test]
    fn with_a_new_account_only_the_person_ends_step_six() {
        let s = Seen {
            identity: true,
            restored: true,
            lost: true,
            ..Seen::default()
        };
        let n = held(&Notes::default(), &s);
        assert!(n.sheet && n.started, "though no note was kept");
        let Step::After(a) = step(&s, None, &n) else {
            panic!("steps left")
        };
        assert_eq!((a.shown, a.pair), (6, Left::Done));
        assert_eq!(left_words(6, a.reach), "Whoever is missing");
        let aside = Notes {
            aside: vec![6],
            ..n
        };
        assert_eq!(step(&s, None, &aside), Step::None);
        // One other device took it over: the sheet's way, as ever.
        let other = Seen {
            devices: vec![Remembered {
                key: "01".into(),
                name: Some("laptop".into()),
                back: false,
            }],
            ..s
        };
        assert!(!held(&Notes::default(), &other).started);
    }

    #[test]
    fn steps_one_to_three_follow_recover() {
        let none = Notes::default();
        let mut s = Seen::default();
        assert_eq!(step(&s, None, &none), Step::None, "first setup");
        s.under_way = true;
        assert_eq!(step(&s, None, &none), Step::Ask);
        s.known = true;
        assert_eq!(
            step(&s, None, &none),
            Step::Read,
            "a guardian's invitation named whom"
        );
        s.guardians = 2;
        s.threshold = 2;
        s.endorsed = 1;
        assert_eq!(step(&s, None, &none), Step::Read);
        s.endorsed = 2;
        assert_eq!(step(&s, None, &none), Step::Wait { in_effect: false });
        s.in_effect = true;
        assert_eq!(step(&s, None, &none), Step::Wait { in_effect: true });
        assert_eq!(step(&s, None, &none).number(), Some(3));
    }

    #[test]
    fn step_four_holds_until_the_words_are_proved() {
        let none = Notes::default();
        let mut s = guardians_way();
        assert_eq!(step(&s, Some("abandon ability"), &none), Step::Words);
        assert_eq!(step(&s, Some("  "), &none).number(), Some(5));
        // a finish cut short: `recover` gives them once more
        s.words = Some("abandon ability".into());
        assert_eq!(step(&s, None, &none), Step::Words);
        let words: Vec<String> = (0..24).map(|i| format!("w{i}")).collect();
        let at = proof_at(&words);
        assert_ne!(at[0], at[1]);
        assert!(at.iter().all(|i| *i < 24));
        assert_eq!(proof_at(&words), at, "the same words, the same two asked");
        let right = [words[at[0]].to_uppercase(), format!(" {} ", words[at[1]])];
        assert!(proved(&words, at, [&right[0], &right[1]]));
        assert!(!proved(&words, at, [&right[0], "nope"]));
        assert_eq!(
            not_proved([2, 9]),
            "Those are not words 3 and 10. Look again at what you wrote down."
        );
    }

    #[test]
    fn steps_five_to_seven_say_what_is_left_and_end_when_each_is_done_or_set_aside() {
        let mut notes = Notes::default();
        let mut s = guardians_way();
        let Step::After(a) = step(&s, None, &notes) else {
            panic!()
        };
        assert_eq!(
            (a.shown, a.pair, a.reach, a.review),
            (5, Left::Some(1), Left::Some(1), Left::Some(2))
        );
        assert_eq!(
            away_line(&a),
            "Getting back: Pair your devices again (1 device left), Reach your people (1 person \
             left), Review your spaces (2 spaces left)."
        );
        // The step looked at last is the one landed on.
        notes.at = Some(6);
        assert_eq!(step(&s, None, &notes).number(), Some(6));
        // The laptop paired again: the service names its old key no more,
        // and the window knows it by the name it noted.
        notes
            .names
            .insert("0102030405060708".into(), "laptop".into());
        s.pair_again[0].name = None;
        s.devices.push(Remembered {
            key: "aaaaaaaaaaaaaaaa".into(),
            name: Some("laptop".into()),
            back: false,
        });
        let Step::After(a) = step(&s, None, &notes) else {
            panic!()
        };
        assert_eq!(a.pair, Left::Done);
        assert_eq!(to_pair(&s, &notes)[0].1, Pairing::Back);
        // Dee reached; the reviews set aside.
        s.unreached.clear();
        notes.aside.push(7);
        assert_eq!(
            step(&s, None, &notes),
            Step::None,
            "every step done or set aside"
        );
        notes.aside.clear();
        let Step::After(a) = step(&s, None, &notes) else {
            panic!()
        };
        assert_eq!(a.shown, 6, "where the person was, though done");
        notes.over = true;
        assert_eq!(step(&s, None, &notes), Step::None, "once over, never again");
    }

    #[test]
    fn a_device_no_longer_had_is_left_off() {
        let mut notes = Notes::default();
        let s = guardians_way();
        notes.settled.push("0102030405060708".into());
        let Step::After(a) = step(&s, None, &notes) else {
            panic!()
        };
        assert_eq!(a.pair, Left::Done);
        assert_eq!(
            pairing_words(Pairing::Settled, false),
            "Left off: you no longer have it."
        );
        assert_eq!(device_name(&s.pair_again[0], &notes), "laptop");
    }

    #[test]
    fn the_sheet_skips_one_to_four_and_lists_the_devices_still_listed() {
        let notes = Notes {
            sheet: true,
            ..Notes::default()
        };
        let mut s = Seen {
            identity: true,
            devices: vec![Remembered {
                key: "0909090909090909".into(),
                name: Some("phone".into()),
                back: false,
            }],
            ..Seen::default()
        };
        let Step::After(a) = step(&s, None, &notes) else {
            panic!()
        };
        assert_eq!(
            (a.pair, a.reach, a.review),
            (Left::Some(1), Left::Done, Left::Done)
        );
        // Before the account arrives, step 5 waits for it.
        let none_yet = Seen {
            devices: Vec::new(),
            ..s.clone()
        };
        let Step::After(a) = step(&none_yet, None, &notes) else {
            panic!()
        };
        assert_eq!(a.pair, Left::Some(0));
        assert_eq!(left_words(5, a.pair), "Arriving");
        // The phone removed as lost: gone from the list, and its work
        // waits for review; the always-on device, still had.
        s.devices = vec![Remembered {
            key: "0a0a0a0a0a0a0a0a".into(),
            name: Some("nuc".into()),
            back: false,
        }];
        s.reviews = 1;
        let notes = Notes {
            settled: vec!["0a0a0a0a0a0a0a0a".into()],
            ..notes
        };
        assert_eq!(to_pair(&s, &notes)[0].1, Pairing::Settled);
        assert_eq!(step(&s, None, &notes).number(), Some(7));
        assert_eq!(
            step(&Seen::default(), None, &notes),
            Step::None,
            "no device yet"
        );
    }

    #[test]
    fn a_contact_to_reach_says_which_device_recorded_them() {
        let s = guardians_way();
        assert_eq!(recorded_by(&s.unreached[0]), "Recorded by your laptop");
        let u = Unreached {
            added_by: None,
            ..s.unreached[0].clone()
        };
        assert_eq!(
            recorded_by(&u),
            "Recorded by a device of yours whose name is not known"
        );
        assert_eq!(
            asked_via("Bo", "Dee"),
            "Asked Bo to put you back in touch with Dee."
        );
        assert_eq!(left_words(6, Left::Some(2)), "2 people left");
        assert_eq!(title(6), "Reach your people");
        assert_eq!(step_of(6), "Step 6 of 7");
    }

    #[test]
    fn the_notes_are_read_as_written() {
        let mut all = BTreeMap::new();
        all.insert(
            "0a0b".to_owned(),
            Notes {
                aside: vec![6],
                at: Some(7),
                ..Notes::default()
            },
        );
        assert_eq!(read_notes(&write_notes(&all)), all);
        assert!(read_notes("not json").is_empty());
    }

    /// D296: what the account holds of steps 5 to 7 stands in for the
    /// window's notes on every device; the sheet's way is known from it
    /// too; a device paired again is back as the service says (D270); and
    /// step 3 says about how long is left.
    #[test]
    fn the_service_holds_what_was_set_aside_and_how_long_is_left() {
        let mut s = guardians_way();
        // Nothing held yet: the notes, as before.
        let mine = Notes {
            aside: vec![6],
            ..Notes::default()
        };
        assert_eq!(held(&mine, &s), mine);
        // Held: the account's word, read on another device as here.
        s.set_aside = Some(vec![7]);
        s.no_longer_had = Some(vec!["0102030405060708".into()]);
        s.still_had = Some(vec!["ffffffffffffffff".into()]);
        let n = held(&mine, &s);
        assert_eq!(
            (n.aside.clone(), n.settled.clone()),
            (vec![7], vec!["0102030405060708".to_owned()])
        );
        let Step::After(a) = step(&s, None, &n) else {
            panic!()
        };
        assert_eq!(
            (a.pair, a.reach, a.review),
            (Left::Done, Left::Some(1), Left::Aside)
        );
        // Taken up again elsewhere: none set aside, none left off.
        s.set_aside = Some(Vec::new());
        s.no_longer_had = Some(Vec::new());
        let n = held(&mine, &s);
        assert!(n.aside.is_empty() && n.settled.is_empty());
        // The sheet's way, from the account: the devices still had settle.
        s.restored = true;
        let n = held(&Notes::default(), &s);
        assert!(n.sheet);
        assert_eq!(n.settled, ["ffffffffffffffff"]);
        // Paired again, as the service says, with no name to go by.
        let mut s = guardians_way();
        s.pair_again[0].name = None;
        s.pair_again[0].back = true;
        assert_eq!(to_pair(&s, &Notes::default())[0].1, Pairing::Back);
        // Step 3's time left.
        assert_eq!(wait_line(&s), None, "before enough endorsed");
        s.confirm_in = Some(3 * 86_400_000);
        assert_eq!(
            wait_line(&s).as_deref(),
            Some("Your guardians can confirm it in about 3 days.")
        );
        s.confirm_in = Some(90_000);
        assert_eq!(
            wait_line(&s).as_deref(),
            Some("Your guardians can confirm it in about 2 minutes.")
        );
        s.confirm_in = Some(0);
        assert_eq!(
            wait_line(&s).as_deref(),
            Some("Your guardians can confirm it now.")
        );
    }
}
