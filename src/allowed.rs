//! Preferences › Programs (D366): what each program may have of the
//! person's, and what they have, one question to a page. The first page
//! only opens the others: a program's, with a row for each kind of thing,
//! which opens how much of it the program has; a kind's, with each thing of
//! it, which opens who is in it, which programs may see it, and Rename… and
//! Leave…; and what was deleted. The pages are `ui_allowed.rs`'s.
//!
//! Decides nothing: what each page shows from what the service gave, and
//! what a choice on it asks of the service.

use cardinal_interface as iface;

use crate::deleted;
use crate::model;
pub use crate::programs::Tick;
use crate::programs::{program_named, taken_name, ticks};

pub const PROGRAMS: &str = "Programs you allowed";
pub const THINGS: &str = "Your things";
/// Where no program has anything.
pub const NONE_YET: &str = "No program may see anything of yours.";
/// Of something whose application is not known here.
pub const OTHER: &str = "Other things";
/// Under a program that has nothing now.
pub const NOTHING: &str = "Nothing of yours";
/// At the foot of a program's page.
pub const TAKE_ALL: &str = "Take everything back";
/// Beside what a program was given one at a time, before D366.
pub const TAKE_BACK: &str = "Take back";
pub const DETAILS: &str = "Details";
/// What an approval from before D105 covers now.
pub const COVERS_NOTHING: &str = "Allowed long ago, and gives nothing now";

/// How much of a kind of thing a program has, as its page offers it.
pub const ALL: &str = "All, now and later";
pub const SOME: &str = "Only those you choose";
pub const NONE: &str = "None";
/// Under those chosen.
pub const AND_ITS_OWN: &str = "It also has what it starts itself.";
pub const REFUSED: &str = "You said no, and it does not ask any more.";

/// On the page of one thing.
pub const WHO: &str = "Who is in it";
pub const ONLY_YOU: &str = "Only you";
pub const MAY_SEE: &str = "Programs that may see it";
pub const NO_PROGRAM: &str = "None";
/// Beside a program that may not change it.
pub const ONLY_SEE: &str = "Can see it, and change nothing";
/// Over the people in it, where one can be added.
pub const ADDING: &str = "Add as a contact asks them first. If they say no, you are not told.";

/// How much of a kind of thing a program has.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Allowed {
    /// Everything of the person's in it, now and later.
    All,
    /// Only what they chose, and what it started.
    Some,
    None,
    /// They said no until it asked no more.
    Refused,
}

impl Allowed {
    pub fn word(self) -> &'static str {
        match self {
            Allowed::All => "All",
            Allowed::Some => "Some",
            Allowed::None | Allowed::Refused => "None",
        }
    }

    pub fn any(self) -> bool {
        matches!(self, Allowed::All | Allowed::Some)
    }
}

/// One kind of thing a program uses, by its application, and what the
/// person changes by its `id` (`approval-set`).
#[derive(Clone, Debug, PartialEq)]
pub struct Kind {
    pub id: [u8; 16],
    pub application: [u8; 32],
    pub title: String,
    pub allowed: Allowed,
    pub change: bool,
    /// While it has none, those it would have again.
    pub things: Vec<Tick>,
    /// It was refused, and has no approval yet.
    pub asked_no_more: bool,
}

impl Kind {
    pub fn has(&self, space: &[u8; 32]) -> bool {
        self.allowed.any() && self.things.iter().any(|t| t.on && t.space == *space)
    }
}

/// What a program was given one at a time, before it was asked about once.
#[derive(Clone, Debug, PartialEq)]
pub struct Single {
    pub id: [u8; 16],
    pub space: Option<[u8; 32]>,
    pub name: String,
    pub change: bool,
}

/// A program on one device: its name, how that device names it, and which.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Key {
    pub name: String,
    pub program: String,
    pub on: String,
}

/// A program the person was asked about, on one device of theirs.
#[derive(Clone, Debug, PartialEq)]
pub struct Program {
    pub key: Key,
    pub this_device: bool,
    pub kinds: Vec<Kind>,
    pub singles: Vec<Single>,
}

/// A thing a program keeps for the person, by its space.
#[derive(Clone, Debug, PartialEq)]
pub struct Thing {
    pub space: [u8; 32],
    pub name: String,
    pub kind: String,
    /// Nobody else is in it: it is deleted, not left.
    pub alone: bool,
    /// It ended for them, who have it to read.
    pub ended: bool,
    pub members: Vec<iface::Member>,
    /// One they joined (`app-taken`): its id there, and the programs on
    /// this device given it for that.
    pub taken: Option<([u8; 16], Vec<String>)>,
}

