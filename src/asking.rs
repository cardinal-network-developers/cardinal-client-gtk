//! The words, and what is decided from what the service gives, of the
//! questions that come in a small window of their own: deleting or leaving
//! something (D367), sharing it, and sending a copy of it (D368); and of
//! the card a copy is drawn as in a conversation (`basics/copies.md`).
//! The windows and the card are `ui_asking.rs`'s.

use std::collections::HashMap;

use cardinal_interface as iface;

use crate::api::Refused;
use crate::deleted;
use crate::model;
use crate::programs;

/// Whether a program's question comes in a small window of its own, since
/// the person is at the program that asks.
pub fn in_its_own_window(q: &iface::AppQuestion) -> bool {
    matches!(&*q.asks, "share" | "send-copy" | "leave")
}

/// Something of the person's, by their name for it.
fn named(name: &str) -> &str {
    match name.trim() {
        "" => "it",
        n => n,
    }
}

/// On the card of a question whose window was closed unanswered.
pub fn waits_line(q: &iface::AppQuestion) -> String {
    let program = programs::program_named(&q.name, &q.program);
    let name = named(q.space_name.as_deref().unwrap_or_default());
    match &*q.asks {
        "share" => format!("{program} wants to share {name}."),
        "send-copy" => format!("{program} wants to send a copy of {}.", called(q)),
        _ if q.leaving.as_ref().is_some_and(|l| l.alone) => {
            format!("{program} wants to delete {name}.")
        }
        _ => format!("{program} wants you to leave {name}."),
    }
}

// ---- Deleting and leaving (D367) ----

/// Under "Delete Bread?", of one that ended for the person (D369).
const IT_ENDED: &str = "It ended for you, and this deletes what you kept to read.";

/// Under "Delete Bread?", and said here alone: for how many days it can be
/// brought back, as the service counts them. One that does not say has the
/// window say nothing of it.
fn delete_says(ended: bool, days: Option<u64>) -> String {
    let back = days.map(|n| format!("You can bring it back for {}.", deleted::days(n)));
    let ended = ended.then(|| IT_ENDED.to_owned());
    ended.into_iter().chain(back).collect::<Vec<_>>().join(" ")
}

/// Under "Leave Bread?": for how many days the person can come back by
/// themselves, or who (`ask`) would have to add them.
fn leave_says(days: Option<u64>, ask: Option<&[String]>) -> String {
    let back = match (ask, days) {
        (Some([]), _) => " To come back, one of them would have to add you again.".to_owned(),
        (Some(who), _) => format!(
            " To come back, {} would have to add you again.",
            deleted::or_list(who)
        ),
        (None, Some(n)) => format!(" You can come back for {}.", deleted::days(n)),
        (None, None) => String::new(),
    };
    format!("The others keep it.{back}")
}

pub const DELETE: &str = "Delete";
pub const LEAVE: &str = "Leave";
pub const DELETING: &str = "Deleting…";
pub const LEAVING: &str = "Leaving…";
/// Over the others in it, where the person owns it and no admin stays.
pub const WHO_LOOKS_AFTER: &str = "Who looks after it?";
/// The no to each of them, after which nothing has changed.
pub const CANCEL: &str = "Cancel";

/// Something the person is asked whether to delete or leave, by a program
/// or from Preferences.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Leaving {
    pub name: String,
    /// Nobody else is in it: it is deleted, not left.
    pub alone: bool,
    /// It ended for the person, who has it to read.
    pub ended: bool,
    /// For how many days it can be brought back.
    pub days: Option<u64>,
    /// Who would have to add the person again, where they could not come
    /// back by themselves.
    pub ask: Option<Vec<String>>,
    /// Who may look after it, by their id: a name may be another's too.
    pub choose: Vec<([u8; 8], String)>,
    /// Whom the person's devices have been passing messages between.
    pub relayed: Vec<(String, String)>,
}

