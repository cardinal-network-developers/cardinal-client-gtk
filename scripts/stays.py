#!/usr/bin/env python3
"""A computer set to stay on, by real clicks, judged by the service (D376).

Lou's computer is an ordinary laptop: nothing is said of logging out. She
makes it a host, and its service would stop when she logs out: a bar above
the chats says so, and Settings beside the switch. Its button asks first,
for the secrets then lie in files; where the computer refuses, the window
says what an administrator does, and nothing changed; allowed, the login
lingers, the bar goes, and Settings says that it goes on, and how the
secrets are kept. The switch, turned off, turns lingering off again. Where
it was on before, it is left on, and she is told.

`loginctl` is a stand-in (CARDINAL2_LOGINCTL): the login this runs in is
neither asked nor changed. Same isolation as scene.py.

    scripts/stays.py [shots-directory]
"""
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
from call import check, results
from guardians import found, lines, shown, tap, until_true, window

OUT = Path(out_arg or scene.HERE / "shots")
call.OUT = OUT

MAIN = "Cardinal Contact"
KEEP = "Keep it running"
SWITCH = "Starts before anyone signs in"
GOES_ON = "Cardinal goes on here when you log out."
IN_FILES = "Cardinal Contact keeps this device's secrets in files only your account can read"
STAND_IN = """#!/bin/sh
cd '{at}' || exit 1
case "$2" in show-user) [ -e lingers ] && echo yes || echo no; exit;; esac
if [ -e no ]; then echo 'Could not enable linger: Access denied' >&2; exit 1; fi
case "$2" in enable-linger) : >lingers;; disable-linger) rm -f lingers;; esac
"""


def settings(w):
    w.xdo("mousemove", 700, 400)
    w.xdo("key", "ctrl+comma")
    time.sleep(1.2)
    tap(w, "General", MAIN)
    time.sleep(0.8)


def answer(w):
    """Clicks Keep it running in the question, which stands in the middle:
    the button that asked it is still there behind."""
    asked = lambda: [p for p in found(w, KEEP) if 570 <= p["x"] <= 740]
    ok = until_true(asked, 10)
    time.sleep(0.6)
    if ok:
        w.click((int(asked()[0]["x"]), int(asked()[0]["y"])))
    return ok


def says(w, words):
    return any(words in (p.get("words") or "") for p in shown(w))


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    root = tempfile.mkdtemp(prefix="cs", dir=scene.TMP)
    login = Path(root) / "login"
    login.mkdir()
    stand_in = login / "loginctl"
    stand_in.write_text(STAND_IN.format(at=login))
    stand_in.chmod(0o755)
    lingers, no = login / "lingers", login / "no"
    lou = Person(root, "Lou", env={"CARDINAL2_LOGINCTL": str(stand_in), "CARDINAL2_SECRETS": "platform",
                                   "DBUS_SESSION_BUS_ADDRESS": f"unix:path={root}/none"})
    w = None
    boot = lambda: lou.ask({"cmd": "starts-at-boot"})
    try:
        lou.cli("init", "--yes", "--name", "Lou")
        until(lambda: lou.ask({"cmd": "status"}).get("mounted"), "Lou mounts")
        w = window(":87", lou, root, "")
        time.sleep(2)
        check("an ordinary laptop is told nothing", not found(w, KEEP, MAIN))
        w.shot("stays-1-laptop.png")

        lou.cli("host", "--address", f"127.0.0.1:{lou.port}")
        check("a host that would stop at logout is told so above the chats",
              until_true(lambda: found(w, KEEP, MAIN), 20))
        time.sleep(0.5)
        w.shot("stays-2-bar.png")

        no.touch()
        tap(w, KEEP, MAIN)
        until_true(lambda: len(found(w, KEEP)) > 1, 10)
        time.sleep(0.5)
        w.shot("stays-3-asks.png")
        before = boot()["on"]
        check("its button asks first", answer(w) and before is False)
        check("refused, it says what an administrator does",
              until_true(lambda: says(w, "sudo loginctl enable-linger"), 15))
        w.shot("stays-4-refused.png")
        check("and nothing changed", boot()["on"] is False and not lingers.exists())
        tap(w, "OK")
        no.unlink()
        time.sleep(1)

        settings(w)
        # the bar's button is still there, behind Settings
        check("Settings says it too, beside the switch",
              until_true(lambda: len(found(w, KEEP, MAIN)) == 2, 10))
        w.xdo("mousemove", 560, 400)
        for _ in range(10):
            w.xdo("click", 5)
        time.sleep(0.8)
        w.shot("stays-5-settings.png")
        tap(w, KEEP, MAIN, nth=1)
        check("and its button asks first too", answer(w))
        check("allowed, the login lingers", until_true(lambda: lingers.exists() and boot()["on"], 15))
        check("the page says that it goes on, and that the secrets lie in files",
              until_true(lambda: any(x.startswith(GOES_ON) and IN_FILES in x for x in lines(w)), 15))
        check("and the warning is gone", until_true(lambda: not found(w, KEEP, MAIN), 10))
        w.shot("stays-6-goes-on.png")

        tap(w, SWITCH, MAIN)
        check("the switch off, lingering is off again",
              until_true(lambda: not lingers.exists() and not boot()["on"], 15))
        time.sleep(1)
        lingers.touch()
        tap(w, SWITCH, MAIN)
        until(lambda: boot()["on"], "on again", 15)
        time.sleep(1.5)
        tap(w, SWITCH, MAIN)
        check("where it was on before, it is left on and she is told",
              until_true(lambda: says(w, "that was left on") and lingers.exists(), 15))
        w.shot("stays-7-left-on.png")
        check("the switch is off all the same", boot()["on"] is False)
    finally:
        if w:
            w.close()
            for line in w.errors:
                if "panicked" in line or "CRITICAL" in line:
                    results.append((line, False))
        lou.stop()
    failed = [x for x, ok in results if not ok]
    print(f"\n{len(results) - len(failed)} passed, {len(failed)} failed")
    sys.exit(1 if failed or not results else 0)


if __name__ == "__main__":
    main()
