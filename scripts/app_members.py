#!/usr/bin/env python3
"""An application's space's members (`app-members`, 236) and an invitation
a newer one replaced (node round 1220d), by real clicks. Ben's program
(scripts/program.py, Guests) shares Deck with Ana and Carl, his contacts,
who are not each other's:

- Preferences › Programs lists Deck, joined, with Members: its dialog
  lists Ben, her contact, the owner, and Carl, who gives no name in Deck
  and so is "Someone", with Add as a contact beside him alone; Add as a
  contact writes an invitation for Carl, by his id, in Deck, and says so
  in a note shown whole, never cut short; his row then says he is
  invited, with Withdraw;
- Carl's window gives the one notice. With Ben's device stopped, Ana
  writes a newer invitation, which Carl's device cannot hear of; Accept on
  the older is refused at once ("they no longer take that invitation…"):
  the notice goes, with nothing said; once Ben is back and the newer one
  is listed, the window accepts it with no second notice, and Ana and
  Carl are contacts; Ana's Members then offer nothing more for Carl.

Judged by what the services hold, and what the windows show. Same
isolation as scene.py.

    scripts/app_members.py [shots-directory]

APP_MEMBERS_REPLACED=1 takes only the second part, Ana's invitation written
by the interface: for a window that has no Members.
"""
import json
import os
import subprocess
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
import program
from guardians import finish, found, lines, meet, shown, tap, until_true, window

OUT = Path(out_arg or scene.HERE / "shots")
call.OUT = OUT
NOTICE = "“Ana” would like to be a contact (as they call themselves), from Deck."
# APP_MEMBERS_REPLACED=1: only the replaced invitation, Ana's invitation
# written by the interface (for a window with no Members).
REPLACED_ONLY = os.environ.get("APP_MEMBERS_REPLACED") == "1"
# Carl gives no name in Deck, and is no contact of Ana's: she sees him as
# "Someone", told apart by his id alone, which is what the window sends.
INVITED = "You invited Someone to be a contact. They are told once, and can say yes when they like."


def ident(p, name):
    return bytes.fromhex(next(c["identity"] for c in p.ask({"cmd": "contacts"})["contacts"]
                              if c["name"] == name))


def contacts(p):
    return {c["name"].strip("“”") for c in p.ask({"cmd": "contacts"})["contacts"]}


def listed(p, mine=None):
    out = p.ask({"cmd": "space-invitations"}).get("invitations") or []
    return [i for i in out if mine is None or bool(i.get("mine")) == mine]


def deck(p):
    return next((bytes.fromhex(t["space"]) for t in p.ask({"cmd": "app-taken"}).get("taken") or []
                 if t["name"] == "Deck"), None)


def member(p, space, who):
    """The member of `space` whose id starts with `who`'s first bytes."""
    for m in p.ask({"cmd": "app-members", "space": space}).get("members") or []:
        if bytes.fromhex(m["id"]) == who[:8]:
            return m
    return None


def note_whole(screen, words):
    """A note says `words`, all of it: its line is not cut short."""
    try:
        shown = json.loads(screen.places.read_text())
    except (OSError, ValueError):
        return False
    return any(p["words"] == words and p.get("toast") and p.get("cut") is False for p in shown)


