//! What the desktop is told of new messages and calls, decided apart from
//! GTK so that it can be tested: which conversations to notify of, with
//! which words, and which notifications to take away. `notices` puts it on
//! the screen. The rules are the Android app's (`Notify.kt` there), so a
//! person's phone and computer tell of the same things.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::model::{Conversation, Message};
use crate::records::{hex, ChatId};
use cardinal_interface as iface;

/// One message, as a notification shows it.
#[derive(Clone, Debug, PartialEq)]
pub struct Said {
    pub id: String,
    pub mine: bool,
    pub text: String,
    pub time: Option<u64>,
    /// Who wrote it, in a group.
    pub from: Option<String>,
}

/// A message with no words says what came with it instead.
pub fn said_from(m: &Message) -> Said {
    let mut text = m.text.clone();
    if text.trim().is_empty() {
        if let Some(first) = m.attachments.first() {
            text = if first.r#type.starts_with("image/") {
                "Sent a picture".to_owned()
            } else {
                first.name.clone()
            };
            if m.attachments.len() > 1 {
                text = format!("{text} and {} more", m.attachments.len() - 1);
            }
        }
    }
    Said {
        // Kept among what was told of, on this computer's disk, as text.
        id: hex(&m.id),
        mine: m.mine,
        text,
        time: m.time,
        from: if m.mine { None } else { m.from.clone() },
    }
}

/// What is told of in a conversation: every message but those its group's
/// owner took down (D335), which the service does not count as unread
/// either.
pub fn told_of(messages: &[Message]) -> Vec<Said> {
    messages
        .iter()
        .filter(|m| !crate::model::is_taken_down(m))
        .map(said_from)
        .collect()
}

/// One conversation, as the list of people has it: `seen` changes whenever
/// something in it does, so that a conversation the same as last time is
/// not asked for its messages again.
#[derive(Clone, Debug, PartialEq)]
pub struct Talk {
    pub id: String,
    /// Whose it is, as a request about it names it.
    pub chat: ChatId,
    pub name: String,
    pub group: bool,
    pub unread: u64,
    pub seen: String,
}

impl Talk {
    pub fn of(c: &Conversation) -> Talk {
        Talk {
            id: c.id.clone(),
            chat: c.chat,
            name: c.name.clone(),
            group: c.is_group(),
            unread: c.unread,
            seen: format!("{}|{:?}", c.unread, c.last),
        }
    }
}

/// The messages not yet read, as the service counts them: the last
/// `unread` from others. The service moves a read marker, so those after
/// it are the newest of theirs.
pub fn unread_of(messages: &[Said], unread: u64) -> Vec<&Said> {
    let theirs: Vec<&Said> = messages.iter().filter(|m| !m.mine).collect();
    let n = (unread as usize).min(theirs.len());
    theirs[theirs.len() - n..].to_vec()
}

/// What a notification says: who, and what.
#[derive(Clone, Debug, PartialEq)]
pub struct Shown {
    pub title: String,
    pub body: String,
    /// What it shows, to tell whether it would change.
    pub key: String,
}

/// A conversation's notification shows the newest message not yet read:
/// who wrote it (in a group, "Sam in Walk"), and what it says.
pub fn shown(talk: &Talk, waiting: &[&Said]) -> Option<Shown> {
    let last = waiting.last()?;
    let title = match (&last.from, talk.group) {
        (Some(from), true) if !from.is_empty() => format!("{from} in {}", talk.name),
        (_, true) => format!("Someone in {}", talk.name),
        _ => talk.name.clone(),
    };
    let mut body = last.text.clone();
    if waiting.len() > 1 {
        body = format!("{body}\n{} new messages", waiting.len());
    }
    let key = format!("{}|{}|{}", last.id, title, body);
    Some(Shown { title, body, key })
}