/// All of it, as last asked.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Held {
    pub programs: Vec<Program>,
    pub things: Vec<Thing>,
    /// None where the service keeps nothing of what was deleted.
    pub deleted: Option<Vec<deleted::Row>>,
}

/// Every program the person was asked about, those of this device first:
/// from the applications' rows of `approvals`, what is `refused`, and the
/// approvals from before, for one thing each. Of those, one taken back
/// already says nothing, one that goes with an application's row is in it,
/// and one for something the person is in no more (`in_it` says) gives
/// nothing and has no name to tell it by.
pub fn programs(
    approvals: &[iface::ApprovalShown],
    refused: &[iface::RefusedProgram],
    in_it: impl Fn(&[u8; 32]) -> bool,
) -> Vec<Program> {
    let mut all: Vec<Program> = Vec::new();
    fn of<'a>(
        all: &'a mut Vec<Program>,
        name: &str,
        program: &str,
        on: String,
        this_device: bool,
    ) -> &'a mut Program {
        let key = Key {
            name: program_named(name, program).to_owned(),
            program: program.to_owned(),
            on,
        };
        let at = all.iter().position(|p| p.key == key).unwrap_or_else(|| {
            all.push(Program {
                key,
                this_device,
                kinds: Vec::new(),
                singles: Vec::new(),
            });
            all.len() - 1
        });
        &mut all[at]
    }
    for a in approvals {
        let on = model::on_device(a.this_device, a.device.as_deref());
        if let (Some(every), Some(application)) = (a.all, a.application) {
            let kind = Kind {
                id: a.id,
                application,
                title: a.title.clone().unwrap_or_else(|| a.covers.clone()),
                allowed: match (a.revoked, every) {
                    (true, _) => Allowed::None,
                    (false, true) => Allowed::All,
                    (false, false) => Allowed::Some,
                },
                change: a.change,
                things: ticks(a.spaces.as_deref().unwrap_or_default(), |s| {
                    s.given == Some(true)
                }),
                asked_no_more: false,
            };
            of(&mut all, &a.name, &a.program, on, a.this_device)
                .kinds
                .push(kind);
        } else if !a.revoked && a.under.is_none() && a.space.as_ref().is_none_or(&in_it) {
            let single = Single {
                id: a.id,
                space: a.space,
                name: match a.space {
                    Some(_) => a.covers.clone(),
                    None => COVERS_NOTHING.to_owned(),
                },
                change: a.change,
            };
            of(&mut all, &a.name, &a.program, on, a.this_device)
                .singles
                .push(single);
        }
    }
    for r in refused {
        let kind = Kind {
            id: r.id,
            application: r.application,
            title: r.title.clone(),
            allowed: Allowed::Refused,
            change: r.change,
            things: ticks(&r.spaces, |s| s.given == Some(true)),
            asked_no_more: true,
        };
        of(
            &mut all,
            &r.name,
            &r.program,
            model::on_device(true, None),
            true,
        )
        .kinds
        .push(kind);
    }
    for p in &mut all {
        p.kinds.sort_by_key(|k| k.title.to_lowercase());
        p.singles.sort_by_key(|s| s.name.to_lowercase());
    }
    all.sort_by_key(|p| (!p.this_device, p.key.name.to_lowercase(), p.key.on.clone()));
    all
}

/// What the person has of what programs keep, before who is in each is
/// asked: those of the programs' kinds, those they joined, and those
/// allowed one at a time, each once.
pub fn things(programs: &[Program], taken: &[iface::AppTaken]) -> Vec<Thing> {
    let mut all: Vec<Thing> = Vec::new();
    let mut add = |space: [u8; 32], name: &str, kind: Option<&str>| {
        if let Some(t) = all.iter_mut().find(|t| t.space == space) {
            if let (OTHER, Some(kind)) = (t.kind.as_str(), kind) {
                t.kind = kind.to_owned();
            }
            return;
        }
        all.push(Thing {
            space,
            name: name.to_owned(),
            kind: kind.unwrap_or(OTHER).to_owned(),
            alone: false,
            ended: false,
            members: Vec::new(),
            taken: None,
        });
    };
    for p in programs {
        for (k, t) in p
            .kinds
            .iter()
            .flat_map(|k| k.things.iter().map(move |t| (k, t)))
        {
            add(t.space, &t.name, Some(&k.title));
        }
        for s in &p.singles {
            if let Some(space) = s.space {
                add(space, &s.name, None);
            }
        }
    }
    let stands = || taken.iter().filter(|t| t.left != Some(true));
    for t in stands() {
        let kind = t.application.as_deref().map(str::trim);
        add(t.space, &taken_name(t), kind.filter(|k| !k.is_empty()));
    }
    for t in stands().filter(|t| !t.revoked) {
        if let Some(one) = all.iter_mut().find(|o| o.space == t.space) {
            one.taken = Some((t.id, t.programs.clone()));
        }
    }
    all.sort_by_key(|t| (t.name.to_lowercase(), t.space));
    all
}

