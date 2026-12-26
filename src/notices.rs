//! New messages and calls, told of as any messaging app does: one
//! notification for each conversation, which a new message replaces, and
//! one for a call ringing, through `GNotification`, so the desktop's own
//! notifications show them (GNOME's, a portal's, or any freedesktop
//! notification server). What to show is decided in `notify`.
//!
//! The window keeps running when it is closed, so this goes on with no
//! window on the screen.

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};

use gtk::prelude::*;
use gtk::{gio, glib};

use crate::model::{Conversation, Message};
use crate::notify::{self, Notice, Ring, Said, Talk, Told};

pub struct Notices {
    app: gtk::Application,
    /// Whose service this is, once it has an identity.
    identity: Option<String>,
    /// What each conversation was when last looked at.
    seen: HashMap<String, String>,
    /// What each conversation's notification shows, where there is one.
    showing: HashMap<String, String>,
    /// Missed calls told of, by conversation.
    missed: HashSet<String>,
    told: Told,
    /// The call ringing here, until it is answered or ends.
    rang: Option<Ring>,
    /// A call this person declined here, which is then not missed.
    pub declined: Option<String>,
    /// The call whose notification is up.
    ringing: Option<String>,
    ring_sound: Option<Child>,
    /// What this person hears while a call of theirs rings.
    calling_sound: Option<Child>,
    /// The last copy from another device told of.
    clip: Option<(String, String)>,
}

/// Where what has been told of is kept: the window's config directory.
fn told_at() -> PathBuf {
    glib::user_config_dir()
        .join(crate::DIR)
        .join("notices.json")
}

pub(crate) fn now_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

impl Notices {
    pub fn new(app: &gtk::Application) -> Notices {
        let told = std::fs::read_to_string(told_at())
            .map(|t| Told::read(&t))
            .unwrap_or_default();
        Notices {
            app: app.clone(),
            identity: None,
            seen: HashMap::new(),
            showing: HashMap::new(),
            missed: HashSet::new(),
            told,
            rang: None,
            declined: None,
            ringing: None,
            ring_sound: None,
            calling_sound: None,
            clip: None,
        }
    }

    /// The service went away: what it said may no longer hold.
    pub fn forget(&mut self) {
        self.identity = None;
        self.seen.clear();
    }

    fn keep(&self) {
        let at = told_at();
        if let Some(dir) = at.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let _ = std::fs::write(at, self.told.write());
    }

    /// Takes away what is said of a conversation: it was read, or is on the
    /// screen now.
    pub fn withdraw(&mut self, conversation: &str) {
        if self.showing.remove(conversation).is_some() {
            self.app
                .withdraw_notification(&notify::message_id(conversation));
        }
        if self.missed.remove(conversation) {
            self.app
                .withdraw_notification(&notify::missed_id(conversation));
        }
    }

    /// Whether a notification of this conversation is up.
    pub fn tells_of(&self, conversation: &str) -> bool {
        self.showing.contains_key(conversation) || self.missed.contains(conversation)
    }

    fn post(&mut self, t: &Talk, shown: &notify::Shown, alert: bool) {
        let n = gio::Notification::new(&shown.title);
        n.set_body(Some(&shown.body));
        n.set_priority(gio::NotificationPriority::High);
        n.set_category(Some("im.received"));
        let target = t.id.to_variant();
        n.set_default_action_and_target_value("app.open", Some(&target));
        n.add_button_with_target_value("Mark as read", "app.mark-read", Some(&target));
        n.add_button_with_target_value("Open", "app.open", Some(&target));
        self.app
            .send_notification(Some(&notify::message_id(&t.id)), &n);
        self.showing.insert(t.id.clone(), shown.key.clone());
        if alert {
            let _ = sound("message-new-instant", false);
        }
    }

    /// An offer to host this person, new here: told of as a message is,
    /// and opening the conversation with the host, where its card is.
    pub fn host_offer(&mut self, conversation: &str, title: &str) {
        let n = gio::Notification::new(title);
        n.set_priority(gio::NotificationPriority::High);
        n.set_category(Some("im.received"));
        let target = conversation.to_variant();
        n.set_default_action_and_target_value("app.open", Some(&target));
        n.add_button_with_target_value("Open", "app.open", Some(&target));
        self.app
            .send_notification(Some(&format!("host-offer-{conversation}")), &n);
        let _ = sound("message-new-instant", false);
    }

