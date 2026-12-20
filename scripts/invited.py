#!/usr/bin/env python3
"""Contacts from a shared space (D324), by real clicks. Ana's Club has Bo,
Cy and Dee, her contacts, who are not each other's; her Loft has Bo and
Cy too. In Club's Details Bo's window offers Add as a contact beside Cy
and Dee, never beside Ana; he adds Cy: the row says she is invited, with
Withdraw, which takes it back, and he adds her again; his Invitations
list (the menu) shows his own, waiting, with Withdraw. Cy's window gives
one notice, "“Bo” would like to be a contact (as they call themselves),
from Club.", with Loft shared, Accept and No thanks; No thanks tells Bo
nothing and the notice goes; Bo invites her again, and nothing more is
said. Dee invites her too, and her notice's Accept makes them contacts.
Cy's Invitations list shows Bo's, declined, with Accept, which makes them
contacts; then Bo's row has nothing more to add. Judged by what the
services hold, and by what the windows show. Same isolation as scene.py.

    scripts/invited.py [shots-directory]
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
from guardians import finish, found, lines, meet, tap, until_true, window

OUT = Path(out_arg or scene.HERE / "shots")
call.OUT = OUT
NOTICE_BO = "“Bo” would like to be a contact (as they call themselves), from Club."
NOTICE_DEE = "“Dee” would like to be a contact (as they call themselves), from Club."
SHARED = "You are also both in Loft."
DECLINED = "You said no to it. You can still accept it."


def group(p, name):
    return next((g for g in p.ask({"cmd": "groups"})["groups"] if g["name"] == name), None)


def listed(p, mine=None):
    out = p.ask({"cmd": "space-invitations"}).get("invitations") or []
    return [i for i in out if mine is None or bool(i.get("mine")) == mine]


def contacts(p):
    return {c["name"] for c in p.ask({"cmd": "contacts"})["contacts"]}


def member_id(p, g, name):
    for m in p.ask({"cmd": "group-members", "group": bytes.fromhex(g)})["members"]:
        if m["name"].strip("“”") == name:
            return bytes.fromhex(m["id"])
    return None


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    root = tempfile.mkdtemp(prefix="ci", dir=scene.TMP)
    everyone, screens = [], []
    try:
        ana, bo, cy, dee = (Person(root, n) for n in ("Ana", "Bo", "Cy", "Dee"))
        everyone = [ana, bo, cy, dee]
        for p in everyone:
            p.cli("init", "--yes", "--name", p.name)
            until(lambda: p.ask({"cmd": "status"}).get("mounted"), f"{p.name} mounts", 60)
        for p in (bo, cy, dee):
            meet(ana, p)
        made = {}
        for name, them in (("Club", (bo, cy, dee)), ("Loft", (bo, cy))):
            made[name] = ana.ask({"cmd": "group-create", "name": name,
                                  "people": [p.name for p in them]})["group"]
            for p in them:
                until(lambda: any(o["name"] == name for o in p.ask({"cmd": "groups"})["offers"]),
                      f"{p.name} is offered {name}", 60)
                p.ask({"cmd": "group-join", "group": bytes.fromhex(made[name])})
        club = made["Club"]
        until(lambda: member_id(bo, club, "Cy") and member_id(bo, club, "Dee")
              and member_id(dee, club, "Cy"), "everyone sees everyone in Club", 90)

        b = window(":178", bo, root, "")
        c = window(":179", cy, root, "")
        screens += [b, c]

        # Bo, in Club's Details: Add as a contact beside those who are not.
        tap(b, "Club")
        time.sleep(0.8)
        tap(b, "Details")
        check("Club's members offer Bo Add as a contact beside Cy and Dee",
              until_true(lambda: found(b, "Add as a contact Cy") and found(b, "Add as a contact Dee"), 30))
        check("and never beside Ana, his contact", not found(b, "Add as a contact Ana"))
        tap(b, "Add as a contact Cy")
        check("Add as a contact writes an invitation for Cy in Club (space-invite)",
              until_true(lambda: [i for i in listed(bo, True) if i["space"] == club], 20))
        check("her row says she is invited, with Withdraw",
              until_true(lambda: "Invited to be your contact" in lines(b)
                         and found(b, "Withdraw the invitation for Cy"), 20))
        b.shot("gtk2-20-member-invited.png")
        tap(b, "Withdraw the invitation for Cy")
        check("Withdraw takes it back", until_true(lambda: not listed(bo, True), 20))
        check("and Add as a contact is back", until_true(lambda: found(b, "Add as a contact Cy"), 20))
        tap(b, "Add as a contact Cy")
        until(lambda: listed(bo, True), "Bo invites Cy again", 20)
        first = listed(bo, True)[0]["id"]
        tap(b, "Menu")
        time.sleep(0.6)
        tap(b, "Invitations")
        check("Bo's Invitations list shows his own, waiting, with Withdraw",
              until_true(lambda: "In Club. Waiting for them to accept." in lines(b)
                         and found(b, "Withdraw the invitation for Cy"), 20))
        b.shot("gtk2-20-invitations-yours.png")
        tap(b, "Done")

        # Cy: one notice, with what else they share.
        check("Cy's window gives the notice: Bo's own name, from Club",
              until_true(lambda: NOTICE_BO in lines(c), 90) or print("  ", lines(c)))
        check("with Loft, which they also share", SHARED in lines(c))
        check("Accept and No thanks", found(c, "Accept") and found(c, "No thanks"))
        check("one notice", lines(c).count(NOTICE_BO) == 1)
        time.sleep(0.5)
        c.shot("gtk2-20-invitation-notice.png")
        tap(c, "No thanks")
        check("No thanks: declined, and still listed for Cy",
              until_true(lambda: [i for i in listed(cy, False) if i.get("declined")], 20))
        check("the notice goes", until_true(lambda: NOTICE_BO not in lines(c), 20))
        check("Bo is told nothing: his is still waiting", [i["id"] for i in listed(bo, True)] == [first])
        # A newer one from Bo: no second notice.
        bo.ask({"cmd": "space-invite", "space": bytes.fromhex(club), "who": member_id(bo, club, "Cy")})
        check("Bo writes a newer one, which takes the older's place",
              until_true(lambda: [i["id"] for i in listed(cy, False)] not in ([], [first]), 90))
        time.sleep(6)
        check("and Cy's window says nothing more of Bo", NOTICE_BO not in lines(c))

        # Dee invites her too; the notice's Accept makes them contacts.
        dee.ask({"cmd": "space-invite", "space": bytes.fromhex(club), "who": member_id(dee, club, "Cy")})
        check("Dee's invitation is its own notice",
              until_true(lambda: NOTICE_DEE in lines(c), 90) or print("  ", lines(c)))
        tap(c, "Accept")
        check("Accept: Cy and Dee are contacts",
              until_true(lambda: "Dee" in contacts(cy) and "Cy" in contacts(dee), 60))
        check("and the notice goes", until_true(lambda: NOTICE_DEE not in lines(c), 20))

        # The Invitations list: Bo's, declined, with Accept.
        tap(c, "Menu")
        time.sleep(0.6)
        tap(c, "Invitations")
        check("Cy's Invitations list shows Bo's, from Club, declined, with Accept",
              until_true(lambda: "“Bo”" in lines(c) and "From Club" in lines(c) and DECLINED in lines(c)
                         and found(c, "Accept Bo"), 20) or print("  ", lines(c)))
        check("with Loft, which they also share", SHARED in lines(c))
        time.sleep(0.5)
        c.shot("gtk2-20-invitations.png")
        tap(c, "Accept Bo")
        check("Accept: Cy and Bo are contacts",
              until_true(lambda: "Bo" in contacts(cy) and "Cy" in contacts(bo), 60))
        check("the list has nothing left", until_true(
            lambda: any(l.startswith("Nobody in the spaces you share") for l in lines(c)), 20))
        check("for either", until_true(lambda: not listed(bo) and not listed(cy), 30))
        tap(c, "Done")
        check("Bo's row for Cy offers nothing more to add",
              until_true(lambda: not found(b, "Add as a contact Cy")
                         and not found(b, "Withdraw the invitation for Cy"), 30))
        check("neither window stopped", b.client.poll() is None and c.client.poll() is None)
    except SystemExit as stopped:
        check(f"stopped: {stopped.code}", False)
    finally:
        finish(screens, everyone)


if __name__ == "__main__":
    main()
