#!/usr/bin/env python3
"""A clean way out of pairing (D315): the new device's window, on a display
of its own; Ana's device is asked directly.

A new device of Ana's: from the step that names the device, Back leads to
the start. Its code shown, Back on that page stops it (`pair-stop`): the
start is shown again, the service says `idle`, and the old code typed at
its address finds nothing. A new code shown, the window is closed and
opened again: it shows that code and its addresses (`status`'s `pairing`)
and follows it, so that when the code is typed wrong too often it says
the pairing failed and offers "Show a new code" beside the way back.

Each way of leaving a failed pairing asks `pair-stop`, which clears the
failure (D317), so that it does not come back when the window opens
again: closing the window (opened again, it shows the start), Back, Quit
(started again, the window shows the start), and "Show a new code",
whose new code, typed on Ana's device with its address, adds the device.

With CARDINAL_OLD_BIN, the release before (of the 2 line, before D317),
whose service keeps a failure it is asked to stop: the window leaves the
page all the same, says nothing of it, and opened again shows the start
and shows a new code when asked. Without it, or with one that has D317
(0.2.3 on), that is said as CROSS-VERSION SKIPPED (scripts/drives.py).

What was done is judged by the services, never by what the windows show.
"""
import os
import shutil
import subprocess
import sys
import tempfile
import time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
sys.argv = sys.argv[:1]
import guardians  # noqa: E402
import pairing  # noqa: E402
import scene  # noqa: E402
from scene import Person, until  # noqa: E402
from words import Win  # noqa: E402
from pairing import key, lines, shown, type_text, window, xdo_on  # noqa: E402

OUT = Path(os.environ.get("DRIVE_SHOTS", scene.HERE / "shots"))
TITLE = pairing.TITLE
START = "This is my first device"
ADD_THIS = "I already use Cardinal Contact on another device"
SHOW = "Show the code"
NEW_CODE = "Show a new code"  # model::SHOW_NEW_CODE
# The header bar's close button, top right, as notify.py clicks it.
CLOSE = (1092, 29)
# What the service logs as it clears a failure (node pair.rs, D317).
CLEARED = "the pairing that failed was cleared"
OLD_BIN = os.environ.get("CARDINAL_OLD_BIN")
# The first release with D317: from it on, a service clears the failure.
D317 = (0, 2, 3)
# How many times a code may be typed wrong (contact crate, MAX_ATTEMPTS).
TRIES = 3
results = []


def check(what, ok):
    results.append((what, bool(ok)))
    print(("PASS  " if ok else "FAIL  ") + what, flush=True)


def pair_status(p):
    return p.ask({"cmd": "pair-status"})


def wrong(code):
    """The code with its words in another order: the same channel, a
    different secret."""
    n, *w = code.split("-")
    turned = list(reversed(w))
    if turned == w:
        turned = w[1:] + w[:1]
    return "-".join([n, *turned])


def close(N):
    """The header bar's close button, clicked once the pointer is over it
    (a button takes a press only after the pointer has come in)."""
    N.xdo("mousemove", CLOSE[0] - 20, CLOSE[1] + 20)
    time.sleep(0.3)
    N.xdo("mousemove", *CLOSE)
    time.sleep(0.5)
    N.xdo("click", 1)
    time.sleep(0.5)


def cleared(p):
    """How many times `p`'s service has logged clearing a failure."""
    return (p.home / "log").read_bytes().count(CLEARED.encode())


def fail(ana, p, N):
    """`p`'s code on show, typed wrong too often on Ana's device at its
    address: the service says `failed`, and the window says so, as a
    sentence, with "Show a new code". The code and the sentence."""
    st = pair_status(p)
    bad = wrong(st["code"])
    at = scene.reachable(st.get("addrs"))
    for i in range(TRIES):
        r = ana.ask({"cmd": "pair-type", "code": bad, "at": at})
        print(f"  wrong code {i + 1}: {r.get('error')!r}", flush=True)
    until(lambda: pair_status(p).get("state") == "failed", "the pairing fails", 30)
    why = pair_status(p).get("error") or ""
    said = why[:1].upper() + why[1:].rstrip(".") + "."
    print(f"  the service: {why!r}", flush=True)
    guardians.until_true(lambda: said in lines(N) and shown(N, NEW_CODE), 10)
    return st["code"], said


