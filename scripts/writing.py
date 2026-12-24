#!/usr/bin/env python3
"""Writing a message in the window, by real keys: what is written wraps, the
box grows a line at a time to six and then scrolls, Shift+Enter starts a new
line and Enter sends, and the message at the bottom of the conversation stays
there as the box grows, at the end or after scrolling back. Judged by what the
other person's service holds and by where the window says its view is
(CARDINAL_UI_REPORT). The box starts one line tall, as tall as the buttons
beside it; and a conversation whose newest messages are a picture and a line
opens at its end, the line in view, though the picture is laid out late.
Same isolation as scene.py.
"""
import json
import os
import re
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
DISPLAY = scene.xdisplay(":95")
FIELD = (700, 688)     # the box written in, in a 1120x720 window
MESSAGES = (700, 350)  # the conversation
results = []


def check(what, ok):
    results.append((what, bool(ok)))
    print(("PASS  " if ok else "FAIL  ") + what, flush=True)


def xdo(*args):
    env = {**os.environ, "DISPLAY": DISPLAY, "LD_LIBRARY_PATH": str(TOOLS / "usr/lib/x86_64-linux-gnu")}
    tool = TOOLS / "usr/bin/xdotool"
    r = subprocess.run([str(tool) if tool.exists() else "xdotool", *map(str, args)], env=env,
                       capture_output=True, text=True, timeout=30)
    return r.stdout.strip()


def shot(name):
    subprocess.run(["import", "-display", DISPLAY, "-window", "root", str(OUT / name)], timeout=20)


