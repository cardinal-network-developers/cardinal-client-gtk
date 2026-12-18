#!/usr/bin/env python3
"""Adding people to a call (D92 to D94), by real clicks, judged by what the
services hold. Same isolation as scene.py; tones for microphones, the test
picture for cameras.

Ana calls Bo. Add people on the call's page, Cy: one sheet says that a
group call with them is started, that this call ends, and that everyone,
Bo included, is rung and joins by answering. On yes the call between two
ends, a group made for the call holds Ana, Bo and Cy, and both are rung in
it; each answers. Add people again, Dee: Ana is told that Dee will see the
group's whole history (D254); on yes Dee is added and rung into the call under way, and
Bo and Cy are not rung again. On the group call there is one button to its
people, Who is in it, and no Add people beside it: it opens, over the
call, who is in the group, each on the call or with Ring, and Add people.
Cy leaves the call: beside her, Ring rings her alone into it. Ana's camera
on, the same button is in the compact row over the picture, and its list
opens over the picture, nothing stacked below it: Cy leaves again, and Ring
rings her in again. In Bo's window, Bo being no admin, Add people in the
list cannot be clicked and says who can add people.

    scripts/call_add.py [shots-directory]
"""
import os
import shutil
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
from call import check, results
import guardians
from guardians import found, lines, tap, until_true
import call_groups
from call_groups import answer, tap_last, meet, group, offer, the_call, shown_as, keep_shot
from video import drawn, stir

# This drive says each device's conditions itself (`conditions`, on a
# connection held open: scene.py); a window says nothing of them, since a
# window's word replaces the drive's (D291).
os.environ.setdefault("CARDINAL_UI_METERED", "none")

OUT = Path(out_arg or scene.HERE / "shots")
call.OUT = OUT
guardians.OUT = OUT


