#!/usr/bin/env python3
"""An application's space's members (`app-members`, 236) and invitations
no longer taken (node round 1220d; round 1220f), by real clicks. Ben's
program (scripts/program.py, Guests) shares Deck with Ana and Carl, his
contacts, who are not each other's:

- Preferences › Programs lists Deck, joined, with Members: its dialog
  lists Ben, her contact, the owner, and Carl, who gives no name in Deck,
  as "someone in Deck" with the start of his id beneath, and Add as a
  contact beside him alone; Add as a contact writes an invitation for
  Carl, by his id, in Deck, and says so in a note shown whole, never cut
  short; his row then says he is invited, with Withdraw;
- Carl's window gives the one notice. With Ben's device stopped, Ana
  withdraws it, which Carl's device cannot hear of; Accept is refused at
  once ("they no longer take that invitation…"): the notice goes, with
  nothing said until about 30 s later, said once. Ana invites him again
  after that: no replacement, so the window neither accepts it nor gives
  a second notice; it waits in Invitations, with Accept;
- With Ben's device stopped again, Ana writes a newer one; Accept in
  Invitations on the one it replaced is refused at once; Ben is back, and
  the newer one, listed within about 30 s, is accepted, with no notice:
  Ana and Carl are contacts; Ana's Members then offer nothing more for
  Carl.

Judged by what the services hold, and what the windows show. Same
isolation as scene.py.

    scripts/app_members.py [shots-directory]

APP_MEMBERS_REPLACED=1 takes only the invitations' part, Ana's first
invitation written by the interface: for a window that has no Members.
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
# someone in Deck, told apart by the start of his id, which is what the
# window sends.
HOLDS_S = 30


def unheard(short):
    """How Ana's window names Carl: where he is, and the start of his id."""
    h = short.hex()
    return f"someone in Deck (id {h[:4]} {h[4:8]})"