def start_again(p):
    p.proc = subprocess.Popen(
        [scene.BIN, "daemon", "--no-discovery", "--listen", f"127.0.0.1:{p.port}", "--mount", str(p.mount)],
        env=p.env, stdout=open(p.home / "log", "ab"), stderr=subprocess.STDOUT)

    def up():
        try:
            return p.sock.exists() and p.ask({"cmd": "status"}) is not None
        except OSError:
            return False
    until(up, f"{p.name} starts again", 30)


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    root = tempfile.mkdtemp(prefix="cm", dir=scene.TMP)
    everyone, screens, progs = [], [], []
    try:
        ana, ben, carl = (Person(root, n) for n in ("Ana", "Ben", "Carl"))
        everyone = [ana, ben, carl]
        for p in everyone:
            p.cli("init", "--yes", "--name", p.name)
            until(lambda: p.ask({"cmd": "status"}).get("mounted"), f"{p.name} mounts", 60)
        meet(ben, ana)
        meet(ben, carl)
        prog = program.Program(ben)
        progs.append(prog)
        space = program.start(ben, prog, "Deck")
        prog.send({0: program.SHARE, 1: space})
        q = program.question(ben, "share")
        ben.ask({"cmd": "app-answer", "id": q["id"], "yes": True,
                 "people": [ident(ben, "Ana"), ident(ben, "Carl")], "role": "writer"})
        assert prog.recv().get(0) == 0
        for p in (ana, carl):
            offers = []

            def offered():
                offers[:] = [o for o in p.ask({"cmd": "app-offers"}).get("offers") or [] if o["name"] == "Deck"]
                return offers
            until(offered, f"{p.name} is offered Deck", 60)
            p.ask({"cmd": "app-join", "space": bytes.fromhex(offers[0]["space"])})
        ana_deck = deck(ana)
        carl_whole = ident(ben, "Carl")
        until(lambda: member(ana, ana_deck, carl_whole), "Ana sees Carl in Deck", 120)
        carl_id = carl_whole[:8]
        check("app-members: Carl is no contact of Ana's, shown as Someone",
              (lambda m: not m["contact"] and m["name"] == "Someone")(member(ana, ana_deck, carl_whole)))

        a = window(":186", ana, root, "")
        c = window(":187", carl, root, "")
        screens += [a, c]

        if REPLACED_ONLY:
            # Only the replaced invitation: Ana invites Carl by the
            # interface, by his id, as the window would.
            first = ana.ask({"cmd": "space-invite", "space": ana_deck, "who": carl_id})["id"]
        else:
            # Preferences › Programs: Deck, with Members.
            a.xdo("key", "ctrl+comma")
            time.sleep(1)
            tap(a, "Programs")
            check("Preferences › Programs lists Deck, joined, with Members",
                  until_true(lambda: "Deck" in lines(a) and found(a, "Members of Deck"), 20)
                  or print("  ", lines(a)))
            tap(a, "Members of Deck")
            check("Members lists Carl, as Someone, with Add as a contact",
                  until_true(lambda: found(a, "Add as a contact Someone"), 20) or print("  ", lines(a)))
            check("and Ben, her contact, with nothing to add",
                  any(l.startswith("Ben") for l in lines(a)) and not found(a, "Add as a contact Ben"))
            check("nor beside herself", [p["words"] for p in shown(a) if p["words"].startswith("Add as a contact")]
                  == ["Add as a contact Someone"])
            time.sleep(0.5)
            a.shot("gtk2-21-app-members.png")
            tap(a, "Add as a contact Someone")
            check("the note says so whole, not cut short",
                  until_true(lambda: note_whole(a, INVITED), 6) or print("  ", [
                      p for p in shown(a) if p.get("toast")]))
            check("Add as a contact writes an invitation for Carl, by his id, in Deck",
                  until_true(lambda: [i for i in listed(ana, True)
                                      if bytes.fromhex(i["identity"]).startswith(carl_id)
                                      and bytes.fromhex(i["space"]) == ana_deck], 20)
                  or print("  ", listed(ana, True), carl_whole.hex()))
            first = listed(ana, True)[0]["id"]
            check("his row says he is invited, with Withdraw",
                  until_true(lambda: "Invited to be your contact" in lines(a)
                             and found(a, "Withdraw the invitation for Someone"), 20))
            time.sleep(0.5)
            a.shot("gtk2-21-app-member-invited.png")

        # Carl: the one notice.
        check("Carl's window gives the notice: Ana's own name, from Deck",
              until_true(lambda: NOTICE in lines(c), 90) or print("  ", lines(c)))
        until(lambda: [i for i in listed(carl, False) if i["id"] == first], "Carl's device lists it", 30)

        # Ben's device stops: Carl's cannot hear of a newer one.
        ben.stop()
        newer = ana.ask({"cmd": "space-invite", "space": ana_deck, "who": carl_id})["id"]
        check("Ana writes a newer one, which takes the older's place",
              [i["id"] for i in listed(ana, True)] == [newer] and newer != first)
        check("Carl's device still lists only the older",
              [i["id"] for i in listed(carl, False)] == [first])
        check("and his window still shows its notice", NOTICE in lines(c))
        time.sleep(0.5)
        tap(c, "Accept")
        check("Accept on the older: refused, the notice goes",
              until_true(lambda: NOTICE not in lines(c), 20) or print("  ", lines(c)))
        time.sleep(4)
        check("with nothing said of it yet",
              not any("no longer take" in l for l in lines(c)) or print("  ", lines(c)))
        check("and they are not contacts", "Ana" not in contacts(carl))

        # Ben is back: the newer one reaches Carl, and is accepted.
        start_again(ben)
        second = []

        def contacts_now():
            if NOTICE in lines(c):
                second.append(True)
            return "Ana" in contacts(carl) and "Carl" in contacts(ana)
        check("the newer one, once listed, is accepted: Ana and Carl are contacts",
              until_true(contacts_now, 180) or print("  ", lines(c), listed(carl)))
        check("with no second notice", not second)
        check("Carl's window says so, whole",
              until_true(lambda: any(p["words"].endswith("is now your contact. They call themselves “Ana”.")
                                     and p.get("toast") and p.get("cut") is False for p in shown(c)), 8)
              or print("  ", [p for p in shown(c) if p.get("toast")]))
        c.shot("gtk2-21-newer-accepted.png")
        check("nothing waits on either side", until_true(lambda: not listed(ana) and not listed(carl), 30))
        check("Ana's Members offer nothing more for Carl",
              until_true(lambda: not found(a, "Add as a contact Someone")
                         and not found(a, "Withdraw the invitation for Someone"), 30))
        check("neither window stopped", a.client.poll() is None and c.client.poll() is None)
    except SystemExit as stopped:
        check(f"stopped: {stopped.code}", False)
    finally:
        for p in progs:
            p.close()
        finish(screens, everyone)


if __name__ == "__main__":
    main()