impl Leaving {
    /// As a program asks.
    pub fn asked(q: &iface::AppQuestion) -> Leaving {
        Leaving {
            name: q.space_name.clone().unwrap_or_default(),
            choose: q
                .choose_admins
                .iter()
                .flatten()
                .map(|s| (s.id, s.name.clone()))
                .collect(),
            relayed: q
                .relayed_for
                .iter()
                .flatten()
                .map(|p| (p.a.clone(), p.b.clone()))
                .collect(),
            ..q.leaving.as_ref().map(Leaving::does).unwrap_or_default()
        }
    }

    /// From Preferences, by who is in it, and what the service says leaving
    /// does (`does`). Whom the person's devices passed messages between it
    /// says when it is left.
    pub fn of(name: &str, members: &[iface::Member], does: &iface::Leaving) -> Leaving {
        let in_it = || members.iter().filter(|m| model::still_in(m));
        let mut others = in_it().filter(|m| !m.you);
        let mine = in_it().any(|m| m.you && m.role == "owner");
        let stays = others.clone().any(|m| m.role == "admin");
        Leaving {
            name: name.to_owned(),
            choose: if mine && !stays && !does.alone {
                others.by_ref().map(|m| (m.id, m.name.clone())).collect()
            } else {
                Vec::new()
            },
            ..Leaving::does(does)
        }
    }

    fn does(l: &iface::Leaving) -> Leaving {
        Leaving {
            alone: l.alone,
            ended: l.ended,
            days: l.days,
            ask: l.ask.clone(),
            ..Leaving::default()
        }
    }

    /// The question again, with what the service said has to be answered
    /// first; nothing where it said no for another reason.
    pub fn again(&self, r: &Refused) -> Option<Leaving> {
        if r.choose_admins.is_empty() && r.relayed_for.is_empty() {
            return None;
        }
        let mut now = self.clone();
        // someone else is in it, whatever it was when it was asked
        now.alone = false;
        now.ended = false;
        if !r.choose_admins.is_empty() {
            now.choose = r.choose_admins.clone();
        }
        if !r.relayed_for.is_empty() {
            now.relayed = r.relayed_for.clone();
        }
        Some(now)
    }

    pub fn title(&self) -> String {
        format!("{} {}?", self.yes(), named(&self.name))
    }

    pub fn says(&self) -> String {
        if self.alone {
            delete_says(self.ended, self.days)
        } else {
            leave_says(self.days, self.ask.as_deref())
        }
    }

    pub fn yes(&self) -> &'static str {
        if self.alone {
            DELETE
        } else {
            LEAVE
        }
    }

    pub fn doing(&self) -> &'static str {
        if self.alone {
            DELETING
        } else {
            LEAVING
        }
    }

    /// Who may lose touch with whom here once the person has left.
    pub fn may_lose_touch(&self) -> Vec<String> {
        let line =
            |(a, b): &(String, String)| format!("{a} and {b} may lose touch with each other here.");
        self.relayed.iter().map(line).collect()
    }
}

// ---- The person's own name for something (D370) ----

pub const RENAME: &str = "Rename";
pub const RENAMING: &str = "Renaming…";
pub const YOUR_NAME: &str = "Your name for it";
/// Where others are in it. The second half is said before the person
/// confirms: a name meant for oneself would reach whoever is added later.
pub const RENAME_SAYS: &str = "The others keep their own name for it. If you share it with \
    someone new, they get this name.";
/// The most characters of a name (`app-rename`).
pub const LONGEST_NAME: i32 = 120;

pub fn rename_title(name: &str) -> String {
    format!("{RENAME} {}", named(name))
}

/// Whether anyone else is in it.
pub fn others_in(members: &[iface::Member]) -> bool {
    members.iter().any(|m| !m.you && model::still_in(m))
}

pub fn rename(space: &[u8; 32], name: &str) -> iface::AppRenameArgs {
    iface::AppRenameArgs {
        space: Some(crate::records::id(space)),
        name: Some(name.trim().into()),
    }
}

// ---- Sharing, and sending a copy (D368) ----