/// Who is in it, as `app-members` says.
pub fn with_members(mut t: Thing, r: &iface::AppMembersReply) -> Thing {
    t.members = r.members.clone();
    t.alone = r.leaving.alone;
    t.ended = r.leaving.ended;
    t
}

// ---- The pages ----

/// Which page is open over the first.
#[derive(Clone, Debug, PartialEq)]
pub enum At {
    Program(Key),
    /// How much of a kind a program has: by the kind's application, since
    /// the row's id is another once what was refused is allowed.
    Kind(Key, [u8; 32]),
    /// The person's things of one kind, by its name.
    Things(String),
    Thing([u8; 32]),
    Deleted,
}

/// A row that opens a page: what it says, a quiet line under it, and a
/// word or a number at its end.
#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    pub title: String,
    pub under: Option<String>,
    pub end: Option<String>,
    pub opens: At,
}

/// A program's row, by the file it is, for its icon.
pub type ProgramRow = (Row, Option<String>);

#[derive(Clone, Debug, Default, PartialEq)]
pub struct First {
    pub programs: Vec<ProgramRow>,
    pub things: Vec<Row>,
    pub deleted: Option<Row>,
}

/// What a page shows.
#[derive(Clone, Debug, PartialEq)]
pub enum Page {
    Program {
        name: String,
        kinds: Vec<Row>,
        singles: Vec<Single>,
        /// Whether there is anything to take back.
        any: bool,
        details: Vec<String>,
    },
    Kind {
        title: String,
        program: String,
        asks: String,
        allowed: Allowed,
        things: Vec<Tick>,
        /// Under what is chosen.
        says: String,
    },
    Things {
        title: String,
        rows: Vec<Row>,
    },
    Thing {
        thing: Thing,
        may_see: Vec<MaySee>,
    },
    Deleted(Vec<deleted::Row>),
}

/// A program that may see a thing, or could.
#[derive(Clone, Debug, PartialEq)]
pub struct MaySee {
    pub name: String,
    pub under: Option<String>,
    pub on: bool,
    pub by: By,
}

/// By what it is given, and so how that is changed.
#[derive(Clone, Debug, PartialEq)]
pub enum By {
    /// Its application's row: turned on and off.
    Kind(Key, [u8; 32]),
    /// An approval for this alone, which can only be taken back.
    Single([u8; 16]),
    /// Given for having been joined, to a program from before.
    Taken([u8; 16]),
}

impl Page {
    pub fn title(&self) -> &str {
        match self {
            Page::Program { name, .. } => name,
            Page::Kind { title, .. } | Page::Things { title, .. } => title,
            Page::Thing { thing, .. } => &thing.name,
            Page::Deleted(_) => deleted::TITLE,
        }
    }
}

/// "With Ben", "With Ben and Cy", "With Ben, Cy and 3 others".
pub fn with_line(names: &[String]) -> Option<String> {
    let most: Vec<String> = match names {
        [] => return None,
        [a, b, rest @ ..] if rest.len() > 1 => {
            vec![a.clone(), b.clone(), format!("{} others", rest.len())]
        }
        all => all.to_vec(),
    };
    Some(format!("With {}", model::and_list(&most)))
}

fn capital(s: &str) -> String {
    let mut c = s.chars();
    c.next()
        .map(|f| f.to_uppercase().chain(c).collect())
        .unwrap_or_default()
}

impl Held {
    fn program(&self, key: &Key) -> Option<&Program> {
        self.programs.iter().find(|p| p.key == *key)
    }