#[derive(Clone, Debug, PartialEq)]
pub enum Notice {
    /// No notification for it: take away any there is.
    Withdraw,
    /// Leave it as it is.
    Leave,
    /// Show this; with a sound where `alert`.
    Show(Shown, bool),
}

/// What to do with a conversation's notification, and which messages count
/// as told of after.
#[derive(Clone, Debug, PartialEq)]
pub struct Decision {
    pub notice: Notice,
    pub told: BTreeSet<String>,
}

/// Decides for one conversation. A message is told of once: `told` holds
/// the unread ones already told of, kept across restarts. Never told of:
/// this person's own, from any of their devices; anything in the
/// conversation open in the window while it is in front (`open`); and what
/// was there before the window started telling (`priming`, or older than
/// `primed_at`: messages that come in while a new device catches up).
/// `showing` is what its notification shows now, where there is one.
pub fn decide(
    talk: &Talk,
    messages: &[Said],
    told: &BTreeSet<String>,
    primed_at: u64,
    open: bool,
    priming: bool,
    showing: Option<&str>,
) -> Decision {
    let waiting = unread_of(messages, talk.unread);
    if waiting.is_empty() {
        return Decision {
            notice: Notice::Withdraw,
            told: BTreeSet::new(),
        };
    }
    // Whatever happens now, every unread message has been told of, shown in
    // the open conversation, or was there before: none is told of again.
    let now_told: BTreeSet<String> = waiting.iter().map(|m| m.id.clone()).collect();
    if open {
        return Decision {
            notice: Notice::Withdraw,
            told: now_told,
        };
    }
    let fresh = waiting
        .iter()
        .any(|m| !told.contains(&m.id) && m.time.unwrap_or(u64::MAX) >= primed_at);
    let notice = match shown(talk, &waiting) {
        _ if priming => Notice::Leave,
        Some(s) if fresh => Notice::Show(s, true),
        // Read on another device in part: what is shown follows, quietly.
        Some(s) if showing.is_some_and(|k| k != s.key) => Notice::Show(s, false),
        _ => Notice::Leave,
    };
    Decision {
        notice,
        told: now_told,
    }
}

/// The notification's id for a conversation: a new message replaces it.
pub fn message_id(conversation: &str) -> String {
    format!("message:{conversation}")
}

pub fn missed_id(conversation: &str) -> String {
    format!("missed:{conversation}")
}

pub const RING_ID: &str = "ring";

/// The notification of a copy made on another of the person's devices.
pub const CLIP_ID: &str = "clip";

/// What a copy from another device is told of as: where, and the start of it.
pub fn clip_told(from: &str, text: &str) -> (String, String) {
    let first = text
        .lines()
        .map(str::trim)
        .find(|l| !l.is_empty())
        .unwrap_or("");
    let mut preview: String = first.chars().take(80).collect();
    if first.chars().count() > 80 || text.trim().lines().count() > 1 {
        preview.push('…');
    }
    (format!("Copied on {from}"), preview)
}

/// Whether a copy is to be told of: one made on another device, as the
/// service says, not told of already. `told` is the last one told of.
pub fn clip_is_news(
    clip: &cardinal_interface::ClipReply,
    told: Option<&(String, String)>,
) -> Option<(String, String)> {
    let text = clip.text.as_deref()?;
    let from = clip.from.as_deref()?;
    let now = (from.to_owned(), text.to_owned());
    (clip.here == Some(false) && told != Some(&now)).then_some(now)
}

/// What a ringing call says. A ring that offers video says nothing more:
/// a client that can do video always offers it, so that either side can
/// turn a camera on later, and offering is not asking.
pub fn ringing_line(name: &str) -> String {
    format!("{name} is calling")
}

/// What a call that rang here and was not answered says.
pub fn missed_call_line(name: &str) -> String {
    format!("Missed call from {name}")
}

