//! Keeping copies of each other's things, how many copies there are, and a
//! device that is full (D329 to D333, D353): what the window says of each,
//! in the words of clients.md, from what the service says. It decides
//! nothing about where a copy goes.

use cardinal_interface as iface;

use crate::model::{list_and, size};
use crate::records::hex;

// ---- Keeping a copy for someone, and theirs of the person's things ----

/// What stands between this person and `who` (their id in hex, or its
/// start, as the list of people names them), one way: the last offer that
/// has not ended.
pub fn standing<'a>(
    list: &'a iface::StoringReply,
    who: &str,
    mine: bool,
) -> Option<&'a iface::Storing> {
    list.storing
        .iter()
        .rfind(|s| s.mine == mine && !s.ended && is(s, who))
}

/// What this device still holds for `who` after the person stopped, until
/// its days are up: how much.
pub fn left_behind<'a>(
    list: &'a iface::StoringReply,
    who: &str,
) -> Option<(&'a iface::Storing, u64)> {
    if standing(list, who, true).is_some() {
        return None;
    }
    let s = list.storing.iter().rfind(|s| s.mine && is(s, who))?;
    held(s).filter(|n| *n > 0).map(|n| (s, n))
}

fn is(s: &iface::Storing, who: &str) -> bool {
    !who.is_empty() && hex(&s.who).starts_with(who)
}

/// How much is kept, as far as this device can tell: each device keeps a
/// copy of its own, so the fullest, never the sum.
pub fn held(s: &iface::Storing) -> Option<u64> {
    s.devices.iter().filter_map(|d| d.held).max()
}

/// The devices it is kept on: this person's by name, a contact's by how
/// many, since theirs are known here by the start of a key.
fn on(s: &iface::Storing) -> String {
    match (s.mine, s.devices.len()) {
        (_, 0) => String::new(),
        (true, _) => {
            let names: Vec<String> = s.devices.iter().map(|d| d.name.clone()).collect();
            format!(" on {}", list_and(&names))
        }
        (false, 1) => " on one of their devices".to_owned(),
        (false, n) => format!(" on {n} of their devices"),
    }
}

/// ", up to 100.0 GB", and "on each" where there is more than one.
fn up_to(bytes: Option<u64>, devices: usize) -> String {
    let each = if devices > 1 { " on each" } else { "" };
    bytes.map_or_else(String::new, |b| format!(", up to {}{each}", size(b)))
}

/// An offer to this person: "Ben offers to keep a copy of your things on
/// one of their devices, up to 100.0 GB."
fn offers(name: &str, devices: usize, on: &str, bytes: Option<u64>) -> String {
    format!(
        "{name} offers to keep a copy of your things{on}{}.",
        up_to(bytes, devices)
    )
}

/// What stands, in a line.
pub fn line(s: &iface::Storing) -> String {
    let n = &s.name;
    match (s.mine, s.accepted) {
        (true, true) => match (held(s), s.bytes) {
            (Some(h), Some(b)) => {
                format!(
                    "You keep a copy of {n}'s things, {} of {}.",
                    size(h),
                    size(b)
                )
            }
            _ => format!(
                "You keep a copy of {n}'s things{}{}.",
                on(s),
                up_to(s.bytes, s.devices.len())
            ),
        },
        (true, false) => format!(
            "You offered to keep a copy of {n}'s things{}{}. Waiting for an answer.",
            on(s),
            up_to(s.bytes, s.devices.len())
        ),
        (false, true) => match held(s) {
            Some(0) => format!("{n} keeps a copy of your things. Nothing is there yet."),
            Some(h) => format!("{n} keeps a copy of your things, {} so far.", size(h)),
            None => format!("{n} keeps a copy of your things."),
        },
        (false, false) => offers(n, s.devices.len(), &on(s), s.bytes),
    }
}

/// How long what is let go of stays there.
pub fn days_line(s: &iface::Storing) -> Option<String> {
    let days = s.days.map(days)?;
    Some(if s.mine {
        format!("What {} deletes goes from here {days} later.", s.name)
    } else {
        format!("What you delete goes from there {days} later.")
    })
}

fn days(n: u64) -> String {
    match n {
        1 => "a day".to_owned(),
        n => format!("{n} days"),
    }
}

pub const NOBODY: &str = "You keep a copy for nobody, and nobody keeps one for you.";

