#!/usr/bin/env python3
"""A guardian's window during a recovery. Ana's one device is her host; Bo
and Cy are her guardians (2 of 2, 6 s wait). A new device starts recovering
with Bo's help code. Bo's window shows the recovery; he types the code the
new device shows and agrees, Cy agrees through the service, and after the
wait Bo's window confirms. No camera, no microphone; same isolation as
scene.py."""
import os
import re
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
from call import Screen, check, results

OUT = Path(out_arg or scene.HERE / "shots")
call.OUT = OUT
AT = lambda var, x, y: (int(os.environ.get(var + "_X", x)), int(os.environ.get(var + "_Y", y)))
ENTRY, ACT = AT("ENTRY", 670, 696), AT("ACT", 1038, 696)
# After agreeing, the line above is one line shorter.
ENTRY2, ACT2 = AT("ENTRY2", 660, 677), AT("ACT2", 1033, 677)


def words_of(said):
    numbered = {int(n): w for n, w in re.findall(r"\b(\d+)\.\s+([a-z]+)", said)}
    return " ".join(numbered[i] for i in range(1, 25))


def meet(a, b):
    code = a.ask({"cmd": "invite", "address": f"127.0.0.1:{a.port}", "name": a.name})["code"]
    b.cli("accept", code, "--name", a.name)


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    root = tempfile.mkdtemp(prefix="cr", dir=scene.TMP)
    people, screens = [], []
    try:
        ana, bo, cy = Person(root, "Ana"), Person(root, "Bo"), Person(root, "Cy")
        people = [ana, bo, cy]
        said = {}
        for p in people:
            said[p.name] = p.cli("init", "--yes", "--name", p.name)
            until(lambda: p.ask({"cmd": "status"}).get("mounted"), f"{p.name} mounts")
        sheet = ana.cli("host", "--address", f"127.0.0.1:{ana.port}")
        key = next(l.split("Key:", 1)[1].strip() for l in sheet.splitlines() if "Key:" in l)
        meet(ana, bo)
        meet(ana, cy)
        until(lambda: len(ana.ask({"cmd": "contacts"})["contacts"]) == 2, "Ana has two contacts")
        names = [c["name"] for c in ana.ask({"cmd": "contacts"})["contacts"]]
        r = ana.ask({"cmd": "guardians-set", "who": names, "threshold": 2, "delay": 6,
                     "words": words_of(said["Ana"])})
        check("Ana names Bo and Cy", r.get("ok") is not False)
        for g in (bo, cy):
            until(lambda: g.ask({"cmd": "guarding"})["guarding"], f"{g.name} guards Ana", 60)

        new = Person(root, "New")
        people.append(new)
        code = next(l.strip() for l in bo.cli("guarding", "code", "Ana", "--address", f"127.0.0.1:{bo.port}").splitlines()
                    if l.strip().startswith("cardinal-help:"))
        started = new.cli("recover", "start", code, "--key", key)
        fp = next(l.strip() for l in started.splitlines() if len(l.strip()) == 11 and l.strip()[5] == "-")
        print("fingerprint", fp, flush=True)
        until(lambda: any(g["recoveries"] for g in bo.ask({"cmd": "guarding"})["guarding"]),
              "Bo's device sees the recovery", 60)

        b = Screen(":93", bo, 660, Path(root) / "b.json", "devices")
        screens = [b]
        time.sleep(2.5)
        b.shot("guarding-1-bo-sees-recovery.png")
        b.click(ENTRY)
        b.xdo("type", "--delay", "30", fp)
        b.click(ACT)
        until(lambda: bo.ask({"cmd": "guarding"})["guarding"][0]["recoveries"][0]["endorsed_by_me"],
              "Bo agreed through the window", 20)
        check("Bo agrees in the window, with the code the new device shows", True)
        cy.cli("guarding", "endorse", "Ana", fp)
        until(lambda: bo.ask({"cmd": "guarding"})["guarding"][0]["recoveries"][0]["pending"],
              "Bo sees the threshold", 60)
        time.sleep(8)
        # The page is drawn again when the service says something changed;
        # going to another page and back draws it now.
        b.click((95, 572))
        time.sleep(0.8)
        b.click((95, 613))
        time.sleep(1.5)
        b.shot("guarding-2-bo-may-confirm.png")
        b.click(ENTRY2)
        b.xdo("type", "--delay", "30", fp)
        b.click(ACT2)
        until(lambda: bo.ask({"cmd": "guarding"})["guarding"][0]["recoveries"][0]["confirmed_by_me"],
              "Bo confirmed through the window", 20)
        check("after the wait, Bo confirms in the window", True)
        time.sleep(1.5)
        b.shot("guarding-3-bo-confirmed.png")
    finally:
        for screen in screens:
            screen.close()
        for p in people:
            p.stop()
    failed = [w for w, ok in results if not ok]
    print(f"\n{len(results) - len(failed)} passed, {len(failed)} failed")
    sys.exit(1 if failed else 0)


if __name__ == "__main__":
    main()
