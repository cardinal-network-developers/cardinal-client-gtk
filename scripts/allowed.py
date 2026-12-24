#!/usr/bin/env python3
"""Preferences › Programs with much in it, by real clicks: six programs,
five kinds of things and twenty things with long names, some shared, two
that ended and three deleted.

- the first page has only rows that open, a line for each program and a
  number for each kind, and no more;
- every page is walked, and Back goes one step up, to where the page before
  was scrolled;
- what is changed on a program's page is so on a thing's, and the other way;
  a thing deleted from its page closes it, and the page of its kind when it
  was the last;
- every page in the dark, in large text, and in a narrow window: nothing is
  wider than the window, and no row is cut short.

Same isolation as scene.py.

    scripts/allowed.py [shots-directory]
"""
import os
import shutil
import subprocess
import sys
import tempfile
import time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
import programs as d  # noqa: E402  (takes the shots' directory)
import guardians  # noqa: E402
import program  # noqa: E402
import scene  # noqa: E402
from leaving import joined  # noqa: E402
from one_question import ALL, NONE, SENTENCES, close, leave_page, other_program, programs_page  # noqa: E402
from programs import check, end_of, is_on, key, says, shot, shows, tap, turn_to  # noqa: E402
from scene import until  # noqa: E402
from words import Win  # noqa: E402

KINDS = {**SENTENCES,
         "Patterns": "What you knit and crochet, and which row you are at.",
         "Trips": "Where you are going, and what to take."}
RECIPES = ["Baking", "Soups and everything else that takes a whole afternoon", "What the children will eat without a word",
           "Breakfasts", "Grandmother's Christmas cakes, as she wrote them down", "Sauces", "Things to bring to a neighbour",
           "Zucchini, for when there is too much of it"]
SHOPPING = ["Weekly", "Hardware store", "For the garden, once it is warm enough", "Pharmacy"]
CHORES = ["House", "The house by the lake, before anyone arrives in June"]
PATTERNS = ["Blankets", "Mittens and hats for the winter market"]
TRIPS = ["Lisbon"]
SHARED = ["Birthday dinner for Ben", "Camping food"]
ENDED = "Cooking club of the old street"
DELETED = ["Old list", "Things we never cooked and never will", "Test"]


def docs(*titles):
    return [(t, KINDS[t]) for t in titles]


def much(root, ana, ben, cy):
    """What is there to list."""
    other_program(root, ana, "Lists", docs("Recipes", "Shopping", "Chores"),
                  [(0, n) for n in RECIPES[:4]] + [(1, n) for n in SHOPPING[:2]] + [(2, CHORES[0])])
    other_program(root, ana, "Meals", docs("Recipes", "Shopping"),
                  [(0, n) for n in RECIPES[4:]] + [(1, n) for n in SHOPPING[2:]])
    other_program(root, ana, "Household planner for large families", docs("Chores", "Shopping"), [(0, CHORES[1])])
    other_program(root, ana, "Stitches", docs("Patterns"), [(0, n) for n in PATTERNS])
    other_program(root, ana, "Travel", docs("Trips", "Shopping"), [(0, n) for n in TRIPS])
    mine = program.Program(ana, "Kitchen screen", [program.document(*x) for x in docs("Recipes")])
    bens = program.Program(ben, "Meals", [program.document(*x) for x in docs("Recipes")])
    cys = program.Program(cy, "Meals", [program.document(*x) for x in docs("Recipes")])
    for p, prog in ((cy, cys), (ben, bens)):
        program.start(p, prog, f"{p.name}'s own")
    for n in DELETED:
        program.start(ana, mine, n)
        until(lambda: kept(ana, n), f"{n} is kept", 20)
        ana.ask({"cmd": "app-leave", "space": bytes.fromhex(kept(ana, n))})
    for n, who in ((SHARED[0], ((ben, bens),)), (SHARED[1], ((ben, bens), (cy, cys)))):
        space = program.start(ana, mine, n)
        for w, prog in who:
            program.share(ana, mine, space, d.ident(ana, w.name))
            joined(w, prog, n)
    club = program.start(ben, bens, ENDED)
    program.share(ben, bens, club, d.ident(ben, "Ana"))
    joined(ana, mine, ENDED)
    bens.send({0: program.UNSHARE, 1: club, 2: bens.member(club, "Ana")})
    ben.ask({"cmd": "app-answer", "id": program.question(ben, "unshare")["id"], "yes": True})
    bens.recv()
    # Some of the rest: one program has some of a kind, and one nothing of another.
    for a in ana.ask({"cmd": "approvals"})["approvals"]:
        if a.get("spaces") is None:
            continue
        if (a["name"], a.get("title")) == ("Kitchen screen", "Recipes"):
            some = [bytes.fromhex(s["space"]) for s in a["spaces"] if s["name"] in ("Baking", "Sauces", *SHARED, ENDED)]
            ana.ask({"cmd": "approval-set", "id": bytes.fromhex(a["id"]), "spaces": some})
        if (a["name"], a.get("title")) == ("Travel", "Shopping"):
            ana.ask({"cmd": "approval-revoke", "id": bytes.fromhex(a["id"])})
    until(lambda: any(r["leaving"]["ended"] for r in [ana.ask({"cmd": "app-members", "space": bytes.fromhex(kept(ana, ENDED))})]),
          "it ended for her", 90)
    return mine, bens, cys


