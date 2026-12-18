#!/usr/bin/env python3
"""Data another version of Cardinal wrote: the service will not start on it,
and the window says why in words, where it used to say only that Cardinal
was not running: a later version's, one it cannot tell, data whose marker
cannot be read at all, and an earlier one's, each in its own words. A
service that holds the data and does not answer yet is starting, and data
that cannot be locked is said in the command's words. It asks the `cardinal` command
(`cardinal store`), and nothing in the data is changed by any of it. Then
the person starts again with the `cardinal` command, and the window picks
up by itself. Same isolation as scene.py.

    scripts/refused.py [shots-directory]

The words are read off the window as a person would copy them: marked with
the mouse and keys, and taken from the selection. That needs python3-gi
with GTK 4 for /usr/bin/python3; without it the words are not checked, and
it says so.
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
import drive
from drive import click, key, shot, xdo
import scene
from scene import BIN, CLIENT, Person, until

OUT = Path(out_arg or scene.HERE / "shots")
# The middle of the page, where the window says why there is nothing to show.
# What the page says is found by its place (CARDINAL_UI_PLACES): the line
# under the page's title.
PLACES = None
OLD_DATA = ("Cardinal Contact's data on this device was written by an earlier version, and this version "
            "cannot read it. Nothing was changed. Keep using the earlier version, or copy out the "
            "files you want with it and then start again here.")
LATER_DATA = ("Cardinal Contact's data on this device was written by a later version, and this version "
              "cannot read it. Nothing was changed. Update Cardinal Contact on this device to use it.")
OTHER_DATA = ("Cardinal Contact's data on this device was written by another version, and this version "
              "cannot read it. Nothing was changed.")
STARTING = "Starting Cardinal Contact"
CANNOT_LOCK = "Cardinal cannot lock its data directory"
UNREADABLE_DATA = ("Cardinal Contact cannot tell what its data on this device is, so it has not started. "
                   "Nothing was changed.")
READ_SELECTION = """
import gi
gi.require_version("Gdk", "4.0")
gi.require_version("Gtk", "4.0")
from gi.repository import Gdk, GLib, Gtk
Gtk.init()
loop = GLib.MainLoop()
def got(clipboard, result):
    try:
        print(clipboard.read_text_finish(result) or "")
    finally:
        loop.quit()
Gdk.Display.get_default().get_primary_clipboard().read_text_async(None, got)
GLib.timeout_add_seconds(5, loop.quit)
loop.run()
"""
results = []


def check(what, ok):
    results.append((what, bool(ok)))
    print(("PASS  " if ok else "FAIL  ") + what, flush=True)


def everything(home):
    """Every file of the service's there: its path, its size, and when it was
    last written. Not the test's own log, nor the folder the files show in."""
    found = []
    for at, dirs, files in os.walk(home):
        if Path(at) == Path(home):
            dirs[:] = [d for d in dirs if d != "files"]
            files = [f for f in files if f not in ("log", "s")]
        for f in files:
            st = os.lstat(Path(at) / f)
            found.append((str(Path(at) / f), st.st_size, st.st_mtime_ns))
    return sorted(found)


def answers(p):
    try:
        return p.ask({"cmd": "status"}).get("ok")
    except OSError:
        return False


def said_at():
    """Where the line under "Cardinal Contact isn't running" is."""
    end = time.time() + 10
    while time.time() < end:
        try:
            listed = json.loads(PLACES.read_text())
        except (OSError, ValueError):
            listed = []
        title = [p for p in listed if p["words"] == "Cardinal Contact isn't running"]
        under = [p for p in listed if title and p.get("label") and p["y"] > title[0]["y"]]
        if under:
            return (int(under[0]["x"]), int(under[0]["y"]))
        time.sleep(0.3)
    return (560, 420)


