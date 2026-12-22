#!/usr/bin/env python3
"""A whole recovery in windows, step by step (clients.md, "Recovery, step by
step"), through two guardians who are strangers to each other, with no host
(D77-D80): the scenarios "A guardian recovery runs from first setup through
steps 1 to 7, and lands on the same step after the window is closed" and
"Reach your people lists every contact with the device that recorded them;
an invitation reaches one again and takes them off the list; a refusal does
too".

Ana's one device asks Bo and Cy to guard her; they accept, she names them
(2 of 2, 4 s wait), and each holds a sealed copy of her account. Bo and Cy
are not each other's contacts. Her device is then gone for good. A new
device's window, from its welcome page ("I lost my devices", "My guardians
can help"), makes an invitation for Cy, who is there in person, before it
knows whom it recovers; Cy's window takes it up under Add someone and asks
whom it is for. The window shows the five words to read out and how far the
recovery has come, and adds Bo's recovery invitation, read from the QR code
in Bo's window. Bo agrees and confirms in his
window, with the five words; Cy through the service. The new device's window
says when it is in effect and the account is back, asks nothing of when the
devices were lost (D212), and Finish makes the device Ana's. Closed and
opened again at steps 2, 4 and 6, the window lands on the same step.

4. The new words, until two of them are typed back right; then the service
   is told they are written down (`recover-words-written`) and forgets them.
5. Her lost laptop, listed to pair again: started again, it is told it
   was removed by a contact who knows (D287), and its window says so and
   offers to pair it again on its own (`pair-again`, D268), keeping what it
   holds; the code it shows is typed on the new device, and step 5 says it
   is back.
6. Every contact, each with the laptop that recorded them (`unreached`,
   `added_by`). An invitation reaches Dee again and takes her off; Eve is
   refused and goes too; Dee, back in touch, is asked to put her back in
   touch with Fay (`group-connect` `via`), and is asked. The rest are set
   aside, which her account holds (`recover-steps`, D296): her laptop reads
   it back, and the window, its own notes gone, still says so.
7. The review, from the step: Keep all until none wait.

Then the sequence ends, the window shows her conversations, and opened
again it stays there. Bo's window says, under her name, that she was
recovered by guardians she chose, and that the device he met her through
was removed, so they meet again to talk (D199). No camera, no microphone;
same isolation as scene.py.

    scripts/recovering.py [shots-directory]

GUARD_PROBE stops at a screenshot: `here`, `reading`, `finish`, `words`.
"""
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
from scene import BIN, Person, until
import call
from call import check
import drive
from guardians import (Probe, finish, found, guarded, lines, meet, name_guardians, people, probe, tap,
                       tap_open, to_bottom, until_true, window, words_of)

OUT = Path(out_arg or scene.HERE / "shots")
call.OUT = OUT
LOST = "I lost my devices"
GUARDIANS = "My guardians can help"
REVIEW = "Review your spaces"
AGREE = "Agree to Ana's recovery"
CONFIRM = "Confirm Ana's recovery"


KEPT = ("Your lost devices did this in your groups before you removed them. "
        "Look for anything that wasn't you.")


# What a window says where the device met was removed (interface.md, D199).
REMOVED_MET = "Ana's devices say the one you met was removed. Meet Ana again to talk."


def start_again(p):
    """`p`'s service again, as it was (scripts/review.py)."""
    p.sock.unlink(missing_ok=True)
    p.proc = subprocess.Popen(
        [BIN, "daemon", "--no-discovery", "--listen", f"127.0.0.1:{p.port}", "--mount", str(p.mount)],
        env=p.env, stdout=open(p.home / "log", "ab"), stderr=subprocess.STDOUT)
    until(lambda: answers(p), f"{p.name} starts", 30)


def answers(p):
    """Whether `p`'s service answers."""
    try:
        return p.sock.exists() and p.ask({"cmd": "status"}).get("ok") is not False
    except OSError:
        return False


def shown(g, who):
    return (guarded(g, who)["recoveries"] or [{}])[0]


