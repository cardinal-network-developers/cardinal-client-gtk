#!/usr/bin/env python3
"""A whole recovery in windows, through two guardians who are strangers to
each other, with no host (D77-D80).

Ana's one device asks Bo and Cy to guard her; they accept, she names them
(2 of 2, 4 s wait), and each holds a sealed copy of her account. Bo and Cy
are not each other's contacts. Her device is then gone for good. A new
device's window, from its welcome page ("I lost my devices, and my guardians
can help"), takes up Bo's recovery invitation, read from the QR code in Bo's
window, and shows the five words to read out and how far the recovery has
come. Cy is there in person: the new device's window makes an invitation,
and Cy's window takes it up under Add someone. Bo agrees and confirms in his
window, with the five words; Cy through the service. The new device's window
says when it is in effect and the account is back, asks when the devices
were lost, and Finish makes the device Ana's: new words, then "Pair your
other devices again". Her contacts are back; Bo's window says, under her
name, that she was recovered by guardians she chose. No camera, no
microphone; same isolation as scene.py.

    scripts/recovering.py [shots-directory]

GUARD_PROBE stops at a screenshot: `reading`, `here`, `finish`, `words`.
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
import drive
from guardians import (Probe, finish, found, guarded, meet, name_guardians, people, probe, tap,
                       to_bottom, until_true, window, words_of)

OUT = Path(out_arg or scene.HERE / "shots")
call.OUT = OUT
LOST = "I lost my devices, and my guardians can help"
AGREE = "Agree to Ana's recovery"
CONFIRM = "Confirm Ana's recovery"


def shown(g, who):
    return (guarded(g, who)["recoveries"] or [{}])[0]


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    root = tempfile.mkdtemp(prefix="cv", dir=scene.TMP)
    everyone, screens = [], []
    try:
        (ana, bo, cy), said = people(root, "Ana", "Bo", "Cy")
        everyone = [ana, bo, cy]
        meet(ana, bo)
        meet(ana, cy)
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
        b = window(":93", bo, root, "devices")
        screens = [n, b]
        n.shot("recovering-1-welcome.png")

        # Bo gives an invitation; the new device's window takes it up.
        tap(b, "Recovery invitation…")
        time.sleep(1.5)
        b.shot("recovering-2-bo-invitation.png")
        codes = drive.read_qr(OUT / "recovering-2-bo-invitation.png")
        tap(b, "Done", "Recovery invitation")
        tap(n, LOST)
        time.sleep(0.8)
        n.shot("recovering-3-asking.png")
        tap(n, "cardinal:…")
        n.xdo("type", "--delay", "2", codes[0])
        tap(n, "Start")
        check("the new device's window starts the recovery with Bo's invitation",
              until_true(lambda: new.ask({"cmd": "recover"}).get("under_way"), 30))
        fp = new.ask({"cmd": "recover"})["fingerprint"]
        print("fingerprint", fp, flush=True)
        check("the fingerprint is five words", len(fp.split()) == 5)
        until(lambda: new.ask({"cmd": "recover"}).get("asked"), "Bo's device proposes it", 60)
        time.sleep(2)
        probe("reading", n)
        n.shot("recovering-4-read-these-words.png")

        # Cy is there: the new device makes an invitation, Cy's window takes it.
        tap(n, "Make an invitation for a guardian here…")
        time.sleep(1.5)
        probe("here", n)
        n.shot("recovering-5-for-a-guardian-here.png")
        here = drive.read_qr(OUT / "recovering-5-for-a-guardian-here.png")
        check("the new device's window makes an invitation for a guardian there",
              len(here) == 1 and here[0].startswith("cardinal:"))
        tap(n, "Done", "For a guardian here")
        c = window(":95", cy, root, "add")
        screens.append(c)
        tap(c, "cardinal:")
        c.xdo("type", "--delay", "2", here[0])
        tap(c, "Connect")
        check("Cy's window takes it up, and the new device is in touch with both",
              until_true(lambda: new.ask({"cmd": "recover"})["guardians"] == 2, 60))
        time.sleep(1)
        c.shot("recovering-6-cy-took-it-up.png")
        check("for Cy it is no new contact",
              not any("recovery" in x["name"].lower() for x in cy.ask({"cmd": "contacts"})["contacts"]))
        c.close()
        screens.remove(c)
        until(lambda: shown(cy, ana).get("fingerprint") == fp, "Cy's device sees it", 60)
        until(lambda: shown(bo, ana).get("fingerprint") == fp, "Bo's device sees it", 60)

        # Bo agrees in the window, with the words read out; Cy through the service.
        tap(b, "Agree…")
        tap(b, "I understand", AGREE)
        tap(b, "five words", AGREE)
        b.xdo("type", "--delay", "20", fp)
        tap(b, "Agree", AGREE)
        check("Bo agrees in the window",
              until_true(lambda: shown(bo, ana)["endorsed_by_me"], 20))
        r = cy.ask({"cmd": "guarding-endorse", "who": "Ana", "fingerprint": fp, "understood": True})
        check("Cy agrees through the service", r.get("ok") is not False)
        until(lambda: new.ask({"cmd": "recover"})["endorsed"] == 2, "the new device sees both agreed", 60)
        time.sleep(2)
        n.shot("recovering-7-agreed.png")
        tap(b, "Confirm…", secs=40)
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

        # When were the devices lost, and Finish.
        until(lambda: found(n, "Finish"), "the window offers to finish", 10)
        probe("finish", n)
        n.shot("recovering-8-in-effect.png")
        tap(n, "I am not sure, or more than a week ago")
        time.sleep(0.6)
        n.xdo("key", "Down")
        n.xdo("key", "Return")
        check("the window asks when the devices were lost",
              until_true(lambda: found(n, "Within the last hour"), 5))
        n.shot("recovering-9-lost-when.png")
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
                         >= {"bo", "cy"}, 60))
        tap(n, "I have written them down")
        until(lambda: found(n, "Done"), "the devices to pair again are shown", 10)
        time.sleep(1)
        n.shot("recovering-11-pair-again.png")
        again = new.ask({"cmd": "recover"})["pair_again"]
        print("pair again", again, flush=True)
        check("the device she lost is to pair again, by its name",
              any(p["name"] == ana_device for p in again))
        tap(n, "Done")
        time.sleep(2)
        n.shot("recovering-12-back.png")

        # Her contacts are told, calmly, under her name.
        b.close()
        screens.remove(b)
        check("Bo's service says Ana was recovered by guardians she chose",
              until_true(lambda: any(x["name"] == "Ana" and x.get("recovered")
                                     for x in bo.ask({"cmd": "contacts"})["contacts"]), 60))
        b = window(":93", bo, root, "person:Ana")
        screens.append(b)
        time.sleep(2.5)
        b.shot("recovering-13-bo-sees-ana-recovered.png")
    except Probe:
        pass
    finally:
        finish(screens, everyone)


if __name__ == "__main__":
    main()
