//! What programs ask of the person, and what they send into a conversation,
//! as the window shows them (D318, D320, D321): the words of `unshare`,
//! `set-role` and `propose`, the cards drawn under a message from a node of
//! a Basic (`basics/links.md`, `basics/mail.md`), the spaces taken for
//! programs (`app-taken`) and leaving one (`app-leave`).
//!
//! Decides nothing: what to draw from what the service gave.

use std::collections::HashMap;

use cardinal_interface as iface;

use crate::model::{self, Message};

// ---- What a program asks ----

/// What a program's question to change a space does beyond the service's
/// sentence (D321): taking someone out, or letting them only see it, is
/// done by starting the space again without them, or with them as a
/// reader (`spaces.md#succession`), so the others go on in a new one. A
/// writer is made in place, and says nothing more.
pub fn change_note(q: &iface::AppQuestion) -> Option<String> {
    let who = q.who.as_deref().map(str::trim).filter(|w| !w.is_empty());
    let who = who.unwrap_or("them");
    let space = q
        .space_name
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());
    let space = space.unwrap_or("it");
    match (&*q.asks, q.role.as_deref()) {
        ("unshare", _) => Some(format!(
            "Taking {who} out makes a new {space} for everyone else, with everything in it so \
             far. {who} is not in the new one."
        )),
        ("set-role", Some("reader")) => Some(format!(
            "To do that, {space} is made again for everyone, with everything in it so far: in \
             the new one {who} can see it and change nothing."
        )),
        _ => None,
    }
}

/// The yes of a program's question, in the words of what it does.
pub fn yes_words(q: &iface::AppQuestion) -> String {
    let who = q.who.as_deref().map(str::trim).filter(|w| !w.is_empty());
    let who = who.unwrap_or("them");
    let space = q
        .space_name
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());
    match (&*q.asks, q.role.as_deref()) {
        ("share", _) => model::APP_SHARE.to_owned(),
        ("unshare", _) => format!("Take {who} out"),
        ("set-role", Some("reader")) => format!("Only let {who} see it"),
        ("set-role", _) => format!("Let {who} change it"),
        ("propose", _) => PROPOSE_CHOOSE.to_owned(),
        // Handing a space on and stepping out of it (round 1220c): the
        // service's sentence says the rest.
        ("hand-on", _) => match space {
            Some(s) => format!("Hand {s} to {who}"),
            None => format!("Hand it to {who}"),
        },
        _ => model::APP_ALLOW.to_owned(),
    }
}

/// Who asks, under a program's question: the program by the name it gave
/// itself (`hello`), never its file's path, which a person need not read
/// (G34). A program that gave no name is named by its path.
pub fn asked_by(q: &iface::AppQuestion) -> String {
    let name = q.name.trim();
    let program = q.program.trim();
    format!("Asked by {}", if name.is_empty() { program } else { name })
}

/// Under "Details", for whoever wants it: the program's file, where the
/// name it gave itself is something else.
pub fn program_details(q: &iface::AppQuestion) -> Option<String> {
    let (name, program) = (q.name.trim(), q.program.trim());
    (!name.is_empty() && !program.is_empty() && name != program)
        .then(|| format!("Program: {program}"))
}

pub const DETAILS: &str = "Details";

/// What the Details under a question are called, to a screen reader: whose
/// they are, so that they are not taken for a conversation's Details.
pub fn details_of(q: &iface::AppQuestion) -> String {
    format!(
        "{DETAILS} of {}",
        asked_by(q).trim_start_matches("Asked by ")
    )
}

/// The no of a program's question.
pub fn no_words(q: &iface::AppQuestion) -> &'static str {
    match &*q.asks {
        "propose" => PROPOSE_NO,
        _ => model::APP_NO,
    }
}

/// On a message a program proposes: the way to its picker, and its no.
pub const PROPOSE_CHOOSE: &str = "Choose where…";
pub const PROPOSE_NO: &str = "Don't send";
/// The picker's title and question (D318): where the message goes, of the
/// conversations and groups the service lists, first.
pub const PROPOSE_TITLE: &str = "Send a message";
pub const PROPOSE_WHERE: &str = "Where should it go?";
pub const PROPOSE_NEXT: &str = "Next";
pub const PROPOSE_BACK: &str = "Back";
pub const PROPOSE_SEND: &str = "Send";

/// A conversation or group to pick, as the picker lists it: a group says
/// that it is one, so that a person and a group of the same name differ.
pub fn target_words(s: &iface::AppSpace) -> String {
    match s.group {
        Some(true) => format!("{} (group)", s.name),
        _ => s.name.clone(),
    }
}

/// Above what will be sent, once where is picked.
pub fn propose_to(s: &iface::AppSpace) -> String {
    match s.group {
        Some(true) => format!("This goes to everyone in {}:", s.name),
        _ => format!("This goes to {}:", s.name),
    }
}

/// Where a program proposes a node of a kind this window draws no card
/// for: the message still goes as its text says, with the node under it.
pub const PROPOSE_UNKNOWN: &str =
    "It carries something for a program in a format this app doesn't read; the text says what it is.";

// ---- One question for a program (D366) ----

/// The question for all a program's applications at once, which this window
/// asks in a small window of its own.
pub fn asks_for_applications(q: &iface::AppQuestion) -> bool {
    &*q.asks == "applications"
}

/// The small window's title.
pub fn allow_title(q: &iface::AppQuestion) -> String {
    format!("Allow {}?", program_named(&q.name, &q.program))
}

/// A program by the name it gave itself, or by its file where it gave none.
fn program_named<'a>(name: &'a str, program: &'a str) -> &'a str {
    match name.trim() {
        "" => program.trim(),
        n => n,
    }
}

/// Under an application a program asks for: how many of the person's
/// things it has there; nothing where they have none, or where the
/// service's sentence says it already, as it does of the `only` one.
pub fn have_already(n: usize, only: bool, sentence: &str) -> Option<String> {
    let line = format!("You have {n} already.");
    (n > 0 && !(only && sentence.contains(&line))).then_some(line)
}

/// Whether there is anything to choose from.
pub fn may_choose(q: &iface::AppQuestion) -> bool {
    q.applications
        .iter()
        .flatten()
        .any(|a| !a.spaces.is_empty())
}

