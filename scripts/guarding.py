#!/usr/bin/env python3
"""A guardian's window during a recovery (D77-D80). Bo and Cy guard Ana, 2 of
2, with a 4 s wait. Bo's window gives a recovery invitation, read from its QR
code as a phone would, and a new device takes it up. That device is lost
before anything is done: a second one starts over, through both guardians.
Bo's window shows the first, warns of the second, and Bo says never to
confirm the first. Then he agrees to the second: the service's warning, "I
understand", and the five words the new device shows; words that are not
the ones shown are refused, in the service's words. Cy agrees through the
service. Ana's own window then says, above her chats, that a recovery of
her is under way, with Object (D292), which she presses: the alert stays,
saying so. After the (doubled) wait Bo confirms in the window, Cy through the service,
and the recovery is in effect. Bo and Cy give back no account (the
service's CARDINAL2_TEST_GIVE_NO_ACCOUNT), so the new device's window, opened
then, asks before going on without it. No camera, no microphone; same isolation as
scene.py.

    scripts/guarding.py [shots-directory]

GUARD_PROBE stops at a screenshot: `invite`, `two`, `agree`,
`confirm`.
"""
import os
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
from call import Screen, check
import drive
from guardians import (Probe, finish, found, guarded, lines, meet, name_guardians, people, probe,
                       tap, to_bottom, until_true, window, words_of)

OUT = Path(out_arg or scene.HERE / "shots")
call.OUT = OUT
AGREE = "Agree to Ana's recovery"
# D292: what each of the person's devices shows above the chats.
ALERT = "A recovery of you is under way. If this isn't you, object."
OBJECTED = "You said it is not you, so your guardians wait twice as long."
CONFIRM = "Confirm Ana's recovery"


