#!/usr/bin/env python3
"""A video call between two windows. Ana's camera is GStreamer's test
picture (CARDINAL_UI_CAMERA=test): no camera is opened. Sound is each
window's test tone, as in call.py. Ana turns her camera on with the
window's own button, and Sam's window shows her picture."""
import json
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
from call import Screen, CALL_BUTTON, ANSWER, check, results

OUT = Path(out_arg or scene.HERE / "shots")
call.OUT = OUT
# Live, with video: Mute, Camera, End call, centred.
CAMERA = (int(os.environ.get("CAMERA_X", "709")), int(os.environ.get("CAMERA_Y", "555")))
END = (int(os.environ.get("END_X", "841")), int(os.environ.get("END_Y", "555")))


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    os.environ["CARDINAL_UI_CAMERA"] = "test"
    root = tempfile.mkdtemp(prefix="cv", dir=scene.TMP)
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
        heard_a, heard_s = Path(root) / "ana.json", Path(root) / "sam.json"
        a = Screen(":97", ana, 440, heard_a, f"person:{name}")
        s = Screen(":98", sam, 660, heard_s, "person:Ana")
        screens = [a, s]

        a.click(CALL_BUTTON)
        until(lambda: sam.ask({"cmd": "call"})["call"], "the call rings", 10)
        offered = sam.ask({"cmd": "call"})["call"].get("offered") or []
        check("the ring offers voice and video", len(offered) == 2)
        time.sleep(0.8)
        s.click(ANSWER)
        until(lambda: (ana.ask({"cmd": "call"})["call"] or {}).get("state") == "live", "answered", 10)
        taken = ana.ask({"cmd": "call"})["call"].get("taken") or []
        check("the answer takes both", taken == offered)
        time.sleep(1.5)
        a.shot("video-1-live.png")
        a.click(CAMERA)
        time.sleep(6)
        a.shot("video-2-ana-camera-on.png")
        s.shot("video-3-sam-sees-ana.png")
        a.click(END)
        until(lambda: sam.ask({"cmd": "call"})["call"] is None, "hung up", 10)
        check("hanging up ends it", ana.ask({"cmd": "call"})["call"] is None)
        until(lambda: heard_a.exists() and heard_s.exists(), "reports", 10)
        ra, rs = json.loads(heard_a.read_text()), json.loads(heard_s.read_text())
        print("ana video sent", ra.get("video_sent"), "shown", ra.get("video_shown"),
              "| sam video sent", rs.get("video_sent"), "shown", rs.get("video_shown"))
        print("sound: ana heard", ra["frames"], "lost", ra["lost"], "sam heard", rs["frames"], "lost", rs["lost"])
        check("Ana's camera went out", (ra.get("video_sent") or 0) > 100)
        check("Sam's window showed her pictures", (rs.get("video_shown") or 0) > 40)
        check("Sam sent no video, his camera being off", (rs.get("video_sent") or 0) == 0)
        check("sound went on beside it", rs["frames"] > 200 and rs["lost"] < 10)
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