/// Under the list: which of this person's devices can keep copies for
/// others now, or why none can, in the service's words.
pub fn can_line(r: &iface::StoringReply) -> String {
    match (&r.can[..], &r.why_not) {
        ([], why) => why.as_deref().unwrap_or_default().to_owned(),
        (can, _) => format!("{} can keep copies for others now.", list_and(can)),
    }
}

/// The button on a trusted contact's page, and the dialog's title.
pub fn offer_button(name: &str) -> String {
    format!("Keep a copy of {name}'s things…")
}

/// Beneath it, before anything is asked of the service.
pub fn offer_why(name: &str) -> String {
    format!("So that nothing is lost if {name}'s devices are. You cannot open it.")
}

/// Said once an offer is made, or changed.
pub fn offered(name: &str, changing: bool) -> String {
    if changing {
        format!("Keeping a copy of {name}'s things, as changed.")
    } else {
        format!("Offered to keep a copy of {name}'s things.")
    }
}

pub fn told(name: &str, sees: &str) -> String {
    format!("{name} is told: {sees}")
}

pub const YES: &str = "Yes, thank you";
pub const NO: &str = "No thanks";
pub const CHANGE: &str = "Change…";
pub const STOP: &str = "Stop…";
pub const STOP_YES: &str = "Stop";
pub const DELETE_NOW: &str = "Delete it now";
pub const UP_TO: &str = "Keep up to";
pub const ON_EACH: &str = "On";
pub const SIZE_WRONG: &str = "Give a size, such as 100 GB.";
/// What is in the field for a new offer: the person's to change.
pub const SIZE_FIRST: &str = "100 GB";

/// "Saint Joseph has room for 412.0 GB."
pub fn room_line(device: &str, room: u64) -> String {
    format!("{device} has room for {}.", size(room))
}

pub fn accepted(name: &str) -> String {
    format!("{name} keeps a copy of your things now.")
}

pub fn declined(name: &str) -> String {
    format!("Declined {name}'s offer.")
}

/// Said once it is stopped, and what was deleted here with it.
pub fn stopped(name: &str, mine: bool, deleted: Option<u64>) -> String {
    match (mine, deleted) {
        (_, Some(n)) => format!("Deleted {name}'s things from this device: {}.", size(n)),
        (true, None) => format!("You no longer keep a copy of {name}'s things."),
        (false, None) => format!("{name} no longer keeps a copy of your things."),
    }
}

/// Asked before Stop.
pub fn stop_title(s: &iface::Storing) -> String {
    if s.mine {
        format!("Stop keeping a copy of {}'s things?", s.name)
    } else {
        format!("Stop {} keeping a copy of your things?", s.name)
    }
}

/// What a Stop leaves. `only` is how many of the person's files would then
/// have one copy, where that can be known ([`one_copy_without`]).
pub fn stop_says(s: &iface::Storing, only: Option<u64>) -> String {
    let n = &s.name;
    if !s.accepted {
        return format!("Your offer to {n} ends. Nothing was kept yet.");
    }
    if s.mine {
        let after = s.days.map_or_else(
            || "after a while".to_owned(),
            |d| format!("after {}", days(d)),
        );
        return format!(
            "You will stop keeping a copy of {n}'s things. {n} is told, and what is here goes \
             {after}."
        );
    }
    let says = format!("{n} will stop keeping a copy of your things.");
    match only {
        Some(1) => format!("{says} 1 file would then have only one copy."),
        Some(k) if k > 1 => format!("{says} {k} files would then have only one copy."),
        _ => says,
    }
}

/// How many files would have one copy without `who`'s: known only where
/// theirs is the only other one, of a device that keeps some or all.
pub fn one_copy_without(c: Option<&iface::Copies>, who: &[u8; 32]) -> Option<u64> {
    let c = c?;
    let partly = c.partly.as_deref().unwrap_or_default();
    let theirs = partly.iter().filter(|k| k.contact.as_ref() == Some(who));
    let files = theirs.map(|k| k.files).max().filter(|n| *n > 0)?;
    let other = c.holders.iter().any(|h| !h.this)
        || partly
            .iter()
            .any(|k| !k.this && k.contact.as_ref() != Some(who) && k.files > 0);
    (!other).then_some(files)
}

/// On the page of someone this person stopped keeping things for, while
/// this device still has them.
pub fn left_line(name: &str, bytes: u64, days_kept: Option<u64>) -> String {
    let goes = days_kept.map_or_else(String::new, |d| {
        format!(" It goes {} after you stopped.", days(d))
    });
    format!(
        "What you kept of {name}'s things is still here, {}.{goes}",
        size(bytes)
    )
}

