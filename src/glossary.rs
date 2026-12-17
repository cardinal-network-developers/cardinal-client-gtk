//! The words this window uses, the same in all three clients
//! (`ui-review/design-language.md` §1), and a check that the words it never
//! uses on everyday screens stay out.
//!
//! | Concept | Say | Never say (on everyday screens) |
//! |---|---|---|
//! | The list of conversations | Chats | People (as a title) |
//! | Start something | New chat (Invite someone · Use an invitation · New group) | Add someone |
//! | Make an invitation | Invite someone | Make an invitation |
//! | The panel about a contact or group | Details | About, Members, Info |
//! | Presence | Online · Not connected | Trusted · Connected directly |
//! | Hosting, for the person hosted | "Sam keeps your messages while you're offline" | host, mailbox, envelopes, relay, rendezvous, introductions |
//! | Hosting, for the host | "You keep Maria's messages", "Offer to keep Maria's messages…" | |
//! | An always-on device | always-on device (Connection and Preferences only) | host, router, node |
//! | Delete a message | Delete for everyone | Delete for both of you |
//! | Settings | Preferences (GNOME's word) | Settings |
//!
//! Since D275 these are a preference: where a word can be said plainly at
//! no cost it is, and where the plain way would say less, the word is
//! used. The check below is a note, never a failure.
//!
//! Labels: verb first, sentence case, at most three words; an ellipsis only
//! when another step follows; never a bare "End" or "Clear name".
//!
//! The words are allowed one level down, where the technical 10% look:
//! Details › Connection, Preferences › Network and Helping others, and
//! Technical details. A string shown only there carries the comment
//! `// technical: <where>` on its line or the line before it.

/// Never on an everyday screen, as whole words, any case.
#[cfg(test)]
pub const NEVER: &[&str] = &[
    "host",
    "hosts",
    "hosted",
    "hosting",
    "mailbox",
    "mail",
    "envelope",
    "envelopes",
    "relay",
    "relayed",
    "relays",
    "rendezvous",
    "introductions",
    "router",
    "routers",
    "node",
    "nodes",
    "trusted",
    "connected directly",
    "delete for both of you",
    "add someone",
    "make an invitation",
    "members",
    "settings",
    "clear name",
    "about this person",
    "about this group",
];

/// Phrases the specification gives whole (clients.md's words), in which a
/// "never" word stands: "can no longer be trusted" is said of someone
/// whose identity is frozen, not of the 0.1 window's Trusted.
#[cfg(test)]
pub const SPEC_PHRASES: &[&str] = &["can no longer be trusted"];

/// Never as a whole label.
#[cfg(test)]
pub const NEVER_LABEL: &[&str] = &["End", "People", "About", "Info"];

#[cfg(test)]
mod tests {
    use super::*;

    /// The string literals of a source file, with the line each starts on
    /// and whether it is marked as shown only one level down (a
    /// `// technical` comment on its lines or the line before). Comments,
    /// and the tests at the end, are left out.
    fn literals(src: &str) -> Vec<(usize, String, bool)> {
        let end = src.find("\n#[cfg(test)]\nmod tests").unwrap_or(src.len());
        let src = &src[..end];
        let lines: Vec<&str> = src.lines().collect();
        let cs: Vec<char> = src.chars().collect();
        let mut out = Vec::new();
        let (mut i, mut line) = (0usize, 1usize);
        while i < cs.len() {
            let c = cs[i];
            if c == '\n' {
                line += 1;
                i += 1;
            } else if c == '/' && cs.get(i + 1) == Some(&'/') {
                while i < cs.len() && cs[i] != '\n' {
                    i += 1;
                }
            } else if c == '\'' {
                // A char literal, or a lifetime.
                if cs.get(i + 1) == Some(&'\\') {
                    let mut j = i + 3;
                    while j < cs.len() && cs[j] != '\'' {
                        j += 1;
                    }
                    i = j + 1;
                } else if cs.get(i + 2) == Some(&'\'') {
                    i += 3;
                } else {
                    i += 1;
                }
            } else if c == '"' {
                let start = line;
                let mut text = String::new();
                i += 1;
                while i < cs.len() {
                    let d = cs[i];
                    if d == '\\' && cs.get(i + 1) == Some(&'\n') {
                        // A line continued: its leading space is dropped.
                        i += 1;
                        while i < cs.len() && cs[i].is_whitespace() {
                            if cs[i] == '\n' {
                                line += 1;
                            }
                            i += 1;
                        }
                        continue;
                    }
                    if d == '\\' {
                        text.push(d);
                        if let Some(&e) = cs.get(i + 1) {
                            text.push(e);
                        }
                        i += 2;
                        continue;
                    }
                    i += 1;
                    if d == '"' {
                        break;
                    }
                    if d == '\n' {
                        line += 1;
                    }
                    text.push(d);
                }
                let from = start.saturating_sub(2);
                let to = line.min(lines.len());
                let marked = lines[from..to].iter().any(|l| l.contains("// technical"));
                out.push((start, text, marked));
            } else {
                i += 1;
            }
        }
        out
    }