    /// The call under way, as the service says it: rings while it rings,
    /// and tells of one missed. `ended` is how the last call ended, and
    /// `open` the conversation in front.
    /// A copy made on another of the person's devices: told of once, with
    /// Copy here, which puts it on this computer's clipboard. `clip` is the
    /// service's `clip`.
    pub fn clip(&mut self, clip: &cardinal_interface::ClipReply) {
        let Some(new) = notify::clip_is_news(clip, self.clip.as_ref()) else {
            return;
        };
        let (title, body) = notify::clip_told(&new.0, &new.1);
        let n = gio::Notification::new(&title);
        n.set_body(Some(&body));
        n.set_default_action("app.clip-here");
        n.add_button("Copy here", "app.clip-here");
        self.app.send_notification(Some(notify::CLIP_ID), &n);
        self.clip = Some(new);
    }

    pub fn call(
        &mut self,
        call: Option<&cardinal_interface::Call>,
        ended: Option<&cardinal_interface::CallEnded>,
        open: Option<&str>,
    ) {
        // The one who calls hears it ring, until someone answers.
        if call.is_some_and(|c| c.state == "calling") {
            if self.calling_sound.is_none() {
                self.calling_sound = sound("phone-outgoing-calling", true);
            }
        } else {
            stop_sound(&mut self.calling_sound);
        }
        let now = Ring::of(call);
        let declined = self.declined.as_deref();
        let (rang, missed) = notify::missed_or_not(self.rang.take(), now, declined, ended);
        match &rang {
            Some(r) if self.ringing.as_deref() != Some(r.id.as_str()) => {
                let (title, body) = notify::ring_says(r);
                let n = gio::Notification::new(&title);
                n.set_body(Some(&body));
                n.set_priority(gio::NotificationPriority::Urgent);
                n.set_category(Some("call.incoming"));
                n.set_default_action("app.show");
                let target = r.id.to_variant();
                n.add_button_with_target_value("Answer", "app.answer", Some(&target));
                n.add_button_with_target_value("Decline", "app.decline", Some(&target));
                self.app.send_notification(Some(notify::RING_ID), &n);
                self.ringing = Some(r.id.clone());
                self.stop_ringing_sound();
                self.ring_sound = sound("phone-incoming-call", true);
            }
            Some(_) => {}
            None => {
                if self.ringing.take().is_some() {
                    self.app.withdraw_notification(notify::RING_ID);
                    self.declined = None;
                }
                self.stop_ringing_sound();
            }
        }
        self.rang = rang;
        if let Some(m) = missed.filter(|m| Some(m.conversation.as_str()) != open) {
            let n = gio::Notification::new(&notify::missed_ring_line(&m));
            n.set_priority(gio::NotificationPriority::High);
            n.set_category(Some("call.unanswered"));
            let target = m.conversation.to_variant();
            n.set_default_action_and_target_value("app.open", Some(&target));
            n.add_button_with_target_value("Call back", "app.call-back", Some(&target));
            self.app
                .send_notification(Some(&notify::missed_id(&m.conversation)), &n);
            self.missed.insert(m.conversation);
        }
    }

    /// The window's own Decline: the call ringing is then not missed.
    pub fn decline_here(&mut self) {
        if let Some(r) = &self.rang {
            self.declined = Some(r.id.clone());
        }
    }

    fn stop_ringing_sound(&mut self) {
        stop_sound(&mut self.ring_sound);
    }
}

fn stop_sound(playing: &mut Option<Child>) {
    if let Some(mut c) = playing.take() {
        let _ = c.kill();
        let _ = c.wait();
    }
}