/// On Help *name* come back, where this person keeps a copy for them (D341).
pub fn kept_comes_back(name: &str) -> String {
    format!("Everything you keep for {name} comes back with it.")
}

/// A size as a person types one: "100 GB", "2MB", "1.5 TB", "1,5 TB". A
/// number with no unit says too little, and is refused.
pub fn size_typed(text: &str) -> Option<u64> {
    let t = text.trim().replace(',', ".");
    let at = t.find(|c: char| !(c.is_ascii_digit() || c == '.'))?;
    let (n, unit) = t.split_at(at);
    let n: f64 = n.parse().ok()?;
    let k = match unit.trim().to_ascii_lowercase().as_str() {
        "kb" => 1e3,
        "mb" => 1e6,
        "gb" | "g" => 1e9,
        "tb" | "t" => 1e12,
        _ => return None,
    };
    let bytes = n * k;
    (bytes >= 1.0 && bytes < (1u64 << 60) as f64).then_some(bytes as u64)
}

/// A size for the field: "100 GB", which [`size_typed`] reads back.
pub fn size_field(bytes: u64) -> String {
    size(bytes).replace(".0 ", " ")
}

// ---- How many copies ----

pub const WANTED: &str = "Copies of what you write";
pub const WANTED_WHY: &str = "On all your devices together";
pub const WANTED_AWAY: &str = "Of those, with other people";
pub const CHOSEN: &str = "Cardinal chose this";
pub const LET_CHOOSE: &str = "Let Cardinal choose";

/// What stands under a number: what it is of, and, where the person has
/// given none (`copies_chosen`, `away_chosen`), that Cardinal chose it.
pub fn chosen_line(by_cardinal: bool, of: &str) -> String {
    match (by_cardinal, of) {
        (false, _) => of.to_owned(),
        (true, "") => CHOSEN.to_owned(),
        (true, o) => format!("{o}. {CHOSEN}"),
    }
}

// ---- Whether there are enough ----

pub const ADD_A_DEVICE: &str = "Add a device";
pub const ASK_SOMEONE: &str = "Ask someone to keep a copy…";
pub const ASK_TITLE: &str = "Ask someone to keep a copy";
pub const ASK_WRITE: &str = "Write to them";
pub const ASK_NOBODY: &str = "There is nobody to ask yet: invite someone you know first.";
/// The message put in the field for the person to send or change.
pub const ASK_MESSAGE: &str = "Could your always-on device keep a copy of my things? You would \
     not be able to open them. In Cardinal, open my name and choose to keep a copy of my things.";

/// Whether there are as many copies as the person wants.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Enough {
    /// One plain sentence.
    pub says: String,
    /// What else is short, or not counted.
    pub more: Vec<String>,
    /// There are too few: the ways to more are offered.
    pub short: bool,
}

fn files(n: u64) -> String {
    match n {
        1 => "1 file".to_owned(),
        n => format!("{n} files"),
    }
}

fn have(n: u64) -> &'static str {
    if n == 1 {
        "has"
    } else {
        "have"
    }
}

