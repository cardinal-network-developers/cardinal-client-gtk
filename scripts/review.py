#!/usr/bin/env python3
"""After a loss, on a device that survived it: the review (clients.md,
"Recovery, step by step", step 7, and its scenario "The count of reviews
waiting shows on a device that survived a removal, and Keep all and Not me
from here bring it to none").

Ana has a laptop and a phone. Her laptop makes Garden club with Bo and Cy,
and accepts guarding Lu. While the laptop is away, the phone says "mine"
and "not mine" to Bo and "for Cy" to Cy, and takes Cy out of Garden club;
then the phone is lost. Her laptop's window removes it from Your devices, as lost or stolen,
before the laptop hears of what the phone wrote, and then:

- shows how many of her spaces wait for her review, at the foot, and Bo's
  window shows the phone's messages marked as not confirmed yet, in place
  (D212, D230, D243);
- tells her whom she guards whose keys the phone held, above the chats
  and under People you guard, only on this device (D247, D259);
- says in Garden club that the phone took Cy out, and that the group waits
  for her to say so (D334), with Review, which leads to the review: there
  she answers Not me, and Garden club stays as it was, Cy in it, and says
  that the phone's change was undone (D252, D260);
- Review your spaces says of a shopping list what the phone did there, by
  the things' names, the last change first, with The last change wasn't me
  under it, in a narrow window too;
- it lists her conversation with Bo with the latest of
  what the phone wrote, and leads to it (D281): each of her messages
  awaiting review offers Not me, from this one on there; she marks "not mine",
  the one before the latest, and back in the review keeps the rest, then
  Keep all for Cy's, and for any other space listed: the count goes, the
  service says none wait, Bo's service and window say "not mine" was not
  hers and "mine" is no longer marked, and Cy's says "for Cy" is hers.

Judged by what the services hold, and by what the windows show. Same
isolation as scene.py.

    scripts/review.py [shots-directory]
"""
import json
import re
import subprocess
import sys
import tempfile
import time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
out_arg = sys.argv[1] if len(sys.argv) > 1 else None
sys.argv = sys.argv[:1]
import scene
from a_list import a_list, on_it, program
from scene import BIN, Person, until
import call
from call import check
from copies import pair
from guardians import finish, found, lines, meet, tap, until_true, window

OUT = Path(out_arg or scene.HERE / "shots")
call.OUT = OUT
NOT_ME = "Not me, from this one on"
REVIEW = "Review your spaces"
WAITING = re.compile(r"^\d+ of your spaces waits? for your review\.$")
# node 792078d's words (D275)
LOST_HELD = ("Your lost device held what you need to guard Lu. Tell them, so they can make you "
             "their guardian again.")
UNCONFIRMED = "Ana lost the device this came from and hasn't confirmed it yet."
NOT_THEIRS = "Ana says they didn't write this."


def start(p):
    """`p`'s service again, as it was."""
    p.proc = subprocess.Popen(
        [BIN, "daemon", "--no-discovery", "--listen", f"127.0.0.1:{p.port}", "--mount", str(p.mount)],
        env=p.env, stdout=open(p.home / "log", "ab"), stderr=subprocess.STDOUT)
    until(lambda: p.sock.exists() and p.ask({"cmd": "status"}).get("ok"), f"{p.name} starts", 30)
    until(lambda: p.ask({"cmd": "status"}).get("mounted"), f"{p.name} mounts", 60)


def stop(p):
    p.stop()
    p.sock.unlink(missing_ok=True)


def look(p, at, who="Bo"):
    """`p` reaches `who` at `at` now, rather than when it next would."""
    subprocess.run([BIN, "contacts", who, "--look", "--at", at], env=p.env, capture_output=True,
                   timeout=30)


def said(p, who, text):
    """What `p`'s conversation with `who` says of the message `text`: its
    id, and whether it is marked unconfirmed and not_theirs."""
    for m in p.ask({"cmd": "messages", "who": who}).get("messages") or []:
        if m["text"] == text:
            return m["id"], bool(m.get("unconfirmed")), bool(m.get("not_theirs"))
    return None


def waiting_shown(screen):
    """The count of reviews waiting, as the window shows it, if it does."""
    try:
        listed = json.loads(screen.places.read_text())
    except (OSError, ValueError):
        return None
    return next((p["words"] for p in listed if WAITING.match(p["words"])), None)


