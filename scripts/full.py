#!/usr/bin/env python3
"""A device that is full and holds the only copy (D353), by real clicks.

Ana's Laptop keeps files on demand, with room for next to nothing; her
Desktop does too. She writes two films on the Laptop while the Desktop is
off: a card above the chats says that the Laptop is full, that no other
device could be asked, and to turn on the Desktop; OK puts it away, and
Preferences › Storage goes on saying it, with Look again. With the Desktop
on, itself without room, the Laptop says that 2 files are not on her other
devices and stay. Given room, the Desktop takes them up, Look again makes
room, and nothing says full any more. No button anywhere removes them
anyway. Judged by what the services say and hold, with screenshots. Same
isolation as scene.py.

    scripts/full.py [shots-directory]
"""
import os
import subprocess
import sys
import tempfile
import time
import traceback
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
out_arg = sys.argv[1] if len(sys.argv) > 1 else None
sys.argv = sys.argv[:1]
import scene
import call
from call import check
from copies import content
from guardians import finish, found, lines, tap, until_true, window
from host_card import on_screen, shows
from hosting import pair
from settings import prefs

os.environ.setdefault("CARDINAL_UI_METERED", "none")
OUT = Path(out_arg or scene.HERE / "shots")
call.OUT = OUT
MAIN = "Cardinal Contact"
QUICK = {
    "CARDINAL2_TEST_SPREAD_INTERVAL_MS": "400",
    "CARDINAL2_TEST_SPREAD_AGAIN_MS": "1500",
    "CARDINAL2_TEST_CHECK_INTERVAL_MS": "1000",
    "CARDINAL2_TEST_CHECK_MIN_AGE_MS": "1",
    "CARDINAL2_TEST_FREE_MIN_AGE_MS": "0",
}


def budget(p, n):
    """`p`'s device keeps files on demand, up to `n` bytes."""
    (p.home / "config.toml").write_text(
        f'[daemon]\nretention = "on-demand"\non_demand_budget = {n}\n')


class Small(scene.Person):
    """A device with room for `n` bytes, which can be off for a while."""

    def __init__(self, root, name, n):
        super().__init__(root, name, env=QUICK)
        # Its room is read as it starts.
        self.stop()
        budget(self, n)
        self.start()

    def start(self):
        self.proc = subprocess.Popen(
            [scene.BIN, "daemon", "--no-discovery", "--listen", f"127.0.0.1:{self.port}",
             "--mount", str(self.mount)],
            env=self.env, stdout=open(self.home / "log", "ab"), stderr=subprocess.STDOUT)
        scene.until(lambda: answers(self), f"{self.name} starts")


def answers(p):
    try:
        return bool(p.ask({"cmd": "status"}))
    except (OSError, SystemExit, ValueError):
        return False


def old(p):
    return p.ask({"cmd": "status"}).get("old") or {}


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    root = tempfile.mkdtemp(prefix="fu", dir=scene.TMP)
    everyone, screens = [], []
    try:
        laptop = Small(root, "Laptop", 1000)
        everyone.append(laptop)
        laptop.cli("init", "--yes", "--name", "Ana", "--device-name", "Laptop")
        scene.until(lambda: laptop.ask({"cmd": "status"}).get("mounted"), "Laptop mounts")
        desktop = Small(root, "Desktop", 1000)
        everyone.append(desktop)
        pair(laptop, desktop, "Desktop")
        check("the Desktop joins", until_true(lambda: desktop.ask({"cmd": "status"}).get("mounted"), 90))
        for p in everyone:
            p.ask({"cmd": "conditions", "plugged_in": True, "metered": False})
        time.sleep(2)
        desktop.stop()

        for i, n in enumerate(("Lake.mp4", "Snow.mp4")):
            (laptop.mount / n).write_bytes(content(3_000_000, 40 + i))
        laptop.cli("flush")
        laptop.ask({"cmd": "free-space"})
        check("the Laptop's service could ask nobody", until_true(lambda: old(laptop).get("unchecked"), 20))

        w = window(":193", laptop, root, "chats")
        screens.append(w)
        full = "This device, Laptop, is full. "
        nobody = full + "No other device that keeps your files could be asked just now, so " \
                        "everything here stays until one can."
        check("a card above the chats says it is full, and that everything stays",
              until_true(lambda: nobody in lines(w, MAIN), 30))
        time.sleep(0.5)
        w.shot("full-1-the-card.png")
        tap(w, "Open Storage", MAIN)
        check("Open Storage leads there", until_true(lambda: found(w, "Look again", MAIN), 10))
        check("which says to turn on the Desktop",
              until_true(lambda: "Turn on Desktop, if it has room for them." in lines(w, MAIN), 20))
        check("with the ways to more room, once",
              len(found(w, "Add a device", MAIN)) == 1 and len(found(w, "Ask someone to keep a copy…", MAIN)) == 1)
        time.sleep(0.7)
        w.shot("full-2-nobody-to-ask.png")

        # On, and without room itself.
        desktop.start()
        desktop.ask({"cmd": "conditions", "plugged_in": True, "metered": False})
        only = lambda: (old(laptop).get("only_here") or {}).get("files") or 0

        def looks():
            tap(w, "Look again", MAIN)
            time.sleep(1)
            return only() == 2
        check("Look again: the service asked the Desktop, which has neither", until_true(looks, 60))
        stay = full + "2 files here, 6.0 MB, are not on your other devices yet, so removing them to " \
                      "make room would lose them. They stay here until they are somewhere else too."
        check("the page says how much stays, and until when", until_true(lambda: stay in lines(w, MAIN), 20))
        check("and that nothing could be removed",
              until_true(lambda: "Nothing could be removed yet." in lines(w, MAIN), 10))
        check("nothing offers to remove it anyway",
              not any("anyway" in p["words"].lower() for p in on_screen(w)))
        time.sleep(0.7)
        w.shot("full-3-only-here.png")
        check("both films are whole", all((laptop.mount / n).stat().st_size == 3_000_000
                                          for n in ("Lake.mp4", "Snow.mp4")))
        w.xdo("key", "Escape")
        time.sleep(1)
        w.shot("full-3b-chats.png")
        check("the card above the chats is not said again", not shows(w, full))

        # Given room, the Desktop takes them up.
        desktop.stop()
        budget(desktop, 1 << 30)
        desktop.start()
        desktop.ask({"cmd": "conditions", "plugged_in": True, "metered": False})
        blobs = lambda: sum(f.stat().st_size for f in (desktop.home / "blobs").rglob("*") if f.is_file())
        check("given room, the Desktop takes them up", until_true(lambda: blobs() > 6_000_000, 90))
        prefs(w, "Storage")

        def made():
            if found(w, "Look again", MAIN):
                tap(w, "Look again", MAIN)
            time.sleep(1)
            return not only() and not old(laptop).get("unchecked")
        check("Look again makes room", until_true(made, 60))
        check("and nothing says full any more", until_true(lambda: not shows(w, full), 20))
        time.sleep(1)
        w.shot("full-4-room-again.png")
        check("the films still open, from the Desktop",
              (laptop.mount / "Lake.mp4").read_bytes() == content(3_000_000, 40))
    except SystemExit as stopped:
        check(f"stopped: {stopped.code}", False)
    except Exception:
        traceback.print_exc()
        check("stopped by an error", False)
    finally:
        finish(screens, everyone)


if __name__ == "__main__":
    main()
