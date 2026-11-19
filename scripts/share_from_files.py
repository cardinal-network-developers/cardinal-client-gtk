#!/usr/bin/env python3
"""Sharing from Files: the menu's Share from Files puts a script in Files'
Scripts menu, and running it as Files does, with the window already open,
brings the window's share dialog for those files. A file from elsewhere is
copied into the folder shared with the person (no message), or sent in a
message, which puts it there too; a file already in the Cardinal folder is
shared from there. Judged by what the other person's service holds. Same
isolation as scene.py: a bus of its own, homes under a temporary directory.

    scripts/share_from_files.py [shots-directory]
"""
import os
import shutil
import subprocess
import sys
import tempfile
import time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
out_arg = sys.argv[1] if len(sys.argv) > 1 else None
sys.argv = sys.argv[:1]
import drive
from drive import click, key, shot, type_text
import scene
from scene import CLIENT, Person, until

OUT = Path(out_arg or scene.HERE / "shots")
# Dialogs open at the screen's corner, with no window manager here.
SHARE_SEARCH = (190, 70)
SHARE_MESSAGE = (190, 383)
MENU = (970, 27)
APP = ("network.cardinal.Client", "/network/cardinal/Client")
results = []


def check(what, ok):
    results.append((what, bool(ok)))
    print(("PASS  " if ok else "FAIL  ") + what, flush=True)


def names(p, path):
    return [f["name"] for f in p.ask({"cmd": "files", "path": path})["files"]]


def set_item(on):
    """The menu's Share from Files, through the actions the menu itself uses."""
    subprocess.run(["gdbus", "call", "--session", "--dest", APP[0], "--object-path", APP[1],
                    "--method", "org.gtk.Actions.SetState", "files-item",
                    "<true>" if on else "<false>", "{}"],
                   check=True, capture_output=True, timeout=10)


def item_state():
    """Whether the menu's Share from Files says it is on."""
    out = subprocess.run(["gdbus", "call", "--session", "--dest", APP[0], "--object-path", APP[1],
                          "--method", "org.gtk.Actions.Describe", "files-item"],
                         capture_output=True, text=True, timeout=10).stdout
    return "[<true>]" in out


