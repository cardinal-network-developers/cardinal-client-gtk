//! Recently deleted (D369): what the person deleted or left that this
//! device has not erased yet, how long it keeps each, what bringing it back
//! does, and erasing one now. The page and the window are `ui_deleted.rs`'s.

use cardinal_interface as iface;

pub const TITLE: &str = "Recently deleted";
pub const WHY: &str = "What you delete or leave is kept here for a while, and then erased. Until \
    then, Bring back puts it back on all your devices.";
pub const NONE: &str = "Nothing here now.";
pub const BRING_BACK: &str = "Bring back";
/// It asks for the recovery words first.
pub const ERASE: &str = "Erase now…";
pub const ERASE_NOW: &str = "Erase now";
pub const ERASING: &str = "Erasing…";
pub const CLEAR_AWAY: &str = "Clear away";
/// Beside the field for them.
pub const ENTER_WORDS: &str = "Enter your recovery words.";

/// "30 days", "1 day".
pub fn days(n: u64) -> String {
    match n {
        1 => "1 day".to_owned(),
        n => format!("{n} days"),
    }
}

/// "Ben", "Ben or Cy", "Ben, Cy or Dora".
pub fn or_list(names: &[String]) -> String {
    match names {
        [] => String::new(),
        [one] => one.clone(),
        [most @ .., last] => format!("{} or {last}", most.join(", ")),
    }
}

/// One of them, as the page draws it.
#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    pub space: [u8; 32],
    pub name: String,
    /// What it is, and how long it is kept.
    pub line: String,
    /// What bringing it back does, or who can.
    pub back: Option<String>,
    pub may_bring_back: bool,
    pub may_erase: bool,
    /// Left before there were deletions: it can be cleared away.
    pub may_clear: bool,
    /// Others had it too, and have it still.
    pub others: bool,
}

/// `reviewing`: some of the person's spaces wait for their review.
pub fn row(s: &iface::DeletedSpace, reviewing: bool) -> Row {
    let waits = s.waits == Some(true);
    let earlier = s.days.is_none() && !waits;
    let kept = match s.days {
        _ if waits && reviewing => {
            "Kept until you have looked at what the device you removed did".to_owned()
        }
        _ if waits => "Kept while someone else may have your recovery words".to_owned(),
        Some(n) => format!("{} left on this device", days(n)),
        None => "Left earlier, still kept here".to_owned(),
    };
    let app = s.application.as_deref().map(str::trim).unwrap_or_default();
    let line = match app {
        "" => format!("{kept}."),
        app => format!("{app}. {kept}."),
    };
    let who = s.who.as_deref().unwrap_or_default();
    let back = match &*s.back {
        _ if earlier => None,
        "rejoin" => Some("Bring back adds you to it again.".to_owned()),
        "read" => Some("It ended. Bring back lets you read what you had.".to_owned()),
        "ask" if who.is_empty() => Some("Someone in it can add you again.".to_owned()),
        "ask" => Some(format!("{} can add you again.", or_list(who))),
        _ => None,
    };
    Row {
        space: s.space,
        name: match s.name.trim() {
            "" => crate::programs::TAKEN_UNNAMED.to_owned(),
            n => n.to_owned(),
        },
        line,
        back,
        may_bring_back: !earlier && s.back != "ask",
        may_erase: !earlier,
        may_clear: earlier,
        others: s.back != "whole",
    }
}

pub fn erase_title(name: &str) -> String {
    format!("Erase {name} now?")
}

/// What erasing it now does and does not reach. `stored` is what
/// `storing` lists.
pub fn erase_says(row: &Row, stored: &[iface::Storing]) -> Vec<String> {
    let mut says = vec![
        "It can't be brought back.".to_owned(),
        "Your other devices erase it when they next connect.".to_owned(),
    ];
    let with = stored
        .iter()
        .filter(|s| !s.mine && s.accepted && !s.ended && !s.declined);
    for s in with {
        says.push(match s.days {
            Some(n) => format!("{}'s device lets it go within {}.", s.name, days(n)),
            None => format!("{}'s device is told to let it go.", s.name),
        });
    }
    if row.others {
        says.push("Others who had it still do.".to_owned());
    }
    says
}

