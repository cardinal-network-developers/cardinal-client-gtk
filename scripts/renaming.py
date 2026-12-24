#!/usr/bin/env python3
"""The person's own name for something a program keeps (D370), from
Preferences › Programs, by real clicks, judged by what the services hold.
Ana has a phone too; Ben is in one of hers. The program is the drive's own,
Guests:

- Rename… beside Leave…: "Your name for it", the name there to be typed
  over, and Rename not to be pressed on an empty one. One nobody else is in
  says nothing of others; the new name is on her phone, for its program;
- one Ben is in: that the others keep their own name, and whoever it is
  shared with later gets this one, before she confirms; Ben's stays;
- renamed on her phone, Preferences has the new name;
- renamed on her phone while a program's question waits, to share, to send a
  copy, to leave: the question is by the new name;
- two of one name: what is renamed, and deleted, is the one pressed;
- in large text and in a narrow window.

Same isolation as scene.py.

    scripts/renaming.py [shots-directory]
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
import copies  # noqa: E402
import guardians  # noqa: E402
import program  # noqa: E402
import scene  # noqa: E402
from leaving import gone, shared  # noqa: E402
from one_question import close, leave_page, programs_page  # noqa: E402
from programs import MAIN, check, key, says, shows, shot, tap, turn_to, xdo  # noqa: E402
from scene import Person, until  # noqa: E402
from words import Win  # noqa: E402

OTHERS = "The others keep their own name for it. If you share it with someone new, they get this name."


def named(prog, space):
    """What the program is told a space is called, by its handle, which is
    another for each device's program."""
    return next((s.get(2) for s in prog.spaces() if s[1] == space), None)


def is_named(prog, space, name, secs=60):
    return guardians.until_true(lambda: named(prog, space) == name, secs)


def id_of(p, name):
    """A space's id, by the name `p` has for it, among what their programs have."""
    rows = p.ask({"cmd": "approvals"})["approvals"]
    return next(s["space"] for a in rows for s in a.get("spaces") or [] if s["name"] == name)


def types(name):
    # The window may only just have come up.
    time.sleep(0.8)
    xdo("type", "--delay", "6", name)
    time.sleep(0.3)


def from_preferences(ana, phone, ben, prog, on_phone, bens):
    diary = program.start(ana, prog, "Diary")
    garden = shared(ana, prog, "Garden", (ben, bens))
    his = bens.space("Garden")
    until(lambda: {"Diary", "Garden"} <= {s.get(2) for s in on_phone.spaces()}, "her phone has both", 60)
    diary_there, garden_there = on_phone.space("Diary"), on_phone.space("Garden")
    programs_page()
    turn_to("Guests", "Diary")
    ask = "Rename Diary"
    tap(ask, None)
    check("Rename… asks for her name for it", shows("Rename", ask) and guardians.until_true(
        lambda: any("Your name for it" == p["words"] for p in guardians.shown(d.W, ask)), 5))
    check("nobody else in it, nothing is said of others", OTHERS not in d.lines(ask))
    shot("gtk-rename-1-own.png")
    key("BackSpace")
    check("an empty name cannot be given", shows("Rename", ask, 5, sensitive=False))
    types("   ")
    check("nor one of spaces", shows("Rename", ask, 5, sensitive=False))
    shot("gtk-rename-2-empty.png")
    tap("Cancel", ask)
    check("Cancel changes nothing", gone(ask) and named(prog, diary) == "Diary")
    tap(ask, None)
    shows("Rename", ask)
    types("Journal")
    key("Return")
    check("the new name is typed over the old, and Return gives it", gone(ask) and is_named(prog, diary, "Journal", 10))
    check("Preferences has it", shows("Rename Journal", None) and not guardians.found(d.W, ask))
    check("and her phone's program", is_named(on_phone, diary_there, "Journal"))

    turn_to("Guests", "Garden")
    ask = "Rename Garden"
    tap(ask, None)
    check("where Ben is in it, whom the name reaches is said first", says(OTHERS, ask) and shows("Rename", ask))
    shot("gtk-rename-3-others.png")
    types("For Ben's birthday")
    tap("Rename", ask)
    check("renamed", gone(ask) and is_named(on_phone, garden_there, "For Ben's birthday"))
    time.sleep(2)
    check("Ben's is called what it was", named(bens, his) == "Garden")

    turn_to("Guests", "Journal")
    phone.ask({"cmd": "app-rename", "space": id_of(phone, "Journal"), "name": "Notes"})
    check("renamed on her phone, the page open has it", shows("Rename Notes", None, 60))
    shot("gtk-rename-4-from-phone.png")
    leave_page()
    return garden