def scrolled(screen, clicks, way=5):
    """The review's list, where the mouse is over it, this much further down, or up (4)."""
    screen.xdo("mousemove", 200, 400)
    for _ in range(clicks):
        screen.xdo("click", way)
    time.sleep(0.8)


def below(screen, window, line, words):
    """Clicks `words` nearest below the line that says `line`, in `window`,
    once two of the window's reports, apart, agree on where that is: the
    cards move up as the one before them goes."""
    last = None
    for _ in range(40):
        try:
            listed = json.loads(screen.places.read_text())
        except (OSError, ValueError):
            listed = []
        at = [p for p in listed if p["window"] == window and p.get("label") and p["words"] == line]
        hits = [p for p in listed if p["window"] == window and p["words"] == words
                and not p.get("label") and at and p["y"] >= at[0]["y"]]
        if at and hits:
            near = min(hits, key=lambda t: t["y"] - at[0]["y"])
            if not near.get("in_view", True):
                scrolled(screen, 1, 5 if near["y"] >= 360 else 4)
                last = None
                continue
            spot = (int(near["x"]), int(near["y"]))
            if spot == last:
                screen.click(spot)
                return True
            last = spot
        else:
            last = None
        time.sleep(0.7)
    return False


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    root = tempfile.mkdtemp(prefix="cr", dir=scene.TMP)
    everyone, screens = [], []
    try:
        laptop, bo, cy, lu = (Person(root, n) for n in ("Ana", "Bo", "Cy", "Lu"))
        everyone = [laptop, bo, cy, lu]
        for p in everyone:
            p.cli("init", "--yes", "--name", p.name)
            until(lambda: p.ask({"cmd": "status"}).get("mounted"), f"{p.name} mounts", 60)
        phone = Person(root, "Phone")
        everyone.append(phone)
        pair(laptop, phone)
        until(lambda: phone.ask({"cmd": "status"}).get("mounted"), "the phone mounts", 60)
        # Two devices of one computer are both named after it: the phone is
        # named so, on both.
        key = next(d["key"] for d in laptop.ask({"cmd": "status"})["devices"] if not d.get("this"))
        laptop.ask({"cmd": "device-rename", "device": bytes.fromhex(key), "name": "Phone"})
        until(lambda: any(d["name"] == "Phone" for d in phone.ask({"cmd": "status"})["devices"]),
              "the phone hears its name", 60)
        for p in (bo, cy, lu):
            meet(laptop, p)
        # Lu asks Ana to guard her, and Ana accepts: her account holds her
        # guardian keys for Lu, which the phone holds too.
        lu.ask({"cmd": "guardians-ask", "who": "Ana"})
        until(lambda: "Lu" in laptop.ask({"cmd": "guarding"})["asked"], "Ana is asked by Lu", 30)
        laptop.ask({"cmd": "guarding-accept", "who": "Lu"})
        g = laptop.ask({"cmd": "group-create", "name": "Garden club", "people": ["Bo", "Cy"]})["group"]
        for p in (bo, cy):
            until(lambda: any(o["name"] == "Garden club" for o in p.ask({"cmd": "groups"})["offers"]),
                  f"{p.name} is offered Garden club", 60)
            p.ask({"cmd": "group-join", "group": bytes.fromhex(g)})
        until(lambda: len(phone.ask({"cmd": "group-members", "group": bytes.fromhex(g)})
                          .get("members") or []) == 3, "the phone holds Garden club with all three", 90)
        until(lambda: phone.ask({"cmd": "say", "who": "Bo", "text": "hello from the phone"}).get("ok"),
              "the phone talks to Bo", 60)
        bo.ask({"cmd": "say", "who": "Ana", "text": "hello from Bo"})
        until(lambda: said(bo, "Ana", "hello from the phone") and said(phone, "Bo", "hello from Bo"),
              "each knows the other's device", 60)

        # The phone's list, held by the laptop too: nothing of hers from
        # another device comes after it.
        gone = a_list(phone)
        there = program(laptop)
        until(lambda: (lambda has: has and gone not in has and len(has) == 4)(on_it(there)),
              "the laptop has the list as the phone left it", 60)
        there.s.close()

        # The laptop is away while the phone, soon lost, writes.
        stop(laptop)
        stop(phone)
        start(phone)
        bo_at = f"127.0.0.1:{bo.port}"
        for t in ("mine", "not mine", "not mine either"):
            r = phone.ask({"cmd": "say", "who": "Bo", "text": t})
            print("the phone says", t, r.get("ok"), r.get("error"), flush=True)
        # And to Cy, which she keeps whole.
        cy_at = f"127.0.0.1:{cy.port}"
        phone.ask({"cmd": "say", "who": "Cy", "text": "for Cy"})
        until(lambda: look(phone, cy_at, "Cy") or said(cy, "Ana", "for Cy"), "Cy has what the phone wrote", 120)
        # Taking someone out asks that someone who holds the group is in
        # touch: Bo, once the phone has reached him.
        moved = {}

        def take_cy_out():
            look(phone, bo_at)
            moved.update(phone.ask({"cmd": "group-remove", "group": bytes.fromhex(g), "who": "Cy"}))
            return moved.get("ok")
        until(take_cy_out, f"the phone takes Cy out of Garden club: {moved.get('error')}", 90)
        g2 = moved["group"]
        until(lambda: look(phone, bo_at) or (said(bo, "Ana", "mine") and said(bo, "Ana", "not mine")),
              "Bo has what the phone wrote", 120)
        until(lambda: look(phone, bo_at) or any(x["group"] == g2 for x in bo.ask({"cmd": "groups"})["groups"]),
              "Bo has the phone's move of Garden club", 120)
        # Lost: the laptop removes it before it hears of any of that.
        stop(phone)
        everyone.remove(phone)
        stop(bo)
        stop(cy)
        start(laptop)
        n = window(":85", laptop, root, "devices")
        screens.append(n)
        tap(n, "Remove…")
        tap(n, "It was lost or stolen")
        check("it says that nothing is lost, and whose copies are set aside too",
              until_true(lambda: any("last things it wrote" in x and "for the people you share with" in x
                                     and "Nothing is lost." in x for x in lines(n)), 10) or print("  ", lines(n)))
        n.shot("review-0-remove.png")
        tap(n, "Yes, or I'm not sure")
        check("Your devices removes the phone, as lost",
              until_true(lambda: all(d["name"] != "Phone" for d in laptop.ask({"cmd": "status"})["devices"]), 30))
        time.sleep(1)
        n.shot("review-1-removed.png")
        check("only this device tells whom she guards whose keys it held (D247, D259)",
              until_true(lambda: LOST_HELD in lines(n), 30))
        check("and Lu is listed so by the service",
              laptop.ask({"cmd": "guarding"}).get("lost_held") == ["Lu"])

        start(bo)
        start(cy)
        everyone_bo = bo
        # What the phone wrote reaches the laptop from Bo; it waits for her
        # review, counted at the foot of the window until none does.
        check("the service counts what waits for review (D243)",
              until_true(lambda: look(laptop, bo_at) or (laptop.ask({"cmd": "status"}).get("reviews_waiting") or 0) >= 1, 120))
        check("and the window shows the count",
              until_true(lambda: waiting_shown(n) is not None, 20))
        print("count shown:", waiting_shown(n), flush=True)
        n.shot("review-2-count.png")
        check("Bo's service shows the phone's messages unconfirmed",
              until_true(lambda: look(laptop, bo_at) or all((said(everyone_bo, "Ana", t) or (0, 0, 0))[1]
                                                            for t in ("mine", "not mine")), 90))
        b = window(":86", bo, root, "person:Ana")
        screens.append(b)
        check("and Bo's window marks them in place, in spaces.md's words",
              until_true(lambda: lines(b).count(UNCONFIRMED) >= 2, 30))
        time.sleep(1)
        b.shot("review-3-bo-unconfirmed.png")

        # Garden club: nothing vouched for the phone's change, so it waits
        # for her (D334), by which device it was.
        did = "Your lost Phone removed Cy from Garden club"
        waits = did + ", and the group waits for you to say so."

        def change():
            r = laptop.ask({"cmd": "groups"})["groups"]
            return next((c for x in r if x["group"] == g for c in x.get("did_not_stand_changes") or []
                         if c.get("device") == "Phone"), None)
        check("the service says the phone's change to Garden club waits",
              until_true(lambda: look(laptop, bo_at) or (change() or {}).get("waits") is True, 90))
        tap(n, "Garden club")
        check("and the window says it as clients.md does, with Review",
              until_true(lambda: waits in lines(n, "Cardinal Contact")
                         and found(n, "Review", "Cardinal Contact"), 20) or print("  ", lines(n)))
        time.sleep(1)
        n.shot("review-4-waits.png")
        until(lambda: any(s["group"] and s.get("changes") for s in laptop.ask({"cmd": "review"})["spaces"]),
              "the review lists the change", 60)
        tap(n, "Review", "Cardinal Contact")
        check("which leads to the review, with the change first, Keep and Not me",
              until_true(lambda: waits in lines(n, REVIEW) and found(n, "Keep", REVIEW)
                         and found(n, "Not me", REVIEW), 20) or print("  ", lines(n, REVIEW)))
        check("and not a second time, as what the phone did last",
              not any("Moved it" in x for x in lines(n, REVIEW)) or print("  ", lines(n, REVIEW)))
        time.sleep(1)
        n.shot("review-4b-change.png")
        tap(n, "Not me", REVIEW)
        tap(n, "Keep the rest", REVIEW)
        check("Not me leaves the group as it was, with Cy in it",
              until_true(lambda: not (change() or {"waits": True})["waits"], 30)
              and any(m["name"] == "Cy" for m in laptop.ask(
                  {"cmd": "group-members", "group": bytes.fromhex(g)})["members"]))
        until(lambda: not any(s["group"] for s in laptop.ask({"cmd": "review"})["spaces"]),
              "the review is done with it", 30)
        tap(n, "Close", REVIEW)
        check("and the window says that was undone",
              until_true(lambda: did + ". That was undone." in lines(n, "Cardinal Contact"), 20)
              or print("  ", lines(n)))
        time.sleep(1)
        n.shot("review-4c-undone.png")

        # The review: Bo's conversation with the phone's latest, "not mine"
        # marked, the rest kept; every other space kept whole.
        def bo_listed():
            look(laptop, bo_at)
            r = laptop.ask({"cmd": "review"})
            return any(s["name"] == "Bo" and any(m["text"] == "not mine either" for m in s["latest"])
                       for s in r["spaces"])
        until(bo_listed, "the review lists what the phone wrote to Bo", 90)

        def cy_listed():
            look(laptop, cy_at, "Cy")
            return any(s["name"] == "Cy" for s in laptop.ask({"cmd": "review"})["spaces"])
        check("and what it wrote to Cy", until_true(cy_listed, 90))
        until(lambda: waiting_shown(n), "the count is shown", 20)
        tap(n, waiting_shown(n))
        check("the count leads to the review",
              until_true(lambda: found(n, "Close", REVIEW), 20))
        check("which shows the latest of what the phone wrote to Bo",
              until_true(lambda: any(x.endswith(": not mine either") for x in lines(n, REVIEW)), 20))
        time.sleep(1)
        n.shot("review-5-page.png")
        # What the phone did to the list, in the service's words:
        # what a person did last is first, whatever it noted by itself after.
        did_there = lambda: next((x for x in lines(n, REVIEW) if f': Deleted "{gone}"' in x), None)
        check("and what it did to the shopping list, by the things' names, the last change first",
              until_true(did_there, 20) or print("  ", lines(n, REVIEW)))
        print("  the list:", did_there(), flush=True)
        check("the list goes by the name she gave it", "Shopping" in lines(n, REVIEW))
        check("with The last change wasn't me there, and This wasn't me under a message",
              found(n, "The last change wasn't me", REVIEW) and found(n, "This wasn't me", REVIEW)
              and lines(n, REVIEW).count("Everything before it is kept.") >= 2)
        page = lambda w, h: (n.xdo("search", "--name", f"^{REVIEW}$", "windowsize", "%@", w, h), time.sleep(1))
        page(360, 720)
        scrolled(n, 15)
        n.shot("review-5a-narrow.png")
        page(560, 620)
        scrolled(n, 20, 4)
        # D281: the review leads to the conversation, where each of her
        # messages awaiting review offers Not me, from this one on; she marks the
        # one before the latest, which the review does not show.
        check("and leads to the conversation (D281)",
              below(n, REVIEW, "Bo", "See them in the conversation"))
        check("which opens, the review closed",
              until_true(lambda: not found(n, "Close", REVIEW) and "not mine" in lines(n, "Cardinal Contact"), 20))
        awaiting = len([m for m in laptop.ask({"cmd": "messages", "who": "Bo"})["messages"]
                        if m.get("mine") and m.get("unconfirmed")])
        check(f"each of her {awaiting} messages awaiting review offers Not me, from this one on, in place",
              awaiting >= 3
              and until_true(lambda: len(found(n, NOT_ME, "Cardinal Contact")) == awaiting, 20))
        time.sleep(1)
        n.shot("review-5b-conversation.png")
        check("she marks \"not mine\" there", below(n, "Cardinal Contact", "not mine", NOT_ME))
        time.sleep(1)
        n.shot("review-5c-marked-there.png")
        until(lambda: waiting_shown(n), "the count is shown", 20)
        # Clicked where it is: at the foot, where tap() would scroll first.
        # With no window manager, once the review's own window has been and
        # gone, X's keyboard focus is left off this window, and each click
        # here is followed by focus leaving and coming back; a press that
        # comes in the middle of that never reaches GTK, which sees only
        # its release (traced 2026-12-17, gtk2-10: no press on any window,
        # an unpaired release on the count). So the first click may not be
        # taken, and the count is clicked again: Xvfb's, not the window's.
        count = next(p for p in json.loads(n.places.read_text())
                     if p["words"] == waiting_shown(n) and not p.get("label"))
        print("  the count at", count, flush=True)
        n.tap((int(count["x"]), int(count["y"])))
        if not until_true(lambda: found(n, "Close", REVIEW), 5):
            n.shot("review-5d-count-not-taken.png")
            print("  the count's first click was not taken; again", flush=True)
            n.tap((int(count["x"]), int(count["y"])))
        check("back in the review, Bo's says one more is marked in the conversation",
              until_true(lambda: "1 more marked as not you in the conversation." in lines(n, REVIEW), 20))
        check("and the keep button says Keep the rest",
              until_true(lambda: found(n, "Keep the rest", REVIEW), 10))
        n.shot("review-6-marked.png")
        below(n, REVIEW, "Bo", "Keep the rest")
        check("Keep the rest reviews Bo's conversation",
              until_true(lambda: not any(s["name"] == "Bo" for s in laptop.ask({"cmd": "review"})["spaces"]), 30))
        check("and Keep all is offered for Cy's", below(n, REVIEW, "Cy", "Keep all"))
        check("Keep all reviews Cy's conversation",
              until_true(lambda: not any(s["name"] == "Cy" for s in laptop.ask({"cmd": "review"})["spaces"]), 30)
              or print("  ", lines(n, REVIEW)))
        # Keep all, for every other space, until none is listed.
        for _ in range(10):
            left = laptop.ask({"cmd": "review"})["spaces"]
            if not left:
                break
            below(n, REVIEW, left[0]["name"], "Keep all")
            time.sleep(2)
        check("Keep all and Not me bring the count to none",
              until_true(lambda: laptop.ask({"cmd": "status"}).get("reviews_waiting") == 0, 30))
        check("and the review says so",
              until_true(lambda: "Nothing waits for your review." in lines(n, REVIEW), 20))
        n.shot("review-7-none.png")
        tap(n, "Close", REVIEW)
        check("the count is no longer shown",
              until_true(lambda: waiting_shown(n) is None, 20))
        n.shot("review-8-back.png")

        # Bo: "mine" counts, "not mine" was not hers.
        check("Bo's service says \"not mine\" and what came after were not hers, and \"mine\" is hers",
              until_true(lambda: look(laptop, bo_at) or (
                  (said(bo, "Ana", "mine") or (0, 1, 1))[1:] == (False, False)
                  and (said(bo, "Ana", "not mine") or (0, 1, 0))[1:] == (False, True)
                  and (said(bo, "Ana", "not mine either") or (0, 1, 0))[1:] == (False, True)), 90))
        check("Bo's window says so, in place",
              until_true(lambda: NOT_THEIRS in lines(b) and UNCONFIRMED not in lines(b), 30))
        time.sleep(1)
        b.shot("review-9-bo-not-theirs.png")
        check("Cy's service says what the phone wrote to Cy is hers",
              until_true(lambda: look(laptop, cy_at, "Cy") or (said(cy, "Ana", "for Cy") or (0, 1, 1))[1:]
                         == (False, False), 90))
    except SystemExit as stopped:
        check(f"stopped: {stopped.code}", False)
    finally:
        finish(screens, everyone)


if __name__ == "__main__":
    main()
