#!/usr/bin/env python3
"""Groups and introductions, by real clicks: a new group made in the
window, offered to two people who join, its conversation saying who wrote
each message, the people in it, and an introduction waiting above the list,
said yes to, that connects two people who say how they met. Judged by what
the services hold. Same isolation as scene.py.

    scripts/groups.py [shots-directory]

With GROUPS_PROBE set it stops after the first screenshots, for finding
where things are.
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
PROBE = os.environ.get("GROUPS_PROBE")
NEW_GROUP = (274, 80)
# In the New group dialog, which opens at the screen's corner with no
# window manager here: its name, then a row for each person, then Make group.
GROUP_NAME = (190, 63)
FIRST_PICK = (31, 136)
SECOND_PICK = (31, 168)
MAKE_GROUP = (310, 427)
FIRST_ROW = (150, 100)
ABOUT = (1085, 79)
# Where About is while the panel beside the conversation is open.
ABOUT_OPEN = (747, 79)
# The first card waiting above the list, and its first answer.
WAITING_YES = (60, 158)
results = []


def check(what, ok):
    results.append((what, bool(ok)))
    print(("PASS  " if ok else "FAIL  ") + what, flush=True)


def said(p, group):
    r = p.ask({"cmd": "messages", "group": group})
    return [(m.get("from"), m["text"]) for m in r.get("messages", [])]


def meet(inviter, them, inviter_called, called):
    code = inviter.ask({"cmd": "invite", "address": f"127.0.0.1:{inviter.port}", "name": inviter_called})["code"]
    them.cli("accept", code, "--name", inviter_called)
    until(lambda: any(c["name"] == them.name for c in inviter.ask({"cmd": "contacts"})["contacts"]),
          f"{inviter.name} lists {them.name}")
    who = next(c for c in inviter.ask({"cmd": "contacts"})["contacts"] if c["name"] == them.name)
    inviter.ask({"cmd": "contact", "who": who["identity"], "name": called})


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    root = Path(tempfile.mkdtemp(prefix="cgg", dir="/tmp"))
    people, xvfb, client = [], None, None
    try:
        ana, bo, cy, dee = (Person(root, n) for n in ("Ana", "Bo", "Cy", "Dee"))
        people = [ana, bo, cy, dee]
        for p in people:
            p.cli("init", "--yes", "--name", p.name)
            until(lambda: p.ask({"cmd": "status"}).get("mounted"), f"{p.name} mounts")
        meet(ana, bo, "Ana", "Bo")
        meet(ana, cy, "Ana", "Cy")
        meet(bo, dee, "Bo", "Dee")

        xvfb = subprocess.Popen(["Xvfb", drive.DISPLAY, "-screen", "0", "1120x720x24", "-nolisten", "tcp"],
                                stderr=subprocess.DEVNULL)
        time.sleep(0.6)
        env = {**os.environ, "DISPLAY": drive.DISPLAY, "GDK_BACKEND": "x11", "GSK_RENDERER": "cairo",
               "CARDINAL_SOCKET": str(ana.sock), "NO_AT_BRIDGE": "1", "GTK_THEME": "Yaru",
               "CARDINAL_UI_ALWAYS_ACTIVE": "1", "XDG_CACHE_HOME": str(root / "cache")}
        env.pop("WAYLAND_DISPLAY", None)
        client = subprocess.Popen([CLIENT], env=env, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        time.sleep(2)
        win = xdo("search", "--name", "^Cardinal$").split()
        if win:
            xdo("windowfocus", win[0])
        shot(OUT / "groups-0-list.png")

        click(NEW_GROUP)
        time.sleep(0.8)
        shot(OUT / "groups-1-new.png")
        if PROBE:
            return 0
        click(GROUP_NAME)
        type_text("Family")
        click(FIRST_PICK)
        click(SECOND_PICK)
        shot(OUT / "groups-2-picked.png")
        click(MAKE_GROUP)
        made = lambda: ana.ask({"cmd": "groups"})["groups"]
        until(lambda: made(), "the group is made", 10)
        g = made()[0]
        check("New group makes a group of three", g["name"] == "Family" and g["members"] == 3)
        for p in (bo, cy):
            until(lambda: p.ask({"cmd": "groups"})["offers"], f"{p.name} is offered it", 20)
            o = p.ask({"cmd": "groups"})["offers"][0]
            check(f"{p.name} is offered it by Ana", o["from"] == "Ana" and o["name"] == "Family")
            p.ask({"cmd": "group-join", "group": o["group"]})
        group = g["group"]
        bo.ask({"cmd": "say", "group": group, "text": "hi from bo"})
        until(lambda: ("Bo", "hi from bo") in said(ana, group), "bo's message", 20)
        time.sleep(1.2)
        shot(OUT / "groups-3-opened.png")
        type_text("hello all")
        key("Return")
        until(lambda: ("Ana", "hello all") in said(cy, group), "ana's message reaches cy", 20)
        check("a message typed in a group reaches everyone, saying who", True)
        check("Cy sees Bo's message by the name Ana gave him", ("Bo", "hi from bo") in said(cy, group))
        click(ABOUT)
        time.sleep(0.8)
        shot(OUT / "groups-4-members.png")
        click(ABOUT_OPEN)

        # Bo introduces Dee to Ana: it waits above the list until Ana says yes.
        bo.ask({"cmd": "introduce", "who": "Dee", "to": "Ana"})
        until(lambda: ana.ask({"cmd": "introductions"})["introductions"], "the introduction", 20)
        time.sleep(3)
        shot(OUT / "groups-5-introduction.png")
        click(WAITING_YES)
        until(lambda: dee.ask({"cmd": "introductions"})["introductions"], "dee hears ana said yes", 20)
        i = dee.ask({"cmd": "introductions"})["introductions"][0]
        dee.ask({"cmd": "introduction-accept", "id": i["id"]})
        known = lambda: [c for c in ana.ask({"cmd": "contacts"})["contacts"] if c["name"].lower() == "dee"]
        until(known, "ana and dee are contacts", 20)
        met = known()[0]["met"]
        check("Meet connects two people introduced", met["how"] == "introduced" and met["by"] == "Bo")
        time.sleep(1.2)
        shot(OUT / "groups-6-after.png")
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
