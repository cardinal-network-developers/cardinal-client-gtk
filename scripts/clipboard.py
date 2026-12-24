#!/usr/bin/env python3
"""The clipboard shared by a person's devices, in the window: a copy made on
the person's laptop is told of on the desk, Copy here on the notification
puts it on the desk's clipboard, and Send clipboard to your devices (Ctrl+Shift+C)
sends the desk's clipboard back. The last proves the first: what the laptop
then has came from the desk's clipboard. Same isolation as notify.py, whose
stand-in notification server this uses.

    scripts/clipboard.py [shots-directory]
"""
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
import copies
import notify
import scene
from scene import CLIENT, Person, until

OUT = Path(out_arg or scene.HERE / "shots")
results = []


def check(what, ok):
    results.append((what, bool(ok)))
    print(("PASS  " if ok else "FAIL  ") + what, flush=True)


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    root = tempfile.mkdtemp(prefix="cc", dir=scene.TMP)
    people, client, xvfb, server = [], None, None, None
    try:
        server = notify.Server(root)
        desk, laptop = Person(root, "Desk"), Person(root, "Laptop")
        people = [desk, laptop]
        desk.cli("init", "--yes", "--name", "Ana")
        until(lambda: desk.ask({"cmd": "status"}).get("mounted"), "the desk mounts")
        copies.pair(desk, laptop)
        until(lambda: len(desk.ask({"cmd": "status"}).get("devices") or []) == 2, "two devices")
        here = desk.ask({"cmd": "status"})["name"]
        there = laptop.ask({"cmd": "status"})["name"]

        xvfb = subprocess.Popen(["Xvfb", notify.DISPLAY, "-screen", "0", "1120x720x24", "-nolisten", "tcp"],
                                stderr=subprocess.DEVNULL)
        time.sleep(0.6)
        env = {**os.environ, "DISPLAY": notify.DISPLAY, "GDK_BACKEND": "x11", "GSK_RENDERER": "cairo",
               "CARDINAL2_SOCKET": str(desk.sock), "CARDINAL_UI_UNIQUE": "1", "NO_AT_BRIDGE": "1",
               "XDG_DATA_HOME": str(desk.home / "data"), "XDG_CACHE_HOME": str(desk.home / "cache"), "XDG_CONFIG_HOME": str(desk.home / "config"),
               "CARDINAL_UI_ALWAYS_ACTIVE": "1", "GTK_A11Y": "none",
               "CARDINAL_UI_SOUND": "none"}
        env.pop("WAYLAND_DISPLAY", None)
        client = subprocess.Popen([CLIENT], env=env, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        until(notify.shown, "the window shows", 10)
        time.sleep(2)

        mark = server.mark()
        laptop.cli("clip", "copy", "the result: 42\nand a second line")
        copied = lambda: [n for n in server.notes(mark) if n["summary"].startswith("Copied on")]
        until(copied, "the copy told of", 15)
        note = copied()[0]
        check(f"a copy on another device is told of: {note['summary']}: {note['body']}",
              note["summary"] == f"Copied on {there}" and note["body"] == "the result: 42…")
        time.sleep(1)
        check("once", len([n for n in server.notes(mark) if n["summary"].startswith("Copied on")]) == 1)

        server.invoke(note["id"], notify.action(note, "Copy here"))
        until(notify.shown, "the window comes forward", 10)
        time.sleep(1)
        notify.shot("clipboard-1-here.png")

        # Back: what the desk's clipboard holds goes to the laptop, from the desk.
        win = notify.xdo("search", "--onlyvisible", "--name", "^Cardinal Contact$").split()
        if win:
            notify.xdo("windowfocus", win[0])
        notify.xdo("key", "ctrl+shift+c")
        until(lambda: laptop.ask({"cmd": "clip"}).get("here") is False, "the laptop has the desk's", 15)
        back = laptop.ask({"cmd": "clip"})
        check("Copy here put it on this computer's clipboard, and Send clipboard to your devices sent it back",
              back["text"] == "the result: 42\nand a second line")
        time.sleep(1)
        check("one's own copy is not told of", len(copied()) == 1)
    finally:
        if client:
            client.terminate()
        if xvfb:
            xvfb.terminate()
        if server:
            server.stop()
        for p in people:
            p.stop()
        time.sleep(0.3)
        shutil.rmtree(root, ignore_errors=True)
    failed = [w for w, ok in results if not ok]
    print(f"{len(results) - len(failed)} passed, {len(failed)} failed")
    return 1 if failed or not results else 0


if __name__ == "__main__":
    sys.exit(main())
