#!/usr/bin/env python3
"""Guardians in the window. Ana names Bo and Cy her guardians (through the
service, with her words); her devices page says who they are, and Bo's lists
Ana among the people he guards. Then Bo's window gives a help code, and
Cy's window opens the dialog for choosing guardians of his own."""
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


def meet(a, b):
    code = a.ask({"cmd": "invite", "address": f"127.0.0.1:{a.port}", "name": a.name})["code"]
    b.cli("accept", code, "--name", a.name)
    until(lambda: any(c["name"] == b.name.lower() or c["connected"] for c in a.ask({"cmd": "contacts"})["contacts"]),
          f"{a.name} meets {b.name}")


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    root = tempfile.mkdtemp(prefix="cg", dir=scene.TMP)
    people, screens = [], []
    try:
        ana, bo, cy = Person(root, "Ana"), Person(root, "Bo"), Person(root, "Cy")
        people = [ana, bo, cy]
        said = {}
        for p in people:
            said[p.name] = p.cli("init", "--yes", "--name", p.name)
            until(lambda: p.ask({"cmd": "status"}).get("mounted"), f"{p.name} mounts")
        meet(ana, bo)
        meet(ana, cy)
        until(lambda: len(ana.ask({"cmd": "contacts"})["contacts"]) == 2, "Ana has two contacts")
        names = [c["name"] for c in ana.ask({"cmd": "contacts"})["contacts"]]
        numbered = {int(n): w for n, w in re.findall(r"\b(\d+)\.\s+([a-z]+)", said["Ana"])}
        words = " ".join(numbered[i] for i in range(1, 25))
        r = ana.ask({"cmd": "guardians-set", "who": names, "threshold": 2, "delay": 86400, "words": words})
        print("set:", r, names, flush=True)
        check("Ana names Bo and Cy her guardians", r.get("ok", True) is not False)
        until(lambda: bo.ask({"cmd": "guarding"})["guarding"], "Bo's device sees he guards Ana", 60)
        a = Screen(":91", ana, 440, Path(root) / "a.json", "devices")
        b = Screen(":92", bo, 660, Path(root) / "b.json", "devices")
        screens = [a, b]
        time.sleep(2)
        a.shot("guardians-1-ana.png")
        b.shot("guardians-2-bo.png")
        b.click((1015, 614))
        time.sleep(2)
        b.shot("guardians-3-bo-help-code.png")
        b.xdo("key", "Escape")
        time.sleep(0.8)
        b.click((406, 531))
        time.sleep(2)
        b.shot("guardians-4-bo-choose.png")
        bo_numbered = {int(n): w for n, w in re.findall(r"\b(\d+)\.\s+([a-z]+)", said["Bo"])}
        b.click((28, 147))
        b.click((200, 413))
        b.xdo("type", "--delay", "20", " ".join(bo_numbered[i] for i in range(1, 25)))
        time.sleep(0.5)
        b.click((346, 486))
        until(lambda: bo.ask({"cmd": "guardians"})["guardians"] == 1, "Bo's guardian is chosen", 20)
        time.sleep(1.5)
        b.shot("guardians-5-bo-chose-ana.png")
        check("choosing in the window names Ana Bo's guardian",
              bo.ask({"cmd": "guardians"})["names"] == ["Ana"])
        check("Bo's service lists Ana", bo.ask({"cmd": "guarding"})["guarding"][0]["name"] == "Ana")
        check("Ana's service says 2 of 2", ana.ask({"cmd": "guardians"})["threshold"] == 2)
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
