#!/usr/bin/env python3
"""A group that moves on, by real clicks: Ana, its owner, takes Bo out of
Choir from About the group, after a dialog that says what it does. Cy's
device follows by itself: the group carries on for him under its new id,
with what it had, and he and Ana go on talking in it. Bo's Choir has ended,
saying why, and he can write nothing more there. Then Ana lowers Cy to a
reader in the same way, which moves the group on again, and Cy follows.
Ana's window shows the group under its new id each time; Bo's shows it
ended, kept to read; Cy's says quietly that it moved on. Ana's second
device follows too, and since another of her devices moved the group, its
window asks for her OK, which keeps the move (`group-confirm-move`). Judged
by what the services hold. Same isolation as scene.py.

    scripts/succession.py [shots-directory]

SUCCESSION_PROBE stops it at a screenshot, for finding where things are:
`members` at About the group, `menu` at what can be done about Bo,
`dialog` at the dialog that asks first, `role` at the roles to choose from,
`held` at what was not carried, to send again, `ok` at the note of how Choir
moved on, in Cy's window, `confirm` at the same note, asking for an OK, in
the window of Ana's second device.

SUCCESSION_HELD=1 adds what was not carried (D106): Cy writes in Band
while nobody else's device runs, Ana takes Bo out and adds Dee, and what
took Band's place does not carry what Cy wrote, which Ana never had. Cy's
window says so, with Send again, which sends it as new, and Dee then has
it. Nothing is sent again on its own. It is not run by default.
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
import copies
import drive
import guardians
from words import Win
from drive import click, shot, type_text, key, xdo
import scene
from scene import CLIENT, Person, until

OUT = Path(out_arg or scene.HERE / "shots")
PROBE = os.environ.get("SUCCESSION_PROBE")
# The role chosen, and the answer to a note of who moved a group.
READER_CHOICE = "Reader: Can read, and cannot write"
# The note's button says OK, whatever it does: its accessible name says
# "OK: …" where it confirms a move and "Seen: …" where it is only seen.
NOTE_OK = "OK"
FIRST_ROW = (150, 140)
SECOND_ROW = (150, 194)
ABOUT = (1085, 79)
# OK beside the note of how a group moved on, under its name.
MOVED_OK = (1077, 124)
# In About a group: the middle of the first member's line, and the half
# heights of a line with a menu beside it (anyone but this person, to its
# owner) and of one without, six apart.
FIRST_MEMBER = (1078, 154)
HALF_WITH_MENU, HALF_PLAIN, GAP = 17, 14, 6
# In the menu beside a member, from the menu: Change role…, then Take out
# of the group….
MENU_ROLE = (-78, 55)
MENU_TAKE_OUT = (-50, 89)
# The dialogs open at the screen's corner with no window manager here.
DIALOG_YES = (340, 135)
ROLE_READER = (28, 93)
ROLE_YES = (343, 265)
results = []


def check(what, ok):
    results.append((what, bool(ok)))
    print(("PASS  " if ok else "FAIL  ") + what, flush=True)


def meet(inviter, them, inviter_called, called):
    code = inviter.ask({"cmd": "invite", "address": f"127.0.0.1:{inviter.port}", "name": inviter_called})["code"]
    them.cli("accept", code, "--name", inviter_called)
    until(lambda: any(c["name"] == them.name for c in inviter.ask({"cmd": "contacts"})["contacts"]),
          f"{inviter.name} lists {them.name}")
    who = next(c for c in inviter.ask({"cmd": "contacts"})["contacts"] if c["name"] == them.name)
    inviter.ask({"cmd": "contact", "who": who["identity"], "name": called})


def choir(p):
    """Choir as p's service lists it, or None."""
    return next((g for g in p.ask({"cmd": "groups"})["groups"] if g["name"] == "Choir"), None)


def said(p, group):
    r = p.ask({"cmd": "messages", "group": group})
    return [(m.get("from"), m["text"]) for m in r.get("messages", [])]