pub const CHOOSE_WHICH: &str = "Choose which…";
pub const CHOOSE_BACK: &str = "Back";
/// On the card of a question whose small window was closed unanswered.
pub const ANSWER: &str = "Answer…";

/// What is chosen from: a program's applications, each with the person's
/// spaces of it, and whether each is ticked at first.
#[derive(Clone, Debug, PartialEq)]
pub struct Choices {
    pub title: String,
    pub says: String,
    pub of: Vec<(String, Vec<Tick>)>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Tick {
    pub space: [u8; 32],
    pub name: String,
    pub on: bool,
}

/// A space's name where a person picks from several.
fn space_named(s: &iface::AppSpace) -> String {
    match s.name.trim() {
        "" => TAKEN_UNNAMED.to_owned(),
        n => n.to_owned(),
    }
}

fn ticks(spaces: &[iface::AppSpace], on: impl Fn(&iface::AppSpace) -> bool) -> Vec<Tick> {
    let tick = |s: &iface::AppSpace| Tick {
        space: s.space,
        name: space_named(s),
        on: on(s),
    };
    spaces.iter().map(tick).collect()
}

/// Which of the person's things a program that asks may have. All are
/// ticked at first; where it has some already, those.
pub fn choices_asked(q: &iface::AppQuestion) -> Choices {
    let name = program_named(&q.name, &q.program);
    let apps = q.applications.as_deref().unwrap_or_default();
    let has_some = apps
        .iter()
        .flat_map(|a| &a.spaces)
        .any(|s| s.given == Some(true));
    Choices {
        title: format!("What may {name} have?"),
        says: format!("{name} gets what you tick here, and may start new ones."),
        of: apps
            .iter()
            .filter(|a| !a.spaces.is_empty())
            .map(|a| {
                let on = |s: &iface::AppSpace| !has_some || s.given == Some(true);
                (a.title.clone(), ticks(&a.spaces, on))
            })
            .collect(),
    }
}

/// A program the person was asked about, on one device of theirs, with
/// what it may do in each application: Preferences › Programs.
#[derive(Clone, Debug, PartialEq)]
pub struct ProgramShown {
    pub name: String,
    pub program: String,
    /// Where it is, in words.
    pub on: String,
    pub this_device: bool,
    pub apps: Vec<AppAllowed>,
}

/// How much of an application a program has.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Allowed {
    /// Everything of the person's in it, now and later.
    All,
    /// Only what they chose, and what it started.
    Chosen,
    Off,
    /// They said no until it asked no more.
    Refused,
}

impl Allowed {
    pub fn word(self) -> &'static str {
        match self {
            Allowed::All => "All",
            Allowed::Chosen => "Only those chosen",
            Allowed::Off => "Off",
            Allowed::Refused => "Not allowed",
        }
    }
}

/// One application of a program's: what the person may change by its id
/// (`approval-set`).
#[derive(Clone, Debug, PartialEq)]
pub struct AppAllowed {
    pub id: [u8; 16],
    pub title: String,
    pub allowed: Allowed,
    pub change: bool,
    pub spaces: Vec<Tick>,
}

/// The choices of an application, as its button offers them.
pub const SET_ALL: &str = "All, now and later";
pub const SET_CHOSEN: &str = "Only those chosen…";
pub const SET_OFF: &str = "Off";

/// Every program the person was asked about, those of this device first,
/// from the applications' rows of `approvals` and what is `refused`.
/// Approvals from before (D105), for one space each, are not among them.
pub fn programs_shown(
    approvals: &[iface::ApprovalShown],
    refused: &[iface::RefusedProgram],
) -> Vec<ProgramShown> {
    let mut all: Vec<ProgramShown> = Vec::new();
    let mut add = |name: &str, program: &str, on: String, this_device: bool, a: AppAllowed| {
        let name = program_named(name, program).to_owned();
        let same = |p: &&mut ProgramShown| p.program == program && p.name == name && p.on == on;
        match all.iter_mut().find(same) {
            Some(p) => p.apps.push(a),
            None => all.push(ProgramShown {
                name,
                program: program.to_owned(),
                on,
                this_device,
                apps: vec![a],
            }),
        }
    };
    for a in approvals {
        let (Some(every), Some(_)) = (a.all, a.application) else {
            continue;
        };
        let app = AppAllowed {
            id: a.id,
            title: a.title.clone().unwrap_or_else(|| a.covers.clone()),
            allowed: match (a.revoked, every) {
                (true, _) => Allowed::Off,
                (false, true) => Allowed::All,
                (false, false) => Allowed::Chosen,
            },
            change: a.change,
            spaces: ticks(a.spaces.as_deref().unwrap_or_default(), |s| {
                s.given == Some(true)
            }),
        };
        let on = model::on_device(a.this_device, a.device.as_deref());
        add(&a.name, &a.program, on, a.this_device, app);
    }
    for r in refused {
        let app = AppAllowed {
            id: r.id,
            title: r.title.clone(),
            allowed: Allowed::Refused,
            change: r.change,
            // nothing is ticked until the person ticks it
            spaces: ticks(&r.spaces, |s| s.given == Some(true)),
        };
        let on = model::on_device(true, None);
        add(&r.name, &r.program, on, true, app);
    }
    for p in &mut all {
        p.apps.sort_by_key(|a| a.title.to_lowercase());
    }
    all.sort_by_key(|p| (!p.this_device, p.name.to_lowercase(), p.on.clone()));
    all
}

/// Under an application of a program's: what it may do there, in words.
pub fn allowed_line(a: &AppAllowed) -> String {
    let may = if a.change {
        "Can see and change"
    } else {
        "Can see"
    };
    match a.allowed {
        Allowed::All => format!("{may} everything of yours in it, now and later."),
        Allowed::Chosen => {
            let given: Vec<String> = a
                .spaces
                .iter()
                .filter(|s| s.on)
                .map(|s| s.name.clone())
                .collect();
            if given.is_empty() {
                format!("{may} only what it starts itself.")
            } else {
                format!(
                    "{may} {}, and what it starts itself.",
                    model::and_list(&given)
                )
            }
        }
        Allowed::Off => "Has nothing of yours in it.".to_owned(),
        Allowed::Refused => "You said no, and it does not ask any more.".to_owned(),
    }
}

