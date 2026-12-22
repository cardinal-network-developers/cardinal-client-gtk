#!/usr/bin/env python3
"""Back with the 24 words and the help of someone she knows (D341, hosts.md
"With a contact's help"; clients.md, "Recovery, step by step").

Grandma has a laptop and a phone, Ben as a contact, Garden club with him,
and Chess, which he owns, with Cy, whom she has not met. Both her devices go
for good, and nothing of hers is stored anywhere else.

- Ben's window: About Grandma has Help Grandma come back…, which first says
  what is at stake, then shows the code, from where it works, and that it
  ends as it is closed. Closed, it has ended: her new device cannot reach
  it. Shown again, it is another, and it is no invitation of his.
- Her new device's window, from its welcome page (I lost my devices, I have
  my 24 words): her words with a slip are refused; then her words and Ben's
  code. Nobody has her account, it says, with her other devices asked about
  and nothing changed. Try again later leaves the page, and the words with
  it. Typed again, All of them are gone asks once more, with the name people
  see, and Start again makes the device hers.
- Step 6 says her list of people did not come back, and lists the two groups
  to join. Joined, Chess lists Cy to invite or to ask to meet. Ben is there,
  with what they said. Set aside, step 6 is over; and after the review, so
  is coming back.
- The words are in nothing her device's window or service wrote.

Judged by what the services hold and by what the windows show. Same
isolation as scene.py.

    scripts/helping.py [shots-directory]
"""
import os
import subprocess
import sys
import tempfile
import time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
out_arg = sys.argv[1] if len(sys.argv) > 1 else None
sys.argv = sys.argv[:1]
# A stand-in for the camera, and never a real one: Scan… is offered.
os.environ["CARDINAL_UI_CAMERA"] = "test"
import scene
from scene import BIN, Person, until
import call
from call import check
from copies import pair
from guardians import finish, found, lines, meet, tap, tap_open, until_true, window, words_of

OUT = Path(out_arg or scene.HERE / "shots")
call.OUT = OUT
HELP = "Help Grandma come back"
SCAN = "Scan the code"
REVIEW = "Review your spaces"
WORDS = "Your 24 recovery words"
CODE = "cardinal:…"
QUICK = {"CARDINAL2_TEST_PULL_SECS": "2", "CARDINAL2_TEST_FILL_GAP_MS": "200",
         "CARDINAL2_TEST_FILL_WHOLE_MS": "1500"}


def code_shown(n):
    return next((x for x in lines(n, HELP) if x.startswith("cardinal:")), None)


def texts(p, who):
    return [m["text"] for m in p.ask({"cmd": "messages", "who": who}).get("messages") or []]


def restore(p, code, words):
    """What the command says of coming back with `code`, whichever way."""
    r = subprocess.run([BIN, "recovery", "restore", "--code", code], env=p.env, input=words,
                       capture_output=True, text=True, timeout=60)
    return r.stdout + r.stderr


def typed(n, field, words):
    tap(n, field)
    n.xdo("key", "ctrl+a")
    n.xdo("type", "--delay", "2", words)