def pairing(p):
    """`p`'s `pair-status`, or nothing while its service starts again."""
    try:
        return p.ask({"cmd": "pair-status"})
    except OSError:
        return {}


def step_shown(screen, n):
    """Whether the window shows step `n` of 7."""
    return f"Step {n} of 7" in lines(screen)


def again(screen, person, root, opening=""):
    """The window closed, and opened again on the same display."""
    display = screen.display
    screen.close()
    time.sleep(0.5)
    return window(display, person, root, opening)


def unreached(p):
    """`p`'s contacts not reached yet, by name, with the device that
    recorded each."""
    return {c["name"]: c.get("added_by") for c in p.ask({"cmd": "contacts"})["contacts"]
            if c.get("unreached")}


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    root = tempfile.mkdtemp(prefix="cv", dir=scene.TMP)
    everyone, screens = [], []
    try:
        (ana, bo, cy, dee, eve, fay), said = people(root, "Ana", "Bo", "Cy", "Dee", "Eve", "Fay")
        everyone = [ana, bo, cy, dee, eve, fay]
        for other in (bo, cy, dee, eve, fay):
            meet(ana, other)
        meet(dee, fay)
        for g in (bo, cy):
            ana.ask({"cmd": "guardians-ask", "who": g.name})
            until(lambda: "Ana" in g.ask({"cmd": "guarding"})["asked"], f"{g.name} is asked", 30)
            g.ask({"cmd": "guarding-accept", "who": "Ana"})
        name_guardians(ana, [bo, cy], words_of(said["Ana"]))
        for g in (bo, cy):
            # in touch as contacts, the guardian takes her account, sealed
            ana.cli("say", g.name, "you guard me now")
            until(lambda: guarded(g, ana)["account_copy"], f"{g.name} holds her account", 90)
        check("Bo and Cy are strangers to each other",
              not any(c["name"].lower() == "cy" for c in bo.ask({"cmd": "contacts"})["contacts"])
              and not any(c["name"].lower() == "bo" for c in cy.ask({"cmd": "contacts"})["contacts"]))
        ana_id = ana.ask({"cmd": "status"})["identity"]
        ana_device = next(d["name"] for d in ana.ask({"cmd": "status"})["devices"] if d.get("this"))
        ana.stop()
        everyone.remove(ana)

        new = Person(root, "New")
        everyone.append(new)
        n = window(":94", new, root, "")
        b = window(":93", bo, root, "recovery")
        screens = [n, b]
        n.shot("recovering-1-welcome.png")

        # Cy is there in person, before any invitation: the new device's
        # window makes one, and Cy's window takes it up, saying whom for.
        tap(n, LOST)
        tap(n, GUARDIANS)
        time.sleep(0.8)
        check("step 1 is Ask your guardians", step_shown(n, 1) and "Ask your guardians" in lines(n))
        n.shot("recovering-2-asking.png")
        tap(n, "A guardian is here with me…")
        # The service makes the new keys first, which a busy machine is slow at.
        until_true(lambda: found(n, "Done", "For a guardian here"), 20)
        time.sleep(1)
        probe("here", n)
        n.shot("recovering-3-for-a-guardian-here.png")
        here = drive.read_qr(OUT / "recovering-3-for-a-guardian-here.png")
        check("from the start, the new device's window makes an invitation for a guardian there",
              len(here) == 1 and here[0].startswith("cardinal:"))
        check("it does not know whom it recovers yet", new.ask({"cmd": "recover"}).get("identity") is None)
        tap(n, "Done", "For a guardian here")
        c = window(":95", cy, root, "add")
        screens.append(c)
        tap(c, "cardinal:")
        c.xdo("type", "--delay", "2", here[0])
        tap(c, "Connect")
        tap(c, "Ana", "Whom is this for?")
        check("Cy's window asks whom it is for, and the new device learns it is Ana",
              until_true(lambda: (new.ask({"cmd": "recover"}).get("identity") or "").startswith(ana_id), 60))
        time.sleep(1)
        c.shot("recovering-4-cy-took-it-up.png")
        check("for Cy it is no new contact",
              not any("recovery" in x["name"].lower() for x in cy.ask({"cmd": "contacts"})["contacts"]))
        c.close()
        screens.remove(c)
        until(lambda: new.ask({"cmd": "recover"}).get("asked"), "Cy's device proposes it", 60)
        fp = new.ask({"cmd": "recover"})["fingerprint"]
        print("fingerprint", fp, flush=True)
        check("the fingerprint is five words", len(fp.split()) == 5)
        check("the window goes on to step 2, the words to read",
              until_true(lambda: step_shown(n, 2) and fp in lines(n), 20))
        probe("reading", n)
        n.shot("recovering-5-read-these-words.png")

        # Bo, elsewhere, gives an invitation; the new device adds it.
        tap(b, "Recovery invitation…")
        time.sleep(1.5)
        b.shot("recovering-6-bo-invitation.png")
        codes = drive.read_qr(OUT / "recovering-6-bo-invitation.png")
        tap(b, "Done", "Recovery invitation")
        tap(n, "cardinal:…")
        n.xdo("type", "--delay", "2", codes[0])
        tap(n, "Add")
        check("Bo's invitation, added in the window, puts the new device in touch with both",
              until_true(lambda: new.ask({"cmd": "recover"})["guardians"] == 2, 60))
        until(lambda: shown(cy, ana).get("fingerprint") == fp, "Cy's device sees it", 60)
        until(lambda: shown(bo, ana).get("fingerprint") == fp, "Bo's device sees it", 60)
        # Closed and opened again, it lands on the same step.
        n = again(n, new, root)
        screens[0] = n
        check("closed and opened again, the window lands on step 2, with the same words",
              until_true(lambda: step_shown(n, 2) and fp in lines(n), 20))

        # Bo agrees in the window, with the words read out; Cy through the service.
        tap_open(b, "Agree…", AGREE, "I understand")
        tap(b, "I understand", AGREE)
        tap(b, "five words", AGREE)
        b.xdo("type", "--delay", "20", fp)
        tap(b, "Agree", AGREE)
        check("Bo agrees in the window",
              until_true(lambda: shown(bo, ana)["endorsed_by_me"], 20))
        r = cy.ask({"cmd": "guarding-endorse", "who": "Ana", "fingerprint": fp, "understood": True})
        check("Cy agrees through the service", r.get("ok") is not False)
        until(lambda: new.ask({"cmd": "recover"})["endorsed"] == 2, "the new device sees both agreed", 60)
        check("with both agreed, the window says to wait (step 3), and that nothing needs doing",
              until_true(lambda: step_shown(n, 3) and any("Nothing needs doing" in x for x in lines(n)), 20)
              or new.ask({"cmd": "recover"}).get("in_effect"))
        # About how long is left, from the service (`confirm_from_ms`, D296).
        left = [x for x in lines(n) if "Your guardians can confirm it" in x]
        print("  step 3 says:", left, new.ask({"cmd": "recover"}).get("confirm_from_ms"), flush=True)
        check("and about how long is left, as the service says it",
              until_true(lambda: any("Your guardians can confirm it" in x for x in lines(n)), 10)
              or new.ask({"cmd": "recover"}).get("in_effect"))
        n.shot("recovering-7-agreed.png")
        tap_open(b, "Confirm…", CONFIRM, "I understand", secs=40)
        tap(b, "I understand", CONFIRM)
        tap(b, "five words", CONFIRM)
        b.xdo("type", "--delay", "20", fp)
        tap(b, "Confirm", CONFIRM)
        check("after the wait, Bo confirms in the window",
              until_true(lambda: shown(bo, ana)["confirmed_by_me"], 20))
        until(lambda: cy.ask({"cmd": "guarding-confirm", "who": "Ana", "fingerprint": fp,
                              "understood": True}).get("ok") is not False, "Cy confirms", 30)
        check("the new device sees it in effect, its account given back",
              until_true(lambda: (lambda v: v.get("in_effect") and v.get("held"))(new.ask({"cmd": "recover"})), 60))

        # Finish, and nothing asked of when the devices were lost: the
        # review after it replaces that (D212).
        until(lambda: found(n, "Finish"), "the window offers to finish", 10)
        probe("finish", n)
        n.shot("recovering-8-in-effect.png")
        check("the window asks nothing of when the devices were lost (D212)",
              not found(n, "I am not sure, or more than a week ago", sensitive=None))
        tap(n, "Finish")
        check("Finish makes the new device Ana's",
              until_true(lambda: new.ask({"cmd": "status"}).get("identity") == ana_id, 60))
        until(lambda: found(n, "I have written them down"), "the new words are shown", 20)
        time.sleep(1)
        probe("words", n)
        n.shot("recovering-10-new-words.png")
        r = new.ask({"cmd": "recovery-check", "words": words_of(said["Ana"])})
        check("her old words no longer work", r.get("ok") is False)
        check("her contacts are back, from what her guardians held",
              until_true(lambda: {c["name"].lower() for c in new.ask({"cmd": "contacts"})["contacts"]}
                         >= {"bo", "cy", "dee", "eve", "fay"}, 60))

        # Step 4: the words stay until proved, across a restart.
        words = new.ask({"cmd": "recover-finish"})["words"].split()
        check("step 4 shows the 24 new words", step_shown(n, 4) and "1. " + words[0] in lines(n))
        n = again(n, new, root)
        screens[0] = n
        check("closed and opened again, the window lands on step 4, with the same words",
              until_true(lambda: step_shown(n, 4) and "24. " + words[23] in lines(n), 20))
        tap(n, "I have written them down")
        until(lambda: any(re.match(r"^Word number \d+$", x) for x in lines(n)), "two words are asked", 10)
        asked = [int(m.group(1)) for x in lines(n) for m in [re.match(r"^Word number (\d+)$", x)] if m]
        check("two of the words are asked back, and they are off the screen",
              len(asked) == 2 and not any(x.startswith("1. ") for x in lines(n)))
        tap(n, "Word", nth=0)
        n.xdo("type", "--delay", "5", "wrong")
        tap(n, "Word", nth=1)
        n.xdo("type", "--delay", "5", words[asked[1] - 1])
        tap(n, "Check")
        check("a wrong word is said, and nothing goes on",
              until_true(lambda: any(x.startswith("Those are not words") for x in lines(n)), 10)
              and new.ask({"cmd": "recover-finish"}).get("words"))
        tap(n, "Word", nth=0)
        n.xdo("key", "ctrl+a")
        n.xdo("type", "--delay", "5", words[asked[0] - 1])
        n.shot("recovering-11-words-asked.png")
        tap(n, "Check")
        check("right, the service is told they are written down, and forgets them (D199)",
              until_true(lambda: new.ask({"cmd": "recover-finish"}).get("ok") is False, 20))

        # Step 5: the laptop she lost, to pair again.
        check("step 5 lists the device she lost, by its name",
              until_true(lambda: step_shown(n, 5) and ana_device in lines(n), 20))
        again_list = new.ask({"cmd": "recover"})["pair_again"]
        print("pair again", again_list, flush=True)
        check("the service lists it to pair again", any(p["name"] == ana_device for p in again_list))
        n.shot("recovering-12-pair-again.png")
        # The laptop was not lost after all: started again, it reaches a
        # contact who knows, is told it was removed (D287), and its window
        # says so and offers to pair it again on its own (D268); where it
        # hears from nobody, Pair again… on Ana's word.
        start_again(ana)
        everyone.append(ana)
        a = window(":96", ana, root, "devices")
        screens.append(a)
        told = until_true(lambda: ana.ask({"cmd": "status"}).get("removed"), 90)
        check("started again, the laptop is told it was removed, by someone who knows (D287)", told)
        if told:
            check("and its window says so, offering to pair it again, on its own",
                  until_true(lambda: "This device was removed" in lines(a) and found(a, "Pair it again"), 20))
            a.shot("recovering-13-laptop-pair-again.png")
            tap(a, "Pair it again")
        else:
            tap_open(a, "Pair again…", "Pair this device again", "Pair it again")
            a.shot("recovering-13-laptop-pair-again.png")
            tap(a, "Pair it again", "Pair this device again")
        check("on her word, the laptop starts again with no identity, keeping what it holds, and shows a code",
              until_true(lambda: pairing(ana).get("state") == "showing", 90))
        showing = ana.ask({"cmd": "pair-status"})
        code = showing.get("code") or ""
        # Where the code's list says it is (D316): on loopback, where the
        # laptop's service listens, as given.
        at = scene.reachable(showing.get("addrs")) or ""
        check("its window shows the code, under the name it had",
              until_true(lambda: code and code in lines(a), 30)
              and ana.ask({"cmd": "status"}).get("name") == ana_device)
        a.shot("recovering-14-laptop-code.png")
        # Typed on the new device; with no local discovery in a test, by
        # the CLI, with where the laptop listens.
        typed = subprocess.run([BIN, "pair", code, "--at", at],
                               env=new.env, capture_output=True, text=True, timeout=60)
        print("pair:", typed.stdout.strip(), typed.stderr.strip(), flush=True)
        check("the new device adds it again, by the same name",
              until_true(lambda: any(d["name"] == ana_device and not d.get("this")
                                     for d in new.ask({"cmd": "status"})["devices"]), 60))
        check("step 5 is done, and the window goes on to step 6",
              until_true(lambda: step_shown(n, 6), 20))
        tap(n, "5. Pair your devices again")
        check("step 5 says the laptop is back", until_true(lambda: "Paired again." in lines(n), 20))
        n.shot("recovering-15-paired-again.png")

        # Step 6: everyone not reached yet, with the device that recorded them.
        tap(n, "6. Reach your people")
        check("step 6 is shown", until_true(lambda: step_shown(n, 6), 10))
        check("the service lists Dee, Eve and Fay unreached, recorded by her laptop",
              until_true(lambda: all(unreached(new).get(x) == ana_device for x in ("Dee", "Eve", "Fay")), 60)
              or print("  unreached:", unreached(new)))
        print("unreached", unreached(new), flush=True)
        recorded = f"Recorded by your {ana_device}"
        check("the window lists every one, each with the device that recorded them",
              until_true(lambda: all(x in lines(n) for x in unreached(new))
                         and lines(n).count(recorded) == len(unreached(new)), 20))
        n.shot("recovering-16-reach.png")
        n = again(n, new, root)
        screens[0] = n
        check("closed and opened again, the window lands on step 6",
              until_true(lambda: step_shown(n, 6) and "Dee" in lines(n), 20))
        # An invitation reaches Dee again.
        tap_open(n, "Invite Dee", "An invitation for Dee", "Done")
        time.sleep(1.5)
        n.shot("recovering-17-invite-dee.png")
        code = drive.read_qr(OUT / "recovering-17-invite-dee.png")
        tap(n, "Done", "An invitation for Dee")
        r = dee.ask({"cmd": "accept", "code": code[0]}) if code else {"ok": False}
        check("Dee takes it up, and is reached again, a contact already", r.get("again") is True or print("  ", r))
        check("Dee leaves the service's list", until_true(lambda: "Dee" not in unreached(new), 60))
        check("and the window's", until_true(lambda: "Dee" not in lines(n), 20))
        # A refusal takes Eve off.
        tap(n, "Refuse Eve")
        check("Eve, refused, leaves the list",
              until_true(lambda: "Eve" not in unreached(new) and "Eve" not in lines(n), 20))
        # Dee, back in touch, is asked to put her back in touch with Fay.
        tap_open(n, "Ask someone to put you back in touch with Fay", "Back in touch with Fay", "Ask Dee")
        tap(n, "Ask Dee", "Back in touch with Fay")
        check("the window says Dee was asked",
              until_true(lambda: "Asked Dee to put you back in touch with Fay." in lines(n), 20))
        check("Dee's service lists her request, naming no group (D244, D256)",
              until_true(lambda: dee.ask({"cmd": "introductions"}).get("requests"), 60)
              or print("  ", dee.ask({"cmd": "introductions"})))
        n.shot("recovering-18-asked-dee.png")
        # Those left wait: set aside, held in her account (D296), so that
        # the window, its own notes gone, and her laptop read it back.
        tap(n, "Set this aside")
        check("set aside, step 6 says so", until_true(lambda: "Set aside" in lines(n), 10))
        check("and her account holds it (`recover-steps`)",
              until_true(lambda: new.ask({"cmd": "recover"}).get("set_aside") == [6], 20))
        check("which her laptop, paired again, reads back from the account",
              until_true(lambda: ana.ask({"cmd": "recover"}).get("set_aside") == [6], 90)
              or print("  laptop:", {k: ana.ask({"cmd": "recover"}).get(k) for k in ("set_aside", "no_longer_had")}))
        display = n.display
        n.close()
        notes = new.home / "config" / "cardinal2-gtk" / "recovery.json"
        print("  the window's notes:", notes.read_text() if notes.exists() else None, flush=True)
        notes.unlink(missing_ok=True)
        time.sleep(0.5)
        n = window(display, new, root, "")
        screens[0] = n
        tap(n, "6. Reach your people")
        check("opened again with its notes gone, the window says step 6 is set aside, from the service",
              until_true(lambda: step_shown(n, 6) and "Set aside" in lines(n), 20))

        # Step 7: the review, from the step.
        tap(n, "7. Review your spaces")
        check("step 7 says how many spaces wait",
              until_true(lambda: step_shown(n, 7) and any("for your review" in x for x in lines(n)), 20))
        n.shot("recovering-19-review-step.png")
        tap_open(n, REVIEW, REVIEW, "Close")
        for _ in range(12):
            if new.ask({"cmd": "status"}).get("reviews_waiting") == 0:
                break
            if until_true(lambda: found(n, "Keep all", REVIEW), 15):
                tap(n, "Keep all", REVIEW)
                time.sleep(2)
        check("Keep all, for each space, brings the count to none",
              until_true(lambda: new.ask({"cmd": "status"}).get("reviews_waiting") == 0, 30))
        tap(n, "Close", REVIEW)

        # Every step done or set aside: the sequence ends.
        check("with each step done or set aside, the window shows her conversations",
              until_true(lambda: not step_shown(n, 7) and found(n, "Your devices"), 30))
        n.shot("recovering-20-back.png")
        n = again(n, new, root)
        screens[0] = n
        check("and opened again, stays there",
              until_true(lambda: found(n, "Your devices"), 20) and not any(step_shown(n, k) for k in range(1, 8)))
        # Her one device confirmed no group change before the loss (D84):
        # none is kept to undo, and the window lists none.
        check("no change her old devices confirmed is kept",
              new.ask({"cmd": "recover"}).get("kept_changes") == [])
        check("and the window shows no list of them",
              KEPT not in lines(n))

        # Her contacts are told, calmly, under her name.
        b.close()
        screens.remove(b)
        check("Bo's service says Ana was recovered by guardians she chose",
              until_true(lambda: any(x["name"] == "Ana" and x.get("recovered")
                                     for x in bo.ask({"cmd": "contacts"})["contacts"]), 60))
        # The device Bo met her through is gone from her identity, and
        # nothing kept what it wrote with him: to talk, they meet again
        # (D178, D199).
        check("Bo's service says the device he met Ana through was removed (D199)",
              until_true(lambda: any(x["name"] == "Ana" and x.get("met_device_removed")
                                     for x in bo.ask({"cmd": "contacts"})["contacts"]), 60))
        b = window(":93", bo, root, "person:Ana")
        screens.append(b)
        check("and his window says so, in D199's words",
              until_true(lambda: REMOVED_MET in lines(b), 20))
        time.sleep(1)
        b.shot("recovering-21-bo-sees-ana-recovered.png")
    except Probe:
        pass
    except SystemExit as stopped:
        # A step that never came (a button not shown, a wait timed out)
        # fails the drive: finish's own exit would otherwise hide it.
        check(f"stopped: {stopped.code}", False)
    finally:
        finish(screens, everyone)


if __name__ == "__main__":
    main()