/// Which of an application's spaces a program may have, chosen in
/// Preferences.
pub fn choices_set(p: &ProgramShown, a: &AppAllowed) -> Choices {
    let says = if a.spaces.is_empty() {
        format!(
            "You have nothing in {} yet. {} gets only what it starts itself.",
            a.title, p.name
        )
    } else {
        format!(
            "{} gets what you tick here, and may start new ones.",
            p.name
        )
    };
    Choices {
        title: format!("What may {} have?", p.name),
        says,
        of: if a.spaces.is_empty() {
            Vec::new()
        } else {
            vec![(a.title.clone(), a.spaces.clone())]
        },
    }
}

/// The approvals that are listed one space at a time: those from before a
/// program was asked about once (D366). An application's row is listed
/// with its program, and the spaces that go with it (`under`) not apart.
/// Nor is one for a space the person is in no more: it gives nothing, and
/// has no name to tell it by.
pub fn one_at_a_time(all: &[iface::ApprovalShown], mine: &[[u8; 32]]) -> Vec<iface::ApprovalShown> {
    let left = |a: &iface::ApprovalShown| {
        a.space
            .is_some_and(|s| !mine.contains(&s) && hex::encode(s).starts_with(&a.covers))
    };
    all.iter()
        .filter(|a| a.all.is_none() && a.under.is_none() && !left(a))
        .cloned()
        .collect()
}

pub const ALLOWED_WHY: &str = "What each program may have of yours. Change it here at any time.";
pub const OLDER_TITLE: &str = "Allowed one at a time";
pub const YOURS_TITLE: &str = "What your programs keep";
pub const YOURS_WHY: &str = "Things of yours that programs started or were given, and that you \
     can leave.";

// ---- Cards under a message ----

/// The kind of a link's node (`basics/links.md`), until the Basic is
/// published and named by its document's hash: the hash of its name and
/// draft, as the clipboard's (`cardinal basics clipboard, draft 1`) and a
/// call's video format are named.
pub fn link_kind() -> [u8; 32] {
    *blake3::hash(b"cardinal basics links, draft 1").as_bytes()
}

/// The kind of a letter's heading (`basics/mail.md`), named the same way.
pub fn letter_kind() -> [u8; 32] {
    *blake3::hash(b"cardinal basics mail, draft 1").as_bytes()
}

/// A link (`basics/links.md`): what it is in its writer's words (field
/// 1), the application, by its document's hash (2), and what to open, a
/// URI the application handles (3).
#[derive(Clone, Debug, PartialEq)]
pub struct Link {
    pub title: String,
    pub app: Option<[u8; 32]>,
    pub uri: String,
}

/// What a message carries that is drawn as a card: a letter's subject,
/// a link.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Cards {
    pub subject: Option<String>,
    pub link: Option<Link>,
}

/// The first value of field `key` that decodes: of a field two devices
/// set at once, the first the service gives (D311).
fn value_of(fields: &[iface::BasicField], key: u64) -> Option<cardinal_encoding::Value> {
    fields
        .iter()
        .filter(|f| f.key == key)
        .find_map(|f| cardinal_encoding::decode(&f.value).ok())
}

fn text_of(fields: &[iface::BasicField], key: u64) -> Option<String> {
    value_of(fields, key)?.as_text().map(str::to_owned)
}

/// A link's fields, read: field 3, what to open, is text with a scheme,
/// or it is no link; field 1 is text or nothing; field 2, 32 bytes or
/// nothing.
pub fn link_of(fields: &[iface::BasicField]) -> Option<Link> {
    let uri = text_of(fields, 3)?.trim().to_owned();
    scheme_of(&uri)?;
    let title = text_of(fields, 1).unwrap_or_default().trim().to_owned();
    let app = value_of(fields, 2).and_then(|v| v.as_bytes().and_then(|b| b.try_into().ok()));
    Some(Link { title, app, uri })
}

/// A letter's heading's subject (field 1), where it says one.
pub fn subject_of(fields: &[iface::BasicField]) -> Option<String> {
    let s = text_of(fields, 1)?.trim().to_owned();
    (!s.is_empty()).then_some(s)
}

/// A URI's scheme, in lower case (RFC 3986: a letter, then letters,
/// digits, `+`, `-` and `.`, then `:`).
pub fn scheme_of(uri: &str) -> Option<String> {
    let (scheme, _) = uri.split_once(':')?;
    let mut c = scheme.chars();
    let first = c.next()?;
    (first.is_ascii_alphabetic()
        && c.all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '.')))
    .then(|| scheme.to_ascii_lowercase())
}

/// Whether a link's scheme may be handed to what handles it: never one
/// that opens this computer's own files or runs what the link holds.
pub fn may_open(scheme: &str) -> bool {
    !matches!(scheme, "file" | "data" | "javascript" | "vbscript")
}

/// Whether a node under a message counts as its card: only one the
/// message's own author made (`links.md`, `mail.md`). `person` is the
/// other in a conversation with one person, whose messages name no author.
pub fn counts(m: &Message, node: &iface::BasicNode, person: Option<[u8; 8]>) -> bool {
    if node.parent != m.id {
        return false;
    }
    if m.mine || node.mine {
        return m.mine && node.mine;
    }
    match (m.author, person) {
        (Some(a), _) => node.author == a,
        (None, Some(p)) => node.author == p,
        (None, None) => false,
    }
}

/// The cards of each message, by its id, from the nodes of a link's kind
/// and of a heading's kind in the conversation: of each kind the first
/// that counts, in the order the service gives them (by node id).
pub fn cards(
    messages: &[Message],
    links: &[iface::BasicNode],
    headings: &[iface::BasicNode],
    person: Option<[u8; 8]>,
) -> HashMap<[u8; 16], Cards> {
    let mut out: HashMap<[u8; 16], Cards> = HashMap::new();
    for m in messages {
        let first = |nodes: &[iface::BasicNode]| -> Option<iface::BasicNode> {
            nodes.iter().find(|n| counts(m, n, person)).cloned()
        };
        let link = first(links).and_then(|n| link_of(&n.fields));
        let subject = first(headings).and_then(|n| subject_of(&n.fields));
        if link.is_some() || subject.is_some() {
            out.insert(m.id, Cards { subject, link });
        }
    }
    out
}