def share(script, env, files, message=None):
    """What Files does with the item, then the dialog: Bo, and a message or none."""
    subprocess.run([str(script), *map(str, files)], env=env, timeout=20,
                   stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    time.sleep(1.2)
    click(SHARE_SEARCH)
    type_text("Bo")
    key("Return")
    click(SHARE_MESSAGE)
    if message:
        type_text(message)
        shot(OUT / "share-from-files.png")
    key("Return")


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    root = Path(tempfile.mkdtemp(prefix="cs", dir=scene.TMP))
    people, xvfb, client = [], None, None
    try:
        ana, bo = Person(root, "Ana"), Person(root, "Bo")
        people = [ana, bo]
        for p in people:
            p.cli("init", "--yes", "--name", p.name)
            until(lambda: p.ask({"cmd": "status"}).get("mounted"), f"{p.name} mounts")
        code = ana.ask({"cmd": "invite", "address": f"127.0.0.1:{ana.port}", "name": "Ana"})["code"]
        bo.cli("accept", code, "--name", "Ana")
        until(lambda: ana.ask({"cmd": "conversations"})["conversations"], "met")
        who = ana.ask({"cmd": "conversations"})["conversations"][0]["id"]
        ana.ask({"cmd": "contact", "who": who, "name": "Bo"})
        elsewhere = root / "elsewhere"
        elsewhere.mkdir()
        (elsewhere / "report.txt").write_text("the report\n")
        (elsewhere / "letter.txt").write_text("a letter\n")
        (elsewhere / "notes.txt").write_text("notes\n")
        ana.ask({"cmd": "put", "from": str(elsewhere / "notes.txt"), "to": ""})
        mount = Path(ana.ask({"cmd": "status"})["mounted"])
        until(lambda: (mount / "notes.txt").exists(), "notes in Ana's folder", 10)

        xvfb = subprocess.Popen(["Xvfb", drive.DISPLAY, "-screen", "0", "1120x720x24", "-nolisten", "tcp"],
                                stderr=subprocess.DEVNULL)
        time.sleep(0.6)
        data = root / "data"
        env = {**os.environ, "DISPLAY": drive.DISPLAY, "GDK_BACKEND": "x11", "GSK_RENDERER": "cairo",
               "CARDINAL_SOCKET": str(ana.sock), "CARDINAL_UI_UNIQUE": "1", "NO_AT_BRIDGE": "1",
               "XDG_DATA_HOME": str(data), "XDG_CONFIG_HOME": str(root / "config"),
               "XDG_CACHE_HOME": str(root / "cache"), "GTK_THEME": "Yaru",
               "CARDINAL_UI_ALWAYS_ACTIVE": "1"}
        env.pop("WAYLAND_DISPLAY", None)
        client = subprocess.Popen([CLIENT], env=env, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        time.sleep(2.5)

        script = data / "nautilus" / "scripts" / "Share with Cardinal…"
        set_item(True)
        until(script.exists, "the item in Files' menu", 10)
        check("Share from Files puts an item in Files' Scripts menu", os.access(script, os.X_OK))
        check("which runs this window", str(Path(CLIENT).resolve()) in script.read_text())

        bo_saw = lambda: [m for m in bo.ask({"cmd": "messages", "who": "Ana"})["messages"]]
        before = len(bo_saw())
        share(script, env, [elsewhere / "report.txt"])
        until(lambda: "report.txt" in names(bo, "People/Ana"), "the report with Bo", 20)
        check("a file from elsewhere, with no message, is in the folder shared with Bo",
              "report.txt" in names(ana, "People/Bo"))
        time.sleep(1)
        check("and the conversation shows nothing", len(bo_saw()) == before)
        check("the window was asked, not a second one", client.poll() is None)

        share(script, env, [elsewhere / "letter.txt"], "for you")
        until(lambda: any(m["text"] == "for you" for m in bo_saw()), "the message", 20)
        m = next(m for m in bo_saw() if m["text"] == "for you")
        check("with a message, it is sent in it",
              [a["name"] for a in m["attachments"]] == ["letter.txt"])
        until(lambda: "letter.txt" in names(bo, "People/Ana"), "the letter in the folder", 20)
        check("and is in the shared folder too", "letter.txt" in names(ana, "People/Bo"))

        share(script, env, [mount / "notes.txt"])
        until(lambda: "notes.txt" in names(bo, "People/Ana"), "the notes with Bo", 20)
        check("a file of the Cardinal folder is shared from there",
              names(ana, "People/Bo").count("notes.txt") == 1 and "notes.txt" in names(ana, ""))

        (elsewhere / "real.txt").write_text("real text\n")
        (elsewhere / "link.txt").symlink_to(elsewhere / "real.txt")
        share(script, env, [elsewhere / "link.txt"])
        until(lambda: "real.txt" in names(bo, "People/Ana"), "what the link leads to, with Bo", 20)
        got = next(f for f in bo.ask({"cmd": "files", "path": "People/Ana"})["files"] if f["name"] == "real.txt")
        check("a link is shared as what it leads to", got.get("size") == 10)

        (elsewhere / "album").mkdir()
        (elsewhere / "album" / "a.txt").write_text("a\n")
        share(script, env, [elsewhere / "album"], "the album")
        until(lambda: any(m["text"] == "the album" for m in bo_saw()), "the album's message", 20)
        until(lambda: "album" in names(bo, "People/Ana"), "the album in the folder", 20)
        check("a message with only a folder is still said, and the folder is there", True)

        # Taken away outside the window: its menu says so when opened.
        script.unlink()
        click(MENU)
        time.sleep(0.8)
        key("Escape")
        check("the menu says what is there when it opens, not what was", not item_state())
        set_item(True)
        until(script.exists, "the item back", 10)

        set_item(False)
        until(lambda: not script.exists(), "the item gone", 10)
        check("turned off, the item is gone from Files' menu", not script.exists())
    finally:
        if client:
            client.terminate()
        if xvfb:
            xvfb.terminate()
        for p in people:
            p.stop()
        time.sleep(0.3)
        shutil.rmtree(root, ignore_errors=True)
    failed = [w for w, ok in results if not ok]
    print(f"{len(results) - len(failed)} passed, {len(failed)} failed")
    return 1 if failed or not results else 0


if __name__ == "__main__":
    sys.exit(main())