pub const SHARE_IT: &str = "Share it";
pub const SHARE_IT_SAYS: &str = "Everyone in it sees every change from now on.";
pub const SEND_COPY: &str = "Send a copy";
pub const SEND_COPY_SAYS: &str = "Theirs to keep. What anyone changes later stays their own.";
/// Over the conversations and groups a copy may go to.
pub const SEND_TO: &str = "Send to:";
pub const NOBODY_TO_SEND_TO: &str = "You have no contacts yet, so there is nobody to send it to. \
    Invite someone, and send it once they are here.";
pub const SEND: &str = "Send";
pub const SENDING: &str = "Sending…";
pub const SHARING: &str = "Sharing…";

/// What a copy is called: the one thing it is of, or all of it.
fn called(q: &iface::AppQuestion) -> &str {
    let copy = q.copy.as_ref().map(|c| c.called.as_str());
    let space = q.space_name.as_deref();
    named(
        match &*q.asks {
            "send-copy" => copy.or(space),
            _ => space.or(copy),
        }
        .unwrap_or_default(),
    )
}

/// The window's title: what is shared, or what a copy is sent of.
pub fn share_title(q: &iface::AppQuestion) -> String {
    match &*q.asks {
        "send-copy" => format!("{SEND_COPY} of {}", called(q)),
        _ => format!("Share {}", called(q)),
    }
}

/// Files of this size and more take a while, and room, so their size is
/// said.
const LARGE: u64 = 10_000_000;

/// What a copy holds, in the program's words, and its size where it is
/// large; nothing where there is neither.
pub fn holds_line(holds: Option<&str>, size: u64) -> Option<String> {
    let holds = holds.map(str::trim).filter(|h| !h.is_empty());
    let size = (size >= LARGE).then(|| model::size(size));
    let parts: Vec<String> = holds.map(str::to_owned).into_iter().chain(size).collect();
    (!parts.is_empty()).then(|| parts.join(" · "))
}

/// Why it was not sent, or shared, or left: the service's words as a
/// sentence.
pub fn failed_line(why: &str) -> String {
    model::sentence(why.trim())
}

/// The yes that sends a copy to `space`, a conversation or a group: to a
/// question that could be answered by sharing, one that says it is a copy,
/// so that nothing is shared.
pub fn copy_to(q: &iface::AppQuestion, space: &[u8; 32]) -> iface::AppAnswerArgs {
    iface::AppAnswerArgs {
        id: Some(q.id),
        yes: Some(true),
        space: Some(crate::records::id(space)),
        copy: (&*q.asks == "share").then_some(true),
        ..iface::AppAnswerArgs::new()
    }
}

/// The yes to leaving, with whoever is to look after it, and that the
/// person was told who may lose touch, where they were.
pub fn leave_it(id: u64, admins: &[[u8; 8]], told: bool) -> iface::AppAnswerArgs {
    iface::AppAnswerArgs {
        id: Some(id),
        yes: Some(true),
        admins: (!admins.is_empty())
            .then(|| admins.iter().map(|a| crate::records::id(a)).collect()),
        anyway: told.then_some(true),
        ..iface::AppAnswerArgs::new()
    }
}

// ---- A copy in a conversation (D368) ----

pub const KEEP: &str = "Keep it";
pub const KEEP_IN: &str = "Keep it in…";
pub const A_NEW_ONE: &str = "A new one";
pub const FETCHING: &str = "Fetching…";
pub const DAMAGED: &str = "This copy is damaged and can't be kept.";

/// How keeping a copy goes, from the press until it is kept.
#[derive(Clone, Debug, PartialEq)]
pub enum Keeping {
    Fetching,
    /// It can be tried again.
    Failed(String),
    Damaged,
}

/// What a copy's card says at its head.
pub fn copy_title(c: &iface::MessageCopy) -> String {
    format!("A copy of {}", named(&c.called))
}