def said_on_screen(env):
    """What the page says, marked and read from the selection, on one line."""
    click(said_at())
    key("ctrl+a")
    time.sleep(0.4)
    r = subprocess.run(["/usr/bin/python3", "-c", READ_SELECTION], env={**env, "GDK_BACKEND": "x11"},
                       capture_output=True, text=True, timeout=30)
    if r.returncode:
        return None
    return " ".join(r.stdout.split())


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    root = Path(tempfile.mkdtemp(prefix="cr", dir=scene.TMP))
    ana, xvfb, client = None, None, None
    try:
        ana = Person(root, "Ana")
        ana.cli("init", "--yes", "--name", "Ana")
        until(lambda: ana.ask({"cmd": "status"}).get("mounted"), "Ana mounts")
        (ana.mount / "Notes.txt").write_text("Call the plumber.\n")
        ana.cli("flush")
        ana.stop()

        xvfb = subprocess.Popen(["Xvfb", drive.DISPLAY, "-screen", "0", "1120x720x24", "-nolisten", "tcp"],
                                stderr=subprocess.DEVNULL)
        time.sleep(0.6)
        # The window is told where the data is, as the command is, so that
        # the program it asks speaks of this data and no other.
        env = {**ana.env, "DISPLAY": drive.DISPLAY, "GDK_BACKEND": "x11", "GSK_RENDERER": "cairo",
               "NO_AT_BRIDGE": "1", "XDG_DATA_HOME": str(Path(root) / "data"), "CARDINAL_UI_ALWAYS_ACTIVE": "1",
               "CARDINAL2_BIN": BIN, "XDG_CACHE_HOME": str(root / "cache"),
               "CARDINAL_UI_PLACES": str(root / "places.json")}
        global PLACES
        PLACES = root / "places.json"
        env.pop("WAYLAND_DISPLAY", None)

        def opened_on(whose, marker, words, picture, why="this version cannot read it"):
            """The window, opened on data of another version: what it says,
            and that nothing was changed. Returns the window."""
            if marker is None:
                (ana.home / "format").unlink()
            else:
                (ana.home / "format").write_bytes(marker.encode() if isinstance(marker, str) else marker)
            before = everything(ana.home)
            asked = subprocess.run([BIN, "status"], env=ana.env, capture_output=True, text=True, timeout=30)
            check(f"the service will not start on {whose} data, and the command says why",
                  asked.returncode != 0 and why in asked.stderr)
            window = subprocess.Popen([CLIENT], env=env, stdout=subprocess.DEVNULL, stderr=subprocess.PIPE,
                                      text=True)
            time.sleep(3)
            win = xdo("search", "--name", "^Cardinal Contact$").split()
            check(f"the window opens on {whose} data", win and window.poll() is None)
            if win:
                xdo("windowfocus", win[0])
            shot(OUT / picture)
            said = said_on_screen(env)
            if said is None:
                print("SKIP  the words on screen: /usr/bin/python3 has no GTK 4 to read the selection with",
                      flush=True)
            else:
                print("on screen:", said, flush=True)
                check(f"the window says so of {whose} data in the words every window uses", said == words)
            time.sleep(3)
            check(f"nothing of {whose} data was changed",
                  everything(ana.home) == before and window.poll() is None)
            return window

        def closed(window):
            window.terminate()
            _, err = window.communicate(timeout=5)
            for line in err.splitlines():
                if "panicked" in line or "CRITICAL" in line:
                    print("client:", line)
                    results.append((line, False))

        def away_on(whose, words, picture, starts=True):
            """The window, opened with no service answering on this
            version's data: what it says, read off the screen."""
            window = subprocess.Popen([CLIENT], env=env, stdout=subprocess.DEVNULL, stderr=subprocess.PIPE,
                                      text=True)
            time.sleep(3)
            win = xdo("search", "--name", "^Cardinal Contact$").split()
            if win:
                xdo("windowfocus", win[0])
            shot(OUT / picture)
            said = said_on_screen(env)
            if said is None:
                print("SKIP  the words on screen", flush=True)
            else:
                print("on screen:", said, flush=True)
                check(f"the window says {whose}", said.startswith(words) if starts else said == words)
            return window

        # Something holds the data and has not bound its socket: a service
        # starting on a large store. The window says it is starting.
        import fcntl
        held = os.open(ana.home, os.O_RDONLY)
        fcntl.flock(held, fcntl.LOCK_EX | fcntl.LOCK_NB)
        closed(away_on("a service holding the data is starting", STARTING, "away-starting.png", starts=False))
        os.close(held)
        # A data directory that cannot be locked: said in the command's words.
        os.chmod(ana.home, 0o311)
        try:
            closed(away_on("why the data cannot be locked", CANNOT_LOCK, "away-cannot-lock.png"))
        finally:
            os.chmod(ana.home, 0o755)
        # With nothing holding it, nothing is running.
        closed(away_on("that nothing is running", "Cardinal Contact is not running on this computer.",
                       "away-not-running.png"))

        # A version yet to come, and a marker that says nothing it knows.
        closed(opened_on("a later version's", "7\n", LATER_DATA, "refused-later.png"))
        closed(opened_on("an unknown version's", "two\n", OTHER_DATA, "refused-other.png"))
        # A marker that is there and is not text: nothing can be told of it.
        closed(opened_on("unreadable", b"\xff\xfe\n", UNREADABLE_DATA, "refused-unreadable.png",
                         why="cannot tell which version"))
        # What an earlier version left: everything, and no word of its format.
        client = opened_on("an earlier version's", None, OLD_DATA, "refused-1.png")

        # The person starts again with the command, and starts the service.
        ana.cli("clear", "--yes")
        ana.proc = subprocess.Popen(
            [BIN, "daemon", "--no-discovery", "--listen", f"127.0.0.1:{ana.port}", "--mount", str(ana.mount)],
            env=ana.env, stdout=open(ana.home / "log", "ab"), stderr=subprocess.STDOUT)
        until(lambda: answers(ana), "the service starts again")
        time.sleep(4)
        shot(OUT / "refused-2-started-again.png")
        check("started again, the window picks up by itself, on setup",
              ana.ask({"cmd": "status"})["identity"] is None and client.poll() is None)
    finally:
        if client:
            client.terminate()
            try:
                _, err = client.communicate(timeout=5)
                for line in err.splitlines():
                    if "panicked" in line or "CRITICAL" in line:
                        print("client:", line)
                        results.append((line, False))
            except subprocess.TimeoutExpired:
                client.kill()
        if xvfb:
            xvfb.terminate()
        if ana:
            ana.stop()
        time.sleep(0.3)
        shutil.rmtree(root, ignore_errors=True)
    failed = [w for w, ok in results if not ok]
    print(f"{len(results) - len(failed)} passed, {len(failed)} failed")
    return 1 if failed or not results else 0


if __name__ == "__main__":
    sys.exit(main())
