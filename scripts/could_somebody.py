#!/usr/bin/env python3
"""A lost device: whether somebody else could have used it (D374), and Keep
everything (clients.md, "Recovery, step by step", steps 5 and 7).

Ana has a laptop and a phone, and has said yes to guarding Lu. In her
laptop's window she removes the phone, which is on and unlocked, as lost:

- the first page asks how it goes, the second whether somebody else could
  have used it, each answer with what follows under it; none is chosen:
  Enter, Escape and Cancel on either remove nothing;
- No, nobody else could have used it: what the phone wrote last is fetched
  and kept, nothing waits for a review, the phone is cut off, and she is
  told that it held what she needs to guard Lu;
- of a second phone, removed the same way, what it wrote to Bo while her
  laptop was away, which reaches the laptop only later, is asked about, not
  kept by itself.

Then a tablet, which wrote to Bo and to Cy and changed her shopping
list, is lost, and somebody might have used it: Review your spaces offers
Keep everything above the spaces. Asked once more, Cancel keeps nothing.
She marks the list's last change as not hers, and keeps everything: where
the service refuses one of them (here a stand-in between window and service
says so, once), the others are kept, and the page says which is left and
why, with her mark still there; again, and nothing waits, the change on the
list left out.

Judged by what the services hold and by what the windows show. Same
isolation as scene.py.

    scripts/could_somebody.py [shots-directory]
"""
import sys
import tempfile
import time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
out_arg = sys.argv[1] if len(sys.argv) > 1 else None
sys.argv = sys.argv[:1]
import scene
from a_list import a_list, on_it, program
from between import Between
from scene import Person, until
import call
from call import check
from copies import pair
from guardians import finish, found, lines, meet, tap, until_true, window
from review import REVIEW, below, look, scrolled, start, stop, waiting_shown

OUT = Path(out_arg or scene.HERE / "shots")
call.OUT = OUT
COULD = "Could somebody else have used it?"
RETIRED, LOST = "I no longer use it", "It was lost or stolen"
NOBODY, SOMEBODY = "No, nobody else could have used it", "Yes, or I'm not sure"
KEPT_FOR_GOOD = "Everything it wrote is kept, for good. If something it wrote arrives only later, you are asked about that."
STILL_HELD = ("Phone held what you need to guard Lu. If somebody ever gets into it, tell them, so they can make you "
              "their guardian again.")
EVERYTHING = "Keep everything"


def named(p, laptop, name):
    """The laptop's other device `p`, called `name` on both."""
    key = next(d["key"] for d in laptop.ask({"cmd": "status"})["devices"] if not d.get("this"))
    laptop.ask({"cmd": "device-rename", "device": bytes.fromhex(key), "name": name})
    until(lambda: any(d["name"] == name for d in p.ask({"cmd": "status"})["devices"]), f"{name} hears its name", 60)


def said(p, who, text):
    return next((m for m in p.ask({"cmd": "messages", "who": who}).get("messages") or [] if m["text"] == text), None)


def still(p, name):
    return any(d["name"] == name for d in p.ask({"cmd": "status"})["devices"])


def talks(p, who, to, text):
    """`p` writes `text` to `who`, whose service has it."""
    until(lambda: p.ask({"cmd": "say", "who": who, "text": text}).get("ok"), f"{p.name} writes {text!r}", 60)
    until(lambda: look(p, f"127.0.0.1:{to.port}", who) or said(to, "Ana", text), f"{who} has {text!r}", 90)