/// Whether the message's text says no more than its card does, so that the
/// card stands in its place.
pub fn card_says_it(text: &str, c: &iface::MessageCopy) -> bool {
    let whole = match c.holds.as_deref() {
        Some(h) => format!("A copy of {}, {h}", c.called),
        None => format!("A copy of {}", c.called),
    };
    text.trim() == whole.trim()
}

/// What the person can do with a copy, on its card.
#[derive(Clone, Debug, PartialEq)]
pub enum Offer {
    /// Nothing: it is their own.
    Nothing,
    /// It is kept, in this one of theirs.
    In(iface::AppSpace),
    /// Keep it: a whole one, or one thing with nowhere to go yet.
    Keep,
    /// One thing, which goes with the person's others.
    AddTo(iface::AppSpace),
    /// One thing, and several places it could go.
    Which(Vec<iface::AppSpace>),
}

pub fn offer(c: &iface::MessageCopy, mine: bool) -> Offer {
    if mine {
        return Offer::Nothing;
    }
    if let Some(k) = &c.kept {
        return Offer::In(k.clone());
    }
    match c.spaces.as_deref().unwrap_or_default() {
        _ if !c.thing => Offer::Keep,
        [] => Offer::Keep,
        [one] => Offer::AddTo(one.clone()),
        all => Offer::Which(all.to_vec()),
    }
}

/// A place by name, on a card.
pub fn place(s: &iface::AppSpace) -> &str {
    match s.name.trim() {
        "" => programs::TAKEN_UNNAMED,
        n => n,
    }
}

pub fn add_to(s: &iface::AppSpace) -> String {
    format!("Add to {}", place(s))
}

pub fn kept_in(s: &iface::AppSpace) -> String {
    format!("In {}", place(s))
}

/// Why it was not kept, in words for a person: `from` sent it.
pub fn not_kept(why: &str, from: &str) -> Keeping {
    let why = why.trim();
    if why.starts_with("this copy is malformed") || why.starts_with("it cannot be kept") {
        Keeping::Damaged
    } else if why.starts_with("not all of it is here") {
        Keeping::Failed(format!(
            "Not all of it is here yet. Try again when {from} is online."
        ))
    } else {
        Keeping::Failed(failed_line(why))
    }
}

/// Under a copy that is kept, where no program here opens such things: what
/// the person needs, once, and not as a fault.
pub fn opens_with(from: &str) -> String {
    format!("It opens in the app {from} uses for it, once you have that app here.")
}

/// The programs on this device that have what is the person's in each
/// application: what a kept copy can be opened with.
pub fn programs_of(approvals: &[iface::ApprovalShown]) -> HashMap<[u8; 32], Vec<String>> {
    let mut all: HashMap<[u8; 32], Vec<String>> = HashMap::new();
    for a in approvals.iter().filter(|a| a.this_device && !a.revoked) {
        let Some(app) = a.application else {
            continue;
        };
        let of = all.entry(app).or_default();
        if !of.contains(&a.program) {
            of.push(a.program.clone());
        }
    }
    all
}

#[cfg(test)]
mod tests {
    use super::*;

    fn question(asks: &'static str) -> iface::AppQuestion {
        let mut q = iface::new!(iface::AppQuestion {
            asks: asks.into(),
            id: 4,
            name: "Lists".into(),
            program: "/usr/bin/lists".into(),
            what: String::new(),
        });
        q.space_name = Some("Recipes".into());
        q
    }

    fn does(alone: bool, ended: bool, days: Option<u64>, ask: Option<&[&str]>) -> iface::Leaving {
        let mut l = iface::new!(iface::Leaving { alone, ended });
        l.days = days;
        l.ask = ask.map(|a| a.iter().map(|n| (*n).to_owned()).collect());
        l
    }

    fn space(n: u8, name: &str) -> iface::AppSpace {
        iface::new!(iface::AppSpace {
            name: name.into(),
            space: [n; 32],
        })
    }

