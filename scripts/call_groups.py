#!/usr/bin/env python3
"""Calls with several people (D92 to D94), by real clicks: a group call
made in the window, in a group made for the call, and how it is listed,
kept and looked after. Judged by what the services hold. Same isolation as
scene.py; each window sends a tone of its own, and its camera is the test
picture: no microphone or camera is opened.

Ana calls Bo for "Bobby". New group call, Bo and Cy, Call: the service
holds a group made for the call named by the names they suggest, Ana's
first ("Ana, Bo, Cy"), never her own name for Bo, and Ana's window shows
it as "Bobby, Cy". Both are only offered the group, and each is rung by
Ana. Bo, with no always-on device, answers and so joins. Cy has one, and
Bo is not her contact: her window's ringing screen says it is a group call,
that Ana is calling, who else is in it, who looks after it, that answering
adds her to it, and asks the always-on device's question, with no plain
Answer; nothing is answered for her until she clicks Answer without
sharing it, which joins her without sharing it.

Under Calls in Ana's window, the most recent call first: a call group Dee
rang and stopped ringing, offered and missed ("Missed group call from
Dee", with Join and No thanks), then Bobby, Cy, then one never called
here. Keep this group on that last one asks for a name and makes it a
group for everyone, listed with groups. Make admin, beside Cy in Bobby,
Cy, says what it does and makes her an admin, which Bo sees. Each member's
role is beside their name. Remove from calls leaves the group, asked first.

    scripts/call_groups.py [shots-directory]

CALL_GROUPS_SHOTS names a folder that the screenshots the review asks for
are copied to: the ringing screen, the Calls list, the member roles, and
(call_add.py) the add-people sheet and the list Who is in it opens, without
video and over it.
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

# This drive says each device's conditions itself (`conditions`, on a
# connection held open: scene.py); a window says nothing of them, since a
# window's word replaces the drive's (D291).
os.environ.setdefault("CARDINAL_UI_METERED", "none")

OUT = Path(out_arg or scene.HERE / "shots")
call.OUT = OUT
guardians.OUT = OUT
KEEP = os.environ.get("CALL_GROUPS_SHOTS")


def meet(a, b, a_calls_b=None):
    """`a` invites `b`; `b` calls `a` by `a`'s name, `a` calls `b` by
    `a_calls_b` or `b`'s own."""
    code = a.ask({"cmd": "invite", "address": f"127.0.0.1:{a.port}", "name": a.name})["code"]
    b.cli("accept", code, "--name", a.name)

    def known():
        for c in a.ask({"cmd": "contacts"})["contacts"]:
            if b.name in (c.get("name"), c.get("suggested")) and c.get("connected"):
                return c
    until(known, f"{a.name} meets {b.name}")
    c = known()
    if c["name"] != (a_calls_b or b.name):
        r = a.ask({"cmd": "contact", "who": c["identity"], "name": a_calls_b or b.name})
        if r.get("ok") is False:
            raise SystemExit(f"{a.name} names {b.name}: {r}")


def groups(p):
    return p.ask({"cmd": "groups"})


def group(p, gid):
    return next((g for g in groups(p)["groups"] if g["group"] == gid), None)


def offer(p, gid):
    return next((o for o in groups(p)["offers"] if o["group"] == gid), None)


def the_call(p):
    return p.ask({"cmd": "call"})["call"] or {}


def answer(p):
    """Answers the call ringing for `p`, saying it joins the group where
    it does (`join`)."""
    req = {"cmd": "call-answer"}
    if the_call(p).get("joins"):
        req["join"] = True
    r = p.ask(req)
    if r.get("ok") is False:
        raise SystemExit(f"{p.name} cannot answer: {r}")
    return r


def roles(p, gid):
    ms = p.ask({"cmd": "group-members", "group": gid}).get("members") or []
    return {m["name"]: m["role"] for m in ms if not m.get("left")}


def tap_last(screen, words, window):
    """Clicks the last of what shows `words` in `window`, once it does: a
    row in a dialog, not the chat of the same name beside it."""
    if not until_true(lambda: found(screen, words, window), 20):
        screen.shot(f"stopped-{screen.display[1:]}.png")
        raise SystemExit(f"{window!r} shows no {words!r}")
    tap(screen, words, window, nth=-1)


