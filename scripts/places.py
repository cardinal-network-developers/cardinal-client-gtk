#!/usr/bin/env python3
"""A page is where it was when one comes back to it, by real clicks.

Ana's window, on her Details of Bo: scrolled down, Connection opened from
there, and left by its Back button and by Alt+Left; Details is where it was
each time. Details of Cy, opened next, is at its top. Then her chats, a list
longer than the window (fourteen groups of Bo's): the one just joined, with
nothing said in it, is at the top, above one written in before it was joined;
scrolled down, a group opened and Files, and the list is where it was.
Same isolation as scene.py.

    scripts/places.py [shots-directory]
"""
import json
import os
import sys
import tempfile
import time
import traceback
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
out_arg = sys.argv[1] if len(sys.argv) > 1 else None
sys.argv = sys.argv[:1]
import scene
import call
from call import check
from guardians import finish, found, lines, meet, people, tap, until_true, window

OUT = Path(out_arg or scene.HERE / "shots")
call.OUT = OUT
DISPLAY = os.environ.get("PLACES_DISPLAY", ":188")
MAIN = "Cardinal Contact"


def at(screen, words, label=False):
    """How far down `words` are, once two of the window's reports agree."""
    last = None
    end = time.time() + 8
    while time.time() < end:
        hits = found(screen, words, MAIN, label=label)
        now = int(hits[0]["y"]) if hits else None
        if now is not None and now == last:
            return now
        last = now
        time.sleep(0.6)
    return last


def wheel(screen, x, y, button, times):
    screen.xdo("mousemove", x, y)
    for _ in range(times):
        screen.xdo("click", button)
    time.sleep(1.2)


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    root = tempfile.mkdtemp(prefix="pl", dir=scene.TMP)
    everyone, screens = [], []
    try:
        (ana, bo, cy), _ = people(root, "Ana", "Bo", "Cy")
        everyone = [ana, bo, cy]
        meet(ana, bo)
        meet(ana, cy)
        his = next(c["name"] for c in ana.ask({"cmd": "contacts"})["contacts"] if c["name"].lower() == "bo")
        me = next(c["name"] for c in bo.ask({"cmd": "contacts"})["contacts"])
        a = window(DISPLAY, ana, root, f"about:{his}")
        screens = [a]
        until_true(lambda: found(a, "Connection", MAIN), 20)
        time.sleep(2)
        top = at(a, "Connection")
        wheel(a, 950, 400, 5, 8)
        down = at(a, "Connection")
        print("Connection at", top, "then", down, flush=True)
        check("Details of Bo is longer than the window", down is not None and top is not None and down < top - 40)
        a.shot("places-1-details.png")
        for how in ("its Back button", "Alt+Left"):
            before = at(a, "Connection")
            tap(a, "Connection", MAIN)
            until_true(lambda: not found(a, "Connection", MAIN), 10)
            time.sleep(1)
            if how == "Alt+Left":
                a.xdo("key", "alt+Left")
            else:
                a.click((838, 78))
            until_true(lambda: found(a, "Connection", MAIN), 10)
            now = at(a, "Connection")
            print(f"Connection was at {before}, by {how} at {now}", flush=True)
            check(f"left by {how}, Details is where it was", now is not None and abs(now - before) < 20)
        a.shot("places-2-back.png")
        # Cy's row, and the button that shows Details.
        rows = [p for p in json.loads(a.places.read_text())
                if p["x"] < 280 and p["words"].strip("“”").startswith("Cy")]
        print("Cy's row:", rows[:2], flush=True)
        a.click((int(rows[0]["x"]), int(rows[0]["y"])))
        time.sleep(1.5)
        a.click((978, 30))
        until_true(lambda: found(a, "Connection", MAIN), 10)
        now = at(a, "Connection")
        print("Cy's Connection at", now, "Bo's at the top was", top, flush=True)
        check("Details of Cy, opened next, is at its top", now is not None and abs(now - top) < 60)
        a.shot("places-3-cy.png")

        for i in range(14):
            g = bo.ask({"cmd": "group-create", "name": f"Table {i + 1}", "people": [me]})["group"]
            until_true(lambda: any(o["group"] == g for o in ana.ask({"cmd": "groups"}).get("offers", [])), 40)
            ana.ask({"cmd": "group-join", "group": g, "reach": False})
            if i == 12:
                # the last but one is written in, before the last is joined
                ana.ask({"cmd": "say", "group": g, "text": "see you there"})
                time.sleep(1.5)
        until_true(lambda: len(ana.ask({"cmd": "groups"})["groups"]) == 14, 40)
        time.sleep(4)
        names = [f"Table {i + 1}" for i in range(14)]
        first = {n: at(a, n) for n in names if found(a, n, MAIN)}
        a.shot("places-4-joined.png")
        print("at the top:", first, flush=True)
        shown = sorted((n for n in first if first[n] is not None), key=first.get)
        check("a group just joined, nothing said in it, stands above one written in before it",
              shown[:3] == ["Table 14", "Table 13", "Table 12"])
        wheel(a, 150, 500, 5, 6)
        rows = {n: at(a, n) for n in names if found(a, n, MAIN)}
        a.shot("places-4-list.png")
        print("the list:", rows, flush=True)
        name = sorted((n for n in rows if rows[n] and 300 < rows[n] < 600), key=rows.get)[0]
        tap(a, name, MAIN)
        time.sleep(2)
        now = at(a, name)
        print(f"{name} was at {rows[name]}, opened at {now}", flush=True)
        check("a group opened, the list of chats is where it was", now is not None and abs(now - rows[name]) < 20)
        a.shot("places-5-open.png")
    except (Exception, SystemExit):
        traceback.print_exc()
        check("stopped", False)
        for s in screens:
            s.shot("places-stopped.png")
    finish(screens, everyone)


if __name__ == "__main__":
    main()