    fn copy(thing: bool) -> iface::MessageCopy {
        let mut c = iface::new!(iface::MessageCopy {
            called: "Recipes".into(),
            thing,
            size: 900,
            application: [7; 32],
        });
        c.holds = Some("24 recipes".into());
        c
    }

    #[test]
    fn deleting_and_leaving_say_which_they_are() {
        let mut q = question("leave");
        q.leaving = Some(does(true, false, Some(30), None));
        let l = Leaving::asked(&q);
        assert_eq!((l.title().as_str(), l.yes()), ("Delete Recipes?", "Delete"));
        assert_eq!(l.says(), "You can bring it back for 30 days.");
        assert_eq!(waits_line(&q), "Lists wants to delete Recipes.");
        q.leaving = Some(does(false, false, Some(30), None));
        q.choose_admins = Some(vec![iface::new!(iface::Someone {
            id: [2; 8],
            name: "Ben".into(),
        })]);
        q.relayed_for = Some(vec![iface::new!(iface::RelayedFor {
            a: "Ben".into(),
            a_id: [2; 8],
            b: "Cy".into(),
            b_id: [3; 8],
        })]);
        let l = Leaving::asked(&q);
        assert_eq!((l.title().as_str(), l.yes()), ("Leave Recipes?", "Leave"));
        assert_eq!(
            l.says(),
            "The others keep it. You can come back for 30 days."
        );
        assert_eq!(l.choose, [([2; 8], "Ben".to_owned())]);
        assert_eq!(
            l.may_lose_touch(),
            ["Ben and Cy may lose touch with each other here."]
        );
        assert_eq!(waits_line(&q), "Lists wants you to leave Recipes.");
    }

    #[test]
    fn it_says_how_long_there_is_to_come_back() {
        let says = |l: iface::Leaving| Leaving::of("Bread", &[], &l).says();
        assert_eq!(
            says(does(true, true, Some(30), None)),
            "It ended for you, and this deletes what you kept to read. You can bring it back for \
             30 days."
        );
        assert_eq!(
            says(does(false, false, Some(1), None)),
            "The others keep it. You can come back for 1 day."
        );
        assert_eq!(
            says(does(false, false, Some(30), Some(&["Ben", "Cy"]))),
            "The others keep it. To come back, Ben or Cy would have to add you again."
        );
        // Nothing is said of what the service does not say.
        assert_eq!(says(does(true, false, None, None)), "");
    }