def while_asked(ana, phone, prog, garden):
    """A program's question waits, and the name changes on her phone."""
    was = "For Ben's birthday"
    # A copy is of something: one guest.
    program.cook(prog, garden, prog.ask({0: program.MEMBERS, 1: garden})[2][0][1])
    for n, (verb, rec) in enumerate((
            ("Share", {0: program.SHARE, 1: garden, 2: "3 guests"}),
            ("Send a copy of", {0: program.SEND_COPY, 1: garden}),
            ("Leave", {0: program.LEAVE, 1: garden}))):
        now = f"Garden {n + 1}"
        mark = "?" if verb == "Leave" else ""
        prog.send(rec)
        check(f"{verb}: asked by the name it has", shows("Cancel", f"{verb} {was}{mark}", 20))
        phone.ask({"cmd": "app-rename", "space": id_of(phone, was), "name": now})
        ask = f"{verb} {now}{mark}"
        check("renamed while it waits, the question has the new name", says(ask, ask, 60))
        if verb == "Share":
            check("and so has what they will see", any(f"{now}'s whole history" in x for x in d.lines(ask)))
        shot(f"gtk-rename-5-asked-{n + 1}.png")
        tap("Cancel", ask)
        check("and Cancel is a no still", prog.recv().get(0) == 0 and gone(ask))
        until(lambda: id_of(phone, now), "the phone has it", 10)
        was = now


def two_of_a_name(ana, prog, on_phone):
    one, other = program.start(ana, prog, "Lists"), program.start(ana, prog, "Lists")
    programs_page()
    turn_to("Guests")
    both = lambda: guardians.found(d.W, "Lists")  # noqa: E731
    check("two of one name are two rows", guardians.until_true(lambda: len(both()) == 2, 15))
    tap("Lists", None, nth=1)
    tap("Rename Lists", None)
    shows("Rename", "Rename Lists")
    types("Second")
    tap("Rename", "Rename Lists")
    check("one is renamed, and one is not", guardians.until_true(
        lambda: sorted([named(prog, one), named(prog, other)]) == ["Lists", "Second"], 15))
    second = one if named(prog, one) == "Second" else other
    turn_to("Guests")
    rows = lambda: [w for w in d.lines(None) if w in ("Lists", "Second")]  # noqa: E731
    check("the second row it was, where it stood", guardians.until_true(lambda: rows() == ["Lists", "Second"], 15)
          or print("  ", rows()))
    ids = {s["name"]: s["space"] for a in ana.ask({"cmd": "approvals"})["approvals"] for s in a.get("spaces") or []}
    tap("Second", None)
    tap("Rename Second", None)
    shows("Rename", "Rename Second")
    types("Lists")
    key("Return")
    until(lambda: named(prog, second) == "Lists", "one name again", 15)
    turn_to("Guests")
    until(lambda: len(both()) == 2, "two rows of it", 15)
    # Of one name, they stand in the order of their ids.
    tap("Lists", None, nth=int(ids["Second"] > ids["Lists"]))
    tap("Delete Lists", None)
    tap("Delete", "Delete Lists?")
    check("deleted, it is the one pressed", guardians.until_true(lambda: named(prog, second) is None, 30)
          and named(prog, one if second == other else other) == "Lists")
    check("on her phone too", guardians.until_true(
        lambda: [s.get(2) for s in on_phone.spaces()].count("Lists") == 1, 60))
    leave_page()


