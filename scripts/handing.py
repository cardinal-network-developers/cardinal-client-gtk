#!/usr/bin/env python3
"""A group started fresh and handed on, by real clicks (D293-D295, D298).
Ana owns Barn, with Bo and Cy; her phone writes there, and a message of
hers is deleted. In About the group she starts Barn fresh, after a dialog
that says deleted things are left behind: everyone follows, with what was
there and without what was deleted, and Bo's window says it was a fresh
start that left deleted things behind (D305). She removes her phone from
Your devices as no longer used: the dialog that asks first says what of
it the fresh start carried (the service's preview, D305), and the one
after says it again, with Delete its messages, which deletes them there. Then she asks
Bo, from the menu beside him, to take Barn on: About the group says he
hasn't yet, with Withdraw, which takes the ask back; asked again, Bo's
window shows the ask in spaces.md's words, with Take it on, and his yes
hands Barn to him. Ana, the old owner, is offered it as everyone is
(D311): her window says "You handed Barn to Bo." with Stay in it, which
makes her an admin of it; and Cy is offered it, handed on. Judged by what the services hold, and by what the windows show. Same
isolation as scene.py.

    scripts/handing.py [shots-directory]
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
from copies import pair
from guardians import finish, found, lines, meet, tap, until_true, window

OUT = Path(out_arg or scene.HERE / "shots")
call.OUT = OUT
FRESH_SAYS = ("Everyone in Barn goes on in a fresh start of it, with the same roles and what is there "
              "now. Messages and files that were deleted are left behind, and can't be brought back "
              "there. Whoever you add afterwards sees only what is there from then on.")
CARRIED = "What Phone wrote in Barn before the group moved on stays there: 1 message."
ASKED = "Bo hasn't taken it on yet."
TAKE_ON = "Ana wants to hand Barn to you. You would look after it. Take it on?"
# D305: the note of a move that was a fresh start, to those it moved.
FRESH_NOTE = ("Ana started Barn fresh. Messages and files that were deleted were left behind, and "
              "can't be brought back here.")


def barn(p):
    """Barn as `p`'s service lists it, or None."""
    return next((g for g in p.ask({"cmd": "groups"})["groups"] if g["name"] == "Barn"), None)


