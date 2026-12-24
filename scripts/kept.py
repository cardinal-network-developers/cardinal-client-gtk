#!/usr/bin/env python3
"""What a lost device did in the person's groups (D334, D338, clients.md
"What the person is told").

Ana has a laptop and a phone. With the phone she takes Cy out of Garden
club, which the laptop follows; starts Allotment with Bo and adds Cy; and
hands Barn on to Bo. Her laptop's window asks, in Barn, whether the last was
her, with Yes, it was me and No, which says what to do; it answers neither.
The phone is lost. In her laptop's window:

- the dialog that asks before the phone is removed says what it did in each
  group, and what becomes of it if somebody might have used it; and the one after, what
  became of it;
- above her chats are the change that stands, with Undo, and each person the
  phone added, with Take them out. Undo has Cy offered Garden club again;
  Take them out, asked first, takes Cy out of Allotment and off the list;
  OK puts the rest aside, and it stays away when the window is opened again;
- Barn is hers again, and says that handing it on was undone and asks
  whether it was her: Yes, it was me makes it Bo's.

Judged by what the services hold and by what the windows show. Same
isolation as scene.py.

    scripts/kept.py [shots-directory]
"""
import subprocess
import sys
import tempfile
import time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
out_arg = sys.argv[1] if len(sys.argv) > 1 else None
sys.argv = sys.argv[:1]
import scene
from scene import BIN, Person, until
import call
from call import check
from copies import pair
from guardians import finish, found, lines, meet, tap, until_true, window

OUT = Path(out_arg or scene.HERE / "shots")
call.OUT = OUT
MAIN = "Cardinal Contact"
# model::KEPT_HEADING, WAS_ME.
KEPT = ("Your lost devices did this in your groups before you removed them. "
        "Look for anything that wasn't you.")
TOOK_OUT = "Your lost Phone removed Cy from Garden club."
ADDED = "Your lost Phone added {} to Allotment. Take them out, if this wasn't you."
HANDED = "Your Phone handed Barn to Bo. Was this you?"
FELL = "Your lost Phone handed Barn to Bo. That was undone. Was it you?"
WAS_ME = "Yes, it was me"


def group(p, name):
    return next((g for g in p.ask({"cmd": "groups"})["groups"]
                 if g["name"] == name and not g.get("ended")), None)


def offer(p, name):
    return next((o for o in p.ask({"cmd": "groups"})["offers"] if o["name"] == name), None)


def members(p, g):
    all_ = p.ask({"cmd": "group-members", "group": bytes.fromhex(g)}).get("members") or []
    return sorted(m["name"] for m in all_ if not m.get("left") and not m.get("taken_out"))


def look(p, who, at):
    """`p` reaches `who` at `at` now, rather than when it next would."""
    subprocess.run([BIN, "contacts", who, "--look", "--at", f"127.0.0.1:{at.port}"], env=p.env,
                   capture_output=True, timeout=30)


