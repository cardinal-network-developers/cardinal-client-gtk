#!/usr/bin/env python3
"""Files, by real clicks: the folder shared with someone, opening a file,
keeping a copy, adding from this computer, sharing with a message, renaming,
deleting, a new folder, and a picture in a conversation. Judged by what the
services hold. Same isolation as scene.py; nothing is opened in another
application (`CARDINAL_UI_OPENED`).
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
from drive import click, key, shot, type_text, xdo
import scene
from scene import CLIENT, Person, until

OUT = Path(out_arg or scene.HERE / "shots")
FILES = (69, 572)
FIRST_ROW = (700, 265)
SECOND_ROW = (700, 318)
FIRST_ROW_MENU = (1057, 265)
SECOND_ROW_MENU = (1057, 318)
TO_THE_TOP = (360, 150)  # Files, where the folder is shown to be
ADD_FILES = (820, 92)
NEW_FOLDER = (923, 92)
CONVERSATION = (150, 140)
# The items of a file's menu, below a menu opened on the first row of a
# shared folder: Open, Show in folder, Save a copy, Save to my files, ...
SHARED_ITEM = {"Save to my files": (1040, 416)}
# ... and on the second row of the top, which has no Save to my files:
# ..., Share with, Move to, Rename, Delete.
TOP_ITEM = {"Share with": (1040, 469), "Rename": (1040, 537), "Delete": (1040, 571)}
# Dialogs open at the screen's corner, with no window manager here.
SHARE_MESSAGE = (190, 383)
DELETE_YES = (176, 84)
results = []


def check(what, ok):
    results.append((what, bool(ok)))
    print(("PASS  " if ok else "FAIL  ") + what, flush=True)


def names(p, path=""):
    return [f["name"] for f in p.ask({"cmd": "files", "path": path})["files"]]


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    root = Path(tempfile.mkdtemp(prefix="cf", dir=scene.TMP))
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
        (root / "plan.txt").write_text("the plan\n")
        bo.ask({"cmd": "put", "from": str(root / "plan.txt"), "to": "People/Ana"})
        subprocess.run(["convert", "-size", "320x200", "gradient:#2a6fdb-#f2a541", str(root / "photo.jpg")],
                       check=True, timeout=20)
        photo = (root / "photo.jpg").read_bytes()
        opened = root / "opened.txt"

        xvfb = subprocess.Popen(["Xvfb", drive.DISPLAY, "-screen", "0", "1120x720x24", "-nolisten", "tcp"],
                                stderr=subprocess.DEVNULL)
        time.sleep(0.6)
        env = {**os.environ, "DISPLAY": drive.DISPLAY, "GDK_BACKEND": "x11", "GSK_RENDERER": "cairo",
               "CARDINAL_SOCKET": str(ana.sock), "NO_AT_BRIDGE": "1", "XDG_DATA_HOME": str(Path(root) / "data"), "GTK_THEME": "Yaru",
               "CARDINAL_UI_ALWAYS_ACTIVE": "1", "XDG_CACHE_HOME": str(root / "cache"),
               "CARDINAL_UI_OPENED": str(opened), "CARDINAL_UI_PICK": str(root / "photo.jpg")}
        env.pop("WAYLAND_DISPLAY", None)
        client = subprocess.Popen([CLIENT], env=env, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        time.sleep(2)
        win = xdo("search", "--name", "^Cardinal$").split()
        if win:
            xdo("windowfocus", win[0])

        click(FILES)
        click(FIRST_ROW)  # People
        click(FIRST_ROW)  # Bo
        time.sleep(0.5)
        shot(OUT / "files-1-shared.png")
        click(FIRST_ROW)  # plan.txt
        until(opened.exists, "the file opened", 10)
        seen = Path(opened.read_text().strip())
        check("a file in a shared folder opens", seen.name == "plan.txt")
        check("and what opens is what Bo put there", seen.read_text() == "the plan\n")

        click(FIRST_ROW_MENU)
        click(SHARED_ITEM["Save to my files"])
        until(lambda: "plan.txt" in names(ana), "kept in Ana's files", 10)
        check("Save to my files keeps a copy", True)

        click(ADD_FILES)
        until(lambda: "photo.jpg" in names(bo, "People/Ana"), "added for Bo", 15)
        check("Add files puts a file where Bo sees it", True)

        click(TO_THE_TOP)
        time.sleep(0.5)
        shot(OUT / "files-2-top.png")
        check("the top holds People and Ana's own files", names(ana) == ["People", "plan.txt"])

        click(SECOND_ROW_MENU)
        click(TOP_ITEM["Share with"])
        time.sleep(0.6)
        type_text("Bo")
        key("Return")
        click(SHARE_MESSAGE)
        type_text("here it is")
        shot(OUT / "files-3-share.png")
        key("Return")
        said = lambda: bo.ask({"cmd": "messages", "who": "Ana"})["messages"]
        until(lambda: any(m["text"] == "here it is" for m in said()), "the message", 15)
        m = next(m for m in said() if m["text"] == "here it is")
        check("Share with sends it with a message", [a["name"] for a in m["attachments"]] == ["plan.txt"])

        click(SECOND_ROW_MENU)
        click(TOP_ITEM["Rename"])
        time.sleep(0.6)
        type_text("plan-2.txt")
        key("Return")
        until(lambda: "plan-2.txt" in names(ana), "renamed", 10)
        check("Rename renames", "plan.txt" not in names(ana))

        click(SECOND_ROW_MENU)
        click(TOP_ITEM["Delete"])
        time.sleep(0.6)
        shot(OUT / "files-4-delete.png")
        check("Delete asks first", "plan-2.txt" in names(ana))
        click(DELETE_YES)
        until(lambda: "plan-2.txt" not in names(ana), "deleted", 10)
        check("and then deletes", True)

        click(NEW_FOLDER)
        time.sleep(0.6)
        type_text("trip")
        key("Return")
        until(lambda: "trip" in names(ana), "a new folder", 10)
        check("New folder makes one", True)

        bo.ask({"cmd": "say", "who": "Ana", "text": "a picture", "attach": [str(root / "photo.jpg")]})
        until(lambda: ana.ask({"cmd": "conversations"})["conversations"][0]["unread"], "the picture arrives", 15)
        click(CONVERSATION)
        kept = lambda: list((root / "cache/cardinal-gtk/pictures").glob("*photo.jpg"))
        until(kept, "the picture kept to show", 15)
        time.sleep(1)
        shot(OUT / "files-5-picture.png")
        check("a picture in a conversation is shown", kept()[0].read_bytes() == photo)
    finally:
        if client:
            client.terminate()
            try:
                client.wait(5)
            except subprocess.TimeoutExpired:
                client.kill()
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