def menu_of(p, group, name):
    """Where the menu beside a member is in About the group, from the
    order the service lists who is in it, to its owner."""
    members = [m for m in p.ask({"cmd": "group-members", "group": group})["members"] if not m.get("left")]
    half = lambda m: HALF_PLAIN if m.get("you") else HALF_WITH_MENU
    y = FIRST_MEMBER[1]
    for before, m in zip(members, members[1:] + [None]):
        if before["name"] == name:
            return (FIRST_MEMBER[0], y)
        y += half(before) + GAP + half(m)
    raise SystemExit(f"{name} is not in it")


def tap(words, window="Cardinal Contact", nth=0):
    """Clicks by words (scripts/words.py)."""
    guardians.tap(drive.W, words, window, nth=nth)


def tap_text(words):
    """Clicks the line that shows `words`: a choice's own words."""
    end = time.time() + 20
    while time.time() < end:
        hits = [p for p in guardians.found(drive.W, words, "Cardinal Contact", label=True)]
        if hits:
            click((int(hits[-1]["x"]), int(hits[-1]["y"])))
            return
        time.sleep(0.3)
    raise SystemExit(f"no line shows {words!r}")


def in_menu(menu, item):
    return (menu[0] + item[0], menu[1] + item[1])


def role_of(p, group, name):
    members = p.ask({"cmd": "group-members", "group": group}).get("members", [])
    return next((m["role"] for m in members if m["name"] == name), None)


