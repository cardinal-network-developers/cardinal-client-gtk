#!/usr/bin/env python3
"""Back with the recovery sheet (clients.md, "Recovery, step by step": "The
sheet's way skips 1 to 4"; hosts.md, Restore).

Ana's laptop, her first device, knows Bo and writes to him; her nuc, paired
to it, is her always-on device, which her recovery sheet names (`cardinal2
recovery sheet`: its address and its key). The laptop
is lost. A new device's window, from its welcome page ("I lost my devices",
"I have my 24 words"), takes the 24 words and the nuc's address and
key, typed as a person copies them off the sheet (spaced, in capitals; first
with a slip, which the service refuses in its own words, D312), and
restores (`restore-from-host`): the device is Ana's, and the window goes on
at step 5, where her other devices are still hers: the nuc, which she still
has, which her account then holds and the nuc reads back (`recover-steps`,
D296), and the laptop, which she removes as lost, with her words since it
could manage her others (error 5). Step 6 has nobody to reach, and step 7
the review, Keep all until none wait; then the sequence ends, and opened
again the window stays on her conversations. Judged by what the services
hold and the window shows. Same isolation as scene.py.

    scripts/restoring.py [shots-directory]
"""
import os
import re
import subprocess
import sys
import tempfile
import time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
out_arg = sys.argv[1] if len(sys.argv) > 1 else None
sys.argv = sys.argv[:1]
# A stand-in for the camera, never a real one, which the page looks for.
os.environ["CARDINAL_UI_CAMERA"] = "test"
import scene
from scene import Person, until
import call
from call import check
from copies import pair
from guardians import finish, found, lines, meet, tap, tap_open, until_true, window, words_of

OUT = Path(out_arg or scene.HERE / "shots")
call.OUT = OUT
REVIEW = "Review your spaces"
# What the service says of a key typed with a slip (`host::KEY_SLIP`, D312).
SLIP = "that key has a slip in it. Check it against your recovery sheet; nothing was changed."