def texts(p, group):
    return [m["text"] for m in p.ask({"cmd": "messages", "group": bytes.fromhex(group)}).get("messages") or []]


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    root = tempfile.mkdtemp(prefix="ch", dir=scene.TMP)
    everyone, screens = [], []
    try:
        ana, bo, cy = (Person(root, n) for n in ("Ana", "Bo", "Cy"))
        everyone = [ana, bo, cy]
        for p in everyone:
            p.cli("init", "--yes", "--name", p.name)
            until(lambda: p.ask({"cmd": "status"}).get("mounted"), f"{p.name} mounts", 60)
        phone = Person(root, "Phone")
        everyone.append(phone)
        pair(ana, phone)
        until(lambda: phone.ask({"cmd": "status"}).get("mounted"), "the phone mounts", 60)
        key = next(d["key"] for d in ana.ask({"cmd": "status"})["devices"] if not d.get("this"))
        ana.ask({"cmd": "device-rename", "device": bytes.fromhex(key), "name": "Phone"})
        for p in (bo, cy):
            meet(ana, p)
        g = ana.ask({"cmd": "group-create", "name": "Barn", "people": ["Bo", "Cy"]})["group"]
        for p in (bo, cy):
            until(lambda: any(o["name"] == "Barn" for o in p.ask({"cmd": "groups"})["offers"]),
                  f"{p.name} is offered Barn", 60)
            p.ask({"cmd": "group-join", "group": bytes.fromhex(g)})
        until(lambda: phone.ask({"cmd": "say", "group": bytes.fromhex(g), "text": "from the phone"}).get("ok"),
              "the phone writes in Barn", 90)
        ana.ask({"cmd": "say", "group": bytes.fromhex(g), "text": "a slip"})
        until(lambda: "from the phone" in texts(ana, g) and "from the phone" in texts(bo, g),
              "Ana and Bo have what the phone wrote", 90)
        slip = next(m["id"] for m in ana.ask({"cmd": "messages", "group": bytes.fromhex(g)})["messages"]
                    if m["text"] == "a slip")
        ana.ask({"cmd": "delete-message", "group": bytes.fromhex(g), "id": bytes.fromhex(slip)})

        # D294: started fresh from About the group, asked first.
        a = window(":176", ana, root, "")
        screens.append(a)
        tap(a, "Barn")
        time.sleep(0.8)
        tap(a, "Details")
        check("About the group offers its owner Start fresh…",
              until_true(lambda: found(a, "Start fresh…"), 20))
        tap(a, "Start fresh…")
        check("which asks first, saying deleted things are left behind",
              until_true(lambda: FRESH_SAYS in lines(a), 20))
        time.sleep(0.5)
        a.shot("handing-1-start-fresh.png")
        check("nothing changes before it is answered", barn(ana)["group"] == g)
        tap(a, "Start fresh")
        check("Start fresh moves Barn on",
              until_true(lambda: (barn(ana) or {}).get("group") not in (None, g), 30))
        fresh = barn(ana)["group"]
        check("everyone follows",
              until_true(lambda: all((barn(p) or {}).get("group") == fresh for p in (bo, cy)), 60))
        check("with what was there, and without what was deleted",
              until_true(lambda: "from the phone" in texts(bo, fresh) and "a slip" not in texts(bo, fresh), 30))
        check("Bo's service says the move was a fresh start",
              until_true(lambda: ((barn(bo) or {}).get("moved") or {}).get("fresh") is True, 30))
        b = window(":177", bo, root, "")
        screens.append(b)
        tap(b, "Barn")
        check("Bo's window says it was a fresh start, which left deleted things behind",
              until_true(lambda: FRESH_NOTE in lines(b), 30))
        time.sleep(0.5)
        b.shot("handing-1b-bo-fresh.png")

        # D295: the phone removed; what the fresh start carried of it is
        # said, and its messages deleted there on the person's word.
        phone.stop()
        everyone.remove(phone)
        tap(a, "Your devices")
        tap(a, "Remove…")
        check("the dialog that asks first says what of it the fresh start carried",
              until_true(lambda: any(CARRIED in x for x in lines(a)) and found(a, "I no longer use it"), 20))
        check("before anything is removed",
              any(d["name"] == "Phone" for d in ana.ask({"cmd": "status"})["devices"]))
        time.sleep(0.5)
        a.shot("handing-1c-remove-preview.png")
        tap(a, "I no longer use it")
        check("Your devices removes the phone",
              until_true(lambda: all(d["name"] != "Phone" for d in ana.ask({"cmd": "status"})["devices"]), 30))
        check("and says what of it the fresh start carried, with Delete its messages",
              until_true(lambda: any(CARRIED in x for x in lines(a)) and found(a, "Delete its messages"), 20))
        time.sleep(0.5)
        a.shot("handing-2-carried.png")
        tap(a, "Delete its messages")
        check("which deletes them in Barn",
              until_true(lambda: "from the phone" not in texts(ana, fresh), 30))
        check("for everyone", until_true(lambda: "from the phone" not in texts(bo, fresh), 60))

        # D293: Bo asked from the menu beside him, the ask taken back, and
        # asked again; his window asks him, and his yes hands Barn on.
        tap(a, "Barn")
        time.sleep(0.8)
        # Details may still be open beside the conversation.
        if not until_true(lambda: found(a, "What to do about Bo"), 3):
            tap(a, "Details")
        tap(a, "What to do about Bo")
        tap(a, "Hand the group on…")
        check("asking says the group sees it",
              until_true(lambda: any("Everyone in Barn can see that you asked." in x for x in lines(a)), 20))
        a.shot("handing-3-ask.png")
        tap(a, "Ask", nth=-1)
        bo_id = next(m["id"] for m in ana.ask({"cmd": "group-members", "group": bytes.fromhex(fresh)})["members"]
                     if m["name"] == "Bo")
        check("the service lists Bo as asked, by his id",
              until_true(lambda: (barn(ana) or {}).get("asked_take_on_ids") == [bo_id], 30))
        check("About the group says he hasn't taken it on yet, with Withdraw",
              until_true(lambda: ASKED in lines(a) and found(a, "Withdraw"), 20))
        a.shot("handing-4-asked.png")
        until(lambda: (barn(bo) or {}).get("take_on"), "Bo's device hears the ask", 60)
        tap(a, "Withdraw")
        check("Withdraw takes the ask back",
              until_true(lambda: not (barn(ana) or {}).get("asked_take_on"), 30))
        check("and Bo's device no longer has it",
              until_true(lambda: not (barn(bo) or {}).get("take_on"), 60))
        tap(a, "What to do about Bo")
        tap(a, "Hand the group on…")
        tap(a, "Ask", nth=-1)
        until(lambda: (barn(ana) or {}).get("asked_take_on"), "Bo is asked again", 30)
        check("Bo's window asks him, in spaces.md's words, with Take it on",
              until_true(lambda: TAKE_ON in lines(b) and found(b, "Take it on"), 60))
        b.shot("handing-5-bo-asked.png")
        tap(b, "Take it on")
        check("his yes hands Barn on to him",
              until_true(lambda: (barn(bo) or {}).get("group") not in (None, fresh)
                         and barn(bo).get("role") == "owner", 90))
        # The old owner is offered it as everyone is (D311): her window says
        # so in the service's words, with Stay in it, which joins it.
        check("Ana is offered it too, in the service's words, with Stay in it",
              until_true(lambda: "You handed Barn to Bo." in lines(a) and found(a, "Stay in it"), 90)
              or print("  ", lines(a)))
        a.shot("handing-6-ana-offered.png")
        tap(a, "Stay in it")
        check("Stay in it: Ana's device follows, Ana an admin",
              until_true(lambda: (barn(ana) or {}).get("group") == barn(bo)["group"]
                         and barn(ana).get("role") == "admin", 90))
        check("and Cy is offered it, handed on",
              until_true(lambda: any(o.get("handed_on") and o.get("was") == fresh
                                     for o in cy.ask({"cmd": "groups"})["offers"]), 90))
        time.sleep(1)
        b.shot("handing-7-bo-owns.png")
        check("neither window stopped", a.client.poll() is None and b.client.poll() is None)
    except SystemExit as stopped:
        check(f"stopped: {stopped.code}", False)
    finally:
        finish(screens, everyone)


if __name__ == "__main__":
    main()