def key(screen, name):
    screen.xdo("key", name)
    time.sleep(1)


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    root = tempfile.mkdtemp(prefix="cs", dir=scene.TMP)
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
        named(phone, laptop, "Phone")
        for p in (bo, cy, lu):
            meet(laptop, p)
        lu.ask({"cmd": "guardians-ask", "who": "Ana"})
        until(lambda: "Lu" in laptop.ask({"cmd": "guarding"})["asked"], "Ana is asked by Lu", 30)
        laptop.ask({"cmd": "guarding-accept", "who": "Lu"})
        talks(phone, "Bo", bo, "before")
        until(lambda: said(laptop, "Bo", "before"), "the laptop has it", 60)

        n = window(":194", laptop, root, "devices")
        screens.append(n)

        # Nothing is chosen beforehand, and every way out removes nothing.
        tap(n, "Remove…")
        check("the first page asks how the device goes, each answer with what follows",
              until_true(lambda: found(n, RETIRED) and found(n, LOST)
                         and "What it wrote is kept." in lines(n) and "You are asked one thing more." in lines(n), 15)
              or print("  ", lines(n)))
        time.sleep(0.5)
        n.shot("could-1-how.png")
        key(n, "Return")
        check("Enter there removes nothing, and asks nothing more",
              until_true(lambda: not found(n, LOST), 10) and not found(n, NOBODY) and still(laptop, "Phone"))
        for way in ("Return", "Escape", "Cancel"):
            tap(n, "Remove…")
            tap(n, LOST)
            check(f"the second page asks whether somebody else could have used it ({way} next)",
                  until_true(lambda: COULD in lines(n) and KEPT_FOR_GOOD in lines(n) and found(n, SOMEBODY), 15)
                  or print("  ", lines(n)))
            if way == "Return":
                time.sleep(0.5)
                n.shot("could-2-somebody.png")
                n.resize(360, 720)
                time.sleep(1)
                n.shot("could-2b-narrow.png")
                n.resize(1000, 700)
                time.sleep(1)
            if way == "Cancel":
                tap(n, "Cancel")
            else:
                key(n, way)
            check(f"{way} there removes nothing",
                  until_true(lambda: not found(n, NOBODY), 10) and still(laptop, "Phone"))

        # No: kept, cut off, no review.
        until(lambda: phone.ask({"cmd": "say", "who": "Cy", "text": "last moment"}).get("ok"), "the phone writes on", 60)
        tap(n, "Remove…")
        tap(n, LOST)
        tap(n, NOBODY)
        check("the phone is removed", until_true(lambda: not still(laptop, "Phone"), 60))
        check("it says what is kept, and that what arrives later is asked about",
              until_true(lambda: any("Removed Phone. Everything it wrote that has arrived is kept. If something it wrote "
                                     "arrives only later, you are asked about that." in x for x in lines(n)), 20)
              or print("  ", lines(n)))
        check("and that it held what she needs to guard Lu",
              any(STILL_HELD in x for x in lines(n)) or print("  ", lines(n)))
        time.sleep(0.5)
        n.shot("could-3-removed.png")
        tap(n, "OK")
        check("what it wrote last had come, and is hers",
              until_true(lambda: said(laptop, "Cy", "last moment"), 20)
              and not said(laptop, "Cy", "last moment").get("unconfirmed"))
        check("nothing waits for a review", not laptop.ask({"cmd": "status"}).get("reviews_waiting")
              and waiting_shown(n) is None)
        check("the phone, still on, is cut off",
              until_true(lambda: not phone.ask({"cmd": "say", "who": "Cy", "text": "after"}).get("ok"), 60)
              or print("  ", phone.ask({"cmd": "status"})))
        time.sleep(3)
        check("and what it would write reaches nobody", not said(cy, "Ana", "after"))
        phone.stop()
        everyone.remove(phone)

        # Another, which wrote while the laptop was away; only Bo has that.
        old = Person(root, "Old")
        everyone.append(old)
        pair(laptop, old)
        until(lambda: old.ask({"cmd": "status"}).get("mounted"), "the old phone mounts", 60)
        named(old, laptop, "Old phone")
        until(lambda: old.ask({"cmd": "say", "who": "Bo", "text": "before"}).get("ok"), "it can write to Bo", 90)
        until(lambda: said(laptop, "Bo", "before"), "the laptop has it", 60)
        stop(laptop)
        stop(old)
        start(old)
        talks(old, "Bo", bo, "on the train")
        stop(old)
        everyone.remove(old)
        stop(bo)
        start(laptop)
        until(lambda: found(n, "Remove…"), "the window has the laptop's service again", 60)
        tap(n, "Remove…")
        tap(n, LOST)
        tap(n, NOBODY)
        check("another, off for good, is removed the same way", until_true(lambda: not still(laptop, "Old phone"), 60))
        until(lambda: any("Removed Old phone." in x for x in lines(n)), "it says so", 20)
        tap(n, "OK")
        check("and nothing waits", not laptop.ask({"cmd": "status"}).get("reviews_waiting"))
        start(bo)
        bo_at = f"127.0.0.1:{bo.port}"
        check("what arrives only later is asked about, not kept by itself",
              until_true(lambda: look(laptop, bo_at) or (laptop.ask({"cmd": "status"}).get("reviews_waiting") or 0) == 1, 120)
              and (said(laptop, "Bo", "on the train") or {}).get("unconfirmed"))
        until(lambda: waiting_shown(n), "the count is shown", 20)
        tap(n, waiting_shown(n))
        check("the review lists it", until_true(lambda: any("on the train" in x for x in lines(n, REVIEW)), 20))
        check("with one place, there is no Keep everything", not found(n, EVERYTHING, REVIEW))
        time.sleep(0.5)
        n.shot("could-4-one.png")
        below(n, REVIEW, "Bo", "Keep all")
        until(lambda: not laptop.ask({"cmd": "status"}).get("reviews_waiting"), "it is kept", 30)
        n.close()
        screens.remove(n)

        # A tablet, which somebody might have used.
        second = Person(root, "Tablet")
        everyone.append(second)
        pair(laptop, second)
        until(lambda: second.ask({"cmd": "status"}).get("mounted"), "the tablet mounts", 60)
        named(second, laptop, "Tablet")
        until(lambda: second.ask({"cmd": "say", "who": "Bo", "text": "hi"}).get("ok"), "it can write to Bo", 90)
        until(lambda: second.ask({"cmd": "say", "who": "Cy", "text": "hi"}).get("ok"), "and to Cy", 90)
        gone = a_list(second)
        there = program(laptop)
        until(lambda: (lambda has: has and gone not in has and len(has) == 4)(on_it(there)), "the laptop has the list", 60)
        for who in ("Bo", "Cy"):
            second.ask({"cmd": "say", "who": who, "text": f"to {who}"})
            until(lambda: said(laptop, who, f"to {who}"), "the laptop has what it wrote", 60)
        stop(second)
        everyone.remove(second)

        shopping = {}

        def refuse(name, req):
            """Keeping the shopping list, once: what the service says where the space is not open yet."""
            if name == "review-keep" and shopping.get("space") == req[1]:
                shopping.pop("space")
                return "that space is not open yet"
            return None

        def slowly(name, _req, _reply):
            """What it answers to the removal comes after some seconds, as where it fetches much."""
            if name == "remove-device" and not _req.get(4):
                time.sleep(4)
        real = laptop.sock
        laptop.sock = laptop.home / "between"
        between = Between(laptop.sock, real, alter=slowly, refuse=refuse)
        n = window(":195", laptop, root, "devices")
        laptop.sock = real
        screens.append(n)
        tap(n, "Remove…")
        tap(n, LOST)
        tap(n, SOMEBODY)
        going = "Removing Tablet…"
        check("while the removal takes long, the window says that it goes on",
              until_true(lambda: going in lines(n) and "That can take a few seconds." in lines(n), 3) or print("  ", lines(n)))
        time.sleep(0.4)
        n.shot("could-4b-going-on.png")
        check("and says so no more once it is done", until_true(lambda: going not in lines(n), 20))
        check("the tablet is removed", until_true(lambda: not still(laptop, "Tablet"), 60))
        until(lambda: (laptop.ask({"cmd": "status"}).get("reviews_waiting") or 0) >= 3, "its work waits", 30)
        waits = lambda: {s["name"]: bytes.fromhex(s["space"]) for s in laptop.ask({"cmd": "review"})["spaces"]}
        print("  waiting:", list(waits()), flush=True)
        if found(n, "OK"):
            tap(n, "OK")
        until(lambda: waiting_shown(n), "the count is shown", 20)
        tap(n, waiting_shown(n))
        many = len(waits())
        check("Keep everything stands above the spaces",
              until_true(lambda: found(n, EVERYTHING, REVIEW)
                         and f"Says of all {many} places at once that it was you." in lines(n, REVIEW), 20)
              and found(n, EVERYTHING, REVIEW)[0]["y"] < min(p["y"] for p in found(n, "Keep all", REVIEW, sensitive=None))
              or print("  ", lines(n, REVIEW)))
        time.sleep(0.5)
        n.shot("could-5-everything.png")

        asked = lambda: found(n, "Cancel")
        tap(n, EVERYTHING, REVIEW)
        check("it asks once more, and says it cannot be taken back",
              until_true(lambda: asked() and any(f"This says that what waits in all {many} places was you. It cannot be "
                                                 "taken back." in x for x in lines(n)), 15) or print("  ", lines(n)))
        time.sleep(0.5)
        n.shot("could-6-asked.png")
        key(n, "Return")
        check("Enter keeps nothing", until_true(lambda: not asked(), 10) and len(waits()) == many)

        # The list's last change was not hers.
        check("she marks the list's last change as not hers", below(n, REVIEW, "Shopping", "The last change wasn't me"))
        shopping["space"] = waits()["Shopping"]
        time.sleep(1)
        scrolled(n, 30, 4)
        tap(n, EVERYTHING, REVIEW)
        check("then it says that what she marked is left out",
              until_true(lambda: any("What you marked as not you is left out." in x for x in lines(n)), 15)
              or print("  ", lines(n)))
        time.sleep(0.5)
        n.shot("could-7-asked-marked.png")
        tap(n, EVERYTHING, f"{EVERYTHING}?")
        check("all but the refused one are kept", until_true(lambda: list(waits()) == ["Shopping"], 30)
              or print("  ", list(waits())))
        check("and the page says which is left, and why",
              until_true(lambda: "Not kept: Shopping. That space is not open yet." in lines(n, REVIEW), 20)
              or print("  ", lines(n, REVIEW)))
        time.sleep(0.5)
        n.shot("could-8-one-left.png")
        check("her mark on it is still there", until_true(lambda: found(n, "Keep the rest", REVIEW), 10))
        below(n, REVIEW, "Shopping", "Keep the rest")
        check("kept too, nothing waits", until_true(lambda: not waits(), 30))
        check("the page says so", until_true(lambda: "Nothing waits for your review." in lines(n, REVIEW), 20))
        n.shot("could-9-none.png")
        check("the change on the list was left out", until_true(lambda: gone in (on_it(there) or []), 30)
              or print("  ", on_it(there)))
        check("what it wrote to Cy is hers", not said(laptop, "Cy", "to Cy").get("unconfirmed"))
        there.s.close()
        between.close()
    except SystemExit as stopped:
        check(f"stopped: {stopped.code}", False)
    finally:
        finish(screens, everyone)


if __name__ == "__main__":
    main()