def kept(p, name):
    return next((s["space"] for a in p.ask({"cmd": "approvals"})["approvals"]
                 for s in a.get("spaces") or [] if s["name"] == name), None)


def fits(what, title=None):
    """Nothing of the page is cut short (but a long name as its `title`), or
    past the window's side."""
    size = os.environ.get("CARDINAL_UI_SIZE", "1100x700").split("x")
    at = guardians.shown(d.W)
    wide = int(size[0])
    out = [p["words"] for p in at if p["x"] > wide - 8 and p.get("in_view", True)]
    cut = [p["words"] for p in at if p.get("cut") and p["words"] in ALL_WORDS - {title}]
    check(f"{what}: nothing is cut short, or past the side", not out and not cut or print("  ", out, cut))


ALL_WORDS = {*RECIPES, *SHOPPING, *CHORES, *PATTERNS, *TRIPS, *SHARED, ENDED, *KINDS, *DELETED,
             "Household planner for large families", "Kitchen screen", "Recently deleted", "Take everything back"}

PAGES = [("1-first", ()), ("2-program", ("Lists",)), ("3-kind", ("Kitchen screen", "Recipes")),
         ("4-things", ("Recipes",)), ("5-thing", ("Recipes", SHARED[1])), ("6-deleted", ("Recently deleted",)),
         ("7-planner", ("Household planner for large families",)), ("8-ended", ("Recipes", ENDED))]


def pages(size=""):
    programs_page()
    until(lambda: guardians.found(d.W, "Recently deleted", sensitive=None), "it is all there", 30)
    # The dark changes colours alone: a page of each sort shows them.
    for name, rows in PAGES if size != "dark" else PAGES[2:6]:
        turn_to(*rows)
        time.sleep(0.5)
        fits(f"{size or 'plain'} {name}", rows[-1] if rows else None)
        shot(f"gtk-allowed-{name}{size and '-' + size}.png")


def first_page_is_short():
    said = set(d.lines(None))
    check("a row for each program, with what it has in a line", {
        "Lists", "Meals", "Stitches", "Travel", "Kitchen screen", "Household planner for large families",
        "Chores, Recipes, Shopping", "Recipes, Shopping", "Chores, Shopping", "Patterns", "Trips"} <= said
        or print("  ", said))
    check("a row for each kind, with how many", all(
        guardians.end_of(d.W, k) == str(n) for k, n in (("Recipes", 11), ("Chores", 2), ("Shopping", 4), ("Trips", 1)))
        or print("  ", {k: guardians.end_of(d.W, k) for k in KINDS}))
    check("and what was deleted, with how many", end_of("Recently deleted", "3"))
    check("nothing to decide there, and no thing by its name", guardians.until_true(lambda: not any(
        guardians.found(d.W, w) for w in ("Baking", "Leave…", "Delete…", "Rename…", "Take back")), 5))