    /// Where a program is, only where one of its name is on another device
    /// too.
    fn where_twice(&self, key: &Key) -> Option<String> {
        let mut all = self.programs.iter().map(|p| &p.key);
        all.any(|k| k.name == key.name && k.on != key.on)
            .then(|| capital(&key.on))
    }

    pub fn first(&self) -> First {
        let programs = self.programs.iter().map(|p| {
            let mut has: Vec<&str> = p
                .kinds
                .iter()
                .filter(|k| k.allowed.any())
                .map(|k| k.title.as_str())
                .collect();
            has.extend(
                p.singles
                    .iter()
                    .filter(|s| s.space.is_some())
                    .map(|s| s.name.as_str()),
            );
            let has = if has.is_empty() {
                NOTHING.to_owned()
            } else {
                has.join(", ")
            };
            let row = Row {
                title: p.key.name.clone(),
                under: Some(match self.where_twice(&p.key) {
                    Some(on) => format!("{on}. {has}"),
                    None => has,
                }),
                end: None,
                opens: At::Program(p.key.clone()),
            };
            (row, p.this_device.then(|| p.key.program.clone()))
        });
        let mut kinds: Vec<(&str, usize)> = Vec::new();
        for t in &self.things {
            match kinds.iter_mut().find(|(k, _)| *k == t.kind) {
                Some((_, n)) => *n += 1,
                None => kinds.push((&t.kind, 1)),
            }
        }
        kinds.sort_by_key(|(k, _)| (*k == OTHER, k.to_lowercase()));
        First {
            programs: programs.collect(),
            things: kinds
                .into_iter()
                .map(|(k, n)| Row {
                    title: k.to_owned(),
                    under: None,
                    end: Some(n.to_string()),
                    opens: At::Things(k.to_owned()),
                })
                .collect(),
            deleted: self.deleted.as_ref().map(|d| Row {
                title: deleted::TITLE.to_owned(),
                under: None,
                end: (!d.is_empty()).then(|| d.len().to_string()),
                opens: At::Deleted,
            }),
        }
    }

    /// What a page shows now; nothing where what it was about is gone.
    pub fn page(&self, at: &At, others: impl Fn(&Thing) -> Vec<String>) -> Option<Page> {
        match at {
            At::Program(key) => {
                let p = self.program(key)?;
                Some(Page::Program {
                    name: key.name.clone(),
                    kinds: p
                        .kinds
                        .iter()
                        .map(|k| Row {
                            title: k.title.clone(),
                            under: k.allowed.any().then(|| may(k.change).to_owned()),
                            end: Some(k.allowed.word().to_owned()),
                            opens: At::Kind(key.clone(), k.application),
                        })
                        .collect(),
                    singles: p.singles.clone(),
                    any: !p.singles.is_empty() || p.kinds.iter().any(|k| k.allowed.any()),
                    details: vec![capital(&key.on), key.program.clone()],
                })
            }
            At::Kind(key, application) => {
                let kinds = &self.program(key)?.kinds;
                let k = kinds.iter().find(|k| k.application == *application)?;
                let does = if k.change { "see and change" } else { "see" };
                Some(Page::Kind {
                    title: k.title.clone(),
                    program: key.name.clone(),
                    asks: format!("What may {} {does}?", key.name),
                    allowed: k.allowed,
                    things: match k.allowed {
                        Allowed::Some => k.things.clone(),
                        _ => Vec::new(),
                    },
                    says: match (k.allowed, k.things.is_empty()) {
                        (Allowed::Some, false) => AND_ITS_OWN.to_owned(),
                        (Allowed::Some, true) => {
                            format!("You have nothing in {} yet. {AND_ITS_OWN}", k.title)
                        }
                        (Allowed::Refused, _) => REFUSED.to_owned(),
                        _ => String::new(),
                    },
                })
            }
            At::Things(kind) => {
                let rows: Vec<Row> = self
                    .things
                    .iter()
                    .filter(|t| t.kind == *kind)
                    .map(|t| Row {
                        title: t.name.clone(),
                        under: match t.ended {
                            true => Some("It ended".to_owned()),
                            false => with_line(&others(t)),
                        },
                        end: None,
                        opens: At::Thing(t.space),
                    })
                    .collect();
                (!rows.is_empty()).then(|| Page::Things {
                    title: kind.clone(),
                    rows,
                })
            }
            At::Thing(space) => {
                let thing = self.things.iter().find(|t| t.space == *space)?.clone();
                Some(Page::Thing {
                    may_see: self.may_see(&thing),
                    thing,
                })
            }
            At::Deleted => self.deleted.clone().map(Page::Deleted),
        }
    }

