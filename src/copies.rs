//! The copies of files this window makes in its own cache, and when they go.
//!
//! - `conversations`: a file that came with a message, to open, and the
//!   pictures shown in a conversation, one folder for each; and earlier
//!   versions of files shared there.
//! - `open`: a file of the Cardinal folder opened while that is not mounted,
//!   and earlier versions of the person's own.
//! - `camera`: a photo taken for a message, until it is sent.
//! - `thumbs`: small pictures, which no other program is given; `from` in it
//!   holds what one is being made of.
//!
//! They go at the start of the window, but for what was made within the hour:
//! another program may still be opening it. A picture and its small one stay
//! until unused for thirty days; and whatever came with a message goes when
//! that is deleted or taken down. Letting go of any of them loses nothing,
//! since the service has the file, but for one somebody changed: that is left
//! where it is, and so is anything else this window did not write. A copy as
//! it was written is told by its time, which [`wrote`] marks ([`MARK`]) and
//! any change to it moves.

use std::fs::{self, File, FileTimes, Metadata, Permissions};
use std::io;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// The part of a second in the time of a copy nobody changed. One changed
/// has the time of the change, to the nanosecond.
const MARK: u32 = 271_828_000;
/// A copy this new may still be being opened.
const NEW: Duration = Duration::from_secs(60 * 60);
const DAY: Duration = Duration::from_secs(24 * 60 * 60);
/// A picture unused for so long goes.
const UNUSED: Duration = Duration::from_secs(30 * 24 * 60 * 60);

/// Notes that this window just had `file` written, for others to read: its
/// time is marked, and only the person may read it and nobody write it, so
/// that a program offers to save what is changed somewhere else.
pub fn wrote(file: &Path) {
    let marked = mark(file, SystemTime::now())
        .and_then(|()| fs::set_permissions(file, Permissions::from_mode(0o400)));
    if let Err(e) = marked {
        eprintln!("a copy was not marked as this window's: {e}");
    }
}

/// Notes that a picture is shown or opened now, once a day.
pub fn used(file: &Path) {
    let now = SystemTime::now();
    let Ok(m) = fs::symlink_metadata(file) else {
        return;
    };
    if m.is_file() && older(&m, now, DAY) {
        // One somebody changed keeps the time of that.
        let set = match (in_thumbs(file), unchanged(&m)) {
            (true, _) => File::open(file).and_then(|f| f.set_modified(now)),
            (false, true) => mark(file, now),
            (false, false) => Ok(()),
        };
        if let Err(e) = set {
            eprintln!("a picture in the cache was not noted as used: {e}");
        }
    }
}

/// Lets go of what is no longer wanted under `cache`, this window's own
/// folder, as it starts at `now`.
pub fn clean(cache: &Path, now: SystemTime) {
    if !folder(cache) {
        return;
    }
    // Nobody else's to read, whatever the folder it is in allows.
    let _ = fs::set_permissions(cache, Permissions::from_mode(0o700));
    let mut left = 0;
    for who in folders(&cache.join("conversations")) {
        for each in folders(&who) {
            let version = named(&each).starts_with("version-");
            left += let_go(&each, |file, m| {
                let picture = !version && crate::thumbs::is_picture(&named(file));
                older(m, now, if picture { UNUSED } else { NEW })
            });
        }
        let _ = fs::remove_dir(&who);
    }
    for each in folders(&cache.join("open")) {
        left += let_go(&each, |_, m| older(m, now, NEW));
    }
    let camera = cache.join("camera");
    if folder(&camera) {
        left += let_go(&camera, |_, m| older(m, now, NEW));
    }
    if left > 0 {
        eprintln!(
            "left in {}, since changed or not written by this window: {left}",
            cache.display()
        );
    }
    let thumbs = cache.join("thumbs");
    if folder(&thumbs) {
        remove(&thumbs, |_, m| older(m, now, UNUSED));
        let from = thumbs.join("from");
        if folder(&from) {
            remove(&from, |_, m| older(m, now, NEW));
        }
    }
}

/// Lets go of what came with messages of the conversation `who` that are
/// deleted or taken down: the copies, and the small pictures.
pub fn forget(cache: &Path, who: &str, messages: &[[u8; 16]]) {
    if messages.is_empty() || !folder(cache) {
        return;
    }
    let ids: Vec<String> = messages
        .iter()
        .map(|m| format!("{}-", hex::encode(m)))
        .collect();
    let conversations = cache.join("conversations");
    if folder(&conversations) {
        let of = conversations.join(crate::model::safe(who));
        for each in folders(&of) {
            if ids.iter().any(|id| named(&each).starts_with(id)) && let_go(&each, |_, _| true) > 0 {
                eprintln!(
                    "a file under {} was changed, and is left there",
                    each.display()
                );
            }
        }
    }
    let thumbs = cache.join("thumbs");
    if folder(&thumbs) {
        remove(&thumbs, |file, _| {
            let name = named(file);
            let of = name.strip_prefix(who).and_then(|n| n.strip_prefix('-'));
            of.is_some_and(|n| ids.iter().any(|id| n.starts_with(id)))
        });
    }
}

