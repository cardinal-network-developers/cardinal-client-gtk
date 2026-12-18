#!/usr/bin/env python3
"""Suites and moved conversations (piece 7 of the port), by real clicks,
judged by what the services hold:

- Ana and Bo meet in suite 1 and talk. Details of Bo, beneath Connection,
  says Suite 1, and offers Move to a stronger suite… (D206); it asks
  first, and only Move sends `contact-move`. Both services then name the
  relationship in suite 2: Bo's device takes the move on its own;
- the conversation shows where its parts meet (D225): a divider after the
  last message while the new part has none, saying what changed and when
  nothing more of the earlier part is shown; then above Bo's first
  message in the new part, between the two;
- Details of Shore, Ana's group in suite 1, offers the move too, and Move
  moves it (`group-move`): Bo follows it to suite 2; Dock, Bo's group in
  suite 1, says its suite to Ana and offers her no move (only its owner
  moves a group).

Same isolation as scene.py.

    scripts/moving.py [shots-directory]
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
import guardians
import scene
from scene import CLIENT, Person, until
from words import Win

TOOLS = scene.HERE.parent / ".tools/root"
OUT = Path(out_arg or scene.HERE / "shots")
DISPLAY = scene.xdisplay(":86")
MOVE = "Move to a stronger suite…"
DIVIDER = "Moved from suite 1 to suite 2. Signed in a way that holds against quantum computers too."
CUT = "Anything that reached the conversation above after "
W = None
results = []


def check(what, ok):
    results.append((what, bool(ok)))
    print(("PASS  " if ok else "FAIL  ") + what, flush=True)


def xdo(*args):
    env = {**os.environ, "DISPLAY": DISPLAY, "LD_LIBRARY_PATH": str(TOOLS / "usr/lib/x86_64-linux-gnu")}
    r = subprocess.run([str(TOOLS / "usr/bin/xdotool"), *map(str, args)], env=env,
                       capture_output=True, text=True, timeout=10)
    return r.stdout.strip()


def shot(name):
    subprocess.run(["import", "-display", DISPLAY, "-window", "root", str(OUT / name)], timeout=20)


def tap(words, window="Cardinal Contact", nth=0):
    guardians.tap(W, words, window, nth=nth)


def lines(window="Cardinal Contact"):
    return guardians.lines(W, window)


def shows(text, secs=20):
    return guardians.until_true(lambda: text in lines(), secs)


def at_y(words):
    """Where the line `words` is in the conversation: not the list of chats,
    whose preview may say the same."""
    hits = [p for p in guardians.found(W, words, "Cardinal Contact", sensitive=None, label=True)
            if p["x"] > 330]
    return hits[0]["y"] if hits else None


def contact(p, name):
    return next((c for c in p.ask({"cmd": "contacts"})["contacts"] if c["name"] == name), {})


def group(p, name):
    return next((g for g in p.ask({"cmd": "groups"})["groups"] if g["name"] == name), {})


def offer(p, name):
    return next((o for o in p.ask({"cmd": "groups"})["offers"] if o["name"] == name), None)


def join(p, name):
    until(lambda: offer(p, name), f"{p.name} is offered {name}", 40)
    p.ask({"cmd": "group-join", "group": offer(p, name)["group"]})
    until(lambda: group(p, name), f"{p.name} joins {name}", 30)


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    root = Path(tempfile.mkdtemp(prefix="cmv", dir=scene.TMP))
    people, xvfb, client = [], None, None
    try:
        ana, bo = Person(root, "Ana"), Person(root, "Bo")
        people = [ana, bo]
        for p in people:
            p.cli("init", "--yes", "--name", p.name)
            until(lambda: p.ask({"cmd": "status"}).get("mounted"), f"{p.name} mounts")
        made = ana.ask({"cmd": "invite", "address": f"127.0.0.1:{ana.port}", "name": "Ana", "suite": 1})
        bo.cli("accept", made["code"], "--name", "Ana")
        until(lambda: contact(ana, "Bo"), "Ana lists Bo")
        until(lambda: contact(bo, "Ana").get("connected"), "Bo reaches Ana", 40)
        check("they meet in suite 1", contact(ana, "Bo").get("suite") == 1
              and contact(bo, "Ana").get("suite") == 1)
        bo.cli("say", "Ana", "before the move")
        until(lambda: ana.ask({"cmd": "messages", "who": "Bo"})["messages"], "it arrives")
        bo_id = bytes.fromhex(contact(ana, "Bo")["identity"])
        ana_id = bytes.fromhex(contact(bo, "Ana")["identity"])
        shore = ana.ask({"cmd": "group-create", "name": "Shore", "people": [bo_id], "suite": 1})
        join(bo, "Shore")
        dock = bo.ask({"cmd": "group-create", "name": "Dock", "people": [ana_id], "suite": 1})
        join(ana, "Dock")
        check("Shore and Dock are made in suite 1",
              shore.get("suite") == 1 and dock.get("suite") == 1)

        xvfb = subprocess.Popen(["Xvfb", DISPLAY, "-screen", "0", "1120x720x24", "-nolisten", "tcp"],
                                stderr=subprocess.DEVNULL)
        time.sleep(0.6)
        env = {**os.environ, "DISPLAY": DISPLAY, "GDK_BACKEND": "x11", "GSK_RENDERER": "cairo",
               "CARDINAL2_SOCKET": str(ana.sock), "NO_AT_BRIDGE": "1",
               "XDG_DATA_HOME": str(root / "data"), "XDG_CACHE_HOME": str(root / "cache"),
               "CARDINAL_UI_ALWAYS_ACTIVE": "1", "CARDINAL_UI_OPEN": "about:Bo",
               "CARDINAL_UI_PLACES": str(root / "places.json")}
        env.pop("WAYLAND_DISPLAY", None)
        global W
        W = Win(DISPLAY, root / "places.json", xdo, OUT)
        client = subprocess.Popen([CLIENT], env=env, stdout=subprocess.DEVNULL,
                                  stderr=subprocess.PIPE, text=True)
        time.sleep(2)
        win = xdo("search", "--name", "^Cardinal Contact$").split()
        if win:
            xdo("windowfocus", win[0])

        # Details of Bo: the suite, and the move offered.
        check("Details of Bo says Suite 1 (D206)", shows("Suite 1")
              and shows("Signed in a way that holds against today's computers."))
        check("and offers to move to a stronger suite, where the service says one goes (D290)",
              guardians.until_true(lambda: guardians.found(W, MOVE, "Cardinal Contact"), 10)
              and contact(ana, "Bo").get("move_to") == 2)
        shot("moving-1-details.png")
        tap(MOVE)
        check("it asks first, saying what moving does",
              shows("Move Bo to suite 2?", 10)
              and any(l.startswith("Your conversation with Bo moves to suite 2.") for l in lines()))
        check("and nothing is sent before the person's word", contact(ana, "Bo").get("suite") == 1)
        shot("moving-2-asks.png")
        tap("Move")
        check("Move moves it: Ana's service names the relationship in suite 2",
              guardians.until_true(lambda: contact(ana, "Bo").get("suite") == 2, 30))
        check("and Bo's device takes the move on its own",
              guardians.until_true(lambda: contact(bo, "Ana").get("suite") == 2, 90))
        check("Details says Suite 2, and offers no move, as the service says none goes",
              shows("Suite 2", 30)
              and guardians.until_true(lambda: not guardians.found(W, MOVE, "Cardinal Contact"), 10)
              and contact(ana, "Bo").get("move_to") is None)

        # The parts: after the last message while the new one has none.
        check("the conversation says where it moved, after its last message (D225)",
              shows(DIVIDER, 30))
        cut = [l for l in lines() if l.startswith(CUT)]
        check("and when nothing more of the earlier part is shown", bool(cut))
        print("  ", cut, flush=True)
        check("below what came before", (at_y(DIVIDER) or 0) > (at_y("before the move") or 1e9))
        shot("moving-3-moved.png")
        bo.ask({"cmd": "say", "who": ana_id, "text": "after the move"})
        check("Bo's first message in the new part is shown",
              guardians.until_true(lambda: at_y("after the move") is not None, 30))
        check("with the divider above it, between the two parts",
              guardians.until_true(lambda: (at_y("before the move") or 1e9) < (at_y(DIVIDER) or 0)
                                   < (at_y("after the move") or 0), 15))
        shot("moving-4-parts.png")

        # Shore, hers: moved from its Details. Dock, Bo's: no move offered.
        tap("Details")
        time.sleep(0.6)
        tap("Shore")
        time.sleep(0.8)
        tap("Details")
        time.sleep(0.8)
        check("Details of Shore, hers, says Suite 1 and offers the move, as the service says",
              shows("Suite 1") and guardians.until_true(
                  lambda: guardians.found(W, MOVE, "Cardinal Contact"), 10)
              and group(ana, "Shore").get("move_to") == 2)
        shot("moving-5-group.png")
        tap(MOVE)
        check("it asks first", shows("Move Shore to suite 2?", 10))
        tap("Move")
        check("Move moves Shore: Bo follows it to suite 2",
              guardians.until_true(lambda: group(bo, "Shore").get("suite") == 2, 90))
        check("and her service lists Shore in suite 2",
              guardians.until_true(lambda: group(ana, "Shore").get("suite") == 2, 30))
        tap("Details")
        time.sleep(0.6)
        tap("Dock")
        time.sleep(0.8)
        tap("Details")
        time.sleep(0.8)
        check("Details of Dock, Bo's, says Suite 1", shows("Suite 1"))
        check("and offers her no move: the service says none for one not her own",
              not guardians.until_true(lambda: guardians.found(W, MOVE, "Cardinal Contact"), 3)
              and group(ana, "Dock").get("move_to") is None)
        shot("moving-6-not-hers.png")
    except (TimeoutError, SystemExit) as e:
        check(f"timed out: {e}", False)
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