/// The words as they are sent: one space between each.
pub fn typed(words: &str) -> String {
    words.split_whitespace().collect::<Vec<_>>().join(" ")
}

pub fn back_line(name: &str) -> String {
    format!("{name} is back.")
}

pub fn erased_line(name: &str) -> String {
    format!("{name} is erased from this device.")
}

pub fn bring_back(space: &[u8; 32]) -> iface::SpaceBringBackArgs {
    iface::SpaceBringBackArgs {
        space: Some(crate::records::id(space)),
    }
}

pub fn erase(space: &[u8; 32], words: &str) -> iface::SpaceEraseArgs {
    iface::SpaceEraseArgs {
        space: Some(crate::records::id(space)),
        words: Some(typed(words)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn deleted(days: Option<u64>, back: &'static str, who: &[&str]) -> iface::DeletedSpace {
        let mut s = iface::new!(iface::DeletedSpace {
            space: [1; 32],
            name: "Bread".into(),
            back: back.into(),
        });
        s.application = Some("Recipes".into());
        s.days = days;
        s.who = (!who.is_empty()).then(|| who.iter().map(|w| (*w).into()).collect());
        s
    }

    #[test]
    fn each_says_how_long_and_what_bringing_it_back_does() {
        let r = row(&deleted(Some(12), "whole", &[]), false);
        assert_eq!(r.line, "Recipes. 12 days left on this device.");
        assert_eq!(r.back, None);
        assert!(r.may_bring_back && r.may_erase && !r.may_clear && !r.others);
        let r = row(&deleted(Some(1), "rejoin", &[]), false);
        assert_eq!(r.line, "Recipes. 1 day left on this device.");
        assert_eq!(r.back.unwrap(), "Bring back adds you to it again.");
        let r = row(&deleted(Some(3), "read", &[]), false);
        assert!(r.may_bring_back && r.others);
        assert!(r.back.unwrap().contains("lets you read what you had"));
        let r = row(&deleted(Some(3), "ask", &["Ben", "Cy"]), false);
        assert_eq!(r.back.unwrap(), "Ben or Cy can add you again.");
        assert!(!r.may_bring_back && r.may_erase);
        let r = row(&deleted(Some(3), "ask", &[]), false);
        assert_eq!(r.back.unwrap(), "Someone in it can add you again.");
    }

    #[test]
    fn one_that_waits_counts_no_days_and_one_left_earlier_is_cleared_away() {
        let mut s = deleted(None, "whole", &[]);
        s.waits = Some(true);
        let r = row(&s, true);
        assert_eq!(
            r.line,
            "Recipes. Kept until you have looked at what the device you removed did."
        );
        assert!(r.may_bring_back && r.may_erase);
        assert!(row(&s, false).line.contains("someone else may have"));
        let r = row(&deleted(None, "ask", &["Ben"]), false);
        assert_eq!(r.line, "Recipes. Left earlier, still kept here.");
        assert!(r.may_clear && !r.may_bring_back && !r.may_erase && r.back.is_none());
    }

    #[test]
    fn erasing_says_whom_it_does_not_reach() {
        let mine = row(&deleted(Some(3), "whole", &[]), false);
        assert_eq!(erase_says(&mine, &[]).len(), 2);
        let shared = row(&deleted(Some(3), "rejoin", &[]), false);
        assert_eq!(
            erase_says(&shared, &[]).last().unwrap(),
            "Others who had it still do."
        );
        assert_eq!(typed(" abandon \n ability  able "), "abandon ability able");
        let three = ["Ben".to_owned(), "Cy".to_owned(), "Dora".to_owned()];
        assert_eq!(or_list(&three), "Ben, Cy or Dora");
    }
}
