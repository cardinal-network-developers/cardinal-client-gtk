//! An icon of its own for one space, among this computer's applications
//! (`clients.md`, Apps): a desktop entry that has this window open it.

use gtk::glib;
use std::path::PathBuf;

/// How a space is named to this program, before the start of its id.
pub const SCHEME: &str = "cardinal-space";

pub fn at(id: &str) -> PathBuf {
    glib::user_data_dir()
        .join("applications")
        .join(format!("{}.space-{id}.desktop", crate::APP_ID))
}

fn picture(id: &str) -> PathBuf {
    glib::user_data_dir()
        .join(crate::DIR)
        .join("icons")
        .join(format!("{id}.svg"))
}

pub fn set(id: &str, name: &str, icon: &opens::Icon) -> std::io::Result<()> {
    let (entry, svg) = (at(id), picture(id));
    for f in [&entry, &svg] {
        f.parent().map_or(Ok(()), std::fs::create_dir_all)?;
    }
    std::fs::write(&svg, icon.svg())?;
    std::fs::write(
        entry,
        words(&std::env::current_exe()?, id, name, &svg.to_string_lossy()),
    )
}

fn words(exe: &std::path::Path, id: &str, name: &str, picture: &str) -> String {
    let name: String = name
        .replace('\\', "\\\\")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    let exe = crate::notices::quoted(exe);
    format!("[Desktop Entry]\nType=Application\nName={name}\nComment=In {}\nExec={exe} {SCHEME}:{id}\nIcon={picture}\nTerminal=false\nStartupNotify=true\n", crate::NAME)
}

pub fn take(id: &str) -> std::io::Result<()> {
    let _ = std::fs::remove_file(picture(id));
    match std::fs::remove_file(at(id)) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        done => done,
    }
}

/// The space is no longer there: its icon opens the one in its place, or goes.
pub fn moved(id: &str, now: Option<&str>) {
    let Ok(entry) = std::fs::read_to_string(at(id)) else {
        return;
    };
    if let Some(now) = now {
        let _ = std::fs::rename(picture(id), picture(now))
            .and_then(|()| std::fs::write(at(now), entry.replace(id, now)));
    }
    let _ = take(id);
}

/// The space a link of [`SCHEME`] names.
pub fn named(uri: &str) -> Option<String> {
    let id = uri
        .strip_prefix(SCHEME)?
        .strip_prefix(':')?
        .trim_matches('/');
    (id.len() >= 32 && id.bytes().all(|b| b.is_ascii_hexdigit()))
        .then(|| id[..32].to_ascii_lowercase())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_entry_opens_its_space() {
        let id = "0a".repeat(16);
        let e = words(
            std::path::Path::new("/opt/my apps/cardinal2-gtk"),
            &id,
            "Ana \\ Ben\nand us",
            "/i.svg",
        );
        assert!(
            e.contains(&format!(
                "\nExec=\"/opt/my apps/cardinal2-gtk\" cardinal-space:{id}\n"
            )),
            "{e}"
        );
        assert!(e.contains("\nName=Ana \\\\ Ben and us\n"), "{e}");
        assert_eq!(
            named(&format!("cardinal-space:{id}")).as_deref(),
            Some(&id[..])
        );
        assert_eq!(
            named(&format!("cardinal-space:///{}", id.to_uppercase())),
            Some(id)
        );
        for bad in [
            "cardinal-space:",
            "cardinal-space:0a0a",
            "cardinal:abc",
            "file:///x",
            "cardinal-space:zz",
        ] {
            assert_eq!(named(bad), None, "{bad}");
        }
    }
}