/// Asks the service what each conversation holds, and tells of what is new.
/// A conversation the same as last time is not asked again. `me` is whose
/// service it is; `open`, the conversation in front, if any. A request this
/// service does not know leaves things as they are.
pub async fn look(
    notices: &std::cell::RefCell<Notices>,
    me: &str,
    list: &[Conversation],
    open: Option<&str>,
) {
    {
        let mut n = notices.borrow_mut();
        if n.identity.as_deref() != Some(me) {
            n.identity = Some(me.to_owned());
            n.seen.clear();
        }
    }
    let (priming, primed_at) = {
        let n = notices.borrow();
        match n.told.primed.get(me) {
            Some(at) => (false, *at),
            None => (true, now_ms()),
        }
    };
    let mut changed = priming;
    for c in list {
        let t = Talk::of(c);
        let here = open == Some(t.id.as_str());
        let seen = format!("{}|{here}", t.seen);
        if notices.borrow().seen.get(&t.id) == Some(&seen) {
            continue;
        }
        let messages: Vec<Said> = if t.unread == 0 {
            Vec::new()
        } else {
            // Back from the newest, as far as their unread messages go.
            let req = cardinal_interface::MessagesArgs {
                who: t.chat.who(),
                group: t.chat.group(),
                ..cardinal_interface::MessagesArgs::new()
            };
            let unread = t.unread as usize;
            let theirs = move |m: &[Message]| {
                notify::told_of(m).iter().filter(|m| !m.mine).count() >= unread
            };
            let Ok((v, _)) = crate::service::newest_typed(req, t.unread + 10, theirs).await else {
                continue;
            };
            notify::told_of(&v.messages)
        };
        let mut n = notices.borrow_mut();
        let key = Told::key(me, &t.id);
        let told = n.told.told.get(&key).cloned().unwrap_or_default();
        let showing = n.showing.get(&t.id).cloned();
        let d = notify::decide(
            &t,
            &messages,
            &told,
            primed_at,
            here,
            priming,
            showing.as_deref(),
        );
        match d.notice {
            Notice::Withdraw => n.withdraw(&t.id),
            Notice::Leave => {}
            Notice::Show(s, alert) => n.post(&t, &s, alert),
        }
        if here {
            n.withdraw(&t.id);
        }
        if d.told != told {
            changed = true;
            if d.told.is_empty() {
                n.told.told.remove(&key);
            } else {
                n.told.told.insert(key, d.told);
            }
        }
        n.seen.insert(t.id.clone(), seen);
    }
    let mut n = notices.borrow_mut();
    // A conversation no longer listed, such as a group left, says nothing more.
    let listed: HashSet<&str> = list.iter().map(|c| c.id.as_str()).collect();
    let gone: Vec<String> = n
        .showing
        .keys()
        .filter(|k| !listed.contains(k.as_str()))
        .cloned()
        .collect();
    for g in gone {
        n.withdraw(&g);
    }
    if priming {
        n.told.primed.insert(me.to_owned(), primed_at);
    }
    if changed {
        n.keep();
    }
}

/// Plays a sound from the desktop's sound theme, where `canberra-gtk-play`
/// is there to play it: GNOME plays none of its own for an application's
/// notification. `CARDINAL_UI_SOUND` names another program for a test, or
/// `none`. A ring plays on until it is stopped.
fn sound(event: &str, ring: bool) -> Option<Child> {
    let named = std::env::var("CARDINAL_UI_SOUND").ok();
    let program = match named.as_deref() {
        Some("none") => return None,
        Some(p) if !p.is_empty() => PathBuf::from(p),
        _ => {
            let path = std::env::var_os("PATH")?;
            std::env::split_paths(&path)
                .map(|d| d.join("canberra-gtk-play"))
                .find(|p| p.is_file())?
        }
    };
    let mut cmd = Command::new(program);
    cmd.args(["-i", event, "-d", crate::NAME]);
    if ring {
        cmd.args(["-l", "40"]);
    }
    let child = cmd
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    if ring {
        return Some(child);
    }
    // Nothing waits on a short sound but this.
    let mut child = child;
    std::thread::spawn(move || {
        let _ = child.wait();
    });
    None
}