    fn may_see(&self, thing: &Thing) -> Vec<MaySee> {
        let mut all = Vec::new();
        for p in &self.programs {
            let line = |change: bool, on: bool| {
                let sees = (on && !change).then(|| ONLY_SEE.to_owned());
                let says: Vec<String> = self.where_twice(&p.key).into_iter().chain(sees).collect();
                (!says.is_empty()).then(|| says.join(". "))
            };
            let kinds = p.kinds.iter();
            for k in kinds.filter(|k| k.things.iter().any(|t| t.space == thing.space)) {
                let on = k.has(&thing.space);
                all.push(MaySee {
                    name: p.key.name.clone(),
                    under: line(k.change, on),
                    on,
                    by: By::Kind(p.key.clone(), k.application),
                });
            }
            for s in p.singles.iter().filter(|s| s.space == Some(thing.space)) {
                all.push(MaySee {
                    name: p.key.name.clone(),
                    under: line(s.change, true),
                    on: true,
                    by: By::Single(s.id),
                });
            }
        }
        if let Some((id, given)) = &thing.taken {
            for name in given
                .iter()
                .filter(|n| !all.iter().any(|m| m.name == **n))
                .cloned()
                .collect::<Vec<_>>()
            {
                all.push(MaySee {
                    name,
                    under: None,
                    on: true,
                    by: By::Taken(*id),
                });
            }
        }
        all
    }

    /// Changes how much of a kind a program has, here at once: what the
    /// service is then asked is read from it (`asks`).
    pub fn set(&mut self, key: &Key, application: &[u8; 32], want: &Want) {
        let program = self.programs.iter_mut().find(|p| p.key == *key);
        let kind = program.and_then(|p| p.kinds.iter_mut().find(|k| k.application == *application));
        if let Some(k) = kind {
            want.of(k);
        }
    }

    pub fn kind(&self, key: &Key, application: &[u8; 32]) -> Option<&Kind> {
        let kinds = &self.program(key)?.kinds;
        kinds.iter().find(|k| k.application == *application)
    }

    /// What was refused is allowed: its row is this one now.
    pub fn now_allowed(&mut self, key: &Key, application: &[u8; 32], id: [u8; 16]) {
        let program = self.programs.iter_mut().find(|p| p.key == *key);
        let kind = program.and_then(|p| p.kinds.iter_mut().find(|k| k.application == *application));
        if let Some(k) = kind {
            (k.id, k.asked_no_more) = (id, false);
        }
    }

    /// Takes back what was given one at a time, or for having been joined.
    pub fn without(&mut self, by: &By) {
        match by {
            By::Single(id) => {
                for p in &mut self.programs {
                    p.singles.retain(|s| s.id != *id);
                }
            }
            By::Taken(id) => {
                for t in &mut self.things {
                    if t.taken.as_ref().is_some_and(|(i, _)| i == id) {
                        t.taken = None;
                    }
                }
            }
            By::Kind(..) => {}
        }
    }
}

pub fn may(change: bool) -> &'static str {
    if change {
        "Can see and change"
    } else {
        "Can see"
    }
}

/// What the person wants a program to have of a kind of thing.
#[derive(Clone, Debug, PartialEq)]
pub enum Want {
    All,
    /// Those it has now, and no more by itself.
    Some,
    None,
    Give([u8; 32]),
    Take([u8; 32]),
}

impl Want {
    fn of(&self, k: &mut Kind) {
        let had = k.allowed.any();
        k.allowed = match self {
            Want::All => Allowed::All,
            Want::None if k.asked_no_more => Allowed::Refused,
            Want::None => Allowed::None,
            _ => Allowed::Some,
        };
        for t in &mut k.things {
            match self {
                Want::All => t.on = true,
                // One that had nothing is given this and nothing else.
                Want::Give(s) => t.on = (had && t.on) || t.space == *s,
                Want::Take(s) => t.on &= t.space != *s,
                Want::Some | Want::None => {}
            }
        }
    }
}

/// Said where one is taken from a program that had all of a kind, which
/// gives it no new ones either.
pub fn no_new_ones(program: &str, kind: &str) -> String {
    format!("{program} still has your other {kind}. New ones only if you choose them.")
}

