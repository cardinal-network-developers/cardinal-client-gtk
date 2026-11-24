#!/usr/bin/env python3
"""Files, by real clicks: the folder shared with someone, opening a file,
keeping a copy, adding from this computer, sharing with a message, renaming,
deleting, a new folder, and a picture in a conversation. Judged by what the
services hold. Files and Your devices say their names once, on the page;
Files has its search on that line, and fills a window made larger. Same isolation as scene.py; nothing is opened in another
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
import guardians
from words import Win
import scene
from scene import CLIENT, Person, until

OUT = Path(out_arg or scene.HERE / "shots")
# Clicked by words (scripts/words.py), through drive.tap.
def tap(words, window="Cardinal", nth=0):
    guardians.tap(drive.W, words, window, nth=nth)


def place(words, label=True, where=lambda p: p["x"] > 330):
    """Where `words` show in the page (not the list of chats), once two
    reports agree."""
    end = time.time() + 20
    last = None
    while time.time() < end:
        hits = [p for p in guardians.found(drive.W, words, "Cardinal", sensitive=None, label=label)
                if where(p)]
        if hits:
            at = (int(hits[0]["x"]), int(hits[0]["y"]))
            if at == last:
                return at
            last = at
            time.sleep(0.5)
            continue
        time.sleep(0.2)
    raise SystemExit(f"nothing shows {words!r}")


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
               "CARDINAL_SOCKET": str(ana.sock), "NO_AT_BRIDGE": "1", "XDG_DATA_HOME": str(Path(root) / "data"),
               "CARDINAL_UI_ALWAYS_ACTIVE": "1", "XDG_CACHE_HOME": str(root / "cache"),
               "CARDINAL_UI_OPENED": str(opened), "CARDINAL_UI_PICK": str(root / "photo.jpg"),
               "CARDINAL_UI_PLACES": str(root / "places.json")}
        drive.W = Win(drive.DISPLAY, root / "places.json", xdo, OUT)
        guardians.call.OUT = OUT
        env.pop("WAYLAND_DISPLAY", None)
        client = subprocess.Popen([CLIENT], env=env, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        time.sleep(2)
        win = xdo("search", "--name", "^Cardinal$").split()
        if win:
            xdo("windowfocus", win[0])

        tap("Files")
        click(place("People"))
        click(place("Bo"))
        time.sleep(0.5)
        shot(OUT / "files-1-shared.png")
        click(place("plan.txt"))
        until(opened.exists, "the file opened", 10)
        seen = Path(opened.read_text().strip())
        check("a file in a shared folder opens", seen.name == "plan.txt")
        check("and what opens is what Bo put there", seen.read_text() == "the plan\n")

        tap("What to do with plan.txt")
        tap("Save to my files")
        until(lambda: "plan.txt" in names(ana), "kept in Ana's files", 10)
        check("Save to my files keeps a copy", True)

        tap("More")
        tap("Add files")
        until(lambda: "photo.jpg" in names(bo, "People/Ana"), "added for Bo", 15)
        check("Add files puts a file where Bo sees it", True)

        click(place("Files", label=False))
        time.sleep(0.5)
        shot(OUT / "files-2-top.png")
        check("the top holds People and Ana's own files", names(ana) == ["People", "plan.txt"])

        def shown(words, label=True):
            """Where `words` show in the page, once two reports agree."""
            last = None
            for _ in range(20):
                now = [(int(p["x"]), int(p["y"])) for p in
                       guardians.found(drive.W, words, "Cardinal", sensitive=None, label=label)
                       if p["x"] > 330]
                if now == last:
                    return now
                last = now
                time.sleep(0.4)
            return last or []
        titles, search, more = shown("Files"), shown("Search this folder", False), shown("More", False)
        check(f"Files says its name once, on the page ({titles})", len(titles) == 1)
        check(f"its search is on the title's line, between it and the menu ({titles} {search} {more})",
              titles and search and more and abs(search[0][1] - titles[0][1]) < 30
              and titles[0][0] < search[0][0] < more[0][0])
        xdo("search", "--name", "^Cardinal$", "windowsize", 1500, 900)
        time.sleep(1.5)
        wide = shown("More", False)
        shot(OUT / "files-2b-wide.png")
        check(f"made larger, Files fills the window: its menu is at the right edge ({wide})",
              wide and wide[0][0] > 1500 - 80)
        xdo("search", "--name", "^Cardinal$", "windowsize", 1120, 720)
        time.sleep(1.5)
        tap("Your devices")
        time.sleep(1)
        devices = shown("Your devices")
        check(f"Your devices says its name once, on the page ({devices})", len(devices) == 1)
        tap("Files")
        time.sleep(1)

        tap("What to do with plan.txt")
        tap("Share with…")
        time.sleep(0.6)
        type_text("Bo")
        key("Return")
        tap("A message, if you like", None)
        type_text("here it is")
        shot(OUT / "files-3-share.png")
        key("Return")
        said = lambda: bo.ask({"cmd": "messages", "who": "Ana"})["messages"]
        until(lambda: any(m["text"] == "here it is" for m in said()), "the message", 15)
        m = next(m for m in said() if m["text"] == "here it is")
        check("Share with sends it with a message", [a["name"] for a in m["attachments"]] == ["plan.txt"])

        tap("What to do with plan.txt")
        tap("Rename")
        time.sleep(0.6)
        type_text("plan-2.txt")
        key("Return")
        until(lambda: "plan-2.txt" in names(ana), "renamed", 10)
        check("Rename renames", "plan.txt" not in names(ana))

        # Versions: changed, then the earlier one restored.
        (root / "changed.txt").write_text("a changed plan\n")
        ana.ask({"cmd": "write", "from": str(root / "changed.txt"), "path": "plan-2.txt"})
        content = lambda: (ana.ask({"cmd": "save", "path": "plan-2.txt", "to": str(root / "now.txt")}),
                           (root / "now.txt").read_text(), (root / "now.txt").unlink())[1]
        until(lambda: content() == "a changed plan\n", "changed", 10)
        tap("What to do with plan-2.txt")
        tap("Versions…")
        title = "Versions of plan-2.txt"
        until(lambda: guardians.found(drive.W, "Restore", title), "Versions lists the earlier one", 10)
        time.sleep(0.8)
        shot(OUT / "files-3b-versions.png")
        lines = guardians.lines(drive.W, title)
        check(f"Versions says on which device, never an id ({lines})",
              any(l.startswith("From ") for l in lines)
              and not any(len(w) >= 8 and all(c in "0123456789abcdef" for c in w)
                          for l in lines for w in l.replace("·", " ").split()))
        tap("Open", title)
        until(lambda: opened.read_text().split()[-1:] and opened.read_text().split()[-1].endswith("plan-2.txt"),
              "the version there now opened", 10)
        check("the version there now opens", True)
        tap("Restore", title)
        until(lambda: content() == "the plan\n", "the earlier version restored", 15)
        versions = ana.ask({"cmd": "history", "path": "plan-2.txt"})["versions"]
        check(f"Restore brings the earlier version back, and keeps the changed one ({len(versions)})",
              len(versions) == 3 and versions[-1]["current"])
        time.sleep(1)
        shot(OUT / "files-3c-restored.png")
        tap("Close", title)
        time.sleep(0.5)

        tap("What to do with plan-2.txt")
        tap("Delete")
        time.sleep(0.6)
        shot(OUT / "files-4-delete.png")
        check("Delete asks first", "plan-2.txt" in names(ana))
        tap("Delete", nth=-1)
        until(lambda: "plan-2.txt" not in names(ana), "deleted", 10)
        check("and then deletes", True)

        tap("More")
        tap("New folder")
        time.sleep(0.6)
        type_text("trip")
        key("Return")
        until(lambda: "trip" in names(ana), "a new folder", 10)
        check("New folder makes one", True)

        bo.ask({"cmd": "say", "who": "Ana", "text": "a picture", "attach": [str(root / "photo.jpg")]})
        until(lambda: ana.ask({"cmd": "conversations"})["conversations"][0]["unread"], "the picture arrives", 15)
        click(place("Bo", label=False, where=lambda p: p["x"] < 330))
        kept = lambda: list((root / "cache/cardinal-gtk/conversations").glob("*/*/photo.jpg"))
        until(kept, "the picture kept to show", 15)
        time.sleep(1)
        shot(OUT / "files-5-picture.png")
        check("a picture in a conversation is shown", kept()[0].read_bytes() == photo)

        # A group's folder is in Groups (D88), and opens its conversation.
        ana.ask({"cmd": "group-create", "name": "Family", "people": ["Bo"]})
        until(lambda: "Groups" in names(ana), "Groups in the one folder", 20)
        tap("Files")  # at the top, where New folder left it
        click(place("Groups"))
        said = lambda words: any(p["x"] > 330 for p in
                                 guardians.found(drive.W, words, "Cardinal", sensitive=None, label=True))
        until(lambda: said("A folder for each group you're in"), "the heading of Groups", 10)
        check("Groups says it holds a folder for each group", True)
        click(place("Family"))
        until(lambda: said("Shared with everyone in Family"), "the heading of Family's folder", 10)
        shot(OUT / "files-6-group.png")
        check("a group's folder is shared with everyone in it", True)
        tap("Open conversation")
        until(lambda: not said("Shared with everyone in Family") and said("Family"),
              "Family's conversation", 10)
        check("Open conversation opens the group's", True)
        # And back: the group's Details has Shared files, its folder.
        tap("Details")
        time.sleep(0.8)
        shot(OUT / "files-7-group-details.png")
        tap("Shared files")
        until(lambda: said("Shared with everyone in Family"), "Family's folder from Details", 10)
        shot(OUT / "files-8-group-shared.png")
        check("a group's Details opens its shared folder", True)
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