/// The messages in `was`, what a conversation showed, that are gone from
/// `now`, what it holds: from the first in both on, since `now` may begin
/// later. `whole` says that `now` is all there is.
pub fn gone(was: &[[u8; 16]], now: &[[u8; 16]], whole: bool) -> Vec<[u8; 16]> {
    let from = match was.iter().position(|m| now.contains(m)) {
        _ if whole => 0,
        Some(at) => at,
        None => return Vec::new(),
    };
    let missing = was[from..].iter().filter(|m| !now.contains(m));
    missing.copied().collect()
}

/// Removes the copies in `dir` that `which` picks and nobody changed, and
/// the folder with the last of them; how many files there are not as this
/// window wrote them.
fn let_go(dir: &Path, which: impl Fn(&Path, &Metadata) -> bool) -> usize {
    let all = entries(dir).into_iter();
    let changed = all.filter(|(_, m)| !(m.is_file() && unchanged(m))).count();
    remove(dir, |file, m| unchanged(m) && which(file, m));
    // Only an empty one goes.
    let _ = fs::remove_dir(dir);
    changed
}

/// Removes the files in `dir`, and nothing deeper, that `which` picks.
fn remove(dir: &Path, which: impl Fn(&Path, &Metadata) -> bool) {
    for (file, m) in entries(dir) {
        if m.is_file() && which(&file, &m) {
            if let Err(e) = fs::remove_file(&file) {
                eprintln!("a copy could not be removed from the cache: {e}");
            }
        }
    }
}

/// What is in `dir`, each as it is itself, and not what a link leads to.
fn entries(dir: &Path) -> Vec<(PathBuf, Metadata)> {
    let all = fs::read_dir(dir).into_iter().flatten().flatten();
    all.filter_map(|e| Some((e.path(), e.metadata().ok()?)))
        .collect()
}

/// The folders in `dir`, where it is one itself: no link is followed.
fn folders(dir: &Path) -> Vec<PathBuf> {
    if !folder(dir) {
        return Vec::new();
    }
    let all = entries(dir).into_iter();
    all.filter(|(_, m)| m.is_dir()).map(|(p, _)| p).collect()
}

fn folder(at: &Path) -> bool {
    fs::symlink_metadata(at).is_ok_and(|m| m.is_dir())
}

fn named(at: &Path) -> String {
    let name = at.file_name().unwrap_or_default();
    name.to_string_lossy().into_owned()
}

fn in_thumbs(file: &Path) -> bool {
    file.parent().is_some_and(|d| named(d) == "thumbs")
}

fn mark(file: &Path, now: SystemTime) -> io::Result<()> {
    let s = now.duration_since(UNIX_EPOCH).unwrap_or_default().as_secs();
    let at = UNIX_EPOCH + Duration::new(s, MARK);
    File::open(file)?.set_times(FileTimes::new().set_modified(at))
}

fn unchanged(m: &Metadata) -> bool {
    let at = m
        .modified()
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok());
    at.is_some_and(|t| t.subsec_nanos() == MARK)
}

