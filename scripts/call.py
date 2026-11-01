#!/usr/bin/env python3
"""A real call between two windows. Each sends a tone of its own in place of a
microphone, through Opus and the link, and reports what it heard, so a tone
arriving at the far end shows the whole path works. No sound device is opened.
Same isolation as scene.py.
"""
import json
import os
import shutil
import subprocess
import sys
import tempfile
import time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
out_arg = sys.argv[1] if len(sys.argv) > 1 else None
sys.argv = sys.argv[:1]
import scene
from scene import CLIENT, Person, until

TOOLS = scene.HERE.parent / ".tools/root"
OUT = Path(out_arg or scene.HERE / "shots")
CALL_BUTTON = (1047, 79)
ANSWER = (644, 489)
END_ONE = (776, 489)
results = []


def check(what, ok):
    results.append((what, bool(ok)))
    print(("PASS  " if ok else "FAIL  ") + what, flush=True)


class Screen:
    def __init__(self, display, person, hz, report, opening):
        self.display = display
        self.report = report
        self.xvfb = subprocess.Popen(["Xvfb", display, "-screen", "0", "1120x720x24", "-nolisten", "tcp"],
                                     stderr=subprocess.DEVNULL)
        time.sleep(0.6)
        env = {**os.environ, "DISPLAY": display, "GDK_BACKEND": "x11", "GSK_RENDERER": "cairo",
               "CARDINAL_SOCKET": str(person.sock), "NO_AT_BRIDGE": "1", "GTK_THEME": "Yaru",
               "CARDINAL_UI_ALWAYS_ACTIVE": "1", "CARDINAL_UI_AUDIO": f"tone:{hz}:{report}",
               "CARDINAL_UI_OPEN": opening}
        env.pop("WAYLAND_DISPLAY", None)
        self.client = subprocess.Popen([CLIENT], env=env, stdout=subprocess.DEVNULL,
                                       stderr=subprocess.PIPE, text=True)
        time.sleep(1.8)

    def xdo(self, *args):
        env = {**os.environ, "DISPLAY": self.display,
               "LD_LIBRARY_PATH": str(TOOLS / "usr/lib/x86_64-linux-gnu")}
        subprocess.run([str(TOOLS / "usr/bin/xdotool"), *map(str, args)], env=env,
                       capture_output=True, timeout=10)

    def click(self, at):
        self.xdo("mousemove", at[0], at[1], "click", 1)
        time.sleep(0.3)

    def shot(self, name):
        subprocess.run(["import", "-display", self.display, "-window", "root", str(OUT / name)], timeout=20)

    def close(self):
        self.client.terminate()
        try:
            _, err = self.client.communicate(timeout=6)
            for line in err.splitlines():
                print("client:", line[:150])
        except subprocess.TimeoutExpired:
            self.client.kill()
        self.xvfb.terminate()


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    root = tempfile.mkdtemp(prefix="cc", dir="/tmp")
    people, screens = [], []
    try:
        ana, sam = Person(root, "Ana"), Person(root, "Sam")
        people = [ana, sam]
        for p in people:
            p.cli("init", "--yes", "--name", p.name)
            until(lambda: p.ask({"cmd": "status"}).get("mounted"), f"{p.name} mounts")
        code = ana.ask({"cmd": "invite", "address": f"127.0.0.1:{ana.port}", "name": "Ana"})["code"]
        sam.cli("accept", code, "--name", "Ana")
        until(lambda: ana.ask({"cmd": "contacts"})["contacts"] and
              ana.ask({"cmd": "contacts"})["contacts"][0]["connected"], "connected")
        name = ana.ask({"cmd": "contacts"})["contacts"][0]["name"]

        heard_a = Path(root) / "ana.json"
        heard_s = Path(root) / "sam.json"
        a = Screen(":95", ana, 440, heard_a, f"person:{name}")
        s = Screen(":96", sam, 660, heard_s, "person:Ana")
        screens = [a, s]

        a.click(CALL_BUTTON)
        until(lambda: sam.ask({"cmd": "call"})["call"], "the call rings", 10)
        time.sleep(0.8)
        a.shot("call-1-calling.png")
        s.shot("call-2-ringing.png")
        check("clicking call rings the other person", sam.ask({"cmd": "call"})["call"]["state"] == "ringing")
        s.click(ANSWER)
        until(lambda: (ana.ask({"cmd": "call"})["call"] or {}).get("state") == "live", "answered", 10)
        check("clicking answer connects the call", True)
        time.sleep(5)
        a.shot("call-3-live.png")
        check("the clock runs", (ana.ask({"cmd": "call"})["call"] or {}).get("seconds", 0) >= 3)
        a.click(END_ONE)
        until(lambda: sam.ask({"cmd": "call"})["call"] is None, "hung up", 10)
        check("hanging up ends it on both sides", ana.ask({"cmd": "call"})["call"] is None)
        until(lambda: heard_a.exists() and heard_s.exists(), "reports", 10)
        ra, rs = json.loads(heard_a.read_text()), json.loads(heard_s.read_text())
        tone = lambda r: {int(t["hz"]): round(t["strength"], 4) for t in r["tones"]}
        print("ana sent", ra["sent"], "heard", ra["frames"], "lost", ra["lost"], tone(ra))
        print("sam sent", rs["sent"], "heard", rs["frames"], "lost", rs["lost"], tone(rs))
        check("sound reached Ana", ra["frames"] > 150)
        check("sound reached Sam", rs["frames"] > 150)
        check("Ana heard Sam's tone and not her own", tone(ra)[660] > 10 * tone(ra)[440])
        check("Sam heard Ana's tone and not his own", tone(rs)[440] > 10 * tone(rs)[660])
        check("hardly a frame was lost", ra["lost"] + rs["lost"] < 5)
    finally:
        for s in screens:
            s.close()
        for p in people:
            p.stop()
        time.sleep(0.3)
        shutil.rmtree(root, ignore_errors=True)
    failed = [w for w, ok in results if not ok]
    print(f"{len(results) - len(failed)} passed, {len(failed)} failed")
    return 1 if failed or not results else 0


if __name__ == "__main__":
    sys.exit(main())