/// What a message a program proposes carries under it, drawn as the card
/// it will be once sent (D318): none where its kind is one this window
/// draws no card for, or its fields say nothing it can draw.
pub fn proposed(q: &iface::AppQuestion) -> Option<Cards> {
    let kind = q.kind?;
    let fields = q.fields.as_deref().unwrap_or_default();
    if kind == link_kind() {
        let link = Some(link_of(fields)?);
        Some(Cards {
            link,
            subject: None,
        })
    } else if kind == letter_kind() {
        let subject = Some(subject_of(fields)?);
        Some(Cards {
            subject,
            link: None,
        })
    } else {
        None
    }
}

/// What a link's card says under its title: what opens it here.
pub fn opens_in(handler: &str) -> String {
    format!("Opens in {handler}")
}

pub const LINK_OPEN: &str = "Open";
/// Where what opened it before cannot now.
pub const LINK_GONE: &str = "Nothing on this computer opens it now.";

// ---- Spaces taken for programs (D320) ----

pub const TAKEN_TITLE: &str = "Joined for your programs";
pub const TAKEN_WHY: &str = "What you joined when someone shared it with you. Your programs \
    that may see others of the same kind are given it on every device of yours, without being \
    asked again.";
pub const TAKEN_NONE: &str = "You have joined nothing shared with you for a program.";
pub const TAKEN_REVOKE: &str = "Revoke";
pub const TAKEN_LEAVE: &str = "Leave…";
/// Who is in a space taken for programs, with Add as a contact (D324).
pub const TAKEN_MEMBERS: &str = "Members";

/// The members dialog's title, and its button's whole name.
pub fn members_title(name: &str) -> String {
    format!("Members of {}", name.trim())
}

/// Under the members dialog's title.
pub const MEMBERS_SAYS: &str = "Everyone in it, by the names you see them by. Add as a contact \
    asks someone who is not your contact whether they would like to be one. If they say no, \
    you are not told.";

/// What a space taken for programs is, and which programs here have it.
pub fn taken_line(t: &iface::AppTaken) -> String {
    let app = t
        .application
        .as_deref()
        .map(str::trim)
        .filter(|a| !a.is_empty());
    let what = match (t.revoked, t.programs.as_slice()) {
        (true, _) => "Revoked: no program is given it".to_owned(),
        (false, []) => "No program on this device has it yet".to_owned(),
        (false, p) => format!("Given to {} on this device", model::and_list(p)),
    };
    match app {
        Some(a) => format!("{a}. {what}."),
        None => format!("{what}."),
    }
}

/// Its owner asks the person to take a space taken for programs on
/// (`app-taken` 8, 9; round 1220c): in spaces.md's words, as a group's
/// ask is put, and whether the owner steps out of it.
pub fn take_on_says(t: &iface::AppTaken) -> Option<String> {
    let from = t
        .take_on_from
        .as_deref()
        .map(str::trim)
        .filter(|f| !f.is_empty())?;
    let name = taken_name(t, None);
    Some(if t.owner_leaves == Some(true) {
        format!(
            "{from} wants to hand {name} to you and step out of it. You would look after it. \
             Take it on?"
        )
    } else {
        model::take_on_says(from, &name)
    })
}

/// Said once the person answered (`app-take-on`).
pub fn took_on_line(name: &str, yes: bool) -> String {
    if yes {
        format!("You are taking {name} on. Everyone else in it is offered the one you look after.")
    } else {
        format!("You said no to taking {name} on.")
    }
}

/// A space taken for programs, by name: the service's name for it, or
/// where it gives none (as `app-taken` gives none once it is left), the
/// one it had when it was left from here.
pub fn taken_name(t: &iface::AppTaken, left_as: Option<&str>) -> String {
    let named = Some(t.name.trim())
        .filter(|n| !n.is_empty())
        .or(left_as.map(str::trim).filter(|n| !n.is_empty()));
    named.unwrap_or(TAKEN_UNNAMED).to_owned()
}

pub const TAKEN_UNNAMED: &str = "A space with no name on this device";

/// Leaving an application's space (D321), asked first.
pub fn leave_title(name: &str) -> String {
    format!("Leave {name}?")
}

/// What leaving does, for this person and for whoever else is in it,
/// `others` by the names they are seen by.
pub fn leave_says(others: &[String]) -> String {
    match others {
        [] => "Nobody else is in it. Once you leave, no program of yours is given it, on any of \
               your devices, and you cannot get it back."
            .to_owned(),
        _ => format!(
            "What is changed in it stops coming to you, and your programs are no longer given \
             it, on any of your devices. {} {} it and {} that you left.",
            model::and_list(others),
            if others.len() == 1 { "keeps" } else { "keep" },
            if others.len() == 1 { "sees" } else { "see" },
        ),
    }
}

/// Over the approvals of a space the person is in no more, which has no
/// name of theirs then: the service gives the start of its id.
pub const NOT_IN_IT: &str = "Something you are no longer in";

/// Over the approvals of a space: `covers`, the person's name for it.
pub fn approved_heading(covers: &str, space: Option<[u8; 32]>, mine: bool) -> &str {
    match space {
        Some(s) if !mine && !covers.is_empty() && hex::encode(s).starts_with(covers) => NOT_IN_IT,
        _ => covers,
    }
}

/// Of a share, where the person has no contacts: why there is nobody to
/// pick, and what to do.
pub const NOBODY_TO_SHARE_WITH: &str = "You have no contacts yet, so there is nobody to share it \
    with. Invite someone, and share it once they are here.";
pub const INVITE_SOMEONE: &str = "Invite someone";
pub const NOT_NOW: &str = "Not now";

/// Said once it is left: whom leaving made admins, where any.
pub fn left_line(name: &str, admins: &[String]) -> String {
    model::admins_made_line(admins).unwrap_or_else(|| format!("You left {name}."))
}

