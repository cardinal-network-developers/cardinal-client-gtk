//! The local interface's messages, as the window holds what goes wrong
//! with one (`Refused`). The window asks and reads typed, through the
//! crate `cardinal-interface` (see TYPED.md); the old way by name, a tree
//! of names over the tables with bytes as hex (`Value`, `named!`), is
//! kept in [`by_name`] for the tests alone, which show the typed way says
//! and reads what it did. Its tables are the crate's own.

use std::fmt;

#[cfg(test)]
mod by_name;
#[cfg(test)]
pub use by_name::*;

/// The largest message either side sends.
pub const MAX_MESSAGE: usize = 256 * 1024;

/// The errors the window tells apart (`apps.md`, Errors).
pub const MALFORMED: u64 = 2;
pub const UNKNOWN_REQUEST: u64 = 3;
/// A guardian accepting an invitation made for someone they guard must say
/// whom, in `for`.
pub const NEEDS_FOR: u64 = 6;

/// What went wrong with a request: the reply's error and why, or why there
/// was no reply to read.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Refused {
    pub status: u64,
    pub why: String,
    /// Of error 4 to a page: the item too large for a message on its own,
    /// by its place as `after` counts.
    pub at: Option<u64>,
    /// And by its id, where its records have one.
    pub id: Option<Vec<u8>>,
    /// Of a leaving that asks first: whom the person may choose to look
    /// after it, each by the start of their id and the name this person
    /// sees, so that the choice names them by their id.
    pub choose_admins: Vec<([u8; 8], String)>,
    /// And whom their devices have been passing messages between, by name:
    /// they may lose touch once this person has left.
    pub relayed_for: Vec<(String, String)>,
}

impl Refused {
    /// An error with nothing said of an item.
    pub fn new(status: u64, why: impl Into<String>) -> Refused {
        Refused {
            status,
            why: why.into(),
            ..Refused::default()
        }
    }
}

impl fmt::Display for Refused {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.why)
    }
}