def step_shown(n, k):
    return f"Step {k} of 7" in lines(n)


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    root = tempfile.mkdtemp(prefix="cb", dir=scene.TMP)
    everyone, screens = [], []
    try:
        said = {}
        for name in ("Ben", "Cy", "Grandma"):
            p = Person(root, name, env=QUICK)
            everyone.append(p)
            said[name] = p.cli("init", "--yes", "--name", name)
            until(lambda: p.ask({"cmd": "status"}).get("mounted"), f"{name} mounts", 60)
        ben, cy, grandma = everyone
        words = words_of(said["Grandma"])
        phone = Person(root, "Phone", env=QUICK)
        everyone.append(phone)
        pair(grandma, phone)
        meet(grandma, ben)
        meet(ben, cy)
        grandma.cli("say", "Ben", "I wrote the recipe down")
        ben.cli("say", "Grandma", "keep it safe")
        for owner, name, people in ((grandma, "Garden club", ["Ben"]), (ben, "Chess", ["Grandma", "Cy"])):
            owner.ask({"cmd": "group-create", "name": name, "people": people})
            for p in [x for x in everyone[:3] if x.name in people]:
                until(lambda: any(o["name"] == name for o in p.ask({"cmd": "groups"})["offers"]),
                      f"{p.name} is offered {name}", 60)
                o = next(o for o in p.ask({"cmd": "groups"})["offers"] if o["name"] == name)
                p.ask({"cmd": "group-join", "group": bytes.fromhex(o["group"])})
        until(lambda: len(texts(ben, "Grandma")) == 2
              and all(len(ben.ask({"cmd": "group-members", "group": bytes.fromhex(g["group"])})["members"]) == k
                      for g in ben.ask({"cmd": "groups"})["groups"]
                      for k in [2 if g["name"] == "Garden club" else 3]), "Ben has it all", 60)
        who = grandma.ask({"cmd": "status"})["identity"]
        for p in (grandma, phone):
            p.stop()
            everyone.remove(p)

        # Ben shows a code.
        b = window(":107", ben, root, "about:Grandma")
        screens.append(b)
        tap(b, HELP + "…")
        check("before any code, what is at stake is said",
              until_true(lambda: any("Do this only if you are sure it is Grandma" in x for x in lines(b)), 10))
        time.sleep(0.5)
        b.shot("helping-1-asks.png")
        tap(b, "Show the code")
        check("then the code, from where it works, and until when",
              until_true(lambda: code_shown(b) and any("It ends when you close this." in x
                                                       for x in lines(b, HELP)), 20) or print("  ", lines(b)))
        time.sleep(0.5)
        b.shot("helping-2-code.png")
        first = code_shown(b)
        check("it is among none of his invitations",
              all(i.get("used") or i.get("name") for i in ben.ask({"cmd": "invitations"})["invitations"])
              or print("  ", ben.ask({"cmd": "invitations"})["invitations"]))
        new = Person(root, "New", env=QUICK)
        everyone.append(new)
        tap(b, "Done", HELP)
        until(lambda: not lines(b, HELP), "it is closed", 10)
        time.sleep(1)
        check("closed, it has ended: her new device does not reach it",
              "could not reach" in restore(new, first, words).lower())
        tap(b, HELP + "…")
        tap(b, "Show the code")
        until(lambda: code_shown(b), "a code is shown again", 20)
        code = code_shown(b)
        check("shown again, it is another", code != first)

        # Her new device.
        n = window(":108", new, root, "")
        screens.append(n)
        tap(n, "I lost my devices")
        tap(n, "I have my 24 words")
        check("the page has both ways: her always-on device, and someone she knows",
              until_true(lambda: found(n, WORDS) and found(n, CODE) and found(n, "192.168.1.20:7171"), 10))
        check("and Scan…, where there is a camera", until_true(lambda: found(n, "Scan…"), 10))
        time.sleep(0.5)
        n.shot("helping-3-words.png")
        tap_open(n, "Scan…", SCAN, "Cancel")
        time.sleep(1)
        n.shot("helping-3b-scan.png")
        tap(n, "Cancel", SCAN)
        # Two of the words swapped, as one may miscopy them.
        w = words.split()
        typed(n, WORDS, " ".join([w[1], w[0], *w[2:]]))
        typed(n, CODE, code)
        tap(n, "Come back")
        check("words with a slip are refused, and nothing is changed",
              until_true(lambda: any(x.startswith("One of the words is not right. Check each one against your sheet.")
                                     for x in lines(n)), 30)
              and not new.ask({"cmd": "status"}).get("identity"))
        n.shot("helping-3c-refused.png")
        # The code he closed, with her words right.
        typed(n, WORDS, words)
        typed(n, CODE, first)
        tap(n, "Come back")
        check("a code nobody answers says what to do, and nothing technical",
              until_true(lambda: "Could not reach them. Ask them to keep the code open on their screen, then "
                                 "try again." in lines(n), 60) or print("  ", lines(n)))
        n.shot("helping-3d-no-answer.png")
        typed(n, CODE, code)
        tap(n, "Come back")
        gone = "All of them are gone"
        check("nobody has her account, and that is said, with her other devices asked about",
              until_true(lambda: found(n, gone) and found(n, "One of them still works")
                         and any(x.startswith("Ben's device can bring back who you are") for x in lines(n)), 60)
              or print("  ", lines(n)))
        check("and nothing was changed", not new.ask({"cmd": "status"}).get("identity"))
        time.sleep(0.5)
        n.shot("helping-4-nobody.png")
        tap(n, "Try again later")
        tap(n, "I have my 24 words")
        until(lambda: found(n, WORDS), "the page is back", 10)
        tap(n, "Come back")
        check("left, the page forgot the words",
              until_true(lambda: any("Type all 24 words" in x for x in lines(n)), 10))
        typed(n, WORDS, words)
        typed(n, CODE, code)
        tap(n, "Come back")
        until(lambda: found(n, gone), "nobody, again", 60)
        tap(n, gone)
        check("starting again without them is asked once more",
              until_true(lambda: found(n, "Start again")
                         and any("taken off as lost" in x for x in lines(n)), 10))
        typed(n, "Your name", "Grandma")
        time.sleep(0.5)
        n.shot("helping-5-all-gone.png")
        check("and nothing has changed before that", not new.ask({"cmd": "status"}).get("identity"))
        tap(n, "Start again")
        check("Start again makes the new device hers",
              until_true(lambda: new.ask({"cmd": "status"}).get("identity") == who, 90) or print("  ", lines(n)))
        check("step 6 says her list of people did not come back",
              until_true(lambda: step_shown(n, 6)
                         and any("Your list of people did not come back" in x for x in lines(n)), 60)
              or print("  ", lines(n)))
        check("and lists the groups to join",
              until_true(lambda: "Garden club" in lines(n) and "Chess" in lines(n)
                         and found(n, "Join Chess") and found(n, "Join Garden club"), 90) or print("  ", lines(n)))
        time.sleep(0.5)
        n.shot("helping-6-groups.png")
        for name in ("Chess", "Garden club"):
            tap(n, f"Join {name}")
            check(f"Join joins {name}",
                  until_true(lambda: any(g["name"] == name for g in new.ask({"cmd": "groups"})["groups"]), 60))
        check("in Chess is Cy, no contact of hers now, to invite or to ask to meet",
              until_true(lambda: "Cy" in lines(n) and found(n, "Ask to meet Cy") and found(n, "Invite Cy"), 60)
              or print("  ", lines(n)))
        time.sleep(0.5)
        n.shot("helping-7-people.png")
        tap(n, "Ask to meet Cy")
        check("Ask to meet asks",
              until_true(lambda: "Asked to meet Cy." in lines(n), 20) or print("  ", lines(n)))
        check("Ben is there again, with what they said",
              until_true(lambda: {"I wrote the recipe down", "keep it safe"} <= set(texts(new, "Ben")), 60))
        new.cli("say", "Ben", "I am back")
        check("and they go on talking", until_true(lambda: "I am back" in texts(ben, "Grandma"), 60))
        n.close()
        screens.remove(n)
        n = window(":108", new, root, "")
        screens.append(n)
        check("opened again, the window is on step 6",
              until_true(lambda: step_shown(n, 6), 20) or print("  ", lines(n)))
        tap(n, "Set this aside")
        check("set aside, the review is next",
              until_true(lambda: step_shown(n, 7), 20) or print("  ", lines(n)))
        tap_open(n, REVIEW, REVIEW, "Close")
        for _ in range(8):
            if new.ask({"cmd": "status"}).get("reviews_waiting") == 0:
                break
            if until_true(lambda: found(n, "Keep all", REVIEW), 15):
                tap(n, "Keep all", REVIEW)
                time.sleep(2)
        tap(n, "Close", REVIEW)
        check("and then it is over: her conversations",
              until_true(lambda: found(n, "Your devices") and any("Ben" in x for x in lines(n))
                         and not any(step_shown(n, k) for k in range(1, 8)), 30) or print("  ", lines(n)))
        time.sleep(0.5)
        n.shot("helping-8-back.png")
        # Three in a row are hers; one alone is a word like any other.
        three = [" ".join(w[i:i + 3]).encode() for i in range(22)]
        wrote = [f for f in Path(new.home).rglob("*") if f.is_file() and "files" not in f.parts]
        check(f"none of the {len(wrote)} files her device wrote has her words",
              wrote and not [f for f in wrote if any(t in f.read_bytes() for t in three)])
    except SystemExit as stopped:
        check(f"stopped: {stopped.code}", False)
    finally:
        finish(screens, everyone)


if __name__ == "__main__":
    main()