def shown(g, who):
    return (guarded(g, who)["recoveries"] or [{}])[0]


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    root = tempfile.mkdtemp(prefix="cr", dir=scene.TMP)
    everyone, screens = [], []
    try:
        (ana,), said = people(root, "Ana")
        # Bo and Cy give back no account in a recovery (a test hook of the
        # service's), so the new device must ask before going on without.
        os.environ["CARDINAL2_TEST_GIVE_NO_ACCOUNT"] = "1"
        (bo, cy), _ = people(root, "Bo", "Cy")
        os.environ.pop("CARDINAL2_TEST_GIVE_NO_ACCOUNT")
        everyone = [ana, bo, cy]
        meet(ana, bo)
        meet(ana, cy)
        for g in (bo, cy):
            g.ask({"cmd": "guarding-accept", "who": "Ana"})
        name_guardians(ana, [bo, cy], words_of(said["Ana"]))

        b = window(":93", bo, root, "recovery")
        screens = [b]
        tap(b, "Recovery invitation…")
        time.sleep(1.5)
        probe("invite", b)
        b.shot("guarding-1-bo-invitation.png")
        codes = drive.read_qr(OUT / "guarding-1-bo-invitation.png")
        check("Bo's window gives a recovery invitation, as a QR code a phone reads",
              len(codes) == 1 and codes[0].startswith("cardinal:"))
        tap(b, "Done", "Recovery invitation")

        # A new device takes it up, and is lost before anything is done.
        first = Person(root, "First")
        everyone.append(first)
        fp1 = first.ask({"cmd": "recover-start", "code": codes[0]})["fingerprint"]
        print("first", fp1, flush=True)
        until(lambda: shown(bo, ana).get("fingerprint") == fp1, "Bo's device sees the first recovery", 60)
        first.stop()
        # Ana starts over on another, through both guardians.
        second = Person(root, "Second")
        everyone.append(second)
        for g in (cy, bo):
            code = g.ask({"cmd": "guarding-invite", "who": "Ana"})["code"]
            r = second.ask({"cmd": "recover-start", "code": code})
        fp2 = r["fingerprint"]
        print("second", fp2, flush=True)
        check("Bo's device keeps showing the first, and counts the second",
              until_true(lambda: guarded(bo, ana)["waiting"] == 1, 60)
              and shown(bo, ana)["fingerprint"] == fp1)
        # Ana's own device warns of both; the first is not her: she says so.
        a = window(":95", ana, root, "recovery")
        screens.append(a)
        mine = lambda: ana.ask({"cmd": "guardians"})["recoveries"]
        until(lambda: {r["fingerprint"] for r in mine()} >= {fp1, fp2}, "Ana's device sees both", 60)
        until(lambda: len(found(a, "It is not me")) == 2, "her window warns of both", 15)
        check("no alert above her chats while no guardian has agreed (D292)",
              not found(a, ALERT, label=True) and not found(a, "Object"))
        a.shot("guarding-2-ana-warned.png")
        at = [r["fingerprint"] for r in mine() if not r["in_effect"]].index(fp1)
        tap(a, "It is not me", nth=at)
        check("Ana says in her window that the first is not her",
              until_true(lambda: next(r for r in mine() if r["fingerprint"] == fp1)["objected"], 20))
        time.sleep(1.5)
        a.shot("guarding-3-ana-objected.png")
        a.close()
        screens.remove(a)

        time.sleep(3)
        to_bottom(b)
        probe("two", b)
        b.shot("guarding-4-bo-second-arrives.png")

        # Ana tells Bo the first is not hers: never confirm it.
        tap(b, "Never confirm this one…")
        time.sleep(1)
        b.shot("guarding-5-bo-never.png")
        tap(b, "Never confirm it", "Never confirm this recovery")
        check("Bo says never to the first, in the window",
              until_true(lambda: guarded(bo, ana)["never"] == [fp1], 20))
        check("and the second is shown",
              until_true(lambda: shown(bo, ana).get("fingerprint") == fp2, 20))
        # Cy, who may have seen the first too, says never through the service.
        cy.ask({"cmd": "guarding-never", "who": "Ana", "fingerprint": fp1})

        # Bo agrees to the second.
        until(lambda: found(b, "Agree…"), "Bo's window offers to agree", 15)
        to_bottom(b)
        b.shot("guarding-6-bo-sees-second.png")
        tap(b, "Agree…")
        time.sleep(1)
        probe("agree", b)
        b.shot("guarding-7-bo-warning.png")
        check("Agree waits for I understand and five words",
              found(b, "Agree", AGREE, sensitive=False))
        tap(b, "I understand", AGREE)
        tap(b, "five words", AGREE)
        b.xdo("type", "--delay", "20", fp1)
        tap(b, "Agree", AGREE)
        time.sleep(1.5)
        b.shot("guarding-8-bo-wrong-words.png")
        check("the first recovery's words are refused", not shown(bo, ana)["endorsed_by_me"])
        tap(b, "five words", AGREE)
        b.xdo("key", "ctrl+a")
        # Read out loud and typed as heard: capitals and dashes do not matter.
        b.xdo("type", "--delay", "20", fp2.upper().replace(" ", "-"))
        tap(b, "Agree", AGREE)
        check("Bo agrees in the window, with the five words the new device shows",
              until_true(lambda: shown(bo, ana)["endorsed_by_me"], 20))
        r = cy.ask({"cmd": "guarding-endorse", "who": "Ana", "fingerprint": fp2, "understood": True})
        check("Cy agrees through the service", r.get("ok") is not False)
        until(lambda: shown(bo, ana).get("pending"), "Bo sees enough of them agreed", 60)
        # Ana's own device is told, above her chats, with Object, until the
        # recovery is in effect (D292, D298); her Object doubles the wait.
        a = window(":95", ana, root, "")
        screens.append(a)
        check("Ana's window says a recovery of her is under way, above her chats, with Object",
              until_true(lambda: found(a, ALERT, label=True) and found(a, "Object"), 60))
        check("her service says it is pending",
              any(r["fingerprint"] == fp2 and r.get("pending") for r in mine()))
        a.shot("guarding-8a-ana-alerted.png")
        tap(a, "Object")
        check("Object objects to it",
              until_true(lambda: next(r for r in mine() if r["fingerprint"] == fp2)["objected"], 20))
        check("and the alert stays, saying so, without Object",
              until_true(lambda: OBJECTED in lines(a) and found(a, ALERT, label=True)
                         and not found(a, "Object"), 20))
        a.shot("guarding-8b-ana-objected.png")
        a.close()
        screens.remove(a)
        to_bottom(b)
        b.shot("guarding-9-bo-waits.png")
        tap(b, "Confirm…")
        probe("confirm", b)
        b.shot("guarding-10-bo-may-confirm.png")
        tap(b, "I understand", CONFIRM)
        tap(b, "five words", CONFIRM)
        b.xdo("type", "--delay", "20", fp2)
        b.shot("guarding-11-bo-confirming.png")
        tap(b, "Confirm", CONFIRM)
        check("after the wait, Bo confirms in the window",
              until_true(lambda: shown(bo, ana)["confirmed_by_me"], 20))
        until(lambda: cy.ask({"cmd": "guarding-confirm", "who": "Ana", "fingerprint": fp2,
                              "understood": True}).get("ok") is not False, "Cy confirms", 30)
        check("the recovery is in effect",
              until_true(lambda: second.ask({"cmd": "recover"}).get("in_effect"), 60))
        time.sleep(6)
        to_bottom(b)
        b.shot("guarding-12-bo-done.png")

        # The second device's window, opened now, goes on where the recovery
        # is. No guardian gave Ana's account back: Finish asks first.
        b.close()
        screens.remove(b)
        n = window(":94", second, root, "")
        screens.append(n)
        until(lambda: found(n, "Finish"), "the second device's window offers to finish", 20)
        n.shot("guarding-13-second-in-effect.png")
        check("no guardian gave the account back", second.ask({"cmd": "recover"})["held"] == 0)
        tap(n, "Finish")
        until(lambda: found(n, "Go on without my account"), "it asks first", 10)
        n.shot("guarding-14-second-asks.png")
        check("with no account given back, Finish asks before going on without it",
              second.ask({"cmd": "status"}).get("identity") is None)
        tap(n, "Go on without my account")
        check("going on without it makes the device Ana's",
              until_true(lambda: second.ask({"cmd": "status"}).get("identity")
                         == ana.ask({"cmd": "status"})["identity"], 60))
        until(lambda: found(n, "I have written them down"), "the new words are shown", 20)
        n.shot("guarding-15-second-new-words.png")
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