def walked():
    """Back, a step at a time, to where each page was."""
    turn_to("Recipes")
    last = "Zucchini, for when there is too much of it"
    guardians.to_bottom(d.W)
    time.sleep(1)
    before = guardians.found(d.W, last)[0]["y"]
    tap(last, None)
    check("the last of them opens", shows(f"Delete {last}", None))
    key("Escape")
    check("Back is where the page was", guardians.until_true(
        lambda: [p["y"] for p in guardians.found(d.W, last)] == [before], 5)
        or print("  ", before, guardians.found(d.W, last)))
    d.W.click((133, 58))  # its arrow has no words of its own here
    check("the button in its corner goes back too", shows("Programs", None))


def changed(ana):
    """The same thing changed from either side, and undone."""
    turn_to("Trips", "Lisbon")
    check("only those who use the kind are on a thing's page", len([
        p for p in guardians.shown(d.W) if "on" in p]) == 1 and is_on("Travel"))
    tap("Travel", None)
    turn_to("Travel")
    check("taken there, the program's page has it", end_of("Trips", "Some"))
    tap("Trips", None)
    check("and the choice", is_on("Lisbon", False))
    tap(ALL, None)
    turn_to("Trips", "Lisbon")
    check("given back here, the thing's page has it", is_on("Travel"))
    tap("Delete Lisbon", None)
    tap("Delete", "Delete Lisbon?")
    check("deleted, its page closes, and its kind's, which has no other", guardians.until_true(
        lambda: guardians.found(d.W, "Programs"), 20) and not guardians.found(d.W, "Delete Lisbon"))
    check("and it is counted among the deleted", end_of("Recently deleted", "4"))
    check("the kind is there no more, but for the program that uses it", guardians.until_true(
        lambda: not guardians.found(d.W, "Trips"), 10))
    turn_to("Stitches", "Patterns")
    tap(NONE, None)
    turn_to("Stitches")
    check("a program with nothing left has nothing to take back", end_of("Patterns", "None")
          and guardians.until_true(lambda: not guardians.found(d.W, "Take everything back from Stitches"), 10))
    guardians.first_page(d.W)
    check("and the first page says so", says("Nothing of yours", None))


def main():
    d.DISPLAY = scene.xdisplay(":84")
    d.OUT.mkdir(parents=True, exist_ok=True)
    root = Path(tempfile.mkdtemp(prefix="al", dir=scene.TMP))
    people, progs, xvfb, client = [], [], None, None
    try:
        people = [d.fresh(root, n) for n in ("Ana", "Ben", "Cy")]
        ana, ben, cy = people
        guardians.meet(ben, ana)
        guardians.meet(cy, ana)
        guardians.meet(ben, cy)
        progs = much(root, ana, ben, cy)
        xvfb = subprocess.Popen(["Xvfb", d.DISPLAY, "-screen", "0", "1120x720x24", "-nolisten", "tcp"],
                                stderr=subprocess.DEVNULL)
        time.sleep(0.6)
        d.W = Win(d.DISPLAY, root / "places.json", d.xdo, d.OUT)
        log = root / "said"
        for size, env in (("", {}), ("dark", {"CARDINAL_UI_DARK": "1"}),
                          ("large", {"CARDINAL_UI_TEXT": "150"}),
                          ("narrow", {"CARDINAL_UI_SIZE": "360x640"}),
                          ("narrow-large", {"CARDINAL_UI_SIZE": "360x640", "CARDINAL_UI_TEXT": "150"})):
            os.environ.update(env)
            client = d.window(root, ana.sock, log, "")
            d.xdo("mousemove", "180", "400", "click", "1")
            time.sleep(0.5)
            pages(size)
            if not size:
                guardians.first_page(d.W)
                first_page_is_short()
                walked()
            leave_page()
            check(f"{size or 'plain'}: the window stays up", client.poll() is None)
            close(client)
            client = None
            for k in env:
                os.environ.pop(k)
        client = d.window(root, ana.sock, log, "")
        programs_page()
        changed(ana)
        check("the window stays up", client.poll() is None)
    finally:
        for p in progs:
            p.close()
        if client:
            if client.poll() is not None:
                print((root / "window.log").read_text()[-3000:])
            close(client)
        for p in people:
            p.stop()
        if xvfb:
            xvfb.terminate()
        time.sleep(0.3)
        shutil.rmtree(root, ignore_errors=True)
    failed = [w for w, ok in d.results if not ok]
    print(f"{len(d.results) - len(failed)} passed, {len(failed)} failed")
    return 1 if failed or not d.results else 0


if __name__ == "__main__":
    sys.exit(main())
