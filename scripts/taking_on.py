#!/usr/bin/env python3
"""An application's space handed on, its owner stepping out (round 1220c),
by real clicks in Ana's window. Ana, Ben and Carl are each other's
contacts; the programs are the drive's own (scripts/program.py, Guests):

- Ana's program starts Oars, shares it with Ben, and asks to hand it to
  him and step out (`hand-on`): her window shows the question in the
  service's words, asked by Guests (the name the program gave itself,
  never its path, which waits under Details: G34), with Hand Oars to Ben;
  her yes asks Ben, who takes it on, and her program is told Oars ended;
- Ben's program starts Boats, shares it with Ana and Carl, and asks to
  hand it to Ana: her window asks "Ben wants to hand Boats to you and step
  out of it. You would look after it. Take it on?", and Take it on makes
  the one in its place, hers, which Carl is offered handed on; Ben's
  program is told Boats ended;
- Ben's program hands Sails to Carl, who takes it on: Ana's window offers
  it in the service's words, "Ben handed Sails to Carl and stepped out of
  it.", and Join takes it.

Judged by what the services and programs hold, and what the window shows.
Same isolation as scene.py.

    scripts/taking_on.py [shots-directory]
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
import program
from guardians import finish, found, lines, meet, tap, turn_to, until_true, window

OUT = Path(out_arg or scene.HERE / "shots")
call.OUT = OUT
TAKE_ON = "Ben wants to hand Boats to you and step out of it. You would look after it. Take it on?"
HANDED = "Ben handed Sails to Carl and stepped out of it. In Guests."


def ident(p, name):
    return bytes.fromhex(next(c["identity"] for c in p.ask({"cmd": "contacts"})["contacts"]
                              if c["name"] == name))


def share(owner, prog, space, *people):
    """The program shares `space`; its owner picks `people` by the interface."""
    prog.send({0: program.SHARE, 1: space})
    q = program.question(owner, "share")
    owner.ask({"cmd": "app-answer", "id": q["id"], "yes": True,
               "people": [ident(owner, p.name) for p in people], "role": "writer"})
    r = prog.recv()
    assert r.get(0) == 0, r


def join(p, name, secs=60):
    """`p` takes up `name`, offered, by the interface."""
    offers = []

    def offered():
        offers[:] = [o for o in p.ask({"cmd": "app-offers"}).get("offers") or [] if o["name"] == name]
        return offers
    until(offered, f"{p.name} is offered {name}", secs)
    p.ask({"cmd": "app-join", "space": bytes.fromhex(offers[0]["space"])})


def asked_take_on(p, name):
    """The space `p` took that its owner asks them to take on."""
    return next((t for t in p.ask({"cmd": "app-taken"}).get("taken") or []
                 if t["name"] == name and t.get("take_on_from")), None)


def ended(prog, space):
    """Whether the program is told `space` ended (G33's field 6)."""
    return any(s[1] == space and s.get(6) for s in prog.ask({0: program.SPACES}).get(2) or [])


def hand_on(owner, prog, space, to):
    """The program asks to hand `space` on to `to`; its owner says yes by
    the interface."""
    prog.send({0: program.HAND_ON, 1: space, 2: prog.member(space, to)})
    q = program.question(owner, "hand-on")
    owner.ask({"cmd": "app-answer", "id": q["id"], "yes": True})
    r = prog.recv()
    assert r.get(0) == 0 and r.get(2) == 1, r


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    root = tempfile.mkdtemp(prefix="ct", dir=scene.TMP)
    everyone, screens, progs = [], [], []
    try:
        ana, ben, carl = (Person(root, n) for n in ("Ana", "Ben", "Carl"))
        everyone = [ana, ben, carl]
        for p in everyone:
            p.cli("init", "--yes", "--name", p.name)
            until(lambda: p.ask({"cmd": "status"}).get("mounted"), f"{p.name} mounts", 60)
        meet(ana, ben)
        meet(ana, carl)
        meet(ben, carl)
        a = window(":185", ana, root, "")
        screens.append(a)
        aprog, bprog = program.Program(ana), program.Program(ben)
        progs += [aprog, bprog]

        # Ana's program asks to hand Oars to Ben and step out.
        oars = program.start(ana, aprog, "Oars")
        share(ana, aprog, oars, ben)
        join(ben, "Oars")
        until(lambda: any(m[1] == "Ben" for m in aprog.members(oars)), "Ben is in Oars", 60)
        aprog.send({0: program.HAND_ON, 1: oars, 2: aprog.member(oars, "Ben")})
        q = program.question(ana, "hand-on")
        check("the question names Ben and Oars", (q.get("who"), q.get("space_name")) == ("Ben", "Oars"))
        check("the window shows it in the service's words",
              until_true(lambda: q["what"] in lines(a), 20) or print("  ", lines(a)))
        check("asked by Guests, the name the program gave itself (G34)", "Asked by Guests" in lines(a))
        check("never by its path", not any(l.startswith("Asked by /") for l in lines(a)))
        check("which waits under its Details", found(a, "Details of Guests"))
        check("its yes says what it does: Hand Oars to Ben", found(a, "Hand Oars to Ben"))
        a.shot("gtk2-20-hand-on.png")
        tap(a, "Hand Oars to Ben")
        r = aprog.recv()
        check("the program is told Ben was asked", r.get(0) == 0 and r.get(2) == 1)
        check("Ben is asked to take Oars on, Ana stepping out",
              until_true(lambda: (asked_take_on(ben, "Oars") or {}).get("owner_leaves"), 60))
        ben.ask({"cmd": "app-take-on", "space": bytes.fromhex(asked_take_on(ben, "Oars")["space"]),
                 "yes": True})
        check("once he takes it on, Ana's program is told Oars ended",
              until_true(lambda: ended(aprog, oars), 120))

        # Ben's program asks to hand Boats to Ana: her window asks her.
        boats = program.start(ben, bprog, "Boats")
        share(ben, bprog, boats, ana, carl)
        join(ana, "Boats")
        join(carl, "Boats")
        until(lambda: {"Ana", "Carl"} <= {m[1] for m in bprog.members(boats)}, "both are in Boats", 60)
        hand_on(ben, bprog, boats, "Ana")
        check("Ana's window asks her to take Boats on, Ben stepping out",
              until_true(lambda: TAKE_ON in lines(a) and found(a, "Take it on"), 90)
              or print("  ", lines(a)))
        check("with No thanks", found(a, "No thanks"))
        time.sleep(0.5)
        a.shot("gtk2-20-take-on.png")
        tap(a, "Take it on")
        check("Take it on: Ben's program is told Boats ended", until_true(lambda: ended(bprog, boats), 120))
        check("and Carl is offered the one in its place, handed on",
              until_true(lambda: any("Ben handed Boats to Ana" in (o.get("handed_on") or "")
                                     for o in carl.ask({"cmd": "app-offers"}).get("offers") or []), 90))
        check("the ask is gone from Ana's window", until_true(lambda: TAKE_ON not in lines(a), 30))

        # Ben's program hands Sails to Carl: Ana is offered it, handed on.
        sails = program.start(ben, bprog, "Sails")
        share(ben, bprog, sails, ana, carl)
        join(ana, "Sails")
        join(carl, "Sails")
        until(lambda: {"Ana", "Carl"} <= {m[1] for m in bprog.members(sails)}, "both are in Sails", 60)
        hand_on(ben, bprog, sails, "Carl")
        until(lambda: asked_take_on(carl, "Sails"), "Carl is asked to take Sails on", 60)
        carl.ask({"cmd": "app-take-on", "space": bytes.fromhex(asked_take_on(carl, "Sails")["space"]),
                  "yes": True})
        check("Ana's window offers Sails in the service's words of how it was handed on",
              until_true(lambda: HANDED in lines(a) and found(a, "Join"), 120) or print("  ", lines(a)))
        a.shot("gtk2-20-handed-on.png")
        tap(a, "Join")
        check("Join takes it: offered no longer",
              until_true(lambda: not any(o.get("handed_on") for o in
                                         ana.ask({"cmd": "app-offers"}).get("offers") or []), 60))
        # What she joined and what her programs keep are told apart by the id
        # a space has now (D366): the one taken on is in one of them.
        a.xdo("mousemove", 400, 400, "click", 1)
        a.xdo("key", "ctrl+comma")
        tap(a, "Programs")
        turn_to(a, "Guests")
        check("Preferences › Programs lists the one taken on once",
              until_true(lambda: len(found(a, "Boats")) == 1, 20)
              or print("  ", [w["words"] for w in found(a, "Boats")]))
        time.sleep(1)
        a.shot("gtk2-20-listed-once.png")
        check("and once still", len(found(a, "Boats")) == 1)
        check("the window stays up", a.client.poll() is None)
    except SystemExit as stopped:
        check(f"stopped: {stopped.code}", False)
    finally:
        for p in progs:
            p.close()
        finish(screens, everyone)


if __name__ == "__main__":
    main()