def step_shown(screen, n):
    return f"Step {n} of 7" in lines(screen)


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    root = tempfile.mkdtemp(prefix="rs", dir=scene.TMP)
    everyone, screens = [], []
    try:
        laptop, nuc, bo = (Person(root, n) for n in ("Ana", "Nuc", "Bo"))
        everyone = [laptop, nuc, bo]
        said = laptop.cli("init", "--yes", "--name", "Ana")
        words = words_of(said)
        bo.cli("init", "--yes", "--name", "Bo")
        until(lambda: laptop.ask({"cmd": "status"}).get("mounted"), "the laptop mounts", 60)
        pair(laptop, nuc)
        until(lambda: nuc.ask({"cmd": "status"}).get("identity"), "the nuc joins", 60)
        # Each named apart: both would be called after this computer.
        for d in laptop.ask({"cmd": "status"})["devices"]:
            laptop.cli("rename-device", d["key"], "laptop" if d.get("this") else "nuc")
        until(lambda: {d["name"] for d in nuc.ask({"cmd": "status"})["devices"]} == {"laptop", "nuc"},
              "the nuc knows both names", 30)
        meet(laptop, bo)
        # The nuc is her always-on device: the sheet names it.
        r = nuc.ask({"cmd": "host", "addresses": [f"127.0.0.1:{nuc.port}"]})
        check("the nuc is her always-on device", r.get("ok") is not False or print("  ", r))
        until(lambda: laptop.ask({"cmd": "recovery-sheet"}).get("hosts"), "the sheet names it", 60)
        sheet = laptop.cli("recovery", "sheet")
        at = re.search(r"Address:\s+(\S+)", sheet).group(1)
        key = re.search(r"Key:\s+(\S+)", sheet).group(1)
        print("sheet:", at, key, flush=True)
        laptop.cli("say", "Bo", "see you at the market")
        until(lambda: any(m["text"] == "see you at the market"
                          for m in bo.ask({"cmd": "messages", "who": "Ana"})["messages"]),
              "Bo has her message", 60)
        until(lambda: nuc.ask({"cmd": "status"}).get("files_ready"), "the nuc holds her files", 60)
        ana_id = laptop.ask({"cmd": "status"})["identity"]
        lost = next(d["name"] for d in laptop.ask({"cmd": "status"})["devices"] if d.get("this"))
        kept = next(d["name"] for d in nuc.ask({"cmd": "status"})["devices"] if d.get("this"))
        laptop.stop()
        everyone.remove(laptop)

        new = Person(root, "New")
        everyone.append(new)
        n = window(":97", new, root, "")
        screens.append(n)
        tap(n, "I lost my devices")
        tap(n, "I have my 24 words")
        check("the sheet's way asks for the words, the address and the key",
              until_true(lambda: found(n, "Your 24 recovery words") and found(n, "192.168.1.20:7171")
                         and found(n, "The key on your sheet"), 10))
        tap(n, "Your 24 recovery words")
        n.xdo("type", "--delay", "2", words)
        tap(n, "192.168.1.20:7171")
        n.xdo("type", "--delay", "2", at)
        tap(n, "The key on your sheet")
        # First with a slip, one letter miscopied: the key goes as typed,
        # the service reads it and refuses it (D312), and the window shows
        # the service's own sentence. Nothing is changed.
        slipped = ("b" if key[0] != "b" else "c") + key[1:]
        n.xdo("type", "--delay", "2", slipped.replace("-", " ").upper())
        tap(n, "Restore")
        check("a key with a slip is refused in the service's words, and nothing is changed",
              until_true(lambda: any(SLIP in l for l in lines(n)), 30)
              and not new.ask({"cmd": "status"}).get("identity")
              or print("  ", lines(n)))
        n.shot("restoring-1-slip.png")
        tap(n, "The key on your sheet")
        n.xdo("key", "ctrl+a")
        # as a person copies it: spaced, in capitals
        n.xdo("type", "--delay", "2", key.replace("-", " ").upper())
        n.shot("restoring-1-sheet.png")
        tap(n, "Restore")
        check("Restore makes the new device Ana's",
              until_true(lambda: new.ask({"cmd": "status"}).get("identity") == ana_id, 60))
        check("the window goes on at step 5, skipping 1 to 4",
              until_true(lambda: step_shown(n, 5), 30))
        check("step 5 lists her other devices, still hers",
              until_true(lambda: lost in lines(n) and kept in lines(n), 60)
              or print("  ", lines(n)))
        check("and says that each goes on receiving everything until it is removed, and what is asked of a lost one",
              any("each goes on receiving everything" in x and "whether somebody else could have used it." in x for x in lines(n)))
        n.shot("restoring-2-devices.png")
        tap(n, f"I still have {kept}")
        check("the nuc, still had, is said so",
              until_true(lambda: "You still have it." in lines(n), 10))
        # Held in her account (`recover-steps`, D296): the nuc, one of her
        # devices, reads that she came back by the sheet, and that she still
        # has it.
        nuc_key = next(d["key"] for d in nuc.ask({"cmd": "status"})["devices"] if d.get("this"))[:16]
        check("her account holds that she still has the nuc",
              until_true(lambda: nuc_key in (new.ask({"cmd": "recover"}).get("still_had") or []), 20))
        check("and the nuc reads it back: the sheet's way, the nuc still had",
              until_true(lambda: (lambda r: r.get("restored") is True
                                  and nuc_key in (r.get("still_had") or []))(nuc.ask({"cmd": "recover"})), 60)
              or print("  the nuc's recover:", {k: nuc.ask({"cmd": "recover"}).get(k)
                                                 for k in ("restored", "still_had", "set_aside")}))
        tap(n, f"Remove {lost}")
        tap(n, "It was lost or stolen")
        tap(n, "Yes, or I'm not sure")
        # The laptop could manage her others: only her words remove it.
        if until_true(lambda: found(n, "Your 24 recovery words"), 10):
            tap(n, "Your 24 recovery words")
            n.xdo("type", "--delay", "2", words)
            tap(n, "Remove")
        check("the laptop is removed",
              until_true(lambda: all(d["name"] != lost for d in new.ask({"cmd": "status"})["devices"]), 30))
        # The laptop added the nuc, which stays (identity.md: shown): OK.
        check("the window says what the laptop added stays",
              until_true(lambda: any("laptop added nuc" in x for x in lines(n)), 10))
        n.shot("restoring-3-removed.png")
        tap(n, "OK")
        check("step 6 has nobody to reach after the sheet",
              not any(c.get("unreached") for c in new.ask({"cmd": "contacts"})["contacts"]))
        waiting = until_true(lambda: (new.ask({"cmd": "status"}).get("reviews_waiting") or 0) > 0, 60)
        if waiting:
            check("the window goes on to step 7, the review",
                  until_true(lambda: step_shown(n, 7), 30))
            n.shot("restoring-4-review-step.png")
            tap_open(n, REVIEW, REVIEW, "Close")
            for _ in range(10):
                if new.ask({"cmd": "status"}).get("reviews_waiting") == 0:
                    break
                if until_true(lambda: found(n, "Keep all", REVIEW), 15):
                    tap(n, "Keep all", REVIEW)
                    time.sleep(2)
            check("Keep all brings the count to none",
                  until_true(lambda: new.ask({"cmd": "status"}).get("reviews_waiting") == 0, 30))
            tap(n, "Close", REVIEW)
        check("with each step done, the window shows her conversations",
              until_true(lambda: found(n, "Your devices") and not step_shown(n, 5), 30))
        n.shot("restoring-5-back.png")
        n.close()
        screens.remove(n)
        n = window(":97", new, root, "")
        screens.append(n)
        check("and opened again, stays there",
              until_true(lambda: found(n, "Your devices"), 20)
              and not any(step_shown(n, k) for k in range(1, 8)))
    except SystemExit as stopped:
        check(f"stopped: {stopped.code}", False)
    finally:
        finish(screens, everyone)


if __name__ == "__main__":
    main()