fn older(m: &Metadata, now: SystemTime, than: Duration) -> bool {
    let age = m.modified().ok().and_then(|t| now.duration_since(t).ok());
    age.is_some_and(|a| a > than)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    struct Cache(PathBuf);

    impl Cache {
        fn new(name: &str) -> Cache {
            let at = std::env::temp_dir().join(format!("cg-copies-{name}-{}", std::process::id()));
            let _ = fs::remove_dir_all(&at);
            fs::create_dir_all(&at).unwrap();
            Cache(at)
        }

        /// A file as the service writes it for the window.
        fn copy(&self, at: &str) -> PathBuf {
            let file = self.plain(at);
            wrote(&file);
            file
        }

        fn plain(&self, at: &str) -> PathBuf {
            let file = self.0.join(at);
            fs::create_dir_all(file.parent().unwrap()).unwrap();
            fs::write(&file, "as it was").unwrap();
            file
        }

        fn clean_in(&self, time: Duration) {
            clean(&self.0, SystemTime::now() + time);
        }
    }

    impl Drop for Cache {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    const M: [u8; 16] = [7; 16];

    fn of_message(name: &str) -> String {
        format!("conversations/who/{}-0/{name}", hex::encode(M))
    }

    #[test]
    fn copies_go_at_the_start_and_their_folders() {
        let c = Cache::new("start");
        let all = [
            c.copy(&of_message("plan.pdf")),
            c.copy("conversations/who/version-1-2/a.png"),
            c.copy("open/17/plan.txt"),
            c.copy("open/version-1-2/plan.txt"),
            c.copy("camera/Photo 1.jpg"),
        ];
        // One made within the hour may still be being opened.
        c.clean_in(NEW / 2);
        assert!(all.iter().all(|f| f.exists()));
        c.clean_in(NEW * 2);
        for f in &all {
            assert!(!f.exists(), "{}", f.display());
        }
        assert!(!c.0.join("open/17").exists() && !c.0.join("conversations/who").exists());
    }

    #[test]
    fn one_somebody_changed_is_never_removed() {
        let c = Cache::new("changed");
        // Written in place, even with as many letters as before.
        let edited = c.copy("open/17/plan.txt");
        fs::set_permissions(&edited, Permissions::from_mode(0o600)).unwrap();
        let mut f = File::options().write(true).open(&edited).unwrap();
        f.write_all(b"AS IT WAS").unwrap();
        drop(f);
        // Another put in its place, as many editors save.
        let replaced = c.copy(&of_message("plan.odt"));
        let beside = c.plain(&of_message("plan.odt.new"));
        fs::rename(&beside, &replaced).unwrap();
        // Saved under another name beside it, and never one of ours.
        let ours = c.copy("open/18/plan.txt");
        let saved_as = c.plain("open/18/plan (2).txt");
        let picture = c.copy(&of_message("beach.png"));
        fs::remove_file(&picture).unwrap();
        fs::write(&picture, "drawn on").unwrap();

        c.clean_in(UNUSED * 2);
        forget(&c.0, "who", &[M]);
        used(&edited);
        c.clean_in(UNUSED * 2);
        assert_eq!(fs::read_to_string(&edited).unwrap(), "AS IT WAS");
        for f in [&replaced, &saved_as, &picture] {
            assert!(f.exists(), "{}", f.display());
        }
        assert!(!ours.exists());
    }

    #[test]
    fn pictures_stay_until_unused_for_thirty_days() {
        let c = Cache::new("pictures");
        let shown = c.copy(&of_message("beach.png"));
        let small = c.plain("thumbs/file-1.png");
        let from = c.plain("thumbs/from/beach.png");
        c.clean_in(UNUSED - DAY);
        assert!(shown.exists() && small.exists());
        assert!(!from.exists());
        // Used again since: from then on.
        let long_ago = SystemTime::now() - UNUSED * 2;
        for f in [&shown, &small] {
            mark(f, long_ago).unwrap();
            used(f);
        }
        c.clean_in(UNUSED - DAY);
        assert!(shown.exists() && small.exists());
        c.clean_in(UNUSED + DAY);
        assert!(!shown.exists() && !small.exists());
    }

    #[test]
    fn what_came_with_a_message_goes_with_it() {
        let c = Cache::new("message");
        let id = hex::encode(M);
        let its = [
            c.copy(&of_message("plan.pdf")),
            c.copy(&of_message("beach.png")),
            c.plain(&format!("thumbs/who-{id}-0.png")),
        ];
        let others = [
            c.copy(&format!(
                "conversations/who/{}-0/a.png",
                hex::encode([8; 16])
            )),
            c.copy(&format!("conversations/else/{id}-0/a.png")),
            c.plain(&format!("thumbs/else-{id}-0.png")),
            c.plain("thumbs/file-1.png"),
        ];
        forget(&c.0, "who", &[M]);
        assert!(its.iter().all(|f| !f.exists()));
        assert!(others.iter().all(|f| f.exists()));
    }

    #[test]
    fn no_link_is_followed_out() {
        let c = Cache::new("links");
        let away = Cache::new("away");
        let theirs = away.copy("17/plan.txt");
        std::os::unix::fs::symlink(&away.0, c.0.join("open")).unwrap();
        std::os::unix::fs::symlink(&away.0, c.0.join("thumbs")).unwrap();
        fs::create_dir_all(c.0.join("conversations")).unwrap();
        std::os::unix::fs::symlink(&away.0, c.0.join("conversations/who")).unwrap();
        fs::create_dir_all(c.0.join("camera")).unwrap();
        let link = c.0.join("camera/Photo.jpg");
        std::os::unix::fs::symlink(&theirs, &link).unwrap();
        c.clean_in(UNUSED * 2);
        forget(&c.0, "who", &[M]);
        assert!(theirs.exists());
        // The folder itself, being a link, is not touched either.
        let whole = away.0.with_extension("link");
        let _ = fs::remove_file(&whole);
        std::os::unix::fs::symlink(&away.0, &whole).unwrap();
        clean(&whole, SystemTime::now() + UNUSED * 2);
        fs::remove_file(&whole).unwrap();
        assert!(theirs.exists());
    }

    #[test]
    fn a_copy_is_for_reading_and_by_the_person_alone() {
        let c = Cache::new("mode");
        let f = c.copy("open/17/plan.txt");
        assert_eq!(f.metadata().unwrap().permissions().mode() & 0o777, 0o400);
        c.clean_in(Duration::ZERO);
        assert_eq!(c.0.metadata().unwrap().permissions().mode() & 0o777, 0o700);
    }

    #[test]
    fn a_message_gone_is_told_from_one_further_back() {
        let id = |n: u8| [n; 16];
        let was = [id(1), id(2), id(3), id(4)];
        assert_eq!(gone(&was, &[id(2), id(4), id(5)], false), [id(3)]);
        assert!(gone(&was, &[id(8), id(9)], false).is_empty());
        assert!(gone(&was, &was, true).is_empty());
        assert_eq!(gone(&was[..1], &[], true), [id(1)]);
    }
}