/// What `app-leave` asks back, as `group-leave` does (D89): whom to make
/// admins, of those it names, before the owner leaves; or whether to leave
/// anyway, where it says why not. The service says either in a refusal
/// only, so the window reads its sentence.
#[derive(Clone, Debug, PartialEq)]
pub enum LeaveAsks {
    Admins {
        title: String,
        says: String,
        names: Vec<String>,
    },
    Anyway(String),
    No(String),
}

pub fn leave_asks(why: &str) -> LeaveAsks {
    const CHOOSE: &str = "Choose one or more of ";
    const AS_YOU_LEAVE: &str = " to be its admins as you leave.";
    const WHO: &str = "Who looks after ";
    let why = why.trim();
    if let (Some(rest), Some(at)) = (why.strip_prefix(WHO), why.find(CHOOSE)) {
        let q = rest.find('?').map(|q| q + WHO.len()).filter(|q| *q < at);
        if let (Some(q), Some(names)) = (q, why[at + CHOOSE.len()..].strip_suffix(AS_YOU_LEAVE)) {
            let names: Vec<String> = names
                .split(", ")
                .map(str::trim)
                .filter(|n| !n.is_empty())
                .map(str::to_owned)
                .collect();
            if !names.is_empty() {
                return LeaveAsks::Admins {
                    title: why[..=q].to_owned(),
                    says: why[q + 1..at].trim().to_owned(),
                    names,
                };
            }
        }
    }
    if why.ends_with("or leave anyway.") {
        return LeaveAsks::Anyway(why.to_owned());
    }
    LeaveAsks::No(why.to_owned())
}

pub const LEAVE: &str = "Leave";
pub const LEAVE_ANYWAY: &str = "Leave anyway";

#[cfg(test)]
mod tests {
    use super::*;
    use cardinal_encoding::Value;

    fn question(asks: &'static str) -> iface::AppQuestion {
        iface::new!(iface::AppQuestion {
            asks: asks.into(),
            id: 4,
            name: "Calendar".into(),
            program: "/usr/bin/cardinal-calendar".into(),
            what: "Calendar wants something.".into()
        })
    }

    /// D321: the yes says what it does, by name; taking someone out, or
    /// lowering them, says that the others go on in a new space; a raise
    /// says nothing more.
    #[test]
    fn a_change_to_a_space_says_who_what_and_that_a_new_one_is_made() {
        let mut q = question("unshare");
        q.who = Some("Ben".into());
        q.space_name = Some("Kitchen".into());
        assert_eq!(yes_words(&q), "Take Ben out");
        assert_eq!(no_words(&q), "Don't allow");
        let note = change_note(&q).unwrap();
        assert!(note.starts_with("Taking Ben out makes a new Kitchen for everyone else"));
        assert!(note.ends_with("Ben is not in the new one."), "{note}");
        let mut q = question("set-role");
        q.who = Some("Ben".into());
        q.space_name = Some("Kitchen".into());
        q.role = Some("reader".into());
        assert_eq!(yes_words(&q), "Only let Ben see it");
        let note = change_note(&q).unwrap();
        assert!(note.contains("Kitchen is made again"), "{note}");
        assert!(note.contains("Ben can see it and change nothing"), "{note}");
        q.role = Some("writer".into());
        assert_eq!(yes_words(&q), "Let Ben change it");
        assert_eq!(change_note(&q), None);
        // Named by nobody, it still reads.
        let q = question("unshare");
        assert_eq!(yes_words(&q), "Take them out");
        assert!(change_note(&q)
            .unwrap()
            .starts_with("Taking them out makes a new it"));
        // The others as before.
        assert_eq!(yes_words(&question("space")), model::APP_ALLOW);
        assert_eq!(yes_words(&question("share")), model::APP_SHARE);
        assert_eq!(yes_words(&question("propose")), PROPOSE_CHOOSE);
        assert_eq!(no_words(&question("propose")), PROPOSE_NO);
    }

    #[test]
    fn leaving_says_what_happens_for_the_others() {
        assert!(leave_says(&[]).starts_with("Nobody else is in it."));
        assert!(leave_says(&["Ben".into()]).ends_with("Ben keeps it and sees that you left."));
        assert!(leave_says(&["Ben".into(), "Cy".into()])
            .ends_with("Ben and Cy keep it and see that you left."));
        let start = hex::encode([7; 8]);
        assert_eq!(approved_heading(&start, Some([7; 32]), false), NOT_IN_IT);
        assert_eq!(
            approved_heading("Shopping", Some([7; 32]), false),
            "Shopping"
        );
        assert_eq!(
            approved_heading("Shopping", Some([7; 32]), true),
            "Shopping"
        );
        assert_eq!(approved_heading("old", None, false), "old");
    }

    fn space(n: u8, name: &str, given: Option<bool>) -> iface::AppSpace {
        iface::AppSpace {
            given,
            ..iface::new!(iface::AppSpace {
                name: name.into(),
                space: [n; 32]
            })
        }
    }

    /// D366: one question for all a program's applications; what is there
    /// already is ticked where the person chooses, all of it at first.
    #[test]
    fn a_program_is_asked_about_once_with_what_is_there_to_choose_from() {
        let app = |title: &str, spaces| {
            iface::new!(iface::AskedApplication {
                application: [1; 32],
                title: title.into(),
                sentence: "What is to be done.".into(),
                spaces: spaces
            })
        };
        let mut q = question("applications");
        assert!(asks_for_applications(&q) && !asks_for_applications(&question("share")));
        assert_eq!(allow_title(&q), "Allow Calendar?");
        q.applications = Some(vec![app("Chores", vec![]), app("Recipes", vec![])]);
        assert!(!may_choose(&q));
        let two = vec![space(1, "Baking", None), space(2, " ", None)];
        q.applications = Some(vec![app("Chores", vec![]), app("Recipes", two)]);
        assert!(may_choose(&q));
        let c = choices_asked(&q);
        // Only where there is something, each ticked.
        assert_eq!(c.of.len(), 1);
        assert_eq!(c.of[0].0, "Recipes");
        assert!(c.of[0].1.iter().all(|t| t.on));
        assert_eq!(c.of[0].1[1].name, TAKEN_UNNAMED);
        // One that has some already, and asks for more: those.
        let some = vec![space(1, "Baking", Some(true)), space(2, "Soups", None)];
        q.applications = Some(vec![app("Recipes", some)]);
        let on: Vec<bool> = choices_asked(&q).of[0].1.iter().map(|t| t.on).collect();
        assert_eq!(on, [true, false]);
        assert_eq!(have_already(0, false, ""), None);
        let three = Some("You have 3 already.".to_owned());
        let sentence = "Lists wants to keep your things in Cardinal. You have 3 already.";
        assert_eq!(have_already(3, false, sentence), three);
        assert_eq!(have_already(3, true, sentence), None);
        assert_eq!(have_already(3, true, "Lists wants more."), three);
    }