    #[test]
    fn from_preferences_the_owner_chooses_only_where_no_admin_stays() {
        let m = |id: u8, name: &str, role: &'static str, you: bool| {
            iface::new!(iface::Member {
                contact: false,
                id: [id; 8],
                introduce: false,
                left: false,
                name: name.into(),
                role: role.into(),
                you,
            })
        };
        let me = m(1, "Ana", "owner", true);
        let left = does(false, false, Some(30), None);
        let alone = does(true, false, Some(30), None);
        assert!(Leaving::of("Bread", std::slice::from_ref(&me), &alone).alone);
        let l = Leaving::of("Bread", &[me.clone(), m(2, "Ben", "member", false)], &left);
        assert!(!l.alone);
        assert_eq!(l.choose, [([2; 8], "Ben".to_owned())]);
        // One taken out is no other.
        let mut gone = m(2, "Ben", "taken out", false);
        gone.taken_out = Some(true);
        let l = Leaving::of(
            "Bread",
            &[me.clone(), gone, m(3, "Cy", "member", false)],
            &left,
        );
        assert_eq!(l.choose, [([3; 8], "Cy".to_owned())]);
        let l = Leaving::of(
            "Bread",
            &[
                me.clone(),
                m(2, "Ben", "admin", false),
                m(3, "Cy", "member", false),
            ],
            &left,
        );
        assert!(l.choose.is_empty() && !l.alone);
        let l = Leaving::of(
            "Bread",
            &[m(1, "Ana", "member", true), m(2, "Ben", "owner", false)],
            &does(false, false, None, Some(&["Ben"])),
        );
        assert!(l.choose.is_empty() && !l.alone);
        // One that ended has its members as they were, and asks for nobody.
        let l = Leaving::of(
            "Bread",
            &[me, m(2, "Ben", "member", false)],
            &does(true, true, Some(30), None),
        );
        assert!(l.choose.is_empty() && l.alone);
    }

    #[test]
    fn what_the_service_asks_back_is_asked_in_place() {
        let l = Leaving {
            name: "Bread".into(),
            alone: true,
            ..Leaving::default()
        };
        assert_eq!(l.again(&Refused::new(1, "the disk is full")), None);
        let mut r = Refused::new(1, "Who looks after Bread?");
        r.choose_admins = vec![([2; 8], "Ben".into())];
        let now = l.again(&r).unwrap();
        assert!(!now.alone && now.relayed.is_empty());
        assert_eq!(now.choose, r.choose_admins);
        // The next refusal is of the other: what was chosen stays asked.
        let mut r = Refused::new(1, "…");
        r.relayed_for = vec![("Ben".into(), "Cy".into())];
        let then = now.again(&r).unwrap();
        assert_eq!(then.choose, now.choose);
        assert_eq!(then.relayed, r.relayed_for);
    }

    #[test]
    fn a_copy_is_named_for_what_it_is_of() {
        let mut q = question("share");
        q.copy = Some(iface::new!(iface::CopyAsked {
            called: "Recipes".into(),
            thing: false,
            files: 0,
            size: 0,
        }));
        assert_eq!(share_title(&q), "Share Recipes");
        let a = copy_to(&q, &[9; 32]);
        assert_eq!((a.copy, a.people.is_none()), (Some(true), true));
        q.asks = "send-copy".into();
        q.copy.as_mut().unwrap().called = "Tomato soup".into();
        assert_eq!(share_title(&q), "Send a copy of Tomato soup");
        assert_eq!(waits_line(&q), "Lists wants to send a copy of Tomato soup.");
        assert_eq!(copy_to(&q, &[9; 32]).copy, None);
        assert_eq!(holds_line(Some("24 recipes"), 0).unwrap(), "24 recipes");
        assert_eq!(
            holds_line(Some("24 recipes"), 12_000_000).unwrap(),
            "24 recipes · 12.0 MB"
        );
        assert_eq!(holds_line(None, 9_000), None);
    }

    #[test]
    fn a_card_offers_what_can_be_done() {
        let c = copy(false);
        assert_eq!(offer(&c, true), Offer::Nothing);
        assert_eq!(offer(&c, false), Offer::Keep);
        assert!(card_says_it("A copy of Recipes, 24 recipes", &c));
        assert!(!card_says_it("Have these", &c));
        let mut one = copy(true);
        one.spaces = Some(vec![]);
        assert_eq!(offer(&one, false), Offer::Keep);
        one.spaces = Some(vec![space(1, "Recipes")]);
        assert_eq!(offer(&one, false), Offer::AddTo(space(1, "Recipes")));
        assert_eq!(add_to(&space(1, "Recipes")), "Add to Recipes");
        one.spaces = Some(vec![space(1, "Recipes"), space(2, "Suppers")]);
        assert!(matches!(offer(&one, false), Offer::Which(all) if all.len() == 2));
        one.kept = Some(space(2, "Suppers"));
        assert_eq!(offer(&one, false), Offer::In(space(2, "Suppers")));
        assert_eq!(kept_in(&space(2, "Suppers")), "In Suppers");
    }

    #[test]
    fn why_it_was_not_kept_is_in_plain_words() {
        assert_eq!(
            not_kept(
                "not all of it is here, and nobody who has the rest is in touch right now",
                "Ben"
            ),
            Keeping::Failed("Not all of it is here yet. Try again when Ben is online.".into())
        );
        assert_eq!(
            not_kept("this copy is malformed: it is empty", "Ben"),
            Keeping::Damaged
        );
        assert_eq!(
            not_kept("the disk is full", "Ben"),
            Keeping::Failed("The disk is full.".into())
        );
    }
}
