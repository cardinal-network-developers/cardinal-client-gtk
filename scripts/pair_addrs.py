#!/usr/bin/env python3
"""The addresses a device offers (D316), as the window shows them.

Two new devices, each listening on every address (0.0.0.0) and told its
interfaces by CARDINAL2_TEST_INTERFACES (debug builds of the node only), one
window at a time on a display of their own:

- Home is on a local network and a VPN, and also has loopback and a
  carrier's address. Its code shows, under Advanced, the local network's
  address, then the VPN's, as the service gives them, and neither loopback
  nor the carrier's.
- Away has only loopback and a carrier's address. Its code shows with no
  address: Advanced says the other device can still find it by itself, and
  no address is listed. Back leaves it. Made a first device, Away invites
  someone: the service refuses, in words that name no command, and the
  window says them on the page, whole, as a sentence, and opens Advanced.
  With the address typed there, where the window says what an empty field
  does, the invitation is made, and Bo connects with it.
- Away then guards Bo. Its recovery invitation for Bo is refused the same
  way (the persona's service listens where Away's does), and the window
  says the refusal whole, in the invitation's dialog, not in a passing
  note that cuts it.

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
DISPLAY = scene.xdisplay(":189")
TITLE = pairing.TITLE
ADD_THIS = "I already use Cardinal Contact on another device"
SHOW = "Show the code"
GIVE = pairing.GIVE
# model::PAIR_NO_ADDRS and model::INVITE_AT_EMPTY.
NO_ADDRS = ("This device is on no local network or VPN, so it has no address to give. Your other "
            "device may still find it over Bluetooth. Once this device is on a network, go back "
            "and show a new code, with its address.")
AT_EMPTY = "Left empty, your always-on device answers. With none, this device does, on its local network or VPN."
# The node's interfaces for each (addresses.rs, test_interfaces).
HOME = ("lo loopback 127.0.0.1/8; rmnet_data0 100.72.9.9/10; wg0 p2p 10.232.202.250/24; "
        "eth0 192.168.7.20/24")
AWAY = "lo loopback 127.0.0.1/8; rmnet_data0 100.72.9.9/10"
results = []


def check(what, ok):
    results.append((what, bool(ok)))
    print(("PASS  " if ok else "FAIL  ") + what, flush=True)


def pair_status(p):
    return p.ask({"cmd": "pair-status"})


def show_code(root, N, p, name):
    """`p`'s window, its code shown under the name `name`; the window and
    what pair-status says of the code."""
    w = window(root, N, p.sock, name.lower(), ADD_THIS)
    guardians.tap(N, ADD_THIS, TITLE)
    guardians.tap(N, "This device's name", TITLE)
    key(N, "ctrl+a")
    type_text(N, name)
    guardians.tap(N, SHOW, TITLE)
    until(lambda: pair_status(p).get("state") == "showing", f"{name}'s code shows", 15)
    st = pair_status(p)
    check(f"{name}'s window shows its code",
          guardians.until_true(lambda: st["code"] in lines(N), 10) or print("  ", lines(N)))
    return w, st


def invite(N):
    """Invite someone, as its shortcut does it (New chat's menu, Ctrl+N):
    the page, its button focused, pressed."""
    key(N, "ctrl+n")
    time.sleep(0.5)
    key(N, "space")


def guardian_refused(root, N, away, bo, said_bo, windows):
    """Away guards Bo; its recovery invitation for him is refused, as its
    own invitation was, and the window says the refusal whole."""
    until(lambda: any(c["name"] == "Bo" and c["connected"] for c in away.ask({"cmd": "contacts"})["contacts"]),
          "Away and Bo are connected", 30)
    away.ask({"cmd": "guarding-accept", "who": "Bo"})
    guardians.name_guardians(bo, [away], guardians.words_of(said_bo))
    direct = away.ask({"cmd": "guarding-invite", "who": "Bo"})
    why = direct.get("error") or ""
    print(f"  the service's refusal of a recovery invitation: {why!r}", flush=True)
    check("Away's recovery invitation for Bo is refused: no local network or VPN, no host",
          direct.get("ok") is False and "no local network or VPN" in why
          and "cardinal2" not in why and "--" not in why)
    check("naming no address to give, which a guardian cannot know (node f902318)",
          "address this device is reached at" not in why and why.rstrip(".").endswith("make one of your devices a host"))
    w = windows.pop()
    pairing.stop(w)
    os.environ["CARDINAL_UI_OPEN"] = "recovery"
    try:
        windows.append(window(root, N, away.sock, "away-recovery", "Recovery invitation…"))
    finally:
        os.environ.pop("CARDINAL_UI_OPEN")
    guardians.tap(N, "Recovery invitation…")
    whole = why[:1].upper() + why[1:]
    if not whole.endswith("."):
        whole += "."
    check("the window says the refusal whole, in the invitation's dialog",
          guardians.until_true(lambda: whole in guardians.lines(N, "Recovery invitation"), 10) or print("  ", lines(N)))
    check("under the heading the invitation would have had",
          "For Bo's new device" in guardians.lines(N, "Recovery invitation"))
    others = [p["words"] for p in guardians.shown(N, "Recovery invitation") if not p.get("label")]
    check("and the dialog offers no address to type: Done, and nothing else to click or type in",
          "Done" in others and not [w for w in others if w not in ("Done", "Close")] or print("  ", others))
    time.sleep(0.4)
    N.shot("gtk2-18-guardian-refused.png")
    guardians.tap(N, "Done", "Recovery invitation")
    check("Done closes it", guardians.until_true(lambda: not guardians.lines(N, "Recovery invitation"), 10))
    check("the window stays up", all(p.poll() is None for p in windows))


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    root = Path(tempfile.mkdtemp(prefix="ca", dir=scene.TMP))
    people, xvfbs, windows = [], [], []
    try:
        home = Person(root, "Home", listen="0.0.0.0", env={"CARDINAL2_TEST_INTERFACES": HOME})
        away = Person(root, "Away", listen="0.0.0.0", env={"CARDINAL2_TEST_INTERFACES": AWAY})
        bo = Person(root, "Bo")
        people = [home, away, bo]
        said_bo = bo.cli("init", "--yes", "--name", "Bo")
        xvfbs.append(subprocess.Popen(["Xvfb", DISPLAY, "-screen", "0", "1120x720x24", "-nolisten", "tcp"],
                                      stderr=subprocess.DEVNULL))
        time.sleep(0.8)
        N = Win(DISPLAY, root / "places.json", xdo_on(DISPLAY), OUT)

        # Home: a local network and a VPN.
        w, st = show_code(root, N, home, "Home")
        windows.append(w)
        port = st["code"] and (st.get("addrs") or [":"])[0].rsplit(":", 1)[1]
        want = [f"192.168.7.20:{port}", f"10.232.202.250:{port}"]
        check("the service offers the local network's address, then the VPN's, and neither loopback "
              "nor the carrier's", st.get("addrs") == want or print("  ", st.get("addrs")))
        guardians.tap(N, "Advanced", TITLE)
        check("Advanced, opened, says what the addresses are for",
              guardians.until_true(lambda: GIVE in lines(N), 10) or print("  ", lines(N)))
        shown_addrs = [line for line in lines(N) if line in want or line.startswith(("127.", "100.72."))]
        check("and lists each address the service gives, in its order, and no other",
              shown_addrs == want or print("  ", lines(N)))
        time.sleep(0.4)
        N.shot("gtk2-17-addrs.png")
        guardians.tap(N, "Back", TITLE)
        until(lambda: pair_status(home).get("state") == "idle", "Home's code stops", 10)
        pairing.stop(w)
        windows.remove(w)

        # Away: loopback and a carrier's address alone.
        w, st = show_code(root, N, away, "Away")
        windows.append(w)
        check("the service offers no address at all (no loopback, no carrier's)",
              not st.get("addrs") or print("  ", st.get("addrs")))
        check("its window keeps Advanced", shown(N, "Advanced"))
        guardians.tap(N, "Advanced", TITLE)
        check("Advanced says the other device can still find it by itself",
              guardians.until_true(lambda: NO_ADDRS in lines(N), 10) or print("  ", lines(N)))
        check("and lists no address, nor says to give one",
              GIVE not in lines(N)
              and not any(line[:1].isdigit() and ":" in line for line in lines(N)) or print("  ", lines(N)))
        check("and the code is still shown", st["code"] in lines(N))
        # Where each is shown, by its middle: the three lines of words
        # end above Back (they ran into it while the page was measured at
        # their own unbounded width).
        said_at = [p["y"] for p in guardians.found(N, NO_ADDRS, TITLE, label=True)]
        back_at = [p["y"] for p in guardians.found(N, "Back", TITLE)]
        check("and Back is below those words, not over them",
              said_at and back_at and back_at[0] - said_at[0] >= 40 or print("  ", said_at, back_at))
        time.sleep(0.4)
        N.shot("gtk2-17-none.png")
        guardians.tap(N, "Back", TITLE)
        check("Back leaves it: the service says idle",
              guardians.until_true(lambda: pair_status(away).get("state") == "idle", 10))

        # Away, made a first device, invites someone.
        away.cli("init", "--yes", "--name", "Away")
        check("made a first device, Away's window leaves setup",
              guardians.until_true(lambda: shown(N, "New chat"), 30) or print("  ", lines(N)))
        direct = away.ask({"cmd": "invite"})
        why = direct.get("error") or ""
        print(f"  the service's refusal: {why!r}", flush=True)
        check("without a host, on no local network or VPN, the service refuses an invitation, "
              "naming no command",
              direct.get("ok") is False and "no local network or VPN" in why
              and "cardinal2" not in why and "--" not in why)
        invite(N)
        whole = why[:1].upper() + why[1:]
        check("the window says the refusal on the page, whole, as a sentence",
              guardians.until_true(lambda: whole in lines(N), 10) or print("  ", lines(N)))
        check("and nothing is made", not away.ask({"cmd": "invitations"}).get("invitations"))
        time.sleep(0.4)
        N.shot("gtk2-17-invite-refused.png")
        check("and opens Advanced, where the address it asks for is typed",
              guardians.until_true(lambda: AT_EMPTY in lines(N), 10) or print("  ", lines(N)))
        check("Advanced says what an empty address does, by D316's rule",
              guardians.until_true(lambda: AT_EMPTY in lines(N), 10) or print("  ", lines(N)))
        guardians.tap(N, "203.0.113.9:7171", TITLE)
        type_text(N, f"127.0.0.1:{away.port}")
        invite(N)
        until(lambda: away.ask({"cmd": "invitations"}).get("invitations"), "an invitation made", 15)
        check("with the address typed, the invitation is made, and the refusal is gone",
              guardians.until_true(lambda: whole not in lines(N), 10))
        guardians.tap(N, "Show code", TITLE)
        code = None
        if guardians.until_true(lambda: any(line.startswith("cardinal:") for line in lines(N)), 10):
            code = next(line for line in lines(N) if line.startswith("cardinal:"))
        if code:
            bo.cli("accept", code, "--name", "Away")
            check("and Bo connects with it",
                  guardians.until_true(lambda: any(c["name"] == "Bo" for c in
                                                   away.ask({"cmd": "conversations"})["conversations"]), 20))
        else:
            check("and the window shows its code", False)
        check("the window stays up", all(p.poll() is None for p in windows))
        if code:
            guardian_refused(root, N, away, bo, said_bo, windows)
    finally:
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
