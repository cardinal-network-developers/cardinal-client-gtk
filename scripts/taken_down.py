#!/usr/bin/env python3
"""A message the group's owner takes down (D335, spaces.md "What an owner
can take down").

Ana owns Choir, with Bo and Cy. Bo writes something, and Cy after him. In
Ana's window the menu on Bo's message has Remove for everyone, which asks
first; then a line stands where the message was, in every window, saying
who removed whose, and nothing of what it said: not among the messages, nor
as the latest in the list. Bo's window says that Ana removed his; neither
he nor Cy can put it back, and Ana's window does. Ana's own messages offer
Delete for everyone, as ever, and Cy's window offers no Remove for everyone.

Judged by what the services hold and by what the windows show. Same
isolation as scene.py.

    scripts/taken_down.py [shots-directory]
"""
import sys
import tempfile
import time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
out_arg = sys.argv[1] if len(sys.argv) > 1 else None
sys.argv = sys.argv[:1]
import scene
from scene import Person, until
import call
from call import check
from guardians import finish, found, lines, meet, shown, tap, until_true, window

OUT = Path(out_arg or scene.HERE / "shots")
call.OUT = OUT
MAIN = "Cardinal Contact"
REMOVE = "Remove for everyone"
RUDE = "buy cheap watches here"


def message(p, group, text):
    r = p.ask({"cmd": "messages", "group": group})
    return next((m for m in r.get("messages") or [] if m["text"] == text), None)


def taken(p, group):
    r = p.ask({"cmd": "messages", "group": group})
    return [m for m in r.get("messages") or [] if m.get("taken_down")]


def menu_on(n, text):
    """The menu on the message that says `text`."""
    until(lambda: found(n, text, MAIN, label=True), f"{text!r} is shown", 30)
    time.sleep(0.8)
    p = found(n, text, MAIN, label=True)[-1]
    n.xdo("mousemove", int(p["x"]), int(p["y"]), "click", 3)
    time.sleep(0.6)


def nowhere(n, text):
    """Whether the window shows `text` in nothing it draws."""
    return not any(text in p["words"] for p in shown(n))


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    root = tempfile.mkdtemp(prefix="ct", dir=scene.TMP)
    everyone, screens = [], []
    try:
        for name in ("Ana", "Bo", "Cy"):
            p = Person(root, name)
            everyone.append(p)
            p.cli("init", "--yes", "--name", name)
            until(lambda: p.ask({"cmd": "status"}).get("mounted"), f"{name} mounts", 60)
        ana, bo, cy = everyone
        for p in (bo, cy):
            meet(ana, p)
        g = bytes.fromhex(ana.ask({"cmd": "group-create", "name": "Choir", "people": ["Bo", "Cy"]})["group"])
        for p in (bo, cy):
            until(lambda: p.ask({"cmd": "groups"})["offers"], f"{p.name} is offered Choir", 60)
            p.ask({"cmd": "group-join", "group": g})
        ana.ask({"cmd": "say", "group": g, "text": "practice is on Friday"})
        until(lambda: message(bo, g, "practice is on Friday") and message(cy, g, "practice is on Friday"),
              "both have it", 60)
        cy.ask({"cmd": "say", "group": g, "text": "I will be there"})
        until(lambda: message(bo, g, "I will be there"), "Bo has what Cy wrote", 60)
        bo.ask({"cmd": "say", "group": g, "text": RUDE})
        until(lambda: message(ana, g, RUDE) and message(cy, g, RUDE), "all have what Bo wrote", 60)

        a, b, c = (window(d, p, root, "person:Choir")
                   for d, p in ((":104", ana), (":105", bo), (":106", cy)))
        screens = [a, b, c]
        menu_on(c, RUDE)
        check("Cy, no owner, is not offered to remove it",
              until_true(lambda: found(c, "Reply", MAIN), 5) and not found(c, REMOVE))
        c.xdo("key", "Escape")
        menu_on(a, "practice is on Friday")
        check("Ana's own message has Delete for everyone, not this",
              until_true(lambda: found(a, "Delete for everyone", MAIN), 5) and not found(a, REMOVE))
        a.xdo("key", "Escape")
        time.sleep(0.5)
        menu_on(a, RUDE)
        a.shot("taken-down-1-menu.png")
        tap(a, REMOVE)
        check("removing it asks first, saying what it does",
              until_true(lambda: any("Bo will see that you removed it" in x for x in lines(a)), 10)
              and not taken(ana, g))
        time.sleep(0.4)
        a.shot("taken-down-2-asks.png")
        tap(a, "Remove", MAIN)
        check("it is down for everyone",
              until_true(lambda: all(len(taken(p, g)) == 1 for p in everyone), 60))
        check("no service gives what it said any more", not any(message(p, g, RUDE) for p in everyone))
        for n, words, who in ((a, "You removed a message from Bo", "Ana"),
                              (b, "The group's owner removed a message from you", "Bo"),
                              (c, "The group's owner removed a message from Bo", "Cy")):
            check(f"{who}'s window says so where it stood, and shows what it said nowhere",
                  until_true(lambda: words in lines(n) and nowhere(n, RUDE), 30)
                  or print("  ", lines(n)))
        time.sleep(0.5)
        a.shot("taken-down-3-owner.png")
        b.shot("taken-down-4-writer.png")
        c.shot("taken-down-5-another.png")
        check("only Ana is offered to put it back",
              found(a, "Put back") and not found(b, "Put back") and not found(c, "Put back"))
        tap(a, "Put back")
        check("Put back brings it back for everyone",
              until_true(lambda: all(message(p, g, RUDE) and not taken(p, g) for p in everyone), 60))
        check("and every window shows it",
              until_true(lambda: all(RUDE in lines(n) and not any("removed" in x for x in lines(n))
                                     for n in screens), 30))
        a.shot("taken-down-6-put-back.png")
    except SystemExit as stopped:
        check(f"stopped: {stopped.code}", False)
    finally:
        finish(screens, everyone)


if __name__ == "__main__":
    main()