def shown_as(p, gid):
    """How `p`'s window shows a group made for a call: its other people, as
    `p` names them, in the order `group-members` gives them."""
    ms = p.ask({"cmd": "group-members", "group": gid}).get("members") or []
    return ", ".join(m["name"] for m in ms if not m.get("you") and not m.get("left"))


def keep_shot(screen, name):
    screen.shot(name)
    if KEEP:
        Path(KEEP).mkdir(parents=True, exist_ok=True)
        shutil.copy(call.OUT / name, Path(KEEP) / name)


def y_of(screen, words):
    """Where the list beside the conversation shows `words`, if it does."""
    hits = [h for h in found(screen, words, "Cardinal Contact", label=True) if h["x"] < 330]
    return hits[0]["y"] if hits else None


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    os.environ["CARDINAL_UI_CAMERA"] = "test"
    root = tempfile.mkdtemp(prefix="cgc", dir=scene.TMP)
    people, screens = [], []
    try:
        ana, bo, cy, dee = (Person(root, n) for n in ("Ana", "Bo", "Cy", "Dee"))
        people = [ana, bo, cy, dee]
        for p in people:
            p.cli("init", "--yes", "--name", p.name)
            until(lambda: p.ask({"cmd": "status"}).get("mounted"), f"{p.name} mounts")
            p.ask({"cmd": "conditions", "plugged_in": False, "metered": False})
        check("the service says api 3", ana.ask({"cmd": "hello"}).get("api", 0) >= 3)
        meet(ana, bo, "Bobby")
        meet(ana, cy)
        meet(ana, dee)
        meet(dee, bo)
        # Cy has an always-on device, and Bo is not her contact: answering
        # a ring into a group with him in it asks first.
        hosted = cy.ask({"cmd": "host", "addresses": [f"127.0.0.1:{cy.port}"]})
        check("Cy has an always-on device", hosted.get("ok") is not False)

        a = guardians.window(":181", ana, root, "")
        c = guardians.window(":182", cy, root, "")
        screens = [a, c]

        # New group call, in Ana's window.
        tap(a, "New chat")
        time.sleep(0.6)
        tap(a, "New group call")
        time.sleep(0.8)
        check("Call waits for two people",
              until_true(lambda: found(a, "Call", "New group call", sensitive=False), 5))
        tap_last(a, "Bobby", "New group call")
        tap_last(a, "Cy", "New group call")
        tap(a, "Call", "New group call")
        made = lambda: [g for g in groups(ana)["groups"] if g.get("for_call")]
        until(made, "a group made for the call", 20)
        g = made()[0]
        gid = g["group"]
        until(lambda: len(ana.ask({"cmd": "group-members", "group": gid}).get("members") or []) == 3,
              "ana sees who is in it")
        shown = shown_as(ana, gid)
        print("  made:", g["name"], "shown here as", shown_as(ana, gid))
        check("New group call makes a group made for the call, named by what each suggests, Ana first",
              g["name"] in ("Ana, Bo, Cy", "Ana, Cy, Bo") and g["members"] == 3)
        until(lambda: the_call(ana).get("group") == gid, "ana's call is in it", 10)
        check("and calls it", the_call(ana).get("state") in ("calling", "live"))

        # Bo, offered only, is rung by Ana, and answering joins him.
        until(lambda: the_call(bo).get("state") == "ringing", "bo is rung", 40)
        rb = the_call(bo)
        check("Bo, only offered, is rung in the group, by Ana, and answering joins it",
              rb.get("group") == gid and rb.get("joins") is True
              and (rb.get("caller") or {}).get("name") == "Ana" and rb.get("for_call") is True)
        check("who looks after it is Ana", [m["name"] for m in rb.get("admins") or []] == ["Ana"])
        answer(bo)
        until(lambda: group(bo, gid) is not None, "bo joins", 20)
        check("Bo's answer joins him to the group", group(bo, gid) is not None)

        # Cy's ringing screen.
        until(lambda: the_call(cy).get("state") == "ringing", "cy is rung", 40)
        rc = the_call(cy)
        check("Cy is asked about her always-on device", (rc.get("reach") or {}).get("ask") is True)
        said = lambda: lines(c, "Cardinal Contact")
        want = ["Ana", "Group call with Bo", "Looked after by Ana", "Answering adds you to this group."]
        check("the ringing screen is headed by Ana, says it is a group call with Bo, who looks after "
              "it, and that answering adds her; nothing says twice who calls",
              until_true(lambda: all(w in said() for w in want)
                         and "Is calling you" not in said() and "Ana is calling" not in said(), 15))
        if not all(w in said() for w in want):
            print("  shown:", said())
        check("and asks the always-on device's question there",
              any(l.startswith("You have not connected with Bo.") for l in said()))
        check("with Answer and share it and Answer without sharing it, and no plain Answer",
              until_true(lambda: {"answer_share", "answer_no_share"} <= set(c.buttons())
                         and "answer" not in c.buttons(), 10))
        time.sleep(0.5)
        keep_shot(c, "call-groups-ringing.png")
        time.sleep(2)
        check("nothing is answered for her unasked", offer(cy, gid) is not None and group(cy, gid) is None)
        c.press("answer_no_share")
        until(lambda: group(cy, gid) is not None, "cy joins", 20)
        check("Answer without sharing it joins her, not sharing it",
              (group(cy, gid)["reach"] or {}).get("shared") is False)
        until(lambda: the_call(cy).get("state") == "live", "cy is on the call", 20)
        check("and she is on the call", True)
        # Ana's window shows it by her own names for its people.
        check("Ana's window shows the group by her names for its people, not the name it has",
              sorted(shown.split(", ")) == ["Bobby", "Cy"] and until_true(lambda: shown in lines(a, "Cardinal Contact"), 10))
        a.shot("call-groups-live.png")
        # One button to its people, Who is in it, and nothing of them laid
        # out under the call; it opens the list over the call.
        check("the group call has Who is in it, and no Add people beside it",
              until_true(lambda: "who_is_in_it" in a.buttons() and "add_people" not in a.buttons(), 10))
        check("no list of people is laid out under the call",
              not found(a, "On the call", "Cardinal Contact", sensitive=None, label=True))
        a.press("who_is_in_it")
        check("Who is in it opens the list: Bobby and Cy on the call, Add people for Ana, the owner",
              until_true(lambda: lines(a, "Cardinal Contact").count("On the call") == 2
                         and found(a, "Add people", "Cardinal Contact"), 10))
        a.shot("call-groups-who-is-in-it.png")
        a.xdo("key", "Escape")
        until(lambda: not found(a, "On the call", "Cardinal Contact", sensitive=None, label=True),
              "the list closes", 10)
        time.sleep(2)
        for p in (bo, cy):
            p.ask({"cmd": "call-end"})
        a.press("end")
        until(lambda: not the_call(ana), "ana's call ends", 15)

        # Another call group, never called here, and one Dee rings and
        # stops: offered to Ana, and missed.
        never = ana.ask({"cmd": "group-create", "name": "Ana, Dee, Cy", "people": ["Dee", "Cy"],
                         "for_call": True})["group"]
        rung = dee.ask({"cmd": "group-create", "name": "Dee, Ana, Bo", "people": ["Ana", "Bo"],
                        "for_call": True})["group"]
        until(lambda: offer(ana, rung) is not None, "ana is offered dee's group", 30)
        time.sleep(1)
        dee.ask({"cmd": "call-start", "group": rung})
        until(lambda: the_call(ana).get("state") == "ringing", "dee's call rings ana", 40)
        time.sleep(1.5)
        dee.ask({"cmd": "call-end"})
        # Dee's end does not reach a device only offered the group: it rings
        # out, as a call nobody answers does.
        until(lambda: not the_call(ana), "dee's call stops ringing", 70)
        until(lambda: ((offer(ana, rung) or {}).get("last_call") or {}).get("how") == "missed",
              "ana's device says it was missed", 20)
        check("a call rung in an offered group and not answered is missed",
              offer(ana, rung)["last_call"]["how"] == "missed")
        time.sleep(2)
        # Listed under Calls, the most recent first; none among the chats.
        check("Calls lists the missed one with Join and No thanks",
              until_true(lambda: "Missed group call from Dee" in lines(a, "Cardinal Contact")
                         and found(a, "Join", "Cardinal Contact") and found(a, "No thanks", "Cardinal Contact"), 15))
        at = [y_of(a, n) for n in ("Missed group call from Dee", shown, "No calls on this device")]
        check("most recent call first, none on this device last",
              None not in at and at[0] < at[1] < at[2])
        if None in at:
            print("  at:", at, lines(a, "Cardinal Contact"))
        keep_shot(a, "call-groups-calls-list.png")

        # Declining the group while its call rings: the ringing stops, and
        # the offer is gone from Calls.
        dee.ask({"cmd": "call-start", "group": rung})
        until(lambda: the_call(ana).get("state") == "ringing", "dee rings ana again", 40)
        time.sleep(1.5)
        tap(a, "No thanks", "Cardinal Contact")
        until(lambda: offer(ana, rung) is None, "ana declines dee's group", 15)
        check("No thanks while its call rings declines the group",
              offer(ana, rung) is None)
        check("and the ringing stops, the ringing screen with it",
              until_true(lambda: not the_call(ana)
                         and "Missed group call from Dee" not in lines(a, "Cardinal Contact")
                         and "Group call" not in lines(a, "Cardinal Contact"), 15))
        dee.ask({"cmd": "call-end"})
        until(lambda: not the_call(ana), "dee's second call is over for ana", 70)

        # Keep this group, on the one never called.
        names_never = shown_as(ana, never)
        tap(a, names_never)
        time.sleep(1)
        tap(a, "Details")
        time.sleep(1)
        tap(a, "Keep this group")
        time.sleep(0.8)
        check("Keep this group asks for a name, the one it was made with to start with",
              until_true(lambda: found(a, "Name", "Cardinal Contact"), 5))
        tap(a, "Name", "Cardinal Contact")
        a.xdo("key", "ctrl+a")
        a.xdo("type", "--delay", "6", "Book club")
        time.sleep(0.3)
        check("and says that it cannot be undone",
              any("cannot be undone" in l for l in lines(a, "Cardinal Contact")))
        tap(a, "Keep", "Cardinal Contact")
        until(lambda: (group(ana, never) or {}).get("for_call") is False, "kept", 15)
        kept = group(ana, never)
        check("Keep this group makes it an ordinary group, with the name given",
              kept["for_call"] is False and kept["name"] == "Book club")
        check("and it is listed with the groups, not under Calls",
              until_true(lambda: found(a, "Book club", "Cardinal Contact")
                         and "No calls on this device" not in lines(a, "Cardinal Contact"), 10))
        tap(a, "Details")
        time.sleep(0.6)

        # Make admin, in Bobby, Cy.
        tap(a, shown)
        time.sleep(1)
        tap(a, "Details")
        time.sleep(1)
        check("each member's role is beside their name",
              until_true(lambda: "You · Owner" in lines(a, "Cardinal Contact"), 10))
        tap(a, "What to do about Cy")
        time.sleep(0.6)
        tap(a, "Make admin…")
        time.sleep(0.8)
        check("Make admin says what an admin can do, and that it is not taken back",
              any(l.startswith(f"An admin can add people to {shown}") for l in lines(a, "Cardinal Contact")))
        tap(a, "Make admin", "Cardinal Contact")
        until(lambda: roles(ana, gid).get("Cy") == "admin", "cy is an admin", 15)
        check("Make admin makes Cy an admin", True)
        until(lambda: roles(bo, gid).get("Cy") == "admin", "bo sees it", 30)
        check("and the others see it", True)
        # Ana gave Cy no name of hers: Cy leads by the name she gives
        # herself, in quotation marks (clients.md, "Names").
        check("her role is shown beside her name", until_true(lambda: "“Cy” · Admin" in lines(a, "Cardinal Contact"), 10))
        time.sleep(1)
        keep_shot(a, "call-groups-member-roles.png")

        # Remove from calls: leaving, asked first.
        tap(a, "Details")
        time.sleep(0.6)
        tap(a, f"More about {shown}")
        time.sleep(0.6)
        tap(a, "Remove from calls…")
        time.sleep(1)
        check("Remove from calls asks first, as leaving does",
              until_true(lambda: f"Leave {shown}?" in lines(a, "Cardinal Contact"), 10))
        # Where Ana's devices have passed messages between the others, and
        # none of them named a host in the group (D166: Cy answered without
        # sharing hers), the dialog says so and leaves with Leave anyway.
        until_true(lambda: found(a, "Leave anyway", "Cardinal Contact") or found(a, "Leave group", "Cardinal Contact"), 10)
        leave = "Leave anyway" if found(a, "Leave anyway", "Cardinal Contact") else "Leave group"
        print(f"   leaving with {leave}", flush=True)
        tap(a, leave, "Cardinal Contact")
        until(lambda: group(ana, gid) is None, "ana left", 15)
        check("and leaves the group", group(ana, gid) is None)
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
