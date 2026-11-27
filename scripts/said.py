#!/usr/bin/env python3
"""What the window says of things a real service is hard to bring to on
purpose: changes in the folder that could not be saved, some of them
undone, and a yes that
waits for an always-on device that cannot be reached; someone found on the
local network, with an always-on device named to them and one a no keeps
out, under "Is this your network?"; and settings with read markers off. A stand-in answers
the window here, not a service, with records whole, as a service of
0.1.27 or later sends them, and nothing is judged: the screenshots are for
a person to read. One thing is: a stand-in older than 0.1.27, whose replies
this window cannot read, is told plainly to update the service, and asked
nothing more. Same isolation as scene.py.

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
import api

OUT = Path(out_arg or scene.HERE / "shots")
CHOIR = {"group": "cd34" * 16, "name": "Choir", "members": 3, "public": False, "admin": False,
         "introductions": False, "unread": 0, "last": None, "did_not_stand": [],
         "did_not_stand_changes": [], "held_back": 0, "not_posted": 0,
         "reach": {"shared": False, "ask": False, "who": ["Eve"], "what": ["203.0.113.9:7171"],
                   "added": [], "public": False, "waiting": True, "said_no": False, "set": False}}
SAM = {"id": "5a11" * 4, "name": "Sam", "trusted": True, "introductions": True, "connected": True,
       "relayed": False, "nearby": True, "unread": 0, "last": None, "own": False,
       "reach": {"shared": True, "said_no": False, "waiting": False, "named": ["Attic"]}}
NETWORK = {"known": True, "router": "02:00:5e:00:00:01", "name": None, "answered": False,
           "mine": False, "ask": True, "routers": True}
SAYS = {
    "hello": {"api": 2, "version": "0.1.27"},
    "status": {"identity": "57a9d157a9d157a9", "not_saved": 3, "not_saved_undone": 1, "devices": [],
               "network": NETWORK,
               "router": {"on": True, "this_device": True, "everywhere": True, "network": NETWORK,
                          "named": []},
               "bluetooth": {"mode": "off", "on": False, "channels_in": 0, "recognized": 0, "seen": 0,
                             "windows": 0},
               "carrying_calls": 0, "conditions": {"helps": True, "metered": False}, "conflicts": 0,
               "files_ready": True, "home": "/home/stand-in/.local/share/cardinal",
               "inspection": {"on": False}, "left_behind": [], "listen": "0.0.0.0:7171",
               "name": "stand-in", "old": {"keep": "week"}, "peers": [], "pending_changes": False,
               "progress": {"bytes_fetched": 0, "bytes_pending": 0, "bytes_wanted": 0,
                            "files_pending": 0, "rate": 0},
               "read_markers": False, "removed": False, "retention": "a week", "spaces": [],
               "uptime_s": 60, "more": False, "redial": {"alone": False, "helps": True},
               "always_on": []},
    "conversations": {"conversations": [SAM], "more": False},
    "read-markers": {"on": False},
    "groups": {"groups": [CHOIR], "offers": [], "more": False},
    "introductions": {"introductions": [], "more": False},
    "recovery-sheet": {"hosts": [{"name": "Attic", "key": "a771" * 16},
                                {"name": "Shed", "key": "5bed" * 16}]},
    "call": {"call": None},
    "messages": {"messages": [], "more": False},
    "group-members": {"group": "cd34" * 16, "name": "Choir", "more": False, "members": [
        {"name": "You", "you": True, "role": "member", "id": "0001" * 4, "contact": False,
         "introduce": False, "left": False},
        {"name": "Bo", "contact": True, "role": "owner", "id": "b0b0" * 4, "you": False,
         "introduce": False, "left": False},
        {"name": "Eve", "shown": "Eve", "role": "member", "id": "e0e0" * 4, "you": False,
         "contact": False, "introduce": False, "left": False}]},
}


def serve(listener, says=SAYS):
    def one(conn):
        with conn:
            while True:
                msg = conn.recv(api.MAX_MESSAGE + 1)
                if not msg:
                    return
                req = api.decode_request(msg)
                if req is None:
                    conn.send(api.error_reply(3, "this stand-in has no such request"))
                    continue
                cmd = req["cmd"]
                if cmd == "watch":
                    conn.send(api.encode_reply(cmd, {}))
                    conn.send(api.event(1))
                    time.sleep(3600)
                    return
                conn.send(api.encode_reply(cmd, says.get(cmd, {})))

    while True:
        try:
            conn, _ = listener.accept()
        except OSError:
            return
        threading.Thread(target=one, args=(conn,), daemon=True).start()


def told_to_update(root, env):
    """A stand-in of 0.1.26: the window says only that the service is to be
    updated, as a line that can be selected, and asks it nothing past
    `hello`."""
    old = dict(SAYS, hello={"api": 2, "version": "0.1.26"})
    asked = []
    listener = socket.socket(socket.AF_UNIX, socket.SOCK_SEQPACKET)
    listener.bind(str(root / "old"))
    listener.listen()
    counting = dict(old)

    class Noting(dict):
        def get(self, cmd, default=None):
            asked.append(cmd)
            return counting.get(cmd, default)

    threading.Thread(target=serve, args=(listener, Noting()), daemon=True).start()
    places = root / "places-old.json"
    client = subprocess.Popen([CLIENT], env={**env, "CARDINAL_SOCKET": str(root / "old"),
                                             "CARDINAL_UI_PLACES": str(places), "CARDINAL_UI_OPEN": ""},
                              stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    try:
        said, end = [], time.time() + 20
        while time.time() < end and not any("Update the service" in w for w in said):
            time.sleep(0.5)
            try:
                said = [p["words"] for p in json.loads(places.read_text()) if p.get("label")]
            except (OSError, ValueError):
                pass
        time.sleep(1)
        shot(OUT / "said-update-the-service.png")
        print(OUT / "said-update-the-service.png")
        told = any("older than this window. Update the service" in w for w in said)
        if not told:
            print("  the window said:", said)
        if set(asked) - {"hello", "watch"}:
            print("  asked past hello:", sorted(set(asked)))
        return told and not set(asked) - {"hello", "watch"}
    finally:
        client.terminate()
        try:
            client.wait(5)
        except subprocess.TimeoutExpired:
            client.kill()
        listener.close()


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    root = Path(tempfile.mkdtemp(prefix="cs", dir=scene.TMP))
    xvfb, client = None, None
    listener = socket.socket(socket.AF_UNIX, socket.SOCK_SEQPACKET)
    try:
        listener.bind(str(root / "s"))
        listener.listen()
        threading.Thread(target=serve, args=(listener,), daemon=True).start()
        xvfb = subprocess.Popen(["Xvfb", drive.DISPLAY, "-screen", "0", "1120x720x24", "-nolisten", "tcp"],
                                stderr=subprocess.DEVNULL)
        time.sleep(0.6)
        env = {**os.environ, "DISPLAY": drive.DISPLAY, "GDK_BACKEND": "x11", "GSK_RENDERER": "cairo",
               "CARDINAL_SOCKET": str(root / "s"), "NO_AT_BRIDGE": "1",
               "XDG_DATA_HOME": str(root / "data"), "XDG_CACHE_HOME": str(root / "cache"),
               "CARDINAL_UI_ALWAYS_ACTIVE": "1", "CARDINAL_UI_OPEN": "about:Choir"}
        env.pop("WAYLAND_DISPLAY", None)
        ok = True
        for opening, picture in (("about:Choir", "said-not-saved-and-waiting.png"),
                                 ("about:Sam", "said-nearby-and-named.png"),
                                 ("settings", "said-settings-read-markers-off.png")):
            client = subprocess.Popen([CLIENT], env={**env, "CARDINAL_UI_OPEN": opening},
                                      stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
            time.sleep(3)
            win = xdo("search", "--name", "^Cardinal$").split()
            if win:
                xdo("windowfocus", win[0])
            if opening == "about:Sam":
                # What Sam is told of the always-on devices is last in About.
                xdo("mousemove", 946, 400)
                for _ in range(12):
                    xdo("click", 5)
                time.sleep(0.5)
            shot(OUT / picture)
            print(OUT / picture)
            ok = ok and client.poll() is None
            client.terminate()
            client.wait(5)
        client = None
        # Nothing on the pictures is judged; that the window stayed up for
        # every one is, and is counted as one check, for the drives' table.
        checks = [("the window stayed up for every picture", ok)]
        checks.append(("a service older than 0.1.27 is told to update",
                       told_to_update(root, env)))
        for words, good in checks:
            print(f"{'ok  ' if good else 'FAIL'} {words}")
        failed = sum(1 for _, good in checks if not good)
        print(f"{len(checks) - failed} passed, {failed} failed")
        return 1 if failed else 0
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