/// The one sentence at the top of Storage, from the service's count. It
/// never says all is well of what was not counted, nor that anything is
/// safe: only what copies were seen. The service counts four times a minute:
/// with an `other_device` of the person's listed that the count does not
/// know yet, it is from before that one was added, and is not believed.
pub fn enough(c: Option<&iface::Copies>, other_device: bool) -> Enough {
    let not_counted = Enough {
        says: "Not counted yet.".to_owned(),
        ..Enough::default()
    };
    let Some((c, t)) = c.and_then(|c| Some((c, c.tally.as_ref()?))) else {
        return not_counted;
    };
    let wanted = c.wanted.unwrap_or(1);
    let partly = c.partly.as_deref().unwrap_or_default();
    // Messages and small files are not counted: whether anything else keeps
    // them is.
    if t.files == 0 {
        if c.holders.iter().any(|h| !h.this) || partly.iter().any(|k| !k.this) {
            return Enough {
                says: "You have no large files to count yet.".to_owned(),
                ..Enough::default()
            };
        }
        if other_device {
            return not_counted;
        }
        let short = wanted > 1 || c.wanted_away.unwrap_or(0) > 0;
        return Enough {
            says: "Your things are on this device only.".to_owned(),
            more: short.then(|| WORDS_ALONE.to_owned()).into_iter().collect(),
            short,
        };
    }
    // Whether any other device keeps something, or may be starting to.
    let others = c.holders.iter().any(|h| !h.this) || partly.iter().any(|k| !k.this && k.files > 0);
    let here = c.holders.iter().any(|h| h.this && h.counted)
        || partly.iter().any(|k| k.this && k.files > 0);
    let away = partly.iter().any(|k| k.contact.is_some() && k.files > 0);
    let place = if here && !others {
        ", on this device"
    } else {
        ""
    };
    // With no other keeper each file has one copy, however new it is.
    let one = if here && !others { t.files } else { t.one };
    let young = t.young.unwrap_or(0);
    let mut says = Vec::new();
    if t.none > 0 {
        says.push(format!(
            "{} {} no copy on any device heard from lately.",
            files(t.none),
            have(t.none)
        ));
    }
    if one > 0 && wanted > 1 {
        says.push(format!(
            "{} {} only one copy{place}.",
            files(one),
            have(one)
        ));
    }
    // Those with more than one, or kept in parts, which is all that can be
    // said of them.
    let some = t.fewer.saturating_sub(t.one.max(one) + t.none);
    if some > 0 {
        says.push(format!(
            "{} {} fewer copies than you asked for, {}.",
            files(some),
            have(some),
            size(t.missing_bytes)
        ));
    }
    if c.wanted_away.unwrap_or(0) > 0 {
        if !away {
            says.push("None of your files has a copy away from your own devices.".to_owned());
        } else if t.fewer_away > 0 {
            says.push(format!(
                "{} {} fewer copies with other people than you asked for.",
                files(t.fewer_away),
                have(t.fewer_away)
            ));
        }
    }
    let short = !says.is_empty();
    if short && here && !others {
        says.push(WORDS_ALONE.to_owned());
    }
    if !short {
        let counted = t.files.saturating_sub(young);
        if counted > 0 {
            let all = if young > 0 {
                "Everything else you"
            } else {
                "Everything you"
            };
            says.push(match wanted {
                0 | 1 => format!("{all} wrote has a copy."),
                n => format!("{all} wrote has {n} copies or more."),
            });
        }
    }
    // Too new to judge: said first where nothing else is, never as well.
    if young > 0 && (others || !here) {
        let line = match young {
            1 => "1 file is new, and still being copied.".to_owned(),
            n => format!("{n} files are new, and still being copied."),
        };
        let at = if short { says.len() } else { 0 };
        says.insert(at, line);
    }
    let mut says = says.into_iter();
    Enough {
        says: says.next().unwrap_or(not_counted.says),
        more: says.collect(),
        short,
    }
}

/// One device that keeps the person's files: its name and whose it is, how
/// much it keeps and when it was last heard from, and what to say where a
/// check of it failed.
#[derive(Clone, Debug, PartialEq)]
pub struct KeeperShown {
    pub name: String,
    pub says: String,
    pub failed: Option<String>,
}

/// Who keeps the person's files: the devices meant to keep everything, then
/// those that keep some, contacts' among them.
///
/// Of a contact's device `storing` says how much it holds, which it can tell
/// where it cannot tell whole files, holding them locked.
pub fn keepers(
    c: Option<&iface::Copies>,
    storing: Option<&iface::StoringReply>,
) -> Vec<KeeperShown> {
    let Some(c) = c else { return Vec::new() };
    let heard = |t: Option<u64>| t.map(|t| format!("heard from {}", ago(c.now.saturating_sub(t))));
    let one = |name: String, whose: &str, keeps: &str, heard: Option<String>, failed: bool| {
        let parts = [Some(whose.to_owned()), Some(keeps.to_owned()), heard];
        let parts: Vec<String> = parts.into_iter().flatten().collect();
        KeeperShown {
            says: parts.join(" · "),
            failed: failed
                .then(|| format!("{name} no longer has some of your files. Making another copy.")),
            name,
        }
    };
    let mut out = Vec::new();
    for h in &c.holders {
        let keeps = match &*h.state {
            "copying" => "still copying",
            "missing" => "some of your files",
            "unchecked" => "not checked yet",
            "unconfirmed" => "not heard from lately",
            _ => "everything",
        };
        let last = h.last_pass.max(h.last_fail);
        let (whose, last) = if h.this {
            ("This device", None)
        } else if h.online {
            ("Yours", Some("online".to_owned()))
        } else {
            ("Yours", heard(last))
        };
        out.push(one(
            h.name.clone(),
            whose,
            keeps,
            last,
            h.state == "missing",
        ));
    }
    let all = c.tally.as_ref().map(|t| t.files);
    for k in c.partly.iter().flatten() {
        let locked = |who: [u8; 32]| {
            let s = standing(storing?, &hex(&who), false)?;
            held(s).filter(|n| *n > 0)
        };
        let keeps = match k.files {
            0 => (k.contact.and_then(locked)).map_or_else(|| "nothing yet".to_owned(), size),
            n if Some(n) >= all && all.is_some() => "everything".to_owned(),
            n => files(n),
        };
        let (name, whose) = match (k.contact, k.this) {
            (Some(_), _) => (format!("{}'s device", k.name), "Keeps a copy for you"),
            (None, true) => (k.name.clone(), "This device"),
            (None, false) => (k.name.clone(), "Yours"),
        };
        let last = match (k.this, k.online) {
            (true, _) => None,
            (_, true) => Some("online".to_owned()),
            _ => heard(k.last_heard),
        };
        let failed = k.last_fail.is_some() && k.last_fail > k.last_pass;
        out.push(one(name, whose, &keeps, last, failed));
    }
    out
}