/// What a ring says, as its notification's title and body: who is calling
/// and that it is a call; in a group, that it is a group call, and which,
/// and who is calling where the service says (a ring passed on names no
/// caller, and none is guessed: the group is said instead).
pub fn ring_says(r: &Ring) -> (String, String) {
    match (r.group, &r.caller) {
        (false, _) => (ringing_line(&r.name), format!("{} call", crate::NAME)),
        (true, Some(caller)) => (
            ringing_line(caller),
            format!("{} · {}", crate::model::GROUP_CALL, r.name),
        ),
        (true, None) => (r.name.clone(), crate::model::GROUP_CALL.to_owned()),
    }
}

/// What a group call that rang here and was not answered says.
pub fn missed_ring_line(r: &Ring) -> String {
    match (r.group, &r.caller) {
        (false, _) => missed_call_line(&r.name),
        (true, Some(caller)) => format!("Missed group call from {caller}"),
        (true, None) => format!("Missed group call in {}", r.name),
    }
}

/// A call, as the service says it, as far as ringing goes.
#[derive(Clone, Debug, PartialEq)]
pub struct Ring {
    pub id: String,
    /// The conversation it is in: a person's id, or a group's.
    pub conversation: String,
    pub name: String,
    /// A call in a group, and who rang, where the service says.
    pub group: bool,
    pub caller: Option<String>,
}

impl Ring {
    /// From the service's `call`; nothing where there is no call. Its id
    /// and its conversation are the window's text, for a notification's
    /// buttons to carry.
    pub fn of(call: Option<&iface::Call>) -> Option<(Ring, String)> {
        let call = call?;
        let conversation = match call.group {
            Some(g) => ChatId::Group(g).key(),
            None => ChatId::Person(call.who).key(),
        };
        let caller = call
            .caller
            .as_ref()
            .filter(|c| !c.name.is_empty() && !c.you)
            .map(|c| c.name.clone());
        Some((
            Ring {
                id: hex(&call.id),
                conversation,
                name: call.name.clone(),
                group: call.group.is_some(),
                caller,
            },
            call.state.to_string(),
        ))
    }
}

/// A call that rang here and then ended, or gave way to another, without
/// being answered here, was missed, unless it was declined here, or the
/// service says how it ended (`ended`) and that was not missed: answered or
/// declined on another of the person's devices. (A service from before 0.1.18
/// does not say, and one answered elsewhere looks missed.) Given the call that
/// was ringing, and the call now: the call ringing now, and the one missed,
/// if any.
pub fn missed_or_not(
    rang: Option<Ring>,
    now: Option<(Ring, String)>,
    declined: Option<&str>,
    ended: Option<&iface::CallEnded>,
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
    let said = ended.filter(|e| hex(&e.id) == was.id).map(|e| &*e.how);
    let not_missed = said.is_some_and(|how| how != "missed");
    if answered || not_missed || declined == Some(was.id.as_str()) {
        return (None, None);
    }
    (None, Some(was))
}

/// What is kept of telling, across restarts, in the window's config
/// directory: when each identity started being told of things, and the
/// unread messages already told of in each conversation.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Told {
    pub primed: BTreeMap<String, u64>,
    pub told: BTreeMap<String, BTreeSet<String>>,
}

impl Told {
    pub fn key(identity: &str, conversation: &str) -> String {
        format!("{identity}:{conversation}")
    }

    pub fn read(text: &str) -> Told {
        serde_json::from_str(text).unwrap_or_default()
    }