LONG = "Everything we still have to find for the house by the lake"


def other_sizes(root, log, ana, ben, prog, bens):
    # One of Ben's that she joined: its buttons are under it.
    shared(ben, bens, "Picnic", (ana, prog))
    for size_name, size, text in (("large", "1100x700", 150), ("narrow", "360x640", 100),
                                  ("narrow-large", "360x640", 150)):
        os.environ["CARDINAL_UI_TEXT"] = str(text)
        os.environ["CARDINAL_UI_SIZE"] = size
        what = f"{LONG} {size_name}"
        space = shared(ana, prog, what, (ben, bens))
        client = d.window(root, ana.sock, log, "")
        try:
            # The keys were the window's that closed: pressed below the list, they are this one's.
            xdo("mousemove", "180", "400", "click", "1")
            time.sleep(0.5)
            programs_page()
            ask = f"Rename {what}"
            turn_to("Guests")
            check(f"{size_name}: it is listed", guardians.until_true(
                lambda: guardians.found(d.W, what, sensitive=None), 20))
            shot(f"gtk-rename-{size_name}-list.png")
            tap(what, None)
            tap(ask, None)
            check(f"{size_name}: with its answers on the window", shows("Rename", ask) and shows("Cancel", ask)
                  and says(OTHERS, ask))
            shot(f"gtk-rename-{size_name}.png")
            types(f"House {size_name}")
            tap("Rename", ask)
            check(f"{size_name}: and it is renamed", is_named(prog, space, f"House {size_name}", 15))
            gone(ask)
            shows(f"Rename House {size_name}", None)
            shot(f"gtk-rename-{size_name}-thing.png")
            turn_to("Guests", "Picnic")
            tap("Rename Picnic", None)
            check(f"{size_name}: one she joined, too", shows("Rename", "Rename Picnic") and says(OTHERS, "Rename Picnic"))
            tap("Cancel", "Rename Picnic")
            gone("Rename Picnic")
            check(f"{size_name}: with what else it has", all(guardians.found(d.W, w, sensitive=None) for w in (
                "Guests", "Leave Picnic")))
            shot(f"gtk-rename-{size_name}-joined.png")
        finally:
            close(client)
    os.environ.pop("CARDINAL_UI_SIZE")
    os.environ.pop("CARDINAL_UI_TEXT")


def main():
    d.DISPLAY = scene.xdisplay(":88")
    d.OUT.mkdir(parents=True, exist_ok=True)
    root = Path(tempfile.mkdtemp(prefix="rn", dir=scene.TMP))
    people, progs, xvfb, client = [], [], None, None
    try:
        ana, ben = (d.fresh(root, n) for n in ("Ana", "Ben"))
        phone = Person(root, "Phone")
        people = [ana, ben, phone]
        copies.pair(ana, phone, admin=True)
        until(lambda: phone.ask({"cmd": "status"}).get("mounted"), "the phone mounts", 60)
        guardians.meet(ben, ana)
        xvfb = subprocess.Popen(["Xvfb", d.DISPLAY, "-screen", "0", "1120x720x24", "-nolisten", "tcp"],
                                stderr=subprocess.DEVNULL)
        time.sleep(0.6)
        d.W = Win(d.DISPLAY, root / "places.json", d.xdo, d.OUT)
        log = root / "said"
        prog, bens, on_phone = (program.Program(p) for p in (ana, ben, phone))
        progs = [prog, bens, on_phone]
        for p, g in ((ana, prog), (phone, on_phone), (ben, bens)):
            program.start(p, g, f"{p.name}'s own")
        client = d.window(root, ana.sock, log)
        garden = from_preferences(ana, phone, ben, prog, on_phone, bens)
        while_asked(ana, phone, prog, garden)
        two_of_a_name(ana, prog, on_phone)
        check("the window stays up", client.poll() is None)
        close(client)
        client = None
        other_sizes(root, log, ana, ben, prog, bens)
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
