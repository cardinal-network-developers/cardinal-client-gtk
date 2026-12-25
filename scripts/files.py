#!/usr/bin/env python3
"""Files, by real clicks: the folder shared with someone, opening a file,
keeping a copy, adding from this computer, sharing with a message, renaming,
deleting, a new folder, and a picture in a conversation. Versions of a
file, in Ana's own files and in folders shared with Bo and with a group,
says who wrote each and opens an earlier one without bringing it back;
Recently deleted brings back what was deleted, two of one name too. Judged by what the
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
def tap(words, window="Cardinal Contact", nth=0):
    guardians.tap(drive.W, words, window, nth=nth)


def place(words, label=True, where=lambda p: p["x"] > 330):
    """Where `words` show in the page (not the list of chats), once two
    reports agree."""
    end = time.time() + 20
    last = None
    while time.time() < end:
        hits = [p for p in guardians.found(drive.W, words, "Cardinal Contact", sensitive=None, label=label)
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
        said_log = root / "said.txt"
        notes = lambda: said_log.read_text().splitlines() if said_log.exists() else []
        last_opened = lambda: (Path(opened.read_text().split("\n")[-2]) if opened.exists()
                               and opened.read_text().count("\n") else None)

        def saved(p, path, version=None):
            req = {"cmd": "save", "path": path, "to": str(root / "saved.txt")}
            if version:
                req["version"] = version
            try:
                p.ask(req)
                return (root / "saved.txt").read_text()
            except OSError:
                return None
            finally:
                (root / "saved.txt").unlink(missing_ok=True)

        def versions_of(file, title, by, earlier):
            """Versions of `file` says who wrote each, by name, and opens
            the earlier, without bringing it back."""
            tap(f"What to do with {file}")
            tap("Versions…")
            until(lambda: guardians.found(drive.W, "Restore", title), f"{title} lists the earlier one", 10)
            time.sleep(0.8)
            lines = guardians.lines(drive.W, title)
            check(f"{title} says who wrote each, by name, never an id ({lines})",
                  any(l.startswith(by) for l in lines)
                  and not any(len(w) >= 8 and all(c in "0123456789abcdef" for c in w)
                              for l in lines for w in l.replace("·", " ").split()))
            before = opened.read_text() if opened.exists() else ""
            tap("Open", title, nth=1)
            until(lambda: opened.exists() and opened.read_text() != before, "the earlier version opened", 10)
            got = last_opened()
            check(f"an earlier version opens under its own name, as it was ({got})",
                  got.name == file and got.read_text() == earlier)
            return got

        xvfb = subprocess.Popen(["Xvfb", drive.DISPLAY, "-screen", "0", "1120x720x24", "-nolisten", "tcp"],
                                stderr=subprocess.DEVNULL)
        time.sleep(0.6)
        env = {**os.environ, "DISPLAY": drive.DISPLAY, "GDK_BACKEND": "x11", "GSK_RENDERER": "cairo",
               "CARDINAL2_SOCKET": str(ana.sock), "NO_AT_BRIDGE": "1", "XDG_DATA_HOME": str(Path(root) / "data"),
               "CARDINAL_UI_ALWAYS_ACTIVE": "1", "XDG_CACHE_HOME": str(root / "cache"),
               "CARDINAL_UI_OPENED": str(opened), "CARDINAL_UI_PICK": str(root / "photo.jpg"),
               "CARDINAL_UI_PLACES": str(root / "places.json"), "CARDINAL_UI_SAID": str(said_log)}
        drive.W = Win(drive.DISPLAY, root / "places.json", xdo, OUT)
        guardians.call.OUT = OUT
        env.pop("WAYLAND_DISPLAY", None)
        client = subprocess.Popen([CLIENT], env=env, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        time.sleep(2)
        win = xdo("search", "--name", "^Cardinal Contact$").split()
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

        # Versions in a folder shared with Bo: Bo writes a second.
        (root / "bo.txt").write_text("Bo's plan\n")
        bo.ask({"cmd": "write", "from": str(root / "bo.txt"), "path": "People/Ana/plan.txt"})
        until(lambda: saved(ana, "People/Bo/plan.txt") == "Bo's plan\n", "Bo's version arrives", 20)
        title = "Versions of plan.txt"
        got = versions_of("plan.txt", title, "By Bo", "the plan\n")
        shot(OUT / "files-1b-shared-versions.png")
        check("an earlier version is opened from the conversation's folder",
              "/cardinal2-gtk/conversations/" in str(got))
        check("and opening it brings nothing back", saved(ana, "People/Bo/plan.txt") == "Bo's plan\n")
        tap("Restore", title)
        until(lambda: saved(bo, "People/Ana/plan.txt") == "the plan\n", "restored for Bo too", 20)
        check("Restore in a shared folder brings it back for both", True)
        tap("Close", title)
        time.sleep(0.5)

        click(place("Files", label=False))
        time.sleep(0.5)
        shot(OUT / "files-2-top.png")
        check("the top holds People and Ana's own files", names(ana) == ["People", "plan.txt"])

        def shown(words, label=True):
            """Where `words` show in the page, once two reports agree."""
            last = None
            for _ in range(20):
                now = [(int(p["x"]), int(p["y"])) for p in
                       guardians.found(drive.W, words, "Cardinal Contact", sensitive=None, label=label)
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
        xdo("search", "--name", "^Cardinal Contact$", "windowsize", 1500, 900)
        time.sleep(1.5)
        wide = shown("More", False)
        shot(OUT / "files-2b-wide.png")
        check(f"made larger, Files fills the window: its menu is at the right edge ({wide})",
              wide and wide[0][0] > 1500 - 80)
        xdo("search", "--name", "^Cardinal Contact$", "windowsize", 1120, 720)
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
        before = opened.read_text()
        tap("Open", title, nth=1)
        until(lambda: opened.read_text() != before, "the earlier version opened", 10)
        got = last_opened()
        check(f"an earlier version of one's own opens under its own name, as it was ({got})",
              got.name == "plan-2.txt" and got.read_text() == "the plan\n"
              and "/cardinal2-gtk/open/" in str(got))
        check("and opening it brings nothing back", content() == "a changed plan\n")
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

        # Recently deleted brings it back.
        deleted = "Recently deleted"
        tap("More")
        tap(deleted)
        until(lambda: guardians.found(drive.W, "Restore", deleted), "Recently deleted lists it", 10)
        time.sleep(0.8)
        shot(OUT / "files-4b-deleted.png")
        lines = guardians.lines(drive.W, deleted)
        check(f"Recently deleted names it, when and by whom ({lines})",
              "plan-2.txt" in lines and any(l.startswith("Deleted ") and "by you" in l for l in lines))
        tap("Restore", deleted)
        until(lambda: "plan-2.txt" in names(ana), "undeleted", 10)
        check("its Restore brings it back, as it was", content() == "the plan\n")
        until(lambda: "Restored plan-2.txt" in notes(), "the note", 5)
        check("and says so", True)
        tap("Close", deleted)
        time.sleep(0.5)

        # Two deleted of one name, beside a third: each Restore says which,
        # and where it now shows.
        def put_a(words):
            (root / "a.txt").write_text(words)
            ana.ask({"cmd": "put", "from": str(root / "a.txt"), "to": ""})
        put_a("first\n")
        ana.ask({"cmd": "move", "from": "a.txt", "to": "keep.txt"})
        for words in ["second\n", "third\n"]:
            put_a(words)
            ana.ask({"cmd": "remove", "path": "a.txt"})
        ana.ask({"cmd": "move", "from": "keep.txt", "to": "a.txt"})
        gone = ana.ask({"cmd": "deleted", "path": ""})["files"]
        rows = [g["name"] for g in gone]
        check(f"two of one name are deleted ({rows})", rows.count("a.txt") == 2)
        tap("More")
        tap(deleted)
        until(lambda: guardians.lines(drive.W, deleted).count("a.txt") == 2, "both listed", 10)
        time.sleep(0.8)
        shot(OUT / "files-4c-two-deleted.png")
        check("Recently deleted lists both", True)
        tap("Restore", deleted, nth=rows.index("a.txt"))
        until(lambda: len([n for n in names(ana) if n.startswith("a")]) == 2, "one of the two back", 10)
        back = [n for n in names(ana) if n.startswith("a") and n != "a.txt"]
        check(f"the most recent comes back beside the other ({names(ana)})",
              len(back) == 1 and saved(ana, back[0]) == "third\n")
        until(lambda: any(n.startswith("Restored as ") for n in notes()), "the note", 5)
        check(f"and a note says where it shows ({notes()[-1:]})", f"Restored as {back[0]}" in notes())
        until(lambda: guardians.lines(drive.W, deleted).count("a.txt") == 1, "one left", 10)
        rows = [g["name"] for g in ana.ask({"cmd": "deleted", "path": ""})["files"]]
        time.sleep(0.8)
        tap("Restore", deleted, nth=rows.index("a.txt"))
        until(lambda: len([n for n in names(ana) if n.startswith("a")]) == 3, "the other back", 10)
        check("the other comes back too, with no id asked for",
              sorted(saved(ana, n) for n in names(ana) if n.startswith("a")) == ["first\n", "second\n", "third\n"])
        tap("Close", deleted)
        time.sleep(0.5)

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
        kept = lambda: list((root / "cache/cardinal2-gtk/conversations").glob("*/*/photo.jpg"))
        until(kept, "the picture kept to show", 15)
        time.sleep(1)
        shot(OUT / "files-5-picture.png")
        check("a picture in a conversation is shown", kept()[0].read_bytes() == photo)

        # A group's folder is in Groups (D88), and opens its conversation.
        g = ana.ask({"cmd": "group-create", "name": "Family", "people": ["Bo"]})["group"]
        until(lambda: any(o["name"] == "Family" for o in bo.ask({"cmd": "groups"}).get("offers", [])),
              "Bo is offered Family", 30)
        bo.ask({"cmd": "group-join", "group": g})
        until(lambda: "Family" in names(bo, "Groups"), "Bo's Family folder", 30)
        until(lambda: "Groups" in names(ana), "Groups in the one folder", 20)
        tap("Files")  # at the top, where New folder left it
        click(place("Groups"))
        said = lambda words: any(p["x"] > 330 for p in
                                 guardians.found(drive.W, words, "Cardinal Contact", sensitive=None, label=True))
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

        # Versions in a group's folder: Ana writes it, Bo a second.
        (root / "list.txt").write_text("eggs\n")
        ana.ask({"cmd": "put", "from": str(root / "list.txt"), "to": "Groups/Family"})
        until(lambda: "list.txt" in names(bo, "Groups/Family"), "Bo has the list", 30)
        (root / "list.txt").write_text("eggs, milk\n")
        bo.ask({"cmd": "write", "from": str(root / "list.txt"), "path": "Groups/Family/list.txt"})
        until(lambda: saved(ana, "Groups/Family/list.txt") == "eggs, milk\n", "Bo's list arrives", 30)
        place("list.txt")
        got = versions_of("list.txt", "Versions of list.txt", "By Bo", "eggs\n")
        shot(OUT / "files-9-group-versions.png")
        check("an earlier version in a group's folder is opened from its conversation's folder",
              "/cardinal2-gtk/conversations/g_" in str(got))
        tap("Close", "Versions of list.txt")

        # A folder with something of its own in it shows no files: the page
        # says which and why, and shows them again once that is put right.
        held = root / "held"
        held.mkdir()
        (held / "mine.txt").write_text("not in Cardinal\n")
        why = (f'{held} holds something that is not in Cardinal: "mine.txt". Move it somewhere else, or '
               "choose another folder for your files.")
        refused = ana.ask({"cmd": "mount", "path": str(held)})
        check(f"a folder with something in it is refused ({refused})", not refused["ok"] and refused["error"] == why)
        tap("Files")  # which looks again: this is no change the window is told of
        until(lambda: said(why), "the page says why", 20)
        shot(OUT / "files-10-not-shown.png")
        tap("Show my files again")
        until(lambda: said("Nothing has changed there yet."), "it was tried", 10)
        (held / "mine.txt").unlink()
        tap("Show my files again")
        until(lambda: ana.ask({"cmd": "status"}).get("mounted") == str(held), "they are shown there", 20)
        until(lambda: not said(why), "and it is not said any more", 10)
        check("where the folder is not shown the page says why, and shows it again", True)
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