def invited_line(name):
    return f"You invited {name} to be a contact. They are told once, and can say yes when they like."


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
        check("app-members: Carl is no contact of Ana's, named Someone by the service",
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
            carl_said = unheard(carl_id)
            check("Members lists Carl, as someone in Deck, with Add as a contact",
                  until_true(lambda: found(a, f"Add as a contact {carl_said}"), 20) or print("  ", lines(a)))
            check("with the start of his id beneath, to tell him apart",
                  f"id {carl_id.hex()[:4]} {carl_id.hex()[4:8]}" in lines(a)
                  and "someone in Deck" in lines(a) and "Someone" not in lines(a))
            check("and Ben, her contact, with nothing to add",
                  any(l.startswith("Ben") for l in lines(a)) and not found(a, "Add as a contact Ben"))
            check("nor beside herself", [p["words"] for p in shown(a) if p["words"].startswith("Add as a contact")]
                  == [f"Add as a contact {carl_said}"])
            time.sleep(0.5)
            a.shot("gtk2-22-app-members.png")
            tap(a, f"Add as a contact {carl_said}")
            check("the note says so whole, not cut short",
                  until_true(lambda: note_whole(a, invited_line(carl_said)), 6) or print("  ", [
                      p for p in shown(a) if p.get("toast")]))
            check("Add as a contact writes an invitation for Carl, by his id, in Deck",
                  until_true(lambda: [i for i in listed(ana, True)
                                      if bytes.fromhex(i["identity"]).startswith(carl_id)
                                      and bytes.fromhex(i["space"]) == ana_deck], 20)
                  or print("  ", listed(ana, True), carl_whole.hex()))
            first = listed(ana, True)[0]["id"]
            check("his row says he is invited, with Withdraw",
                  until_true(lambda: "Invited to be your contact" in lines(a)
                             and found(a, f"Withdraw the invitation for {carl_said}"), 20))
            time.sleep(0.5)
            a.shot("gtk2-22-app-member-invited.png")

        # Carl: the one notice.
        check("Carl's window gives the notice: Ana's own name, from Deck",
              until_true(lambda: NOTICE in lines(c), 90) or print("  ", lines(c)))
        until(lambda: [i for i in listed(carl, False) if i["id"] == first], "Carl's device lists it", 30)

        # A withdrawal, then a later invitation: no replacement (round
        # 1220f). Ben's device stops: Carl's cannot hear of the withdrawal.
        ben.stop()
        ana.ask({"cmd": "space-invitation-withdraw", "id": first})
        check("Ana withdraws it", not listed(ana, True))
        check("Carl's device still lists it", [i["id"] for i in listed(carl, False)] == [first])
        check("and his window still shows its notice", NOTICE in lines(c))
        time.sleep(0.5)
        tap(c, "Accept")
        refused = time.time()
        check("Accept on the withdrawn one: refused, the notice goes",
              until_true(lambda: NOTICE not in lines(c), 20) or print("  ", lines(c)))
        start_again(ben)
        check("with nothing said of it at first",
              not any("no longer take" in l for l in lines(c)) or print("  ", lines(c)))
        said_at = []

        def said_why():
            if any("no longer take" in p["words"] and p.get("toast") for p in shown(c)):
                said_at.append(time.time() - refused)
            return said_at
        check(f"about {HOLDS_S} s on, why nothing happened is said",
              until_true(said_why, HOLDS_S + 25) and said_at[0] >= HOLDS_S - 2
              or print("  ", said_at, lines(c)))
        print(f"  (said {said_at[:1]} s after the refusal)")
        time.sleep(max(0.0, refused + HOLDS_S + 3 - time.time()))
        later = ana.ask({"cmd": "space-invite", "space": ana_deck, "who": carl_id})["id"]
        check("Ana invites him again, later", [i["id"] for i in listed(ana, True)] == [later])
        check("Carl's device lists the later one",
              until_true(lambda: [i["id"] for i in listed(carl, False)] == [later], 120)
              or print("  ", listed(carl)))
        time.sleep(8)
        check("which is no replacement: not accepted",
              "Ana" not in contacts(carl) and [i["id"] for i in listed(carl, False)] == [later])
        check("nor noticed: Ana's one notice was given", NOTICE not in lines(c) or print("  ", lines(c)))
        tap(c, "Menu")
        time.sleep(0.6)
        tap(c, "Invitations")
        check("it waits in Invitations, with Accept",
              until_true(lambda: found(c, "Accept Ana") and "From Deck" in lines(c), 20)
              or print("  ", lines(c)))
        time.sleep(0.5)
        c.shot("gtk2-22-later-waits.png")

        # A replacement: Ben's device stops again, and Ana writes a newer
        # one, which Carl's device cannot hear of.
        ben.stop()
        newer = ana.ask({"cmd": "space-invite", "space": ana_deck, "who": carl_id})["id"]
        check("Ana writes a newer one, which takes the later's place",
              [i["id"] for i in listed(ana, True)] == [newer] and newer != later)
        check("Carl's device still lists only the later",
              [i["id"] for i in listed(carl, False)] == [later])
        tap(c, "Accept Ana")
        refused = time.time()
        check("Accept in Invitations on the replaced one: refused, it leaves the list",
              until_true(lambda: not found(c, "Accept Ana"), 20) or print("  ", lines(c)))
        check("and they are not contacts", "Ana" not in contacts(carl))
        start_again(ben)
        second, arrived = [], []

        def contacts_now():
            if NOTICE in lines(c):
                second.append(True)
            if not arrived and newer in [i["id"] for i in listed(carl, False)]:
                arrived.append(time.time() - refused)
            return "Ana" in contacts(carl) and "Carl" in contacts(ana)
        check(f"the newer one, listed within about {HOLDS_S} s, is accepted: Ana and Carl are contacts",
              until_true(contacts_now, HOLDS_S + 30) or print("  ", lines(c), listed(carl)))
        print(f"  (accepted {time.time() - refused:.1f} s after the refusal; listed at {arrived})")
        check("with no second notice", not second)
        check("Carl's window says so, whole",
              until_true(lambda: any(p["words"].endswith("is now your contact. They call themselves “Ana”.")
                                     and p.get("toast") and p.get("cut") is False for p in shown(c)), 8)
              or print("  ", [p for p in shown(c) if p.get("toast")]))
        c.shot("gtk2-22-newer-accepted.png")
        tap(c, "Done")
        check("nothing waits on either side", until_true(lambda: not listed(ana) and not listed(carl), 30))
        if not REPLACED_ONLY:
            check("Ana's Members offer nothing more for Carl",
                  until_true(lambda: not found(a, f"Add as a contact {carl_said}")
                             and not found(a, f"Withdraw the invitation for {carl_said}"), 30))
        check("neither window stopped", a.client.poll() is None and c.client.poll() is None)
    except SystemExit as stopped:
        check(f"stopped: {stopped.code}", False)
    finally:
        for p in progs:
            p.close()
        finish(screens, everyone)


if __name__ == "__main__":
    main()