/// "just now", "3 minutes ago", "2 days ago".
fn ago(ms: u64) -> String {
    let some = |n: u64, one: &str| match n {
        1 => format!("1 {one} ago"),
        n => format!("{n} {one}s ago"),
    };
    match ms / 60_000 {
        0 => "just now".to_owned(),
        n @ 1..=59 => some(n, "minute"),
        n @ 60..=1439 => some(n / 60, "hour"),
        n => some(n / 1440, "day"),
    }
}

// ---- A device that is full (D353) ----

pub const LOOK_AGAIN: &str = "Look again";
/// On the card above the chats, which says it once.
pub const OPEN_STORAGE: &str = "Open Storage";

/// A device over the room it may use, and what stays on it: nothing removes
/// what has no other copy.
#[derive(Clone, Debug, PartialEq)]
pub struct Full {
    pub says: String,
    /// The person's other device that is off, which might take them.
    pub turn_on: Option<String>,
}

/// What `status` (`old`) or `free-space` says of this device, `device` by
/// name. `off` are the person's own devices that are off now.
pub fn full(
    only_here: Option<&iface::OnlyHere>,
    unchecked: Option<bool>,
    device: &str,
    off: &[String],
) -> Option<Full> {
    let what = match device.trim() {
        "" => "This device is full.".to_owned(),
        d => format!("This device, {d}, is full."),
    };
    let says = match only_here {
        Some(o) if o.files == 1 => format!(
            "{what} 1 file here, {}, is not on your other devices yet, so removing it to make \
             room would lose it. It stays here until it is somewhere else too.",
            size(o.bytes)
        ),
        Some(o) if o.files > 1 => format!(
            "{what} {} files here, {}, are not on your other devices yet, so removing them to \
             make room would lose them. They stay here until they are somewhere else too.",
            o.files,
            size(o.bytes)
        ),
        _ if unchecked == Some(true) => format!(
            "{what} No other device that keeps your files could be asked just now, so \
             everything here stays until one can."
        ),
        _ => return None,
    };
    let turn_on = match off {
        [] => None,
        [one] => Some(format!("Turn on {one}, if it has room for them.")),
        many => Some(format!(
            "Turn on one of your other devices, if it has room for them: {}.",
            list_and(many)
        )),
    };
    Some(Full { says, turn_on })
}

/// What Look again did.
pub fn looked_again(r: &iface::FreeSpaceReply) -> String {
    let stuck = r.only_here.as_ref().is_some_and(|o| o.files > 0) || r.unchecked == Some(true);
    match (r.bytes, stuck) {
        (0, true) => "Nothing could be removed yet.".to_owned(),
        (0, false) => "There is nothing to remove.".to_owned(),
        (n, _) => format!("Made room: {}.", size(n)),
    }
}

// ---- What the words bring back ----

/// Beside the 24 words wherever they are given or asked for: what they do
/// not bring back by themselves (D333, D341).
pub const WORDS_BRING: &str = "The words bring back who you are. Your files come back only from \
     another device of yours, or from someone who keeps a copy of your things.";
/// On Storage, where nothing else keeps the files.
pub const WORDS_ALONE: &str =
    "If you lost this device, your 24 words would not bring them back by themselves.";