def join(p, name):
    until(lambda: offer(p, name), f"{p.name} is offered {name}", 90)
    p.ask({"cmd": "group-join", "group": bytes.fromhex(offer(p, name)["group"])})


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    root = tempfile.mkdtemp(prefix="ck", dir=scene.TMP)
    everyone, screens = [], []
    try:
        for name in ("Ana", "Bo", "Cy"):
            p = Person(root, name)
            everyone.append(p)
            p.cli("init", "--yes", "--name", name)
            until(lambda: p.ask({"cmd": "status"}).get("mounted"), f"{name} mounts", 60)
        laptop, bo, cy = everyone
        phone = Person(root, "Phone")
        everyone.append(phone)
        pair(laptop, phone)
        until(lambda: phone.ask({"cmd": "status"}).get("mounted"), "the phone mounts", 60)
        # Both are named after this computer: the phone is named so.
        key = next(d["key"] for d in laptop.ask({"cmd": "status"})["devices"] if not d.get("this"))
        laptop.ask({"cmd": "device-rename", "device": bytes.fromhex(key), "name": "Phone"})
        until(lambda: any(d["name"] == "Phone" for d in phone.ask({"cmd": "status"})["devices"]),
              "the phone hears its name", 60)
        for p in (bo, cy):
            meet(laptop, p)
        for name, people in (("Garden club", ["Bo", "Cy"]), ("Barn", ["Bo"])):
            laptop.ask({"cmd": "group-create", "name": name, "people": people})
            for p in (bo, cy)[:len(people)]:
                join(p, name)
        until(lambda: all(group(phone, n) and len(members(phone, group(phone, n)["group"])) == k
                          for n, k in (("Garden club", 3), ("Barn", 2))), "the phone has both", 90)

        # What the phone does, each once it is in touch with Bo.
        done = {}

        def does(cmd, name, **more):
            def once():
                look(phone, "Bo", bo)
                g = group(phone, name)
                done.update(phone.ask({"cmd": cmd, "group": bytes.fromhex(g["group"]), **more}))
                return done.get("ok")
            until(once, f"the phone's {cmd} in {name}: {done.get('error')}", 90)
        does("group-remove", "Garden club", who="Cy")
        moved = done["group"]
        until(lambda: (group(laptop, "Garden club") or {}).get("group") == moved, "the laptop follows", 90)
        phone.ask({"cmd": "group-create", "name": "Allotment", "people": ["Bo"]})
        join(bo, "Allotment")
        does("group-add", "Allotment", people=["Cy"])
        until(lambda: look(phone, "Cy", cy) or offer(cy, "Allotment"), "Cy is offered Allotment", 90)
        join(cy, "Allotment")
        until(lambda: group(laptop, "Allotment") and len(members(laptop, group(laptop, "Allotment")["group"])) == 3,
              "the laptop has Allotment, with all three", 90)
        does("group-hand-on", "Barn", who="Bo")
        until(lambda: look(phone, "Bo", bo) or (group(bo, "Barn") or {}).get("take_on"), "Bo is asked", 60)
        bo.ask({"cmd": "group-take-on", "group": bytes.fromhex(group(bo, "Barn")["group"]), "yes": True})
        join(phone, "Barn")
        until(lambda: any(c.get("handed_to") == "Bo" for c in (group(laptop, "Barn") or {}).get("to_confirm") or []),
              "the laptop is told the phone handed Barn on", 90)

        n = window(":110", laptop, root, "")
        screens.append(n)
        tap(n, "Barn")
        check("Barn asks whether handing it on was her (D334)",
              until_true(lambda: HANDED in lines(n) and found(n, WAS_ME) and found(n, "No"), 20)
              or print("  ", lines(n)))
        time.sleep(0.5)
        n.shot("kept-1-was-this-you.png")
        tap(n, "No")
        check("No says what to do: remove the phone, as lost",
              until_true(lambda: any("remove your Phone, say it was lost or stolen, and that somebody else could have used it" in x for x in lines(n)), 10)
              or print("  ", lines(n)))
        time.sleep(0.5)
        n.shot("kept-2-not-me.png")
        phone.stop()
        everyone.remove(phone)
        tap(n, "Your devices", nth=-1)
        tap(n, "Remove…")
        tap(n, "It was lost or stolen")
        check("before the phone is removed, what it did is said, and what becomes of it if somebody might have used it",
              until_true(lambda: any("Phone removed Cy from Garden club. That stays so" in x
                                     and "Phone handed Barn to Bo. If somebody might have used it, that is undone" in x
                                     for x in lines(n)), 20) or print("  ", lines(n)))
        time.sleep(0.5)
        n.shot("kept-3-before.png")
        tap(n, "Yes, or I'm not sure")
        check("the phone is removed",
              until_true(lambda: all(d["name"] != "Phone" for d in laptop.ask({"cmd": "status"})["devices"]), 30))
        check("and what became of each is said after",
              until_true(lambda: any(TOOK_OUT in x and "Your lost Phone handed Barn to Bo. That was undone." in x
                                     and "Your lost Phone added Cy to Allotment" in x for x in lines(n)), 20)
              or print("  ", lines(n)))
        time.sleep(0.5)
        n.shot("kept-4-after.png")
        tap(n, "OK", nth=-1)

        # Above her chats.
        check("above her chats: what stands, with Undo, and whom the phone added, with Take them out",
              until_true(lambda: KEPT in lines(n) and TOOK_OUT in lines(n)
                         and ADDED.format("Cy") in lines(n) and ADDED.format("Bo") in lines(n)
                         and found(n, "Undo") and len(found(n, "Take them out", sensitive=None)) == 2, 30)
              or print("  ", lines(n)))
        time.sleep(0.5)
        n.shot("kept-5-list.png")
        tap(n, "Undo")
        check("Undo has Cy offered Garden club again",
              until_true(lambda: look(laptop, "Cy", cy) or offer(cy, "Garden club"), 90))
        # Cy's is the one beside the line that names him.
        # The list is drawn anew as the undoing is done: a click on what it
        # replaces is lost. Undo is gone from it, then the button is there.
        until(lambda: not found(n, "Undo", sensitive=None), "the list says it is undone", 20)
        time.sleep(0.6)
        at = next(p for p in found(n, ADDED.format("Cy"), label=True))
        near = min(found(n, "Take them out"), key=lambda p: abs(p["y"] - at["y"]))
        n.click((int(near["x"]), int(near["y"])))
        check("Take them out asks first",
              until_true(lambda: found(n, "Take out"), 10)
              and "Cy" in members(laptop, group(laptop, "Allotment")["group"]))
        time.sleep(0.5)
        n.shot("kept-6-take-out.png")
        tap(n, "Take out", nth=-1)
        check("Cy is out of Allotment",
              until_true(lambda: members(laptop, group(laptop, "Allotment")["group"]) == ["Bo", "You"], 60)
              or print("  ", members(laptop, group(laptop, "Allotment")["group"])))
        check("and off the list, Bo still on it",
              until_true(lambda: ADDED.format("Cy") not in lines(n) and ADDED.format("Bo") in lines(n), 30)
              or print("  ", lines(n)))
        tap(n, "OK")
        check("OK puts the rest aside",
              until_true(lambda: KEPT not in lines(n), 20)
              and not laptop.ask({"cmd": "recover"}).get("kept_members")
              and not laptop.ask({"cmd": "recover"}).get("kept_changes"))

        n.close()
        screens.remove(n)
        n = window(":110", laptop, root, "")
        screens.append(n)
        time.sleep(3)
        check("opened again, the window lists none of it", KEPT not in lines(n))

        # Barn, handed on by the lost phone: hers again until she says.
        tap(n, "Barn")
        check("Barn is hers again, and asks whether it was her",
              until_true(lambda: FELL in lines(n) and found(n, WAS_ME), 30) or print("  ", lines(n)))
        time.sleep(0.5)
        n.shot("kept-7-was-it-you.png")
        tap(n, WAS_ME)
        # Bo's, with a place for her in it, as when anyone hands a group on.
        check("Yes, it was me makes it Bo's, and offers her to stay in it",
              until_true(lambda: look(laptop, "Bo", bo) or (offer(laptop, "Barn") and not group(laptop, "Barn")), 60)
              and (group(bo, "Barn") or {}).get("role") == "owner"
              or print("  ", group(laptop, "Barn"), laptop.ask({"cmd": "groups"})["offers"]))
        check("and it asks no more",
              until_true(lambda: FELL not in lines(n) and not found(n, WAS_ME), 20) or print("  ", lines(n)))
        time.sleep(3)
        n.shot("kept-8-handed-on.png")
        check("nor does the list at the top put to her what she said was her",
              KEPT not in lines(n) and not laptop.ask({"cmd": "recover"}).get("kept_changes")
              or print("  ", lines(n), laptop.ask({"cmd": "recover"}).get("kept_changes")))
    except SystemExit as stopped:
        check(f"stopped: {stopped.code}", False)
    finally:
        finish(screens, everyone)


if __name__ == "__main__":
    main()