def view(log):
    """The window's last word on its view: (below, page, box). The view's
    height (page) is what the box leaves it; the box's own is as last drawn."""
    lines = re.findall(r"view below=(-?\d+) page=(\d+) box=(\d+)", log.read_text(errors="replace"))
    return tuple(map(int, lines[-1])) if lines else None


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    root = tempfile.mkdtemp(prefix="cw", dir=scene.TMP)
    people, xvfb, client = [], None, None
    try:
        ana, ben = Person(root, "Ana"), Person(root, "Ben")
        people = [ana, ben]
        for p in people:
            p.cli("init", "--yes", "--name", p.name)
            until(lambda: p.ask({"cmd": "status"}).get("mounted"), f"{p.name} mounts")
        code = ana.ask({"cmd": "invite", "address": f"127.0.0.1:{ana.port}", "name": "Ana"})["code"]
        ben.cli("accept", code, "--name", "Ana")
        until(lambda: ana.ask({"cmd": "contacts"})["contacts"], "met")
        for i in range(1, 41):
            ben.ask({"cmd": "say", "who": "Ana", "text": f"line {i}"})
        # Last, a picture, whose height is known only once it is drawn, and
        # a line under it.
        photo = Path(root) / "photo.jpg"
        subprocess.run(["convert", "-size", "960x640", "plasma:green-yellow", str(photo)],
                       check=True, timeout=60)
        ben.ask({"cmd": "say", "who": "Ana", "text": "", "attach": [str(photo)]})
        ben.ask({"cmd": "say", "who": "Ana", "text": "the very last line"})
        until(lambda: len(ana.ask({"cmd": "messages", "who": "Ben"})["messages"]) == 42, "they arrive")
        said = lambda: ben.ask({"cmd": "messages", "who": "Ana"})["messages"]

        xvfb = subprocess.Popen(["Xvfb", DISPLAY, "-screen", "0", "1120x720x24", "-nolisten", "tcp"],
                                stderr=subprocess.DEVNULL)
        time.sleep(0.6)
        log = Path(root) / "client.log"
        env = {**os.environ, "DISPLAY": DISPLAY, "GDK_BACKEND": "x11", "GSK_RENDERER": "cairo",
               "CARDINAL2_SOCKET": str(ana.sock), "NO_AT_BRIDGE": "1",
               "XDG_DATA_HOME": str(Path(root) / "data"), "XDG_CACHE_HOME": str(Path(root) / "cache"),
               "CARDINAL_UI_ALWAYS_ACTIVE": "1", "CARDINAL_UI_OPEN": "person:Ben",
               "CARDINAL_UI_REPORT": "1", "CARDINAL_UI_PLACES": str(Path(root) / "places.json")}
        env.pop("WAYLAND_DISPLAY", None)
        client = subprocess.Popen([CLIENT], env=env, stdout=subprocess.DEVNULL, stderr=open(log, "w"))
        time.sleep(3)
        win = xdo("search", "--name", "^Cardinal Contact$").split()
        if win:
            xdo("windowfocus", win[0])
        shot("writing-1-open.png")
        v = view(log)
        check(f"a conversation opens at its end ({v})", v is not None and v[0] == 0)
        # Where the window says the last line is drawn, not only where its
        # view says it is.
        def last_line():
            try:
                listed = json.loads((Path(root) / "places.json").read_text())
            except (OSError, ValueError):
                return None
            # In the conversation, not its preview in Chats.
            return next((p for p in listed if p.get("words") == "the very last line" and p["x"] > 330),
                        None)
        until(last_line, "the window says where its lines are", 10)
        last = last_line()
        check(f"and its last line is in view, just above the box, under the picture ({last})",
              last is not None and last.get("in_view") and FIELD[1] - 110 < last["y"] < FIELD[1] - 15)
        check(f"the box starts one line tall, as tall as the buttons beside it ({v})",
              v is not None and 30 <= v[2] <= 40)

        xdo("mousemove", *FIELD, "click", 1)
        time.sleep(0.3)
        one = view(log)
        xdo("type", "--delay", "6", "one")
        for word in ["two", "three", "four"]:
            xdo("key", "shift+Return")
            xdo("type", "--delay", "6", word)
        time.sleep(0.8)
        four = view(log)
        check(f"Shift+Enter starts a line, and the box grows with each ({one} -> {four})",
              one is not None and four is not None and four[1] < one[1] - 40)
        check("and the last message stays just above it", four is not None and four[0] == 0)
        for word in ["five", "six", "seven", "eight", "nine"]:
            xdo("key", "shift+Return")
            xdo("type", "--delay", "6", word)
            time.sleep(0.3)
            if word == "six":
                six = view(log)
        time.sleep(0.8)
        nine = view(log)
        check(f"past six lines the box grows no more ({six} -> {nine})",
              six is not None and nine is not None and nine[1] == six[1] and nine[1] < four[1])
        check("and the last message is still in view", nine is not None and nine[0] == 0)
        long = ("A line long enough that it cannot fit across the window, so the box has to "
                "wrap it onto more lines for the person to see what they wrote, all of it. ") * 2
        xdo("key", "shift+Return")
        xdo("type", "--delay", "2", long.strip())
        time.sleep(0.8)
        shot("writing-2-long.png")
        xdo("key", "Return")
        want = "\n".join(["one", "two", "three", "four", "five", "six", "seven", "eight", "nine",
                          long.strip()])
        until(lambda: said()[-1]["text"] == want, "the message, as written", 15)
        check("Enter sends it, every line and the whole long one", True)
        time.sleep(1)
        sent = view(log)
        check(f"the box is one line again, at the end of the conversation ({sent})",
              sent is not None and sent[0] == 0 and one is not None and sent[1] == one[1])

        # Back to an earlier part: that place is kept as the box grows.
        xdo("mousemove", *MESSAGES)
        for _ in range(8):
            xdo("click", 4)
            time.sleep(0.1)
        time.sleep(0.8)
        back = view(log)
        check(f"scrolling back moves the end out of view ({back})", back is not None and back[0] > 200)
        xdo("mousemove", *FIELD, "click", 1)
        xdo("type", "--delay", "6", "a")
        for word in ["b", "c"]:
            xdo("key", "shift+Return")
            xdo("type", "--delay", "6", word)
        time.sleep(2.5)
        grown = view(log)
        shot("writing-3-earlier.png")
        check(f"the box growing keeps the message at the bottom of the view there ({back} -> {grown})",
              back is not None and grown is not None and grown[1] < back[1]
              and abs(grown[0] - back[0]) <= 2)
        xdo("key", "Return")
        until(lambda: said()[-1]["text"] == "a\nb\nc", "the second message", 15)
        time.sleep(1)
        end = view(log)
        check(f"sending shows the end ({end})", end is not None and end[0] == 0)

        # Scrolled back while writing, to someone who cannot be reached: what
        # is sent waits, and the conversation still scrolls and still ends
        # at the end.
        ben.stop()
        xdo("type", "--delay", "6", "d")
        xdo("key", "shift+Return")
        xdo("type", "--delay", "6", "e")
        xdo("mousemove", *MESSAGES)
        for _ in range(8):
            xdo("click", 4)
            time.sleep(0.1)
        time.sleep(0.8)
        up = view(log)
        check(f"scrolling back while writing moves the end out of view ({up})", up is not None and up[0] > 200)
        xdo("key", "Return")
        mine = lambda: ana.ask({"cmd": "messages", "who": "Ben"})["messages"][-1]
        until(lambda: mine()["text"] == "d\ne", "the message kept, to go later", 15)
        time.sleep(1.5)
        end = view(log)
        shot("writing-5-waiting.png")
        check(f"sending what must wait shows the end too ({end}, {mine()['state']})",
              end is not None and end[0] == 0)
        for _ in range(4):
            xdo("click", 4)
            time.sleep(0.1)
        time.sleep(0.8)
        again = view(log)
        check(f"and the conversation still scrolls back ({again})", again is not None and again[0] > 100)
        for _ in range(12):
            xdo("click", 5)
            time.sleep(0.1)
        time.sleep(0.8)
        down = view(log)
        check(f"and forward to the end ({down})", down is not None and down[0] == 0)
        shot("writing-4-sent.png")
    finally:
        if client:
            client.kill()
            client.wait(10)
        if xvfb:
            xvfb.kill()
            xvfb.wait(10)
        for p in people:
            p.stop()
        shutil.copy(Path(root) / "client.log", OUT / "client.log") if (Path(root) / "client.log").exists() else None
        shutil.rmtree(root, ignore_errors=True)
    failed = [w for w, ok in results if not ok]
    print(f"{len(results) - len(failed)} passed, {len(failed)} failed")
    return 1 if failed or not results else 0


if __name__ == "__main__":
    sys.exit(main())