    /// D366: Preferences lists each program once, by device, with how much
    /// of each application it has; what was refused can be allowed there;
    /// and approvals from before, for one space each, are apart.
    #[test]
    fn a_program_is_listed_once_with_how_much_of_each_application_it_has() {
        let approval =
            |title: &str, all: Option<bool>, revoked: bool, here: bool| iface::ApprovalShown {
                device: Some("Laptop".into()),
                application: all.map(|_| [1; 32]),
                title: Some(title.into()),
                all,
                spaces: Some(vec![
                    space(1, "Baking", Some(true)),
                    space(2, "Soups", Some(false)),
                ]),
                ..iface::new!(iface::ApprovalShown {
                    change: true,
                    covers: "x".into(),
                    id: [4; 16],
                    name: "Lists".into(),
                    program: "/usr/bin/lists".into(),
                    revoked: revoked,
                    this_device: here
                })
            };
        let refused = iface::new!(iface::RefusedProgram {
            id: [5; 16],
            program: "/usr/bin/lists".into(),
            name: "Lists".into(),
            application: [2; 32],
            title: "Chores".into(),
            change: true,
            spaces: vec![]
        });
        let all = [
            approval("Recipes", Some(true), false, false),
            approval("Recipes", Some(false), false, true),
            approval("Shopping", Some(true), true, true),
            // from before
            approval("Old", None, false, true),
        ];
        let shown = programs_shown(&all, &[refused]);
        assert_eq!(shown.len(), 2);
        assert_eq!(
            (shown[0].on.as_str(), shown[0].apps.len()),
            ("on this device", 3)
        );
        assert_eq!(shown[1].on, "on Laptop");
        let lines: Vec<(&str, &str, String)> = shown[0]
            .apps
            .iter()
            .map(|a| (a.title.as_str(), a.allowed.word(), allowed_line(a)))
            .collect();
        assert_eq!(
            lines,
            [
                (
                    "Chores",
                    "Not allowed",
                    "You said no, and it does not ask any more.".to_owned()
                ),
                (
                    "Recipes",
                    "Only those chosen",
                    "Can see and change Baking, and what it starts itself.".to_owned()
                ),
                ("Shopping", "Off", "Has nothing of yours in it.".to_owned()),
            ]
        );
        assert_eq!(
            allowed_line(&shown[1].apps[0]),
            "Can see and change everything of yours in it, now and later."
        );
        let c = choices_set(&shown[0], &shown[0].apps[0]);
        assert!(c.of.is_empty() && c.says.starts_with("You have nothing in Chores yet."));
        // One space at a time: from before, of what the person is in still.
        let mut old = approval("Old", None, false, true);
        old.space = Some([7; 32]);
        old.covers = "Kitchen".into();
        let mut left = old.clone();
        left.covers = hex::encode([7; 8]);
        let mut under = old.clone();
        under.under = Some([4; 16]);
        let listed = one_at_a_time(&[all[0].clone(), old.clone(), left.clone(), under], &[]);
        assert_eq!(listed, [old]);
        assert_eq!(one_at_a_time(&[left], &[[7; 32]]).len(), 1);
    }

    /// D318: a group is said to be one where it is listed to pick.
    #[test]
    fn the_picker_says_which_are_groups() {
        let ben = iface::new!(iface::AppSpace {
            name: "Ben".into(),
            space: [1; 32]
        });
        let mut club = iface::new!(iface::AppSpace {
            name: "Club".into(),
            space: [2; 32]
        });
        club.group = Some(true);
        assert_eq!(target_words(&ben), "Ben");
        assert_eq!(target_words(&club), "Club (group)");
        assert_eq!(propose_to(&ben), "This goes to Ben:");
        assert_eq!(propose_to(&club), "This goes to everyone in Club:");
        // A yes names one of those listed, never none (D318).
        let mut q = question("propose");
        q.spaces = Some(vec![ben.clone(), club]);
        assert!(!model::app_yes_ready(&q, None, 0));
        assert!(!model::app_yes_ready(&q, Some(&[9; 32]), 0));
        assert!(model::app_yes_ready(&q, Some(&[1; 32]), 0));
        // Even where only one is listed, the person picks it.
        q.spaces = Some(vec![ben]);
        assert_eq!(model::app_space_picked(&q, None), None);
        assert!(!model::app_yes_ready(&q, None, 0));
        // A space question still takes the only one.
        let mut s = question("space");
        s.spaces = q.spaces.clone();
        assert_eq!(model::app_space_picked(&s, None), Some([1; 32]));
    }

    fn field(key: u64, v: impl Into<Value>) -> iface::BasicField {
        iface::BasicField {
            key,
            value: v.into().encode().into(),
        }
    }

    fn node(id: u8, parent: [u8; 16], author: [u8; 8], mine: bool) -> iface::BasicNode {
        iface::BasicNode {
            id: [id; 16],
            parent,
            author,
            mine,
            fields: Vec::new(),
        }
    }

    fn message(id: u8, mine: bool, author: Option<[u8; 8]>) -> Message {
        let mut m = iface::new!(iface::Message {
            attachments: Vec::new(),
            edited: false,
            id: [id; 16],
            mine,
            reactions: Vec::new(),
            text: "Join my game cardinal-game:open?x".into()
        });
        m.author = author;
        m
    }