    /// Words a person reads: with a space, or starting with a capital.
    /// Request names and fields ("host-offer", "cmd") are neither.
    fn shown(text: &str) -> bool {
        text.contains(' ') || text.chars().next().is_some_and(char::is_uppercase)
    }

    fn has_word(text: &str, word: &str) -> bool {
        let lower = text.to_lowercase();
        let mut from = 0;
        while let Some(at) = lower[from..].find(word) {
            let start = from + at;
            let end = start + word.len();
            let before = lower[..start].chars().next_back();
            let after = lower[end..].chars().next();
            let edge =
                |c: Option<char>| c.is_none_or(|c| !c.is_alphanumeric() && c != '_' && c != '-');
            if edge(before) && edge(after) {
                return true;
            }
            from = end;
        }
        false
    }

    fn breaches(file: &str, src: &str) -> Vec<String> {
        let mut found = Vec::new();
        for (line, text, marked) in literals(src) {
            if marked || !shown(&text) {
                continue;
            }
            let mut said = text.to_lowercase();
            for p in SPEC_PHRASES {
                said = said.replace(p, "");
            }
            for w in NEVER {
                if has_word(&said, w) {
                    found.push(format!("{file}:{line}: {w:?} in {text:?}"));
                }
            }
            if NEVER_LABEL.contains(&text.trim()) {
                found.push(format!("{file}:{line}: the bare label {text:?}"));
            }
        }
        found
    }

    #[test]
    fn literals_are_read_whole() {
        let src = "let a = \"one \\\"two\\\"\"; let b = 'x';\nlet c = \"over \\\n     lines\"; // technical: x\n\nlet d = \"Host\";\n";
        let l = literals(src);
        assert_eq!(l.len(), 3, "{l:?}");
        assert_eq!(l[0].1, "one \\\"two\\\"");
        assert!(l[1].2);
        assert!(l[1].1.starts_with("over"));
        assert_eq!(l[2].1, "Host");
        assert!(!l[2].2);
    }

    #[test]
    fn the_check_catches_what_it_should() {
        assert!(has_word("Daniel offers to host you", "host"));
        assert!(!has_word("Daniel is the host-offer", "host"));
        assert!(!has_word("ghosts", "host"));
        assert!(has_word("Members", "members"));
        assert!(!breaches("x", "let a = \"host-offer\";\n").is_empty() == false);
        assert_eq!(breaches("x", "let a = \"Sam hosts you\";\n").len(), 1);
        assert!(breaches(
            "x",
            "// technical: Connection\nlet a = \"Sam hosts you\";\n"
        )
        .is_empty());
        assert_eq!(breaches("x", "let a = \"End\";\n").len(), 1);
        // clients.md's own phrase, and only it
        assert!(breaches("x", "let a = \"Bo can no longer be trusted.\";\n").is_empty());
        assert_eq!(breaches("x", "let a = \"Bo is trusted\";\n").len(), 1);
    }

    /// The glossary's "never" words on everyday screens, said as a note:
    /// plain words are a preference, not a ban (D275), so finding one
    /// never fails a test. `cargo test glossary -- --nocapture` shows them.
    #[test]
    fn glossary() {
        let files = [
            ("ui.rs", include_str!("ui.rs")),
            ("model.rs", include_str!("model.rs")),
            ("notices.rs", include_str!("notices.rs")),
            ("notify.rs", include_str!("notify.rs")),
            ("call.rs", include_str!("call.rs")),
            ("camera.rs", include_str!("camera.rs")),
            ("writing.rs", include_str!("writing.rs")),
        ];
        let found: Vec<String> = files.iter().flat_map(|(f, s)| breaches(f, s)).collect();
        if !found.is_empty() {
            println!(
                "note: words the glossary would rather not use on everyday screens (D275):\n{}",
                found.join("\n")
            );
        }
    }
}