/// Where the desktop finds this window as an application: GNOME shows
/// notifications only of an application it can find by its id. Written
/// once, where there is none, pointing at this program.
///
/// It also says that this window opens `cardinal:` links, unless another
/// program says so already: this one never puts itself before another, and
/// Cardinal 0.1's own entry is its own. An entry this window wrote before it
/// could open them is brought up to date, and what the person changed in it
/// stays (see [`with_links`]).
pub fn ensure_desktop_entry(app_id: &str) {
    let name = format!("{app_id}.desktop");
    let at = glib::user_data_dir().join("applications");
    let mine = at.join(&name);
    let mut dirs = vec![glib::user_data_dir()];
    dirs.extend(glib::system_data_dirs());
    let there = dirs
        .iter()
        .any(|d| d.join("applications").join(&name).exists());
    // A window beside the login's own, for a test, opens no links for it.
    let links = crate::the_logins_own() && !another_opens_links(&name);
    if there {
        let Some(was) = links.then(|| written_there(&mine)).flatten() else {
            return;
        };
        if let Some(now) = with_links(&was) {
            if write_over(&mine, &now).is_ok() {
                tell_of_links(at);
            }
        } else if was.lines().any(|l| l == CLAIM) && !opens_links(&name) {
            tell_of_links(at);
        }
        return;
    }
    let Ok(exe) = std::env::current_exe() else {
        return;
    };
    let entry = desktop_entry(&exe, false);
    let claimed = links.then(|| with_links(&entry)).flatten();
    let _ = std::fs::create_dir_all(&at);
    let wrote = std::fs::write(&mine, claimed.as_ref().unwrap_or(&entry));
    if wrote.is_ok() && claimed.is_some() {
        tell_of_links(at);
    }
}

/// How the desktop names what opens a `cardinal:` link.
const LINKS: &str = "x-scheme-handler/cardinal";

/// The line of a desktop entry that says so.
const CLAIM: &str = "MimeType=x-scheme-handler/cardinal;";

/// What the entry says the program is for: the line by which one that this
/// window wrote is known.
const FOR: &str = "Comment=Messages, calls and files with the people you know";

/// Whether the desktop knows a program other than `name` that opens
/// `cardinal:` links, chosen for them or not.
fn another_opens_links(name: &str) -> bool {
    let chosen = gio::AppInfo::default_for_type(LINKS, false);
    let all = gio::AppInfo::all_for_type(LINKS).into_iter().chain(chosen);
    let mut ids = all.map(|a| a.id());
    ids.any(|id| id.is_none_or(|id| id != name))
}

fn opens_links(name: &str) -> bool {
    let all = gio::AppInfo::all_for_type(LINKS);
    all.iter().any(|a| a.id().is_some_and(|id| id == name))
}

/// The entry in the person's own folder; nothing where that is a link to a
/// file kept elsewhere, which this window did not make.
fn written_there(at: &std::path::Path) -> Option<String> {
    let file = std::fs::symlink_metadata(at).ok()?.is_file();
    file.then(|| std::fs::read_to_string(at).ok()).flatten()
}

/// Whole or not at all, with who may read it as it was.
fn write_over(at: &std::path::Path, entry: &str) -> std::io::Result<()> {
    let new = at.with_extension("desktop.new");
    let done = std::fs::write(&new, entry)
        .and_then(|()| std::fs::set_permissions(&new, std::fs::metadata(at)?.permissions()))
        .and_then(|()| std::fs::rename(&new, at));
    if done.is_err() {
        let _ = std::fs::remove_file(&new);
    }
    done
}

/// Has the desktop read again which programs open what: an entry's own word
/// counts only once this list is made anew. Where the tool for it is not
/// installed, links are opened once something else makes it.
fn tell_of_links(applications: PathBuf) {
    std::thread::spawn(move || {
        let _ = Command::new("update-desktop-database")
            .arg("-q")
            .arg(&applications)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    });
}

/// `entry` as it is where this window opens `cardinal:` links too: `%u` for
/// the link after the program, and the line that says so. Every other line
/// stays as it is. Nothing where there is nothing to do, or nothing this
/// window may do: an entry it did not write, one hidden, one whose command
/// the person changed, one that says what else it opens, or one the person
/// took the line out of, which leaves the `%u`.
fn with_links(entry: &str) -> Option<String> {
    let mut lines: Vec<String> = entry.split('\n').map(str::to_owned).collect();
    if lines.first()? != "[Desktop Entry]" {
        return None;
    }
    let ends = lines[1..].iter().position(|l| l.starts_with('['));
    let main = 1..ends.map_or(lines.len(), |n| n + 1);
    let own = &lines[main.clone()];
    if !own.iter().any(|l| l == FOR) || turned_off(&own.join("\n")) {
        return None;
    }
    let exec = main.start + own.iter().position(|l| l.starts_with("Exec="))?;
    if !only_a_program(&lines[exec]["Exec=".len()..]) {
        return None;
    }
    let types = own
        .iter()
        .find(|l| l.replace(' ', "").starts_with("MimeType="));
    let claimed = match types {
        None => false,
        // An installer wrote the command afresh, without the link.
        Some(l) if l == CLAIM => true,
        Some(_) => return None,
    };
    lines[exec].push_str(" %u");
    if !claimed {
        lines.insert(exec + 1, CLAIM.to_owned());
    }
    Some(lines.join("\n"))
}