    pub fn write(&self) -> String {
        serde_json::to_string_pretty(self).unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_ring_says_who_is_calling_and_nothing_of_video() {
        assert_eq!(ringing_line("Ana"), "Ana is calling");
    }

    fn said(id: &str, mine: bool, time: u64) -> Said {
        Said {
            id: id.into(),
            mine,
            text: format!("text {id}"),
            time: Some(time),
            from: None,
        }
    }

    fn talk(unread: u64) -> Talk {
        Talk {
            id: "abc".into(),
            chat: ChatId::None,
            name: "Sam".into(),
            group: false,
            unread,
            seen: String::new(),
        }
    }

    fn none() -> BTreeSet<String> {
        BTreeSet::new()
    }

    #[test]
    fn a_new_message_is_told_of_with_a_sound() {
        let m = vec![
            said("1", false, 100),
            said("2", true, 200),
            said("3", false, 300),
        ];
        let d = decide(&talk(1), &m, &none(), 50, false, false, None);
        match d.notice {
            Notice::Show(s, alert) => {
                assert!(alert);
                assert_eq!(s.title, "Sam");
                assert_eq!(s.body, "text 3");
            }
            n => panic!("{n:?}"),
        }
        assert_eq!(d.told, ["3".to_owned()].into());
    }

    #[test]
    fn told_once_only() {
        let m = vec![said("1", false, 100)];
        let told = ["1".to_owned()].into();
        let shown = shown(&talk(1), &unread_of(&m, 1)).unwrap();
        let d = decide(&talk(1), &m, &told, 50, false, false, Some(&shown.key));
        assert_eq!(d.notice, Notice::Leave);
        // Taken away by hand, and not brought back.
        let d = decide(&talk(1), &m, &told, 50, false, false, None);
        assert_eq!(d.notice, Notice::Leave);
    }

    #[test]
    fn a_second_message_replaces_with_both_counted() {
        let m = vec![said("1", false, 100), said("2", false, 200)];
        let told = ["1".to_owned()].into();
        match decide(&talk(2), &m, &told, 50, false, false, Some("x")).notice {
            Notice::Show(s, true) => assert_eq!(s.body, "text 2\n2 new messages"),
            n => panic!("{n:?}"),
        }
    }

    #[test]
    fn nothing_unread_withdraws() {
        let m = vec![said("1", false, 100)];
        let d = decide(
            &talk(0),
            &m,
            &["1".to_owned()].into(),
            50,
            false,
            false,
            Some("k"),
        );
        assert_eq!(d.notice, Notice::Withdraw);
        assert!(d.told.is_empty());
    }

    #[test]
    fn own_messages_are_never_told_of() {
        let m = vec![said("1", true, 100)];
        // The service counts only others' as unread; even a count that says
        // otherwise finds nothing of theirs.
        assert_eq!(
            decide(&talk(1), &m, &none(), 0, false, false, None).notice,
            Notice::Withdraw
        );
    }

    #[test]
    fn the_open_conversation_is_not_told_of_and_counts_as_told() {
        let m = vec![said("1", false, 100)];
        let d = decide(&talk(1), &m, &none(), 0, true, false, None);
        assert_eq!(d.notice, Notice::Withdraw);
        assert_eq!(d.told, ["1".to_owned()].into());
    }

    #[test]
    fn the_backlog_at_first_start_is_not_told_of() {
        let m = vec![said("1", false, 100)];
        let d = decide(&talk(1), &m, &none(), 500, false, true, None);
        assert_eq!(d.notice, Notice::Leave);
        assert_eq!(d.told, ["1".to_owned()].into());
        // Nor what was written before then and comes in later.
        let d = decide(&talk(1), &m, &none(), 500, false, false, None);
        assert_eq!(d.notice, Notice::Leave);
        // What was written after is.
        let m = vec![said("2", false, 600)];
        assert!(matches!(
            decide(&talk(1), &m, &none(), 500, false, false, None).notice,
            Notice::Show(_, true)
        ));
    }

    #[test]
    fn read_in_part_elsewhere_follows_quietly() {
        let m = vec![said("1", false, 100), said("2", false, 200)];
        let told = ["1".to_owned(), "2".to_owned()].into();
        let before = shown(&talk(2), &unread_of(&m, 2)).unwrap();
        match decide(&talk(1), &m, &told, 0, false, false, Some(&before.key)).notice {
            Notice::Show(s, false) => assert_eq!(s.body, "text 2"),
            n => panic!("{n:?}"),
        }
    }

    #[test]
    fn a_group_says_who_wrote_where() {
        let mut t = talk(1);
        t.group = true;
        t.name = "Walk".into();
        let mut m = said("1", false, 1);
        m.from = Some("Sam".into());
        assert_eq!(shown(&t, &[&m]).unwrap().title, "Sam in Walk");
    }

    #[test]
    fn a_message_of_files_says_what_came() {
        use crate::records::test::attachment;
        let m = Message {
            time: Some(1),
            attachments: vec![attachment("a.jpg", "image/jpeg")],
            ..crate::records::test::message()
        };
        assert_eq!(said_from(&m).text, "Sent a picture");
        let m = Message {
            time: Some(1),
            attachments: vec![
                attachment("plan.pdf", "application/pdf"),
                attachment("b", ""),
            ],
            ..crate::records::test::message()
        };
        assert_eq!(said_from(&m).text, "plan.pdf and 1 more");
    }

    /// A call, by one byte of its id; between two, with Sam.
    fn call(id: u8, state: &'static str) -> Option<(Ring, String)> {
        let c = iface::Call {
            id: [id; 16],
            who: SAM,
            name: "Sam".into(),
            state: state.into(),
            ..crate::records::test::call()
        };
        Ring::of(Some(&c))
    }

    /// The id of call `n`, as the window holds it.
    fn c(n: u8) -> String {
        crate::records::test::id(n, 16)
    }

    const SAM: [u8; 8] = [0xab, 0xcd, 0xef, 0x01, 0x23, 0x45, 0x67, 0x89];

    fn ended(id: u8, how: &'static str) -> iface::CallEnded {
        crate::records::test::ended([id; 16], how)
    }

    /// D335: one taken down is not told of, and does not take the place of
    /// the message before it, which is the one unread.
    #[test]
    fn a_message_taken_down_is_not_told_of() {
        let m = |n: u8, text: &str| {
            iface::new!(iface::Message {
                attachments: Vec::new(),
                edited: false,
                id: [n; 16],
                mine: false,
                reactions: Vec::new(),
                text: text.into()
            })
        };
        let mut down = m(2, "");
        down.taken_down = Some(true);
        let told = told_of(&[m(1, "hello"), down]);
        let unread = unread_of(&told, 1);
        assert_eq!(unread.len(), 1);
        assert_eq!(unread[0].text, "hello");
    }

    #[test]
    fn a_call_unanswered_is_missed() {
        let (rang, missed) = missed_or_not(None, call(1, "ringing"), None, None);
        assert_eq!(missed, None);
        let rang = rang.unwrap();
        assert_eq!(rang.conversation, crate::records::hex(&SAM));
        let (now, missed) = missed_or_not(Some(rang), None, None, None);
        assert_eq!(now, None);
        assert_eq!(missed.unwrap().name, "Sam");
    }

    #[test]
    fn a_call_answered_or_declined_here_is_not_missed() {
        let rang = missed_or_not(None, call(1, "ringing"), None, None).0;
        assert_eq!(
            missed_or_not(rang.clone(), call(1, "live"), None, None),
            (None, None)
        );
        assert_eq!(
            missed_or_not(rang.clone(), None, Some(&c(1)), None),
            (None, None)
        );
        // Another call going live is not this one answered.
        assert!(missed_or_not(rang, call(2, "live"), None, None).1.is_some());
    }

    #[test]
    fn a_call_taken_on_another_device_is_not_missed() {
        let rang = missed_or_not(None, call(1, "ringing"), None, None).0;
        for how in ["answered_elsewhere", "declined_elsewhere"] {
            let ended = ended(1, how);
            assert_eq!(
                missed_or_not(rang.clone(), None, None, Some(&ended)),
                (None, None)
            );
        }
        let missed = ended(1, "missed");
        assert!(missed_or_not(rang.clone(), None, None, Some(&missed))
            .1
            .is_some());
        // How another call ended says nothing of this one.
        let other = ended(0, "answered_elsewhere");
        assert!(missed_or_not(rang, None, None, Some(&other)).1.is_some());
    }

    #[test]
    fn a_copy_from_another_device_is_told_of_once_by_where_and_its_start() {
        let said = |text: Option<&str>, from: &str, here: bool| cardinal_interface::ClipReply {
            text: text.map(str::to_owned),
            from: Some(from.to_owned()),
            here: Some(here),
            seconds: Some(5),
        };
        let clip = said(Some("first line\nsecond"), "Saint Joseph", false);
        let new = clip_is_news(&clip, None).unwrap();
        let told = clip_told(&new.0, &new.1);
        assert_eq!(
            told,
            (
                "Copied on Saint Joseph".to_owned(),
                "first line…".to_owned()
            )
        );
        assert_eq!(clip_is_news(&clip, Some(&new)), None, "once");
        let mine = said(Some("x"), "carbonite", true);
        assert_eq!(clip_is_news(&mine, None), None, "not one's own");
        assert_eq!(clip_is_news(&said(None, "Saint Joseph", false), None), None);
        let none = cardinal_interface::ClipReply {
            text: None,
            from: None,
            here: None,
            seconds: None,
        };
        assert_eq!(clip_is_news(&none, None), None);
        let long = "x".repeat(100);
        assert_eq!(clip_told("a", &long).1.chars().count(), 81);
        assert_eq!(clip_told("a", "short").1, "short");
    }

    #[test]
    fn a_group_call_is_in_the_group() {
        let ff = crate::records::test::id(0xff, 32);
        let walk = iface::Call {
            who: SAM,
            name: "Walk".into(),
            state: "ringing".into(),
            group: Some([0xff; 32]),
            ..crate::records::test::call()
        };
        let (r, state) = Ring::of(Some(&walk)).unwrap();
        assert_eq!(state, "ringing");
        assert_eq!(r.conversation, format!("g:{ff}"));
        assert!(Ring::of(None).is_none());
    }

    #[test]
    fn a_group_ring_says_it_is_a_group_call_and_who_is_calling() {
        let ring = |name: &str, group: Option<[u8; 32]>, caller| {
            let call = iface::Call {
                who: SAM,
                name: name.into(),
                state: "ringing".into(),
                group,
                caller,
                ..crate::records::test::call()
            };
            Ring::of(Some(&call)).unwrap()
        };
        let ana = iface::Member {
            contact: true,
            ..crate::records::test::member([1; 8], "Ana")
        };
        let (r, _) = ring("Bo, Cy", Some([0xff; 32]), Some(ana));
        assert_eq!(
            ring_says(&r),
            (
                "Ana is calling".to_owned(),
                "Group call · Bo, Cy".to_owned()
            )
        );
        assert_eq!(missed_ring_line(&r), "Missed group call from Ana");
        let (r, _) = ring("Walk", Some([0xff; 32]), None);
        assert_eq!(ring_says(&r), ("Walk".to_owned(), "Group call".to_owned()));
        assert_eq!(missed_ring_line(&r), "Missed group call in Walk");
        let (r, _) = ring("Ana", None, None);
        assert_eq!(
            ring_says(&r),
            (
                "Ana is calling".to_owned(),
                "Cardinal Contact call".to_owned()
            )
        );
        assert_eq!(missed_ring_line(&r), "Missed call from Ana");
    }

    #[test]
    fn what_is_told_is_kept_and_read_back() {
        let mut t = Told::default();
        t.primed.insert("me".into(), 5);
        t.told
            .insert(Told::key("me", "abc"), ["1".to_owned()].into());
        assert_eq!(Told::read(&t.write()), t);
        assert_eq!(Told::read("not json"), Told::default());
    }
}