    /// A message proposed is drawn as it will be sent: a link, a letter's
    /// subject, or, of a kind this window does not draw, its text alone.
    #[test]
    fn a_proposed_message_is_drawn_from_its_kind_and_fields() {
        let mut q = question("propose");
        assert_eq!(proposed(&q), None);
        q.kind = Some(link_kind());
        q.fields = Some(vec![
            field(1, "Party"),
            field(3, "cardinal-guests:open?p=1"),
        ]);
        let c = proposed(&q).unwrap();
        assert_eq!(c.link.unwrap().uri, "cardinal-guests:open?p=1");
        q.kind = Some(letter_kind());
        assert_eq!(proposed(&q).unwrap().subject.as_deref(), Some("Party"));
        q.kind = Some([3; 32]);
        assert_eq!(proposed(&q), None);
        // A link with nothing to open draws none.
        q.kind = Some(link_kind());
        q.fields = Some(vec![field(1, "Party")]);
        assert_eq!(proposed(&q), None);
    }

    /// The kinds this window reads are named as the Basics' drafts; the
    /// drives name them by these values.
    #[test]
    fn the_kinds_are_named_by_their_drafts() {
        assert_eq!(hex::encode(link_kind()), LINK_KIND_HEX);
        assert_eq!(hex::encode(letter_kind()), LETTER_KIND_HEX);
    }

    const LINK_KIND_HEX: &str = "643e1cafbbec81ebadc4c443ca91aa38dab92e5f456d33d5060ef269a8bfc075";
    const LETTER_KIND_HEX: &str =
        "e57274eeb2d43d6d0713a99a035ab72c9b6b369ccb264602eced4840af727fe6";

    /// A link (`basics/links.md`) is read from its fields as their
    /// encodings: field 3 a URI with a scheme, else no link.
    #[test]
    fn a_link_is_read_from_its_fields() {
        let app = [7u8; 32];
        let fields = vec![
            field(1, "Join my world"),
            field(2, app.to_vec()),
            field(3, "cardinal-game:open?app=ab&space=cd"),
        ];
        let l = link_of(&fields).unwrap();
        assert_eq!(l.title, "Join my world");
        assert_eq!(l.app, Some(app));
        assert_eq!(l.uri, "cardinal-game:open?app=ab&space=cd");
        // Two values of a field: the first.
        let mut two = fields.clone();
        two.insert(1, field(1, "Second"));
        assert_eq!(link_of(&two).unwrap().title, "Join my world");
        // A URI with no scheme, or not text: no link.
        assert_eq!(link_of(&[field(3, "no scheme here")]), None);
        assert_eq!(link_of(&[field(3, 42u64)]), None);
        assert_eq!(link_of(&[field(1, "Only a title")]), None);
        // An application of the wrong size is none.
        let odd = link_of(&[field(2, vec![1u8; 3]), field(3, "x-y:z")]).unwrap();
        assert_eq!((odd.app, odd.title.as_str()), (None, ""));
        // A value that is not an encoding is passed over.
        let bad = iface::BasicField {
            key: 3,
            value: vec![0xff, 0xff].into(),
        };
        assert_eq!(link_of(&[bad]), None);
        assert_eq!(
            subject_of(&[field(1, " Budget 2027 ")]).as_deref(),
            Some("Budget 2027")
        );
        assert_eq!(subject_of(&[field(1, " ")]), None);
    }

    #[test]
    fn a_scheme_is_read_as_rfc_3986_says() {
        assert_eq!(
            scheme_of("cardinal-calendar:open?x").as_deref(),
            Some("cardinal-calendar")
        );
        assert_eq!(scheme_of("HTTPS://example.org").as_deref(), Some("https"));
        assert_eq!(scheme_of("a+b.c-d:x").as_deref(), Some("a+b.c-d"));
        assert_eq!(scheme_of("1abc:x"), None);
        assert_eq!(scheme_of(":x"), None);
        assert_eq!(scheme_of("no colon"), None);
        assert_eq!(scheme_of("sp ace:x"), None);
        assert!(may_open("cardinal-calendar") && may_open("https"));
        assert!(!may_open("file") && !may_open("data") && !may_open("javascript"));
    }

    /// Only a node the message's own author made counts, and of several
    /// the first; one under another message is that one's.
    #[test]
    fn a_card_counts_only_where_the_message_s_author_made_it() {
        let ben = [0xbe; 8];
        let cy = [0xc1; 8];
        let mine = message(1, true, None);
        let bens = message(2, false, None);
        let in_group = message(3, false, Some(cy));
        assert!(counts(&mine, &node(9, [1; 16], [0; 8], true), Some(ben)));
        assert!(!counts(&mine, &node(9, [1; 16], ben, false), Some(ben)));
        assert!(counts(&bens, &node(9, [2; 16], ben, false), Some(ben)));
        assert!(!counts(&bens, &node(9, [2; 16], [0; 8], true), Some(ben)));
        assert!(!counts(&bens, &node(9, [2; 16], cy, false), Some(ben)));
        assert!(!counts(&bens, &node(9, [1; 16], ben, false), Some(ben)));
        // In a group, by the message's author; nobody known, nothing counts.
        assert!(counts(&in_group, &node(9, [3; 16], cy, false), None));
        assert!(!counts(&in_group, &node(9, [3; 16], ben, false), None));
        assert!(!counts(&bens, &node(9, [2; 16], ben, false), None));

        let link = |id: u8, parent: u8, author: [u8; 8], title: &str| {
            let mut n = node(id, [parent; 16], author, false);
            n.fields = vec![field(1, title), field(3, "cardinal-game:open")];
            n
        };
        let mut heading = node(20, [2; 16], ben, false);
        heading.fields = vec![field(1, "About Saturday")];
        let all = cards(
            &[mine, bens, in_group],
            &[
                link(5, 2, cy, "Not his"),
                link(6, 2, ben, "First"),
                link(7, 2, ben, "Second"),
            ],
            &[heading],
            Some(ben),
        );
        assert_eq!(all.len(), 1);
        let c = &all[&[2; 16]];
        assert_eq!(c.link.as_ref().unwrap().title, "First");
        assert_eq!(c.subject.as_deref(), Some("About Saturday"));
    }