/// Whether an entry's command is a program by its whole path and nothing
/// after it, as [`desktop_entry`] writes it.
fn only_a_program(exec: &str) -> bool {
    match exec.strip_prefix('"') {
        None => {
            exec.starts_with('/')
                && exec
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || "/._-+".contains(c))
        }
        Some(quoted) => {
            let mut escaped = false;
            let ends = quoted.find(|c| {
                let end = c == '"' && !escaped;
                escaped = c == '\\' && !escaped;
                end
            });
            quoted.starts_with('/') && ends == Some(quoted.len() - 1)
        }
    }
}

/// A program, as an entry's Exec key names it.
pub fn quoted(exe: &std::path::Path) -> String {
    let exe = exe.to_string_lossy();
    // The Exec key's quoting: a path with anything but plain characters in
    // it is quoted, with its own quotes and backslashes escaped.
    let plain = exe
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || "/._-+".contains(c));
    if plain {
        exe.into_owned()
    } else {
        let escaped: String = exe
            .chars()
            .flat_map(|c| match c {
                '"' | '`' | '$' | '\\' => vec!['\\', c],
                '%' => vec!['%', '%'],
                c => vec![c],
            })
            .collect();
        format!("\"{escaped}\"")
    }
}

/// A desktop entry for this program; at login, it starts with no window.
pub fn desktop_entry(exe: &std::path::Path, at_login: bool) -> String {
    let exe = quoted(exe);
    let exec = if at_login {
        format!("{exe} --background")
    } else {
        exe
    };
    format!(
        "[Desktop Entry]\nType=Application\nName={}\nComment=Messages, calls and files with \
         the people you know\nExec={exec}\nIcon=mail-send-receive\nTerminal=false\n\
         Categories=Network;InstantMessaging;\nStartupNotify=true\n{}",
        crate::NAME,
        if at_login {
            "X-GNOME-Autostart-enabled=true\n"
        } else {
            ""
        }
    )
}

/// Where the desktop looks for what to start at login.
pub fn autostart_path(app_id: &str) -> PathBuf {
    glib::user_config_dir()
        .join("autostart")
        .join(format!("{app_id}.desktop"))
}

/// Whether it opens at login: the entry is there, and nothing (the
/// desktop's own startup settings) has turned it off in it.
pub fn opens_at_login(app_id: &str) -> bool {
    std::fs::read_to_string(autostart_path(app_id)).is_ok_and(|e| !turned_off(&e))
}

fn turned_off(entry: &str) -> bool {
    entry.lines().any(|l| {
        let l = l.replace(' ', "");
        l.eq_ignore_ascii_case("Hidden=true")
            || l.eq_ignore_ascii_case("X-GNOME-Autostart-enabled=false")
    })
}

/// Opens at login, or no longer.
pub fn set_autostart(app_id: &str, on: bool) -> std::io::Result<()> {
    let at = autostart_path(app_id);
    if on {
        if let Some(dir) = at.parent() {
            std::fs::create_dir_all(dir)?;
        }
        std::fs::write(&at, desktop_entry(&std::env::current_exe()?, true))
    } else {
        match std::fs::remove_file(&at) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e),
            _ => Ok(()),
        }
    }
}

/// The name the item has in Files' right-click menu, under Scripts.
pub const FILES_ITEM: &str = "Share with Cardinal Contact…";

/// Its name before the app was named Cardinal Contact.
const FILES_ITEM_BEFORE: &str = "Share with Cardinal 2…";

/// Where Files (Nautilus) looks for what its Scripts menu offers.
fn scripts_dir() -> PathBuf {
    glib::user_data_dir().join("nautilus").join("scripts")
}

