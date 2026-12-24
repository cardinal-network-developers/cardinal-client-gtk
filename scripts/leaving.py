#!/usr/bin/env python3
"""Deleting and leaving at a program's asking (D367), and the same question
from Preferences, by real clicks, judged by what the services hold and what
the program is answered. The program is the drive's own, Guests:

- one nobody else is in: "Delete Bread?" in a small window of its own, with
  Delete and Cancel; closed unanswered it waits as a card, whose Answer…
  opens it again; Cancel changes nothing; Delete takes it from this device
  and from Ana's phone;
- one of Ben's: "Leave Party?", the others keep it, nobody to choose;
- one she owns, with Ben and Cy in it: who looks after it, Leave only once
  one is ticked; Ben looks after it then, and Cy keeps it;
- left on her phone while it is asked: the window goes, and the program is
  told it is done;
- whom her devices passed messages between (said by `between.py`, since it
  takes networks this machine has not): the line, and yes sent as told;
  found out only on the yes, the window stays, and asks again with it;
- a yes that fails says why, in the window, and can be made again;
- from Preferences the same window: Delete where nobody else is in it, who
  looks after it where she owns it;
- in large text and in a narrow window.

Same isolation as scene.py.

    scripts/leaving.py [shots-directory]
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
from between import Between  # noqa: E402
from one_question import close, leave_page, programs_page  # noqa: E402
from programs import MAIN, check, key, reach, says, shows, shot, tap, turn_to  # noqa: E402
from scene import Person, until  # noqa: E402
from words import Win  # noqa: E402

DELETES = "You can bring it back for 30 days."
WHO = "Who looks after it?"
# What the service in between says of a question or a leave.
TOLD = {}


def alter(name, req, reply):
    """What `TOLD` has the service say: whom her devices passed messages
    between, in the question or first on the yes; or that it failed."""
    pair = [{1: "Ben", 2: b"b" * 8, 3: "Cy", 4: b"c" * 8}]
    if name == "app-questions" and TOLD.get("asked"):
        for q in reply.get(2) or []:
            if q.get(1) == "leave":
                q[18] = pair
        return reply
    return None


class Answers(Between):
    """Answers some yeses itself, before the service hears of them."""

    def _up(self, c, s, asked):
        import api
        try:
            while m := c.recv(api.MAX_MESSAGE + 1):
                asked[0] = m
                req = api.decode(m)
                if req[0] == api.BY_NAME["app-answer"]["n"] and req.get(2):
                    TOLD.setdefault("answers", []).append(req)
                    if TOLD.pop("fails", None):
                        c.send(api.encode({0: 1, 1: "the disk is full"}))
                        continue
                    if TOLD.get("late") and not req.get(8):
                        pair = [{1: "Ben", 2: b"b" * 8, 3: "Cy", 4: b"c" * 8}]
                        c.send(api.encode({0: 1, 1: "Your devices have been passing messages.", 5: pair}))
                        continue
                s.send(m)
        except OSError:
            pass
        finally:
            from between import _shut
            _shut(s)


def gone(title):
    return guardians.until_true(lambda: not guardians.shown(d.W, title), 10)


def names(prog):
    return sorted(s.get(2) for s in prog.spaces())


def has(prog, name, there=True, secs=30):
    return guardians.until_true(lambda: (name in names(prog)) == there, secs)


def asks_to_leave(prog, name):
    prog.send({0: program.LEAVE, 1: prog.space(name)})


def joined(p, prog, name):
    """`p` takes what was shared with them, and their program has it."""
    until(lambda: any(o["name"] == name for o in p.ask({"cmd": "app-offers"})["offers"] or []),
          f"{p.name} is offered {name}", 60)
    offer = next(o for o in p.ask({"cmd": "app-offers"})["offers"] if o["name"] == name)
    p.ask({"cmd": "app-join", "space": bytes.fromhex(offer["space"])})
    until(lambda: name in names(prog), f"{p.name}'s program has {name}", 30)


def shared(owner, prog, name, *who):
    space = program.start(owner, prog, name)
    for w, _ in who:
        program.share(owner, prog, space, d.ident(owner, w.name))
    for w, p in who:
        joined(w, p, name)
    until(lambda: len([m for m in prog.members(space) if not m[3]]) == len(who) + 1, f"all are in {name}", 60)
    return space


def deletes(ana, prog, on_phone):
    ask = "Delete Bread?"
    program.start(ana, prog, "Bread")
    check("her phone has Bread too", has(on_phone, "Bread", secs=60))
    asks_to_leave(prog, "Bread")
    check("one nobody else is in: Delete Bread?, in a window of its own", says(ask, ask, 20))
    check("what deleting does", says(DELETES, ask))
    check("Delete and Cancel, and who asks", shows("Delete", ask) and shows("Cancel", ask)
          and says("Asked by Guests", ask))
    check("nobody to choose", WHO not in d.lines(ask))
    shot("gtk-leave-1-delete.png")
    d.xdo("mousemove", 200, 200)
    key("Escape")
    check("closed unanswered, it waits as a card", shows("Answer…", MAIN)
          and says("Guests wants to delete Bread.", MAIN))
    shot("gtk-leave-2-card.png")
    tap("Answer…", MAIN)
    tap("Cancel", ask)
    r = prog.recv()
    check("Cancel changes nothing", r.get(0) == 0 and not r.get(2) and has(prog, "Bread"))
    check("and the window and the card go", gone(ask) and guardians.until_true(
        lambda: not guardians.found(d.W, "Answer…", MAIN), 10))
    asks_to_leave(prog, "Bread")
    tap("Delete", ask)
    r = prog.recv()
    check("Delete deletes it", r.get(0) == 0 and r.get(2) and has(prog, "Bread", False))
    check("on her phone too", has(on_phone, "Bread", False, 60))
    check("and the window goes", gone(ask))


def leaves(ana, ben, cy, prog, bens, cys, on_phone):
    ask = "Leave Party?"
    shared(ben, bens, "Party", (ana, prog))
    asks_to_leave(prog, "Party")
    check("one others are in: Leave Party?", says(ask, ask, 20) and says(
        "The others keep it. To come back, Ben would have to add you again.", ask))
    check("Leave, and nobody to choose", shows("Leave", ask) and WHO not in d.lines(ask))
    shot("gtk-leave-3-leave.png")
    tap("Leave", ask)
    check("Leave leaves it", prog.recv().get(2) and has(prog, "Party", False))
    check("Ben keeps it", has(bens, "Party"))
    gone(ask)

    ask = "Leave Picnic?"
    picnic = shared(ana, prog, "Picnic", (ben, bens), (cy, cys))
    asks_to_leave(prog, "Picnic")
    check("one she owns: who looks after it", says(WHO, ask, 20))
    check("and that she can come back", says("The others keep it. You can come back for 30 days.", ask))
    check("Leave waits until someone is ticked", guardians.until_true(
        lambda: guardians.found(d.W, "Leave", ask, sensitive=False), 10))
    shot("gtk-leave-4-who.png")
    tap("Ben", ask)
    check("then it can be pressed", shows("Leave", ask))
    time.sleep(0.5)
    shot("gtk-leave-5-ben.png")
    tap("Leave", ask)
    check("and leaves it", prog.recv().get(2) and has(prog, "Picnic", False))
    his = bens.space("Picnic")
    check("Ben looks after it now", guardians.until_true(
        lambda: any(m[1] == "Ben" and m[2] in ("admin", "owner") for m in bens.members(his)), 60)
        or print("  ", bens.members(his)))
    check("and Cy keeps it", has(cys, "Picnic"))
    del picnic

    # Left on her phone, while it is asked here.
    ask = "Leave Choir?"
    shared(ben, bens, "Choir", (ana, prog))
    has(on_phone, "Choir", secs=60)
    asks_to_leave(prog, "Choir")
    check("asked again", says(ask, ask, 20))
    space = next(t["space"] for t in ana.ask({"cmd": "app-taken"})["taken"] if t["name"] == "Choir")
    until(lambda: any(t["space"] == space for t in on_phone.person.ask({"cmd": "app-taken"})["taken"] or []),
          "the phone has it", 30)
    on_phone.person.ask({"cmd": "app-leave", "space": bytes.fromhex(space)})
    check("left on her phone meanwhile, the window goes", guardians.until_true(
        lambda: not guardians.shown(d.W, ask), 60))
    r = prog.recv()
    check("and the program is told it is done", r.get(0) == 0 and r.get(2))


def warns(ana, ben, prog, bens):
    ask = "Leave Boats?"
    line = "Ben and Cy may lose touch with each other here."
    shared(ben, bens, "Boats", (ana, prog))
    TOLD["asked"] = True
    asks_to_leave(prog, "Boats")
    check("where her devices passed messages on: who may lose touch", says(ask, ask, 20) and says(line, ask))
    shot("gtk-leave-6-touch.png")
    TOLD["fails"] = True
    TOLD.pop("answers", None)
    tap("Leave", ask)
    check("a yes that fails says why, in the window", says("The disk is full.", ask))
    shot("gtk-leave-7-failed.png")
    check("and can be made again", shows("Leave", ask))
    tap("Leave", ask)
    check("it leaves then, the service told that she knew", prog.recv().get(2)
          and all(a.get(8) for a in TOLD["answers"]) and len(TOLD["answers"]) == 2)
    gone(ask)
    TOLD.clear()

    ask = "Leave Kites?"
    shared(ben, bens, "Kites", (ana, prog))
    TOLD["late"] = True
    asks_to_leave(prog, "Kites")
    check("said only on the yes", says(ask, ask, 20) and line not in d.lines(ask))
    tap("Leave", ask)
    check("the window stays, and says it then", says(line, ask) and shows("Leave", ask))
    shot("gtk-leave-8-late.png")
    tap("Leave", ask)
    check("and the next yes leaves it", prog.recv().get(2) and has(prog, "Kites", False))
    TOLD.clear()
    gone(ask)


def from_preferences(ana, ben, prog, bens):
    """The same question from Preferences › Programs."""
    program.start(ana, prog, "Diary")
    shared(ana, prog, "Garden", (ben, bens))
    programs_page()
    turn_to("Guests")
    check("what she left is no longer among her things", shows("Diary", None) and not guardians.found(d.W, "Party"))
    tap("Diary", None)
    tap("Delete Diary", None)
    ask = "Delete Diary?"
    check("from Preferences, the same words: Delete Diary?", says(ask, ask) and says(DELETES, ask))
    shot("gtk-leave-9-preferences.png")
    tap("Cancel", ask)
    check("Cancel keeps it", gone(ask) and has(prog, "Diary"))
    tap("Delete Diary", None)
    tap("Delete", ask)
    check("Delete deletes it", has(prog, "Diary", False))
    gone(ask)
    check("and its page closes, back to the others of its kind", shows("Garden", None))
    tap("Garden", None)
    tap("Leave Garden", None)
    ask = "Leave Garden?"
    check("one she owns, with Ben alone in it: he is ticked", says(WHO, ask) and shows("Leave", ask))
    shot("gtk-leave-10-preferences-who.png")
    tap("Leave", ask)
    check("Leave leaves it to him", has(prog, "Garden", False) and guardians.until_true(
        lambda: any(m[1] == "Ben" and m[2] in ("admin", "owner")
                    for m in bens.members(bens.space("Garden"))), 60))
    gone(ask)
    leave_page()


LONG = "Everything we still have to find for the house by the lake"


def other_sizes(root, log, ana, ben, cy, prog, bens, cys):
    for name, size, text in (("large", "1100x700", 150), ("narrow", "360x640", 100),
                             ("narrow-large", "360x640", 150)):
        os.environ["CARDINAL_UI_TEXT"] = str(text)
        os.environ["CARDINAL_UI_SIZE"] = size
        client = d.window(root, ana.between.sock, log, "")
        try:
            what = f"{LONG} {name}"
            shared(ana, prog, what, (ben, bens), (cy, cys))
            TOLD["asked"] = True
            ask = f"Leave {what}?"
            asks_to_leave(prog, what)
            check(f"{name}: the question comes up", says(ask, ask, 20))
            check(f"{name}: with its answers on the window", shows("Cancel", ask)
                  and guardians.found(d.W, "Leave", ask, sensitive=None))
            shot(f"gtk-leave-{name}.png")
            reach("Cy", ask)
            tap("Cy", ask)
            tap("Leave", ask)
            check(f"{name}: and leaves it", prog.recv().get(2))
            TOLD.clear()
            program.start(ana, prog, what)
            asks_to_leave(prog, what)
            ask = f"Delete {what}?"
            check(f"{name}: and one of her own", says(ask, ask, 20) and shows("Delete", ask))
            shot(f"gtk-leave-{name}-delete.png")
            tap("Delete", ask)
            check(f"{name}: is deleted", prog.recv().get(2))
        finally:
            TOLD.clear()
            close(client)
    os.environ.pop("CARDINAL_UI_SIZE")
    os.environ.pop("CARDINAL_UI_TEXT")


def main():
    d.DISPLAY = scene.xdisplay(":86")
    d.OUT.mkdir(parents=True, exist_ok=True)
    root = Path(tempfile.mkdtemp(prefix="lv", dir=scene.TMP))
    people, progs, xvfb, client = [], [], None, None
    try:
        ana, ben, cy = (d.fresh(root, n) for n in ("Ana", "Ben", "Cy"))
        phone = Person(root, "Phone")
        people = [ana, ben, cy, phone]
        copies.pair(ana, phone, admin=True)
        until(lambda: phone.ask({"cmd": "status"}).get("mounted"), "the phone mounts", 60)
        guardians.meet(ben, ana)
        guardians.meet(cy, ana)
        guardians.meet(ben, cy)
        ana.between = Answers(root / "between", ana.sock, alter)
        xvfb = subprocess.Popen(["Xvfb", d.DISPLAY, "-screen", "0", "1120x720x24", "-nolisten", "tcp"],
                                stderr=subprocess.DEVNULL)
        time.sleep(0.6)
        d.W = Win(d.DISPLAY, root / "places.json", d.xdo, d.OUT)
        log = root / "said"
        client = d.window(root, ana.between.sock, log)
        prog, bens, cys, on_phone = (program.Program(p) for p in (ana, ben, cy, phone))
        progs = [prog, bens, cys, on_phone]
        for p, g in ((phone, on_phone), (ben, bens), (cy, cys)):
            program.start(p, g, f"{p.name}'s own")
        tap_allow = lambda q: tap("Allow", "Allow Guests?")  # noqa: E731
        program.start(ana, prog, "First", answer=tap_allow)
        deletes(ana, prog, on_phone)
        leaves(ana, ben, cy, prog, bens, cys, on_phone)
        warns(ana, ben, prog, bens)
        from_preferences(ana, ben, prog, bens)
        check("the window stays up", client.poll() is None)
        close(client)
        client = None
        other_sizes(root, log, ana, ben, cy, prog, bens, cys)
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
        if os.environ.get("KEEP_ROOT"):
            print(root)
        else:
            shutil.rmtree(root, ignore_errors=True)
    failed = [w for w, ok in d.results if not ok]
    print(f"{len(d.results) - len(failed)} passed, {len(failed)} failed")
    return 1 if failed or not d.results else 0


if __name__ == "__main__":
    sys.exit(main())
