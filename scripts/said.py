#!/usr/bin/env python3
"""What the window says of things a real service is hard to bring to on
purpose: changes in the folder that could not be saved, some of them
undone, and a yes that
waits for an always-on device that cannot be reached. A stand-in answers
the window here, not a service, and nothing is judged: the screenshots are
for a person to read. Same isolation as scene.py.

    scripts/said.py [shots-directory]
"""
import json
import os
import shutil
import socket
import subprocess
import sys
import tempfile
import threading
import time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
out_arg = sys.argv[1] if len(sys.argv) > 1 else None
sys.argv = sys.argv[:1]
import drive
from drive import shot, xdo
import scene
from scene import CLIENT

OUT = Path(out_arg or scene.HERE / "shots")
CHOIR = {"group": "cd34", "name": "Choir", "members": 3, "public": False, "admin": False,
         "introductions": False, "unread": 0, "last": None,
         "reach": {"shared": False, "ask": False, "who": ["Eve"], "what": ["203.0.113.9:7171"],
                   "added": [], "public": False, "waiting": True}}
SAYS = {
    "hello": {"api": 1, "version": "stand-in"},
    "status": {"identity": "stand-in", "not_saved": 3, "not_saved_undone": 1, "devices": []},
    "conversations": {"conversations": []},
    "groups": {"groups": [CHOIR], "offers": []},
    "introductions": {"introductions": []},
    "recovery-sheet": {"hosts": []},
    "call": {"call": None},
    "messages": {"messages": []},
    "group-members": {"members": [{"name": "You", "you": True, "role": "member"},
                                  {"name": "Bo", "contact": True, "role": "owner"},
                                  {"name": "Eve", "shown": "Eve", "role": "member"}]},
}


def serve(listener):
    def one(conn):
        with conn, conn.makefile("rw") as f:
            for line in f:
                cmd = json.loads(line).get("cmd")
                if cmd == "watch":
                    f.write(json.dumps({"event": "changed", "seq": 1}) + "\n")
                    f.flush()
                    time.sleep(3600)
                    return
                f.write(json.dumps({"ok": True, **SAYS.get(cmd, {})}) + "\n")
                f.flush()

    while True:
        try:
            conn, _ = listener.accept()
        except OSError:
            return
        threading.Thread(target=one, args=(conn,), daemon=True).start()


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    root = Path(tempfile.mkdtemp(prefix="cs", dir=scene.TMP))
    xvfb, client = None, None
    listener = socket.socket(socket.AF_UNIX)
    try:
        listener.bind(str(root / "s"))
        listener.listen()
        threading.Thread(target=serve, args=(listener,), daemon=True).start()
        xvfb = subprocess.Popen(["Xvfb", drive.DISPLAY, "-screen", "0", "1120x720x24", "-nolisten", "tcp"],
                                stderr=subprocess.DEVNULL)
        time.sleep(0.6)
        env = {**os.environ, "DISPLAY": drive.DISPLAY, "GDK_BACKEND": "x11", "GSK_RENDERER": "cairo",
               "CARDINAL_SOCKET": str(root / "s"), "NO_AT_BRIDGE": "1", "GTK_THEME": "Yaru",
               "XDG_DATA_HOME": str(root / "data"), "XDG_CACHE_HOME": str(root / "cache"),
               "CARDINAL_UI_ALWAYS_ACTIVE": "1", "CARDINAL_UI_OPEN": "about:Choir"}
        env.pop("WAYLAND_DISPLAY", None)
        client = subprocess.Popen([CLIENT], env=env, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        time.sleep(3)
        win = xdo("search", "--name", "^Cardinal$").split()
        if win:
            xdo("windowfocus", win[0])
        shot(OUT / "said-not-saved-and-waiting.png")
        print(OUT / "said-not-saved-and-waiting.png")
        return 0 if client.poll() is None else 1
    finally:
        if client:
            client.terminate()
            try:
                client.wait(5)
            except subprocess.TimeoutExpired:
                client.kill()
        if xvfb:
            xvfb.terminate()
        listener.close()
        shutil.rmtree(root, ignore_errors=True)


if __name__ == "__main__":
    sys.exit(main())