/// Where the item is.
pub fn files_item_path() -> PathBuf {
    scripts_dir().join(FILES_ITEM)
}

/// An item this window put there under its earlier name takes the name it
/// has now, so that the switch finds it and nothing is offered twice.
pub fn rename_files_item() -> std::io::Result<()> {
    rename_files_item_in(&scripts_dir())
}

fn rename_files_item_in(dir: &std::path::Path) -> std::io::Result<()> {
    let before = dir.join(FILES_ITEM_BEFORE);
    // Only one this window put there, which says so.
    match std::fs::read_to_string(&before) {
        Ok(s) if s.contains("(menu: Share from Files); taken away") => {
            let now = dir.join(FILES_ITEM);
            if now.exists() {
                std::fs::remove_file(before)
            } else {
                std::fs::rename(before, now)
            }
        }
        _ => Ok(()),
    }
}

/// The script Files runs with the chosen files: this window, given them,
/// asks who to share them with.
fn files_script(exe: &std::path::Path) -> String {
    let exe = exe.to_string_lossy().replace('\'', "'\\''");
    format!(
        "#!/bin/sh\n# Put here by Cardinal Contact (menu: Share from Files); taken away \
         there too.\nexec '{exe}' -- \"$@\"\n"
    )
}

/// Offers sharing in Files' right-click menu, or no longer.
pub fn set_files_item(on: bool) -> std::io::Result<()> {
    let at = files_item_path();
    if on {
        if let Some(dir) = at.parent() {
            std::fs::create_dir_all(dir)?;
        }
        std::fs::write(&at, files_script(&std::env::current_exe()?))?;
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&at, std::fs::Permissions::from_mode(0o755))
    } else {
        match std::fs::remove_file(&at) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e),
            _ => Ok(()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_files_script_hands_this_window_the_files_whatever_its_path() {
        let s = files_script(std::path::Path::new("/opt/cardinal/cardinal-gtk"));
        assert!(s.starts_with("#!/bin/sh\n"));
        assert!(s.ends_with("\nexec '/opt/cardinal/cardinal-gtk' -- \"$@\"\n"));
        let s = files_script(std::path::Path::new("/home/it's me/cardinal-gtk"));
        assert!(s.contains("exec '/home/it'\\''s me/cardinal-gtk' -- "));
    }

    #[test]
    fn an_entry_turned_off_by_the_desktop_is_off() {
        assert!(!turned_off(&desktop_entry(
            std::path::Path::new("/x"),
            true
        )));
        assert!(turned_off("[Desktop Entry]\nExec=x\nHidden=true\n"));
        assert!(turned_off(
            "[Desktop Entry]\nX-GNOME-Autostart-enabled=false\n"
        ));
    }

    /// The 2 line's window is its own application beside the 0.1.x one:
    /// its id, folders, desktop entry, autostart and Files item are all
    /// named apart, so that installing one changes nothing of the other.
    #[test]
    fn the_window_is_named_apart_from_the_0_1_window() {
        assert_eq!(crate::APP_ID, "network.cardinal.Client2");
        assert_eq!(crate::DIR, "cardinal2-gtk");
        let at = autostart_path(crate::APP_ID);
        assert!(
            at.ends_with("autostart/network.cardinal.Client2.desktop"),
            "{at:?}"
        );
        assert!(told_at().ends_with("cardinal2-gtk/notices.json"));
        assert!(files_item_path().ends_with("nautilus/scripts/Share with Cardinal Contact…"));
        let e = desktop_entry(std::path::Path::new("/x"), false);
        assert!(e.contains("\nName=Cardinal Contact\n"), "{e}");
    }

    #[test]
    fn the_files_item_put_there_under_the_name_before_takes_its_name() {
        let dir = std::env::temp_dir().join(format!("cardinal-gtk-scripts-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let (before, now) = (dir.join(FILES_ITEM_BEFORE), dir.join(FILES_ITEM));
        let script = files_script(std::path::Path::new("/x"));
        // One this window put there is carried over, as it was.
        std::fs::write(&before, &script).unwrap();
        rename_files_item_in(&dir).unwrap();
        assert!(!before.exists());
        assert_eq!(std::fs::read_to_string(&now).unwrap(), script);
        // Where both are there, the one before is taken away.
        std::fs::write(&before, files_script(std::path::Path::new("/y"))).unwrap();
        rename_files_item_in(&dir).unwrap();
        assert!(!before.exists());
        assert_eq!(std::fs::read_to_string(&now).unwrap(), script);
        // Another's, of the same name, is left alone.
        std::fs::write(&before, "#!/bin/sh\nexit 0\n").unwrap();
        rename_files_item_in(&dir).unwrap();
        assert!(before.exists());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// An entry this window wrote before it opened links.
    fn before(exec: &str) -> String {
        format!(
            "[Desktop Entry]\nType=Application\nName=Cardinal Contact\nComment=Messages, calls \
             and files with the people you know\nExec={exec}\nIcon=mail-send-receive\n\
             Terminal=false\nCategories=Network;InstantMessaging;\nStartupNotify=true\n"
        )
    }

    #[test]
    fn the_entry_says_that_this_window_opens_cardinal_links() {
        let e = desktop_entry(std::path::Path::new("/opt/cardinal/cardinal-gtk"), false);
        assert_eq!(e, before("/opt/cardinal/cardinal-gtk"));
        let now = with_links(&e).unwrap();
        assert!(now.contains(
            "\nExec=/opt/cardinal/cardinal-gtk %u\nMimeType=x-scheme-handler/cardinal;\nIcon="
        ));
        // Once, and then it is so.
        assert_eq!(with_links(&now), None);
        // A path in quotes, with quotes in it.
        let odd = desktop_entry(std::path::Path::new("/home/a \"b\"/gtk"), false);
        let now = with_links(&odd).unwrap();
        assert!(
            now.contains("\nExec=\"/home/a \\\"b\\\"/gtk\" %u\nMimeType="),
            "{now}"
        );
        // One the window starts with at login opens nothing.
        let login = desktop_entry(std::path::Path::new("/x"), true);
        assert_eq!(with_links(&login), None);
    }

    /// Only an entry this window wrote is brought up to date, and what the
    /// person changed in it stays.
    #[test]
    fn what_the_person_changed_in_the_entry_stays() {
        let was = before("/x")
            .replace("Name=Cardinal Contact", "Name=Chat")
            .replace("Icon=mail-send-receive", "Icon=/home/ana/bird.png")
            + "Actions=quiet;\n\n[Desktop Action quiet]\nName=Quiet\nExec=/x --background\n";
        let now = with_links(&was).unwrap();
        let added = "Exec=/x %u\nMimeType=x-scheme-handler/cardinal;\nIcon=";
        assert_eq!(now, was.replacen("Exec=/x\nIcon=", added, 1));
        // The command changed: it may not take a link.
        assert_eq!(with_links(&before("env GTK_THEME=x /x")), None);
        assert_eq!(with_links(&before("/x --background")), None);
        assert_eq!(with_links(&before("\"/x\" \"--background\"")), None);
        assert_eq!(with_links(&before("cardinal2-gtk")), None);
        // The person took the line out, says what it opens, or hid it.
        assert_eq!(with_links(&before("/x %u")), None);
        assert_eq!(with_links(&(before("/x") + "MimeType=text/plain;\n")), None);
        assert_eq!(with_links(&(before("/x") + "Hidden=true\n")), None);
        // Not written by this window.
        assert_eq!(
            with_links("[Desktop Entry]\nType=Application\nExec=/x\n"),
            None
        );
        assert_eq!(with_links(""), None);
        // An installer that wrote the command afresh, as trial.3's does.
        let now = with_links(&before("/x")).unwrap();
        assert_eq!(
            with_links(&now.replace("Exec=/x %u", "Exec=/y")).unwrap(),
            now.replace("/x", "/y")
        );
    }

    #[test]
    fn an_entry_at_login_starts_hidden() {
        let e = desktop_entry(std::path::Path::new("/opt/cardinal/cardinal-gtk"), true);
        assert!(e.contains("\nExec=/opt/cardinal/cardinal-gtk --background\n"));
        let e = desktop_entry(std::path::Path::new("/home/a b/cardinal-gtk"), false);
        assert!(e.contains("\nExec=\"/home/a b/cardinal-gtk\"\n"));
    }
}