    fn taken(app: Option<&str>, revoked: bool, programs: &[&str]) -> iface::AppTaken {
        iface::AppTaken {
            id: [1; 16],
            space: [2; 32],
            name: "Kitchen".into(),
            application: app.map(str::to_owned),
            revoked,
            programs: programs.iter().map(|p| (*p).to_owned()).collect(),
            left: None,
            take_on_from: None,
            owner_leaves: None,
        }
    }

    /// D320: what each space taken is, and which programs here have it.
    #[test]
    fn a_space_taken_says_which_programs_have_it() {
        assert_eq!(
            taken_line(&taken(Some("Calendar"), false, &["Cardinal Calendar"])),
            "Calendar. Given to Cardinal Calendar on this device."
        );
        assert_eq!(
            taken_line(&taken(Some("Calendar"), false, &["A", "B"])),
            "Calendar. Given to A and B on this device."
        );
        assert_eq!(
            taken_line(&taken(Some("Calendar"), false, &[])),
            "Calendar. No program on this device has it yet."
        );
        assert_eq!(
            taken_line(&taken(None, true, &["A"])),
            "Revoked: no program is given it."
        );
    }

    /// G34: who asks is the program by the name it gave itself, never its
    /// file's path, which waits under Details; a program that gave no name
    /// is named by its path, with no Details.
    #[test]
    fn a_program_is_named_by_the_name_it_gave_itself() {
        let q = question("space");
        assert_eq!(asked_by(&q), "Asked by Calendar");
        assert!(!asked_by(&q).contains('/'));
        assert_eq!(
            model::app_question_lines(&q),
            (
                "Calendar wants something.".to_owned(),
                "Asked by Calendar".to_owned()
            )
        );
        assert_eq!(
            program_details(&q).as_deref(),
            Some("Program: /usr/bin/cardinal-calendar")
        );
        let mut nameless = question("space");
        nameless.name = " ".into();
        assert_eq!(asked_by(&nameless), "Asked by /usr/bin/cardinal-calendar");
        assert_eq!(program_details(&nameless), None);
        assert_eq!(details_of(&q), "Details of Calendar");
    }

    /// Round 1220c: a program asks to hand a space on and step out; the
    /// card is the service's sentence, its yes says what it does.
    #[test]
    fn handing_on_says_to_whom() {
        let mut q = question("hand-on");
        q.who = Some("Ana".into());
        q.space_name = Some("Boats".into());
        assert_eq!(yes_words(&q), "Hand Boats to Ana");
        assert_eq!(no_words(&q), model::APP_NO);
        assert_eq!(change_note(&q), None);
        assert!(model::app_yes_ready(&q, None, 0));
        q.space_name = None;
        assert_eq!(yes_words(&q), "Hand it to Ana");
    }

    /// Round 1220c: the owner's ask to take a space on, in spaces.md's
    /// words, saying whether they step out; nothing where none asks.
    #[test]
    fn an_owner_asks_the_person_to_take_a_space_on() {
        let mut t = taken(Some("Guests"), false, &[]);
        assert_eq!(take_on_says(&t), None);
        t.take_on_from = Some("Ben".into());
        t.owner_leaves = Some(true);
        assert_eq!(
            take_on_says(&t).as_deref(),
            Some(
                "Ben wants to hand Kitchen to you and step out of it. You would look after it. \
                 Take it on?"
            )
        );
        t.owner_leaves = None;
        assert_eq!(
            take_on_says(&t).as_deref(),
            Some("Ben wants to hand Kitchen to you. You would look after it. Take it on?")
        );
        assert_eq!(
            took_on_line("Kitchen", false),
            "You said no to taking Kitchen on."
        );
        assert!(took_on_line("Kitchen", true).starts_with("You are taking Kitchen on."));
    }

    /// Round 1220c: a space handed on in place of one the person took is
    /// offered in the service's words of how, in place of who offered it.
    #[test]
    fn a_space_handed_on_is_offered_in_the_service_s_words() {
        let mut o = iface::new!(iface::AppOffer {
            from: "Ana".into(),
            name: "Boats".into(),
            space: [3; 32]
        });
        o.handed_on = Some("Ben handed Boats to Ana and stepped out of it".into());
        assert_eq!(
            model::app_offer_lines(&o),
            ["Ben handed Boats to Ana and stepped out of it."]
        );
        o.application = Some("Guests".into());
        assert_eq!(
            model::app_offer_lines(&o),
            ["Ben handed Boats to Ana and stepped out of it. In Guests."]
        );
    }

    /// Once left, `app-taken` gives no name: the one it had is kept.
    #[test]
    fn a_space_left_keeps_its_name() {
        let mut t = taken(Some("Guests"), true, &[]);
        assert_eq!(taken_name(&t, Some("Old")), "Kitchen");
        t.name = String::new();
        assert_eq!(taken_name(&t, Some("Picnic")), "Picnic");
        assert_eq!(taken_name(&t, None), TAKEN_UNNAMED);
    }

    /// D321: leaving asks back what `group-leave` asks, read from the
    /// service's own sentences (`groups.rs` `leave_found`).
    #[test]
    fn leaving_asks_back_whom_to_make_admins_or_whether_to_leave_anyway() {
        let why = "Who looks after Kitchen? You own it, and once you leave nobody in it can add \
                   anyone, you included. Choose one or more of Ben, Cy to be its admins as you \
                   leave.";
        match leave_asks(why) {
            LeaveAsks::Admins { title, says, names } => {
                assert_eq!(title, "Who looks after Kitchen?");
                assert_eq!(
                    says,
                    "You own it, and once you leave nobody in it can add anyone, you included."
                );
                assert_eq!(names, ["Ben", "Cy"]);
            }
            other => panic!("{other:?}"),
        }
        let why = "Your devices have been passing messages between Ben and Cy, and neither has \
                   named a host in Kitchen. They may not reach each other once you leave. \
                   Introduce them to each other first, or leave anyway.";
        assert_eq!(leave_asks(why), LeaveAsks::Anyway(why.to_owned()));
        let why = "you are in no application's space 0123abcd";
        assert_eq!(leave_asks(why), LeaveAsks::No(why.to_owned()));
        assert_eq!(left_line("Kitchen", &[]), "You left Kitchen.");
        assert_eq!(
            left_line("Kitchen", &["Ben".into()]),
            "You left. Ben looks after it now."
        );
    }
}