/// What is said of 24 words the service refuses as mistyped, whichever way
/// it puts it; anything else as the service says it.
pub fn words_refused(why: &str) -> String {
    let low = why.to_lowercase();
    if ["checksum", "bip-39", "mistyped"]
        .iter()
        .any(|w| low.contains(w))
    {
        "One of the words is not right. Check each one against your sheet.".to_owned()
    } else {
        why.to_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn storing(mine: bool, accepted: bool, held: Option<u64>) -> iface::Storing {
        iface::Storing {
            bytes: Some(100_000_000_000),
            days: Some(30),
            ..iface::new!(iface::Storing {
                who: [7; 32],
                name: "Ben".into(),
                mine,
                accepted,
                ended: false,
                declined: false,
                devices: vec![iface::StoringDevice {
                    held,
                    ..iface::new!(iface::StoringDevice {
                        name: "Den".into(),
                        outside: true
                    })
                }],
                sees: "".into(),
                keeps: "".into()
            })
        }
    }

    #[test]
    fn what_stands_is_said_each_way() {
        let say = |m, a, h| line(&storing(m, a, h));
        assert_eq!(
            say(true, true, Some(2_100_000)),
            "You keep a copy of Ben's things, 2.1 MB of 100.0 GB."
        );
        assert_eq!(
            say(true, true, None),
            "You keep a copy of Ben's things on Den, up to 100.0 GB."
        );
        assert_eq!(
            say(true, false, None),
            "You offered to keep a copy of Ben's things on Den, up to 100.0 GB. Waiting for an \
             answer."
        );
        assert_eq!(
            say(false, true, Some(2_100_000)),
            "Ben keeps a copy of your things, 2.1 MB so far."
        );
        // A contact's device is known by the start of a key: never named.
        assert_eq!(
            say(false, false, None),
            "Ben offers to keep a copy of your things on one of their devices, up to 100.0 GB."
        );
        let mut two = storing(false, false, None);
        two.devices.push(two.devices[0].clone());
        assert!(line(&two).ends_with("on 2 of their devices, up to 100.0 GB on each."));
    }

    #[test]
    fn what_stands_is_the_last_that_has_not_ended() {
        let mut ended = storing(true, true, Some(5));
        ended.ended = true;
        let mut r = iface::new!(iface::StoringReply {
            storing: vec![ended],
            can: Vec::new()
        });
        let who = hex(&[7; 8]);
        assert!(standing(&r, &who, true).is_none());
        assert_eq!(left_behind(&r, &who).map(|l| l.1), Some(5));
        r.storing.push(storing(true, false, None));
        assert!(standing(&r, &who, true).is_some_and(|s| !s.accepted));
        assert!(left_behind(&r, &who).is_none());
        assert!(standing(&r, &who, false).is_none() && standing(&r, "", true).is_none());
    }

    #[test]
    fn sizes_are_read_as_typed() {
        for (t, n) in [
            ("100 GB", Some(100_000_000_000)),
            (" 2MB", Some(2_000_000)),
            ("1,5 tb", Some(1_500_000_000_000)),
            ("100", None),
            ("GB", None),
            ("0 GB", None),
            ("ten GB", None),
            ("-1 GB", None),
        ] {
            assert_eq!(size_typed(t), n, "{t}");
        }
        assert_eq!(size_field(100_000_000_000), "100 GB");
        assert_eq!(size_typed(&size_field(1_500_000_000)), Some(1_500_000_000));
    }

    fn holder(this: bool, state: &'static str) -> iface::Holder {
        iface::new!(iface::Holder {
            checking: false,
            counted: state == "passed",
            key: [this.into(); 8],
            missed: 0,
            name: if this { "Laptop" } else { "Den" }.into(),
            online: true,
            state: state.into(),
            this
        })
    }

    fn keeper(files: u64, contact: bool) -> iface::Keeper {
        iface::Keeper {
            contact: contact.then_some([9; 32]),
            last_heard: Some(1_000_000),
            ..iface::new!(iface::Keeper {
                key: [3; 8],
                name: if contact { "Ben" } else { "Phone" }.into(),
                this: false,
                online: false,
                files
            })
        }
    }

    /// Ten files, as many short as said.
    fn copies(
        (fewer, one, none, fewer_away, young): (u64, u64, u64, u64, u64),
        holders: Vec<iface::Holder>,
        partly: Vec<iface::Keeper>,
    ) -> iface::Copies {
        iface::Copies {
            wanted: Some(2),
            wanted_away: Some(1),
            tally: Some(iface::Tally {
                young: Some(young),
                ..iface::new!(iface::Tally {
                    files: 10,
                    bytes: 10_000_000,
                    fewer,
                    missing_bytes: fewer * 1_000_000,
                    one,
                    one_bytes: one * 1_000_000,
                    none,
                    fewer_away,
                    room: 1
                })
            }),
            partly: Some(partly),
            ..iface::new!(iface::Copies {
                blobs: 10,
                count: 1,
                eligible: 10,
                holders,
                interval_ms: 1,
                now: 1_180_000,
                older_than_ms: 3_600_000
            })
        }
    }

    #[test]
    fn with_no_large_files_it_is_said_whether_anything_else_keeps_them() {
        let none = |holders, partly, other| {
            let mut c = copies((0, 0, 0, 0, 0), holders, partly);
            c.tally.as_mut().unwrap().files = 0;
            enough(Some(&c), other)
        };
        let me = || holder(true, "passed");
        for e in [none(vec![me()], vec![], false), none(vec![], vec![], false)] {
            assert_eq!(e.says, "Your things are on this device only.");
            assert_eq!(e.more, [WORDS_ALONE]);
            assert!(e.short);
        }
        // Ben's device keeps the messages, which are not counted.
        for e in [
            none(vec![me(), holder(false, "passed")], vec![], true),
            none(vec![me()], vec![keeper(0, true)], false),
        ] {
            assert_eq!(e.says, "You have no large files to count yet.");
            assert!(!e.short && e.more.is_empty());
        }
        // A device just added, which the count does not know yet.
        let e = none(vec![me()], vec![], true);
        assert_eq!((e.says.as_str(), e.short), ("Not counted yet.", false));
    }

    #[test]
    fn whether_there_are_enough_is_one_plain_sentence() {
        assert_eq!(enough(None, false).says, "Not counted yet.");
        let away = "None of your files has a copy away from your own devices.";
        // One device: everything has one copy, however new it is.
        let me = || holder(true, "passed");
        for young in [0, 10] {
            let one = if young == 0 { 10 } else { 0 };
            let e = enough(
                Some(&copies((one, one, 0, one, young), vec![me()], vec![])),
                false,
            );
            assert_eq!(e.says, "10 files have only one copy, on this device.");
            assert_eq!(e.more, [away, WORDS_ALONE]);
            assert!(e.short);
        }
        // Two that keep everything, and nobody else.
        let two = || vec![me(), holder(false, "passed")];
        let e = enough(Some(&copies((0, 0, 0, 10, 0), two(), vec![])), false);
        assert_eq!((e.says.as_str(), e.short), (away, true));
        // Ben has one too: all is as asked.
        let ben = || vec![keeper(10, true)];
        let e = enough(Some(&copies((0, 0, 0, 0, 0), vec![me()], ben())), false);
        assert_eq!(e.says, "Everything you wrote has 2 copies or more.");
        assert!(!e.short && e.more.is_empty());
        // What is new is still being copied: never "everything".
        let e = enough(Some(&copies((0, 0, 0, 0, 3), vec![me()], ben())), false);
        assert_eq!(e.says, "3 files are new, and still being copied.");
        assert_eq!(e.more, ["Everything else you wrote has 2 copies or more."]);
        let e = enough(Some(&copies((0, 0, 0, 0, 10), vec![me()], ben())), false);
        assert_eq!(e.says, "10 files are new, and still being copied.");
        assert!(e.more.is_empty() && !e.short);
        // Some have one, somewhere; and none is worse.
        let e = enough(Some(&copies((1, 1, 0, 0, 0), vec![me()], ben())), false);
        assert_eq!(e.says, "1 file has only one copy.");
        let e = enough(Some(&copies((2, 1, 1, 0, 0), vec![me()], ben())), false);
        assert_eq!(
            e.says,
            "1 file has no copy on any device heard from lately."
        );
        assert_eq!(e.more, ["1 file has only one copy."]);
    }

    #[test]
    fn who_keeps_the_files_is_said_by_name() {
        let mut failed = keeper(4, true);
        (failed.last_pass, failed.last_fail) = (Some(5), Some(6));
        let c = copies(
            (0, 0, 0, 0, 0),
            vec![holder(true, "passed"), holder(false, "copying")],
            vec![keeper(4, false), failed, keeper(10, true)],
        );
        let k = keepers(Some(&c), None);
        let says: Vec<&str> = k.iter().map(|k| k.says.as_str()).collect();
        assert_eq!(
            says,
            [
                "This device · everything",
                "Yours · still copying · online",
                "Yours · 4 files · heard from 3 minutes ago",
                "Keeps a copy for you · 4 files · heard from 3 minutes ago",
                "Keeps a copy for you · everything · heard from 3 minutes ago",
            ]
        );
        assert_eq!(k[3].name, "Ben's device");
        assert_eq!(
            k[3].failed.as_deref(),
            Some("Ben's device no longer has some of your files. Making another copy.")
        );
        assert!(k
            .iter()
            .enumerate()
            .all(|(i, k)| (i == 3) == k.failed.is_some()));
        // Without Ben's, ten files would have one copy only where his is
        // the only other.
        assert_eq!(one_copy_without(Some(&c), &[9; 32]), None);
        let c = copies(
            (0, 0, 0, 0, 0),
            vec![holder(true, "passed")],
            vec![keeper(10, true)],
        );
        assert_eq!(one_copy_without(Some(&c), &[9; 32]), Some(10));
        assert_eq!(one_copy_without(Some(&c), &[8; 32]), None);
    }

    #[test]
    fn a_full_device_says_what_is_stuck() {
        let only = |files| iface::OnlyHere {
            bytes: 3_000_000,
            files,
        };
        assert_eq!(full(None, None, "Laptop", &[]), None);
        assert_eq!(full(Some(&only(0)), Some(false), "Laptop", &[]), None);
        let f = full(Some(&only(2)), Some(false), "Laptop", &["Den".into()]).unwrap();
        assert_eq!(
            f.says,
            "This device, Laptop, is full. 2 files here, 3.0 MB, are not on your other devices \
             yet, so removing them to make room would lose them. They stay here until they are \
             somewhere else too."
        );
        assert_eq!(
            f.turn_on.as_deref(),
            Some("Turn on Den, if it has room for them.")
        );
        let f = full(Some(&only(0)), Some(true), "", &[]).unwrap();
        assert!(f.says.starts_with("This device is full. No other device"));
    }

    #[test]
    fn mistyped_words_are_said_plainly() {
        let plain = "One of the words is not right. Check each one against your sheet.";
        for why in [
            "phrase checksum does not match; check for a mistyped word",
            "Phrase checksum does not match; check for a mistyped word.",
            "word 3 is not in the BIP-39 English list",
        ] {
            assert_eq!(words_refused(why), plain);
        }
        let other = "that device does not know these recovery words";
        assert_eq!(words_refused(other), other);
    }

    /// An offer to keep a copy is a card of its own kind beside one to keep
    /// messages: neither puts the other out, and each is told of once.
    #[test]
    fn an_offer_is_a_card_in_the_conversation() {
        use crate::model::{card_live, cards_from_storing, live_offer, new_offers, CardState};
        let mut s = storing(false, false, None);
        (s.offered_at, s.sees) = (Some(5), "They see how much you keep.".into());
        let mut list = iface::new!(iface::StoringReply {
            storing: vec![s],
            can: Vec::new()
        });
        let cards = cards_from_storing(&list, &hex(&[1; 32]));
        let mail = crate::model::HostCard {
            who: hex(&[7; 32]),
            name: "Ben".into(),
            at: 6,
            mail: true,
            ..Default::default()
        };
        let both = [cards[0].clone(), mail];
        let of: Vec<&_> = both.iter().collect();
        assert!(card_live(&of, 0) && card_live(&of, 1));
        assert_eq!(live_offer(&both, &hex(&[7; 8])).map(|o| o.1), Some(2));
        assert_eq!(
            live_offer(&cards, &hex(&[7; 8])),
            Some(("Offers to keep a copy of your things", 1))
        );
        assert_eq!(new_offers(&both[1..], &cards).len(), 1);
        assert!(new_offers(&both, &cards).is_empty());
        assert_eq!(cards[0].told(), "Ben offers to keep a copy of your things");
        let things = cards[0].things.as_ref().unwrap();
        assert_eq!(things.offer, line(&list.storing[0]));
        assert_eq!(things.sees, "They see how much you keep.");
        // Ended by the other after a yes.
        let e = &mut list.storing[0];
        (e.accepted, e.ended, e.accepted_at) = (true, true, Some(6));
        (e.ended_at, e.ended_by) = (Some(7), Some([7; 32]));
        let c = &cards_from_storing(&list, &hex(&[1; 32]))[0];
        assert_eq!(c.state, CardState::Ended);
        assert_eq!(c.line(), "Ben no longer keeps a copy of your things");
        let c = &cards_from_storing(&list, &hex(&[7; 32]))[0];
        assert_eq!(c.line(), "You stopped Ben keeping a copy of your things");
    }
}