/// Said once everything is taken back.
pub fn took_all(program: &str) -> String {
    format!("{program} has nothing of yours now.")
}

/// Which of a kind the service is told a program has: all, now and later,
/// or these.
pub fn chosen(k: &Kind) -> Option<Vec<[u8; 32]>> {
    let on = || k.things.iter().filter(|t| t.on).map(|t| t.space).collect();
    (k.allowed != Allowed::All).then(on)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn space(n: u8, name: &str, given: bool) -> iface::AppSpace {
        iface::AppSpace {
            given: Some(given),
            ..iface::new!(iface::AppSpace {
                name: name.into(),
                space: [n; 32]
            })
        }
    }

    fn approval(title: &str, app: u8, all: Option<bool>, here: bool) -> iface::ApprovalShown {
        iface::ApprovalShown {
            device: Some("Laptop".into()),
            application: all.map(|_| [app; 32]),
            title: Some(title.into()),
            all,
            spaces: Some(vec![
                space(app, &format!("{title} one"), true),
                space(app + 100, &format!("{title} two"), all == Some(true)),
            ]),
            ..iface::new!(iface::ApprovalShown {
                change: true,
                covers: "x".into(),
                id: [app; 16],
                name: "Lists".into(),
                program: "/usr/bin/lists".into(),
                revoked: false,
                this_device: here
            })
        }
    }

    fn held() -> Held {
        let refused = iface::new!(iface::RefusedProgram {
            id: [5; 16],
            program: "/usr/bin/lists".into(),
            name: "Lists".into(),
            application: [9; 32],
            title: "Chores".into(),
            change: true,
            spaces: vec![space(9, "Garden", false)]
        });
        let mut off = approval("Trips", 3, Some(true), true);
        off.revoked = true;
        let mut old = approval("Old", 4, None, true);
        old.name = "Meals".into();
        old.space = Some([44; 32]);
        old.covers = "Kitchen".into();
        let mut left = old.clone();
        left.space = Some([45; 32]);
        let mut under = old.clone();
        under.under = Some([1; 16]);
        let mut gone = old.clone();
        gone.revoked = true;
        let all = [
            approval("Recipes", 1, Some(false), false),
            approval("Shopping", 2, Some(true), true),
            approval("Recipes", 1, Some(false), true),
            off,
            old,
            left,
            under,
            gone,
        ];
        let programs = programs(&all, &[refused], |s| *s == [44; 32]);
        let joined = |n: u8, app: Option<&str>, given: &[&str]| iface::AppTaken {
            application: app.map(Into::into),
            ..iface::new!(iface::AppTaken {
                id: [n; 16],
                space: [n; 32],
                name: "Party".into(),
                revoked: false,
                programs: given.iter().map(|g| (*g).to_owned()).collect()
            })
        };
        let taken = [
            joined(60, Some("Guests"), &["Guests"]),
            joined(1, Some("Recipes"), &["Lists"]),
        ];
        Held {
            things: things(&programs, &taken),
            programs,
            deleted: Some(Vec::new()),
        }
    }

    fn key(on: &str) -> Key {
        Key {
            name: "Lists".into(),
            program: "/usr/bin/lists".into(),
            on: on.into(),
        }
    }

    #[test]
    fn the_first_page_only_opens_others() {
        let f = held().first();
        let rows: Vec<(&str, Option<&str>)> = f
            .programs
            .iter()
            .map(|(r, _)| (r.title.as_str(), r.under.as_deref()))
            .collect();
        // Which device only where the same program is there twice.
        assert_eq!(
            rows,
            [
                ("Lists", Some("On this device. Recipes, Shopping")),
                ("Meals", Some("Kitchen")),
                ("Lists", Some("On Laptop. Recipes")),
            ]
        );
        let kinds: Vec<(&str, Option<&str>)> = f
            .things
            .iter()
            .map(|r| (r.title.as_str(), r.end.as_deref()))
            .collect();
        assert_eq!(
            kinds,
            [
                ("Chores", Some("1")),
                ("Guests", Some("1")),
                ("Recipes", Some("2")),
                ("Shopping", Some("2")),
                ("Trips", Some("2")),
                (OTHER, Some("1")),
            ]
        );
        assert_eq!(f.deleted.unwrap().end, None);
        assert_eq!(Held::default().first(), First::default());
    }

    #[test]
    fn a_programs_page_has_a_word_for_each_kind() {
        let h = held();
        let Some(Page::Program {
            kinds,
            any,
            details,
            ..
        }) = h.page(&At::Program(key("on this device")), |_| vec![])
        else {
            panic!()
        };
        let said: Vec<_> = kinds
            .iter()
            .map(|k| {
                (
                    k.title.as_str(),
                    k.end.as_deref().unwrap(),
                    k.under.is_some(),
                )
            })
            .collect();
        assert_eq!(
            said,
            [
                ("Chores", "None", false),
                ("Recipes", "Some", true),
                ("Shopping", "All", true),
                ("Trips", "None", false),
            ]
        );
        assert!(any);
        assert_eq!(details, ["On this device", "/usr/bin/lists"]);
        assert_eq!(h.page(&At::Program(key("on Mars")), |_| vec![]), None);
    }

    /// What is asked of the service is what the page shows then.
    #[test]
    fn what_a_program_has_is_changed_a_thing_at_a_time() {
        let mut h = held();
        let k = key("on this device");
        // One taken from a program that had all: the others, and no new ones.
        h.set(&k, &[2; 32], &Want::Take([2; 32]));
        let s = h.kind(&k, &[2; 32]).unwrap();
        assert_eq!(
            (s.allowed, chosen(s)),
            (Allowed::Some, Some(vec![[102; 32]]))
        );
        h.set(&k, &[2; 32], &Want::Give([2; 32]));
        assert_eq!(
            chosen(h.kind(&k, &[2; 32]).unwrap()),
            Some(vec![[2; 32], [102; 32]])
        );
        // Off, it says what it would have again; given one, it has that one.
        let trips = h.kind(&k, &[3; 32]).unwrap();
        assert!(trips.things.iter().all(|t| t.on) && !trips.has(&[3; 32]));
        h.set(&k, &[3; 32], &Want::Give([3; 32]));
        assert_eq!(chosen(h.kind(&k, &[3; 32]).unwrap()), Some(vec![[3; 32]]));
        // All, and only those: the same ones, none lost.
        h.set(&k, &[1; 32], &Want::All);
        assert_eq!(chosen(h.kind(&k, &[1; 32]).unwrap()), None);
        h.set(&k, &[1; 32], &Want::Some);
        assert_eq!(chosen(h.kind(&k, &[1; 32]).unwrap()).unwrap().len(), 2);
        // Refused, and None: as it was, asked no more.
        h.set(&k, &[9; 32], &Want::None);
        assert_eq!(h.kind(&k, &[9; 32]).unwrap().allowed, Allowed::Refused);
        h.set(&k, &[9; 32], &Want::Some);
        assert_eq!(chosen(h.kind(&k, &[9; 32]).unwrap()), Some(vec![]));
    }

    #[test]
    fn a_things_page_has_each_program_that_could_see_it() {
        let mut h = held();
        let see = |h: &Held, n: u8| match h.page(&At::Thing([n; 32]), |_| vec![]) {
            Some(Page::Thing { may_see, .. }) => may_see,
            _ => panic!(),
        };
        let on = |m: &[MaySee]| m.iter().map(|m| (m.name.clone(), m.on)).collect::<Vec<_>>();
        assert_eq!(
            on(&see(&h, 1)),
            [("Lists".to_owned(), true), ("Lists".to_owned(), true)]
        );
        assert_eq!(on(&see(&h, 3)), [("Lists".to_owned(), false)]);
        assert_eq!(see(&h, 44)[0].by, By::Single([4; 16]));
        // One joined, given to a program from before D366.
        let guests = see(&h, 60);
        assert_eq!(on(&guests), [("Guests".to_owned(), true)]);
        h.without(&guests[0].by);
        assert_eq!(see(&h, 60), []);
        h.without(&By::Single([4; 16]));
        assert_eq!(see(&h, 44), []);
    }

    #[test]
    fn who_is_in_it_is_one_short_line() {
        let names = |n: usize| -> Vec<String> {
            ["Ben", "Cy", "Dora", "Ed", "Flo"][..n]
                .iter()
                .map(|s| (*s).to_owned())
                .collect()
        };
        let line = |n| with_line(&names(n));
        assert_eq!(line(0), None);
        assert_eq!(line(1).unwrap(), "With Ben");
        assert_eq!(line(3).unwrap(), "With Ben, Cy and Dora");
        assert_eq!(line(5).unwrap(), "With Ben, Cy and 3 others");
    }
}