def show_again(N, p, what):
    """From the start, a code shown again (the device's name kept)."""
    guardians.tap(N, ADD_THIS, TITLE)
    guardians.tap(N, SHOW, TITLE)
    until(lambda: pair_status(p).get("state") == "showing", what, 15)
    return pair_status(p)


def older_service(root, ana, N, windows):
    """A new device on the release before D317: its service keeps a failure
    `pair-stop` is asked to clear, and the window leaves it all the same."""
    if not OLD_BIN:
        print("CROSS-VERSION SKIPPED a failed pairing left on a service from before D317 "
              "(no CARDINAL_OLD_BIN)", flush=True)
        return
    if scene.version(OLD_BIN) >= D317:
        print("CROSS-VERSION SKIPPED a failed pairing left on a service from before D317 "
              "(CARDINAL_OLD_BIN has it)", flush=True)
        return
    was = scene.BIN
    scene.BIN = OLD_BIN
    try:
        old = Person(root, "Old")
    finally:
        scene.BIN = was
    try:
        w = window(root, N, old.sock, "old", ADD_THIS)
        windows.append(w)
        guardians.tap(N, ADD_THIS, TITLE)
        guardians.tap(N, "This device's name", TITLE)
        key(N, "ctrl+a")
        type_text(N, "Ana's old laptop")
        guardians.tap(N, SHOW, TITLE)
        until(lambda: pair_status(old).get("state") == "showing", "the older service's code shows", 15)
        code, said = fail(ana, old, N)
        check("the older service's failure is said, with a new code offered",
              said in lines(N) and shown(N, NEW_CODE) or print("  ", lines(N)))
        guardians.tap(N, "Back", TITLE)
        check("Back from it is the start again",
              guardians.until_true(lambda: shown(N, START), 10) and said not in lines(N))
        st = pair_status(old)
        print(f"  the older service after pair-stop: {st}", flush=True)
        check("the older service keeps the failure (before D317), and is not told otherwise",
              st.get("state") == "failed" or print("  ", st))
        time.sleep(2.5)
        check("the window stays at the start, saying nothing of it",
              shown(N, START) and said not in lines(N) and not shown(N, NEW_CODE)
              or print("  ", lines(N)))
        pairing.stop(w)
        windows.remove(w)
        w = window(root, N, old.sock, "old", ADD_THIS)
        windows.append(w)
        time.sleep(2.5)
        check("opened again, the window shows the start, not the failure it kept",
              shown(N, START) and said not in lines(N) and not shown(N, NEW_CODE)
              or print("  ", lines(N)))
        st = show_again(N, old, "a new code on the older service")
        check("and a new code is shown when asked",
              st["code"] != code and guardians.until_true(lambda: st["code"] in lines(N), 10))
        guardians.tap(N, "Back", TITLE)
        until(lambda: pair_status(old).get("state") == "idle", "the older service's code stops", 10)
        pairing.stop(w)
        windows.remove(w)
    finally:
        old.stop()


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    root = Path(tempfile.mkdtemp(prefix="cq", dir=scene.TMP))
    people, xvfbs, windows = [], [], []
    try:
        ana, new = Person(root, "Ana"), Person(root, "New")
        people = [ana, new]
        ana.cli("init", "--yes", "--name", "Ana")
        until(lambda: ana.ask({"cmd": "status"}).get("mounted"), "Ana mounts")
        xvfbs.append(subprocess.Popen(["Xvfb", pairing.NEW_DISPLAY, "-screen", "0", "1120x720x24",
                                       "-nolisten", "tcp"], stderr=subprocess.DEVNULL))
        time.sleep(0.8)
        N = Win(pairing.NEW_DISPLAY, root / "places-new.json", xdo_on(pairing.NEW_DISPLAY), OUT)

        # The step that names the device has a way back.
        w = window(root, N, new.sock, "new", ADD_THIS)
        windows.append(w)
        guardians.tap(N, ADD_THIS, TITLE)
        check("naming the device offers Back",
              guardians.until_true(lambda: shown(N, SHOW) and shown(N, "Back"), 10))
        guardians.tap(N, "Back", TITLE)
        check("Back from naming the device is the start again",
              guardians.until_true(lambda: shown(N, START) and not shown(N, SHOW), 10))

        # A code shown, and left by Back.
        guardians.tap(N, ADD_THIS, TITLE)
        guardians.tap(N, "This device's name", TITLE)
        key(N, "ctrl+a")
        type_text(N, "Ana's laptop")
        guardians.tap(N, SHOW, TITLE)
        until(lambda: pair_status(new).get("state") == "showing", "the code shows", 15)
        first = pair_status(new)
        code = first["code"]
        check("the code is shown, with Back and no new code offered",
              guardians.until_true(lambda: code in lines(N) and shown(N, "Back"), 10)
              and not shown(N, NEW_CODE))
        check("pair-status gives the code's addresses while it is on show (D315)",
              bool(first.get("addrs")) or print("  ", first))
        time.sleep(0.4)
        N.shot("gtk2-15-code.png")
        guardians.tap(N, "Back", TITLE)
        check("Back from the code is the start again",
              guardians.until_true(lambda: shown(N, START), 10) and code not in lines(N))
        st = pair_status(new)
        check("the service stopped the code: pair-status says idle, with no addresses",
              st.get("state") == "idle" and "addrs" not in st or print("  ", st))
        check("and status has no pairing", "pairing" not in new.ask({"cmd": "status"}))
        old = ana.ask({"cmd": "pair-type", "code": code, "at": scene.reachable(first["addrs"])})
        print(f"  the old code typed at its address: {old.get('error')!r}", flush=True)
        check("the old code typed at its address finds nothing", old.get("ok") is False)
        time.sleep(2.5)
        check("the window stays at the start (the code left is not taken up again)",
              shown(N, START) and code not in lines(N))
        check("nobody was added", new.ask({"cmd": "status"}).get("identity") is None
              and len(ana.ask({"cmd": "status"}).get("devices") or []) == 1)

        # Another code, and the window closed and opened again.
        guardians.tap(N, ADD_THIS, TITLE)
        guardians.tap(N, SHOW, TITLE)
        until(lambda: pair_status(new).get("state") == "showing", "a second code shows", 15)
        second = pair_status(new)
        check("a second code is another code", second["code"] != code)
        pairing.stop(w)
        windows.remove(w)
        # One window for the program, as a person has: started again, it is
        # the one shown (CARDINAL_UI_UNIQUE, on this run's own bus).
        os.environ["CARDINAL_UI_UNIQUE"] = "1"
        w = window(root, N, new.sock, "new", "Back")
        windows.append(w)
        check("opened again, the window shows the code on show",
              guardians.until_true(lambda: second["code"] in lines(N), 10) or print("  ", lines(N)))
        guardians.tap(N, "Advanced", TITLE)
        check("and its addresses, as the service gives them",
              guardians.until_true(lambda: all(a in lines(N) for a in second["addrs"]), 10)
              or print("  ", lines(N), second["addrs"]))
        check("the same code still: nothing was asked to show another",
              pair_status(new).get("code") == second["code"])

        # Typed wrong too often: the window that took it up follows it.
        _, said = fail(ana, new, N)
        check("the window says the pairing failed, as a sentence",
              guardians.until_true(lambda: said in lines(N), 10) or print("  ", lines(N)))
        check("and offers a new code beside Back",
              shown(N, NEW_CODE) and shown(N, "Back"))
        check("the dead code and its addresses are no longer shown",
              second["code"] not in lines(N) and not shown(N, "Advanced")
              and not any(a in lines(N) for a in second["addrs"]) or print("  ", lines(N)))
        time.sleep(0.4)
        N.shot("gtk2-15-failed.png")

        # Closed on the failure, the window clears it (D317), and opened
        # again shows the start.
        close(N)
        N.shot("pair-stop-closed.png")
        check("closing the window on a failed pairing clears it: pair-status says idle (D317)",
              guardians.until_true(lambda: pair_status(new).get("state") == "idle", 10)
              or print("  ", pair_status(new)))
        check("and status has no pairing", "pairing" not in new.ask({"cmd": "status"}))
        check("the service cleared it as asked", cleared(new) == 1)
        again = window(root, N, new.sock, "new-again", START)
        again.wait(10)
        check("opened again, the window shows the start, not the failure",
              guardians.until_true(lambda: shown(N, START), 10)
              and said not in lines(N) and not shown(N, NEW_CODE) or print("  ", lines(N)))
        check("the window that was closed is the one shown", w.poll() is None)

        # Failed again, Back clears it.
        st = show_again(N, new, "a third code shows")
        fail(ana, new, N)
        check("failed again, the window says so", shown(N, NEW_CODE))
        guardians.tap(N, "Back", TITLE)
        check("Back from a failed pairing clears it: pair-status says idle (D317)",
              guardians.until_true(lambda: pair_status(new).get("state") == "idle", 10)
              and cleared(new) == 2 or print("  ", pair_status(new)))
        check("and the start is shown", guardians.until_true(lambda: shown(N, START), 10))

        # Failed again, Quit clears it before the program ends.
        show_again(N, new, "a fourth code shows")
        fail(ana, new, N)
        check("failed once more, the window says so", shown(N, NEW_CODE))
        key(N, "ctrl+q")
        try:
            w.wait(10)
        except subprocess.TimeoutExpired:
            pass
        check("Quit on a failed pairing ends the program", w.poll() is not None)
        check("and clears the failure first: pair-status says idle (D317)",
              pair_status(new).get("state") == "idle" and cleared(new) == 3
              or print("  ", pair_status(new)))
        windows.remove(w)
        w = window(root, N, new.sock, "new", START)
        windows.append(w)
        check("started again, the window shows the start",
              guardians.until_true(lambda: shown(N, START), 10) and not shown(N, NEW_CODE))

        # Failed a third time, "Show a new code" clears it before the new
        # code is shown.
        second = show_again(N, new, "a fifth code shows")
        fail(ana, new, N)
        guardians.tap(N, NEW_CODE, TITLE)
        until(lambda: pair_status(new).get("state") == "showing", "a sixth code shows", 15)
        check("Show a new code clears the failure first (D317)", cleared(new) == 4)
        third = pair_status(new)
        check("Show a new code shows another code",
              third["code"] != second["code"]
              and guardians.until_true(lambda: third["code"] in lines(N), 10)
              and not shown(N, NEW_CODE))
        r = ana.ask({"cmd": "pair-type", "code": third["code"], "at": scene.reachable(third["addrs"])})
        check("Ana's device takes the new code", r.get("ok") is not False or print("  ", r))
        until(lambda: new.ask({"cmd": "status"}).get("identity"), "the new device joins", 60)
        check("the new device joins Ana's",
              new.ask({"cmd": "status"}).get("identity") == ana.ask({"cmd": "status"}).get("identity"))
        until(lambda: len(ana.ask({"cmd": "status"}).get("devices") or []) == 2, "Ana lists it", 30)
        check("under the name given before the window was closed",
              any(d.get("name") == "Ana's laptop" for d in ana.ask({"cmd": "status"})["devices"])
              or print("  ", ana.ask({"cmd": "status"})["devices"]))
        check("the window leaves setup",
              guardians.until_true(lambda: not shown(N, NEW_CODE) and third["code"] not in lines(N), 20))
        check("the windows stay up", all(p.poll() is None for p in windows))
        os.environ.pop("CARDINAL_UI_UNIQUE", None)
        pairing.stop(w)
        windows.remove(w)
        older_service(root, ana, N, windows)
    finally:
        os.environ.pop("CARDINAL_UI_UNIQUE", None)
        for w in windows:
            pairing.stop(w)
        for x in xvfbs:
            x.terminate()
        for p in people:
            p.stop()
        time.sleep(0.3)
        shutil.rmtree(root, ignore_errors=True)
    failed = [w for w, ok in results if not ok]
    print(f"{len(results) - len(failed)} passed, {len(failed)} failed")
    return 1 if failed or not results else 0


if __name__ == "__main__":
    sys.exit(main())