class Window:
    """This client on the virtual display, on one person's service."""

    def __init__(self, root, p, said_log):
        env = {**os.environ, "DISPLAY": drive.DISPLAY, "GDK_BACKEND": "x11", "GSK_RENDERER": "cairo",
               "CARDINAL2_SOCKET": str(p.sock), "NO_AT_BRIDGE": "1",
               "XDG_DATA_HOME": str(Path(root) / f"data-{p.name}"),
               "CARDINAL_UI_ALWAYS_ACTIVE": "1", "XDG_CACHE_HOME": str(Path(root) / "cache"),
               "CARDINAL_UI_SAID": str(said_log),
               "CARDINAL_UI_PLACES": str(Path(root) / f"places-{p.name}.json")}
        places = Path(root) / f"places-{p.name}.json"
        # A report left by this person's window before is not this one's.
        places.unlink(missing_ok=True)
        drive.W = Win(drive.DISPLAY, places, xdo, OUT)
        guardians.call.OUT = OUT
        env.pop("WAYLAND_DISPLAY", None)
        self.proc = subprocess.Popen([CLIENT], env=env, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        # Up once it says where its first things are, not after a guess.
        until(lambda: guardians.found(drive.W, "New chat", "Cardinal Contact") or self.proc.poll() is not None,
              f"{p.name}'s window draws", 30)
        win = xdo("search", "--name", "^Cardinal Contact$").split()
        if win:
            xdo("windowfocus", win[0])

    def close(self):
        alive = self.proc.poll() is None
        self.proc.terminate()
        try:
            self.proc.wait(5)
        except subprocess.TimeoutExpired:
            self.proc.kill()
        time.sleep(0.5)
        return alive


def tap_note():
    """OK beside the note of who moved the group, once the note is drawn:
    chosen before it is, the tap went to nothing, or to a button about to
    be drawn again."""
    until(lambda: guardians.found(drive.W, NOTE_OK, "Cardinal Contact"), "the note's OK is drawn", 20)
    tap(NOTE_OK)


def restart(p):
    """Starts a person's service again, on what it kept."""
    p.proc = subprocess.Popen(
        [scene.BIN, "daemon", "--no-discovery", "--listen", f"127.0.0.1:{p.port}", "--mount", str(p.mount)],
        env=p.env, stdout=open(p.home / "log", "ab"), stderr=subprocess.STDOUT)

    def answers():
        try:
            return p.ask({"cmd": "status"}).get("ok") is not False
        except OSError:
            return False
    until(answers, f"{p.name} starts again", 30)


def held_back(root, ana, bo, cy, people, laptop):
    """Cy writes in Band while nobody else's device is running. Ana then
    takes Bo out and adds Dee to what took its place. Cy's device follows,
    and what took Band's place does not carry what he wrote, which Ana
    never had (D106); his window says so, and Send again sends it, which
    Dee then has."""
    dee = Person(root, "Dee")
    people.append(dee)
    dee.cli("init", "--yes", "--name", "Dee")
    until(lambda: dee.ask({"cmd": "status"}).get("mounted"), "Dee mounts")
    meet(ana, dee, "Ana", "Dee")
    band = ana.ask({"cmd": "group-create", "name": "Band", "people": ["Bo", "Cy"]})["group"]
    for p in (bo, cy):
        until(lambda: any(o["group"] == band for o in p.ask({"cmd": "groups"})["offers"]),
              f"{p.name} is offered Band", 30)
        p.ask({"cmd": "group-join", "group": band})
    ana.ask({"cmd": "say", "group": band, "text": "band starts"})
    until(lambda: ("Ana", "band starts") in said(cy, band), "cy has it", 30)
    # Nothing of Ana's runs while Cy writes; her laptop comes back with
    # her phone, so that one of her devices is in touch for the move, and
    # neither has what he wrote.
    ana.stop()
    laptop.stop()
    bo.stop()
    cy.ask({"cmd": "say", "group": band, "text": "written while away"})
    cy.stop()
    restart(laptop)
    restart(ana)
    until(lambda: any(d.get("online") and not d.get("this")
                      for d in ana.ask({"cmd": "status"}).get("devices") or []),
          "ana's laptop is in touch", 30)
    out = ana.ask({"cmd": "group-remove", "group": band, "who": "Bo"})
    check("the owner takes someone out with nobody else in touch", out.get("ok") is not False
          or print("  group-remove:", out))
    now = out["group"]
    ana.ask({"cmd": "group-add", "group": now, "people": ["Dee"]})
    until(lambda: any(o["group"] == now for o in dee.ask({"cmd": "groups"})["offers"]), "dee is offered Band", 30)
    dee.ask({"cmd": "group-join", "group": now})
    restart(cy)
    band_of = lambda p: next((g for g in p.ask({"cmd": "groups"})["groups"] if g["name"] == "Band"), {})
    try:
        until(lambda: band_of(cy).get("held_back"), "cy's device counts what was not carried", 60)
    except SystemExit:
        print("  cy:", band_of(cy), said(cy, now), "\n  ana:", band_of(ana), said(ana, now))
        raise
    check("what Cy wrote was not carried, and is not sent again on its own",
          band_of(cy)["held_back"] == 1 and ("Ana", "written while away") not in said(ana, now)
          and band_of(cy)["group"] == now)
    window = Window(root, cy, root / "cy-said-2")
    first = (cy.ask({"cmd": "groups"})["groups"] or [{}])[0].get("name")
    tap("Band")
    time.sleep(1.5)
    shot(OUT / "succession-9-held-back.png")
    if PROBE == "held":
        return window
    check("his window says so", guardians.until_true(
        lambda: "1 thing you wrote was not carried into Band. Send it again, and everyone in it "
                "will see it." in guardians.lines(drive.W, "Cardinal Contact"), 15))
    tap("Send again")
    until(lambda: any(t == "written while away" for _, t in said(dee, now)), "dee has it", 30)
    check("Send again sends it, and Dee has it", band_of(cy).get("held_back") == 0)
    time.sleep(1.5)
    shot(OUT / "succession-10-posted.png")
    check("Cy's window stays up", window.close())
    return None


def notes(log):
    return log.read_text().splitlines() if log.exists() else []


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    root = Path(tempfile.mkdtemp(prefix="cgs", dir=scene.TMP))
    people, xvfb, window = [], None, None
    try:
        ana, bo, cy = (Person(root, n) for n in ("Ana", "Bo", "Cy"))
        people = [ana, bo, cy]
        for p in people:
            p.cli("init", "--yes", "--name", p.name)
            until(lambda: p.ask({"cmd": "status"}).get("mounted"), f"{p.name} mounts")
        meet(ana, bo, "Ana", "Bo")
        meet(ana, cy, "Ana", "Cy")
        # A second device of Ana's, which holds what she holds.
        laptop = Person(root, "AnaLaptop")
        people.append(laptop)
        copies.pair(ana, laptop)
        until(lambda: laptop.ask({"cmd": "status"}).get("identity"), "ana's laptop joins", 30)
        first = ana.ask({"cmd": "group-create", "name": "Choir", "people": ["Bo", "Cy"]})["group"]
        for p in (bo, cy):
            until(lambda: p.ask({"cmd": "groups"})["offers"], f"{p.name} is offered Choir", 30)
            p.ask({"cmd": "group-join", "group": first})
        bo.ask({"cmd": "say", "group": first, "text": "bo was here"})
        cy.ask({"cmd": "say", "group": first, "text": "cy was here"})
        until(lambda: {("Bo", "bo was here"), ("Cy", "cy was here")} <= set(said(ana, first)),
              "ana has what both wrote", 30)

        xvfb = subprocess.Popen(["Xvfb", drive.DISPLAY, "-screen", "0", "1120x720x24", "-nolisten", "tcp"],
                                stderr=subprocess.DEVNULL)
        time.sleep(0.6)
        ana_said = root / "ana-said"
        window = Window(root, ana, ana_said)
        tap("Choir")
        time.sleep(0.8)
        tap("Details")
        time.sleep(1)
        shot(OUT / "succession-1-members.png")
        if PROBE == "members":
            return 0
        tap("What to do about Bo")
        time.sleep(0.8)
        shot(OUT / "succession-2-menu.png")
        if PROBE == "menu":
            return 0
        tap("Take out of the group…")
        time.sleep(0.8)
        shot(OUT / "succession-3-take-out.png")
        if PROBE == "dialog":
            return 0
        check("nothing changes before the dialog is answered", choir(ana)["group"] == first)
        tap("Take out", nth=-1)
        until(lambda: choir(ana)["group"] != first, "ana's Choir moves on", 30)
        second = choir(ana)["group"]
        g = choir(ana)
        check("Take out moves the group on without Bo, and says it took the place of the old one",
              g["was"] == first and g["members"] == 2)
        check("the window says Bo is out, and goes on",
              any("Bo is out of Choir" in n for n in notes(ana_said)) and window.proc.poll() is None)

        until(lambda: (choir(cy) or {}).get("group") == second, "cy's device follows", 30)
        check("Cy's device follows by itself, and the old id still finds the group",
              choir(cy)["was"] == first and
              cy.ask({"cmd": "messages", "group": first}).get("group") == second)
        carried = said(cy, second)
        check("what was said before carries on in it, Bo's by the name he had there",
              ("Bo", "bo was here") in carried and ("You", "cy was here") in carried
              or print("  cy has:", carried))
        moved = choir(cy).get("moved") or {}
        check("Cy is told who moved it and whom that took out",
              moved.get("by") == "Ana" and moved.get("taken_out") == ["Bo"] or print("  moved:", moved))
        out = [m for m in ana.ask({"cmd": "group-members", "group": second})["members"] if m.get("taken_out")]
        check("Bo is listed as taken out, not as having left",
              [m["name"] for m in out] == ["Bo"] and not out[0].get("left"))
        cy.ask({"cmd": "say", "group": second, "text": "still singing"})
        until(lambda: ("Cy", "still singing") in said(ana, second), "ana hears cy in the new group", 30)
        ana.ask({"cmd": "say", "group": second, "text": "me too"})
        until(lambda: ("Ana", "me too") in said(cy, second), "cy hears ana", 30)
        check("Ana and Cy go on talking in it", True)

        until(lambda: (choir(bo) or {}).get("ended"), "bo is told", 30)
        g = choir(bo)
        check("Bo's Choir has ended, saying why", g["group"] == first and "left out" in g["ended"])
        no = bo.ask({"cmd": "say", "group": first, "text": "anyone?"})
        check("Bo can write nothing more in it", no.get("ok") is False)
        check("Bo does not have what was said after", ("Cy", "still singing") not in said(bo, first))
        time.sleep(2)
        shot(OUT / "succession-4-moved-on.png")

        # Lowering Cy to a reader: the owner's, and the group moves on again.
        tap("What to do about Cy")
        time.sleep(0.8)
        tap("Change role…")
        time.sleep(0.8)
        shot(OUT / "succession-5-role.png")
        if PROBE == "role":
            return 0
        tap_text(READER_CHOICE)
        time.sleep(0.3)
        tap("Change", nth=-1)
        until(lambda: choir(ana)["group"] != second, "ana's Choir moves on again", 30)
        third = choir(ana)["group"]
        check("a lower role moves the group on", choir(ana)["was"] == second)
        check("Cy is a reader in it", role_of(ana, third, "Cy") == "reader")
        check("the window says so",
              any("Cy is now a reader in Choir" in n for n in notes(ana_said)))
        until(lambda: (choir(cy) or {}).get("group") == third, "cy's device follows again", 30)
        check("Cy's device follows the lowering, and sees himself a reader",
              (choir(cy) or {}).get("role") == "reader")
        # The service refuses a reader's message, saying so; the window
        # offers no field to write it in.
        no = cy.ask({"cmd": "say", "group": third, "text": "can I?"})
        check("a reader's message is refused, saying why",
              no.get("ok") is False and "reader" in (no.get("error") or ""))
        ana.ask({"cmd": "say", "group": third, "text": "after"})
        until(lambda: ("Ana", "after") in said(cy, third), "cy hears ana after", 30)
        time.sleep(2)
        check("what a reader writes reaches nobody", ("Cy", "can I?") not in said(ana, third))
        time.sleep(2)
        shot(OUT / "succession-6-reader.png")
        check("Ana's window stays up", window.close())

        # Bo's window: Choir ended, kept to read.
        window = Window(root, bo, root / "bo-said")
        tap("Choir")
        time.sleep(1.5)
        shot(OUT / "succession-7-ended.png")
        check("Bo's window shows the ended group", window.close())

        # Cy's window: the quiet note of who moved it and what changed, and
        # OK, which clears it for him.
        moved = choir(cy).get("moved") or {}
        check("Cy is told Ana made him a reader",
              moved.get("by") == "Ana" and [(r["name"], r["to"]) for r in moved.get("roles", [])]
              == [("You", "reader")] or print("  moved:", moved))
        window = Window(root, cy, root / "cy-said")
        tap("Choir")
        time.sleep(1.5)
        shot(OUT / "succession-8-followed.png")
        if PROBE == "ok":
            return 0
        tap_note()
        until(lambda: choir(cy).get("moved") is None, "the note is cleared", 15)
        check("OK clears the note", True)
        time.sleep(1.5)
        shot(OUT / "succession-8b-seen.png")
        check("Cy's window shows the group carried on", window.close())
        window = None

        # Ana's laptop: another of her devices moved Choir, so its window
        # asks for her OK, which keeps the move whatever becomes of the phone.
        until(lambda: (choir(laptop) or {}).get("group") == third, "ana's laptop follows", 60)
        g = choir(laptop)
        phone = ana.ask({"cmd": "status"}).get("name")
        check("the laptop lists the moves the phone made, to confirm",
              set(g.get("confirm") or []) == {first, second} or print("  laptop's choir:", g))
        check("and names the phone as the device that moved it",
              (g.get("moved") or {}).get("device") == phone or print("  moved:", g.get("moved"), phone))
        check("each move to confirm is listed, with the device that made it",
              {m.get("group") for m in g.get("to_confirm") or []} == {first, second}
              and all(m.get("device") == phone for m in g["to_confirm"])
              or print("  to_confirm:", g.get("to_confirm")))
        check("the phone itself is asked nothing", not choir(ana).get("confirm"))
        window = Window(root, laptop, root / "laptop-said")
        tap("Choir")
        time.sleep(1.5)
        shot(OUT / "succession-8c-confirm.png")
        if PROBE == "confirm":
            return 0
        tap_note()
        until(lambda: not (choir(laptop) or {}).get("confirm"), "the move is confirmed", 15)
        check("OK confirms the move: nothing is left to confirm", True)
        until(lambda: (choir(laptop) or {}).get("moved") is None, "the note is cleared", 15)
        check("and the note is cleared", True)
        time.sleep(1.5)
        shot(OUT / "succession-8d-confirmed.png")
        check("the laptop's window stays up", window.close())
        window = None
        if os.environ.get("SUCCESSION_HELD") == "1":
            window = held_back(root, ana, bo, cy, people, laptop)
    finally:
        if window:
            window.close()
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