def close_list(screen):
    """Closes the list of who is in the call, as Escape does."""
    for _ in range(3):
        if not found(screen, "On the call", "Cardinal Contact", sensitive=None, label=True):
            return
        screen.xdo("key", "Escape")
        time.sleep(0.8)
    check("the list of who is in the call closes", False)


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    os.environ["CARDINAL_UI_CAMERA"] = "test"
    root = tempfile.mkdtemp(prefix="cga", dir=scene.TMP)
    people, screens = [], []
    try:
        ana, bo, cy, dee = (Person(root, n) for n in ("Ana", "Bo", "Cy", "Dee"))
        people = [ana, bo, cy, dee]
        for p in people:
            p.cli("init", "--yes", "--name", p.name)
            until(lambda: p.ask({"cmd": "status"}).get("mounted"), f"{p.name} mounts")
            p.ask({"cmd": "conditions", "plugged_in": False, "metered": False})
        meet(ana, bo)
        meet(ana, cy)
        meet(ana, dee)

        a = guardians.window(":183", ana, root, "person:Bo")
        screens = [a]

        # A call between two.
        a.press("call")
        until(lambda: the_call(bo).get("state") == "ringing", "bo is rung", 20)
        first = the_call(bo)["id"]
        answer(bo)
        until(lambda: the_call(ana).get("state") == "live", "the call is live", 20)
        check("a call between two has Add people", until_true(lambda: "add_people" in a.buttons(), 10))
        a.press("add_people")
        time.sleep(0.8)
        tap_last(a, "Cy", "Add people to this call")
        tap(a, "Add people", "Add people to this call")
        time.sleep(0.8)
        says = ("A group call with Bo and Cy is started, and this call ends. Everyone, Bo included, "
                "is rung and joins by answering.")
        check("one sheet says what happens before anything is done",
              until_true(lambda: says in lines(a, "Cardinal Contact"), 10)
              and the_call(ana).get("state") == "live" and the_call(ana).get("group") is None)
        keep_shot(a, "call-groups-add-people.png")
        tap(a, "Start group call", "Cardinal Contact")
        made = lambda: [g for g in call_groups.groups(ana)["groups"] if g.get("for_call")]
        until(made, "a group made for the call", 20)
        gid = made()[0]["group"]
        check("on yes, a group made for the call holds the three",
              made()[0]["members"] == 3 and made()[0]["name"] == "Ana, Bo, Cy")
        until(lambda: the_call(ana).get("group") == gid, "ana calls the group", 15)
        check("the call between two ends and the group's call starts", the_call(ana).get("id") != first)
        for p in (bo, cy):
            until(lambda: the_call(p).get("state") == "ringing" and the_call(p).get("group") == gid,
                  f"{p.name} is rung in the group", 40)
        check("Bo, who was on the call, is rung in the group, and so is Cy; each joins by answering",
              the_call(bo).get("joins") is True and the_call(cy).get("joins") is True)
        for p in (bo, cy):
            answer(p)
            until(lambda: the_call(p).get("state") == "live", f"{p.name} is on the group call", 20)
        check("both are on the group call", group(bo, gid) is not None and group(cy, gid) is not None)
        call_id = the_call(ana)["id"]
        time.sleep(3)
        a.shot("call-add-group-live.png")

        # One button to the call's people: Who is in it, which opens who
        # is in the group over the call, with Add people in it.
        check("a group call has one button to its people, Who is in it, and no Add people beside it",
              until_true(lambda: "who_is_in_it" in a.buttons() and "add_people" not in a.buttons(), 10)
              and found(a, "Who is in it", "Cardinal Contact"))
        check("nothing of the group's people is laid out under the call",
              not found(a, "On the call", "Cardinal Contact", sensitive=None, label=True)
              and not found(a, "Add people", "Cardinal Contact", sensitive=None))
        a.press("who_is_in_it")
        check("it opens who is in the group: Bo and Cy, each on the call, and Add people for Ana",
              until_true(lambda: lines(a, "Cardinal Contact").count("On the call") == 2
                         and found(a, "Add people", "Cardinal Contact"), 10))
        keep_shot(a, "call-groups-who-is-in-it.png")
        # Add Dee during the group call, from there.
        tap(a, "Add people", "Cardinal Contact")
        time.sleep(0.8)
        title = f"Add people to {shown_as(ana, gid)}"
        tap_last(a, "Dee", title)
        tap(a, "Add people", title)
        time.sleep(0.8)
        check("adding says that whoever is added sees the group's whole history (D241, D254)",
              until_true(lambda: any(l.startswith("Dee will see") and "whole history" in l
                                     for l in lines(a, "Cardinal Contact")), 10))
        a.shot("call-add-dee-sheet.png")
        tap(a, "Add and ring", "Cardinal Contact")
        until(lambda: offer(dee, gid) is not None, "dee is offered the group", 30)
        until(lambda: the_call(dee).get("state") == "ringing", "dee is rung", 40)
        rd = the_call(dee)
        check("Dee is added and rung into the call under way, by Ana",
              rd.get("group") == gid and rd.get("joins") is True and rd.get("id") == call_id
              and (rd.get("caller") or {}).get("name") == "Ana")
        check("nobody else is rung again",
              all(the_call(p).get("state") == "live" for p in (bo, cy)))
        answer(dee)
        until(lambda: the_call(dee).get("state") == "live", "dee is on the call", 20)
        check("Dee's answer joins her and the call", group(dee, gid) is not None)

        # Cy leaves the call: Ring rings her alone.
        cy.ask({"cmd": "call-end"})
        until(lambda: not the_call(cy), "cy left the call", 15)
        a.press("who_is_in_it")
        check("Ring is beside Cy once she is off the call",
              until_true(lambda: found(a, "Ring Cy", "Cardinal Contact"), 30))
        a.shot("call-add-ring.png")
        tap(a, "Ring Cy", "Cardinal Contact")
        until(lambda: the_call(cy).get("state") == "ringing", "cy is rung again", 30)
        check("Ring rings her into the call under way",
              the_call(cy).get("id") == call_id and the_call(cy).get("group") == gid)
        check("and nobody else", all(the_call(p).get("state") == "live" for p in (bo, dee)))
        answer(cy)
        until(lambda: the_call(cy).get("state") == "live", "cy is back", 20)

        # With video: Ana's camera on, the same button is in the compact
        # row over the picture, and Ring works from the list it opens.
        close_list(a)
        a.press("camera")
        until(lambda: (drawn(a.report).get("controls") or {}).get("compact"), "ana's row over video", 20)
        cy.ask({"cmd": "call-end"})
        until(lambda: not the_call(cy), "cy left the call again", 15)
        stir(a, a.report)
        d = drawn(a.report)
        band, (x0, y0) = d["controls"]["band"], [round(v) for v in d["at"]]
        wi = a.buttons().get("who_is_in_it")
        check(f"over video, Who is in it is in the compact row ({wi}, {band})",
              wi is not None and band is not None
              and abs((wi[1] + wi[3] / 2) - (y0 + band[1] + band[3] / 2)) < 12
              and "add_people" not in a.buttons())
        a.press("who_is_in_it")
        check("its list opens over the picture, and nothing is stacked below it",
              until_true(lambda: found(a, "Ring Cy", "Cardinal Contact")
                         and (drawn(a.report).get("controls") or {}).get("people_open") is True, 30)
              and drawn(a.report)["controls"].get("stacked") is False
              and drawn(a.report)["controls"].get("compact") is True)
        time.sleep(1)
        keep_shot(a, "call-groups-who-is-in-it-video.png")
        tap(a, "Ring Cy", "Cardinal Contact")
        until(lambda: the_call(cy).get("state") == "ringing", "cy is rung over video", 30)
        check("Ring, while video is on, rings her into the call under way",
              the_call(cy).get("id") == call_id and the_call(cy).get("group") == gid)
        answer(cy)
        until(lambda: the_call(cy).get("state") == "live", "cy is back again", 20)
        close_list(a)

        # Bo looks after nothing: Add people in his list cannot be clicked,
        # and says who can add people.
        b = guardians.window(":184", bo, root, "")
        screens.append(b)
        b.press("who_is_in_it", 30)
        check("Bo's list marks Ana as the owner",
              until_true(lambda: "Ana · Owner" in lines(b, "Cardinal Contact"), 15))
        check("Bo, who is no admin, cannot click Add people, and is told who can",
              until_true(lambda: found(b, "Add people", "Cardinal Contact", sensitive=False)
                         and "Only Ana can add people." in lines(b, "Cardinal Contact"), 20))
        b.shot("call-add-not-admin.png")
        for s in screens:
            check(f"the window on {s.display} did not fail", s.client.poll() is None)
    finally:
        for s in screens:
            s.close()
        for p in people:
            p.stop()
        time.sleep(0.3)
        shutil.rmtree(root, ignore_errors=True)
    failed = [w for w, ok in results if not ok]
    print(f"{len(results) - len(failed)} passed, {len(failed)} failed")
    return 1 if failed or not results else 0


if __name__ == "__main__":
    sys.exit(main())
