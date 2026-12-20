#!/usr/bin/env python3
"""Pairing by address, under Advanced: two windows, each on its own display.

A new device of Ana's shows a code in its window; under a closed Advanced
it gives this device's addresses (`pair-show`, `addrs`), one to a line.
Ana's own service does not look on the local network (scene.py starts
every service with --no-discovery), as over a VPN to another subnet: the
code typed in Your devices with no address is refused, and the window says
the service's refusal as said. Typed again with the address the new
device's window shows, under Advanced on Ana's (`pair-type`, `at`), the new
device joins. Each screen is shot with Advanced closed and open.

What was done is judged by the services, never by what the windows show.
"""
import os
import re
import shutil
import subprocess
import sys
import tempfile
import time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
sys.argv = sys.argv[:1]
import guardians  # noqa: E402
import scene  # noqa: E402
from scene import CLIENT, Person, until  # noqa: E402
from words import Win  # noqa: E402

TOOLS = scene.HERE.parent / ".tools/root"
OUT = Path(os.environ.get("DRIVE_SHOTS", scene.HERE / "shots"))
# Ana's screen, and the new device's.
ANA_DISPLAY = scene.xdisplay(":88")
NEW_DISPLAY = scene.xdisplay(":90")
TITLE = "Cardinal Contact"
# What the window says under Advanced where a code is shown, and where one
# is typed (model::pair_addrs_lines, model::PAIR_AT_SAYS).
GIVE = "If your other device cannot find this one, give it one of these addresses."
AT_SAYS = "If this device cannot find the other one, type an address the other one shows under Advanced."
AT_FIELD = "IP:PORT"
results = []


def check(what, ok):
    results.append((what, bool(ok)))
    print(("PASS  " if ok else "FAIL  ") + what, flush=True)


def xdo_on(display):
    def xdo(*args):
        env = {**os.environ, "DISPLAY": display, "LD_LIBRARY_PATH": str(TOOLS / "usr/lib/x86_64-linux-gnu")}
        r = subprocess.run([str(TOOLS / "usr/bin/xdotool"), *map(str, args)], env=env,
                           capture_output=True, text=True, timeout=10)
        return r.stdout.strip()
    return xdo


def type_text(w, text):
    w.xdo("type", "--delay", "6", text)
    time.sleep(0.2)


def key(w, name):
    w.xdo("key", name)
    time.sleep(0.25)


def lines(w):
    return guardians.lines(w, TITLE)


def shown(w, words):
    """Whether something to click or type in shows `words`."""
    return bool(guardians.found(w, words, TITLE, sensitive=None))


def window(root, w, sock, name, first):
    """A window on `w`'s display for the service at `sock`, once it shows
    `first`."""
    env = {**os.environ, "DISPLAY": w.display, "GDK_BACKEND": "x11", "GSK_RENDERER": "cairo",
           "CARDINAL2_SOCKET": str(sock), "NO_AT_BRIDGE": "1",
           "CARDINAL_UI_ALWAYS_ACTIVE": "1", "XDG_DATA_HOME": str(root / f"data-{name}"),
           "XDG_CACHE_HOME": str(root / f"cache-{name}"), "XDG_CONFIG_HOME": str(root / f"config-{name}"),
           "CARDINAL_UI_PLACES": str(w.places), "CARDINAL_UI_SAID": str(root / f"said-{name}")}
    env.pop("WAYLAND_DISPLAY", None)
    p = subprocess.Popen([CLIENT], env=env, stdout=subprocess.DEVNULL,
                         stderr=open(root / f"window-{name}.log", "ab"))
    until(lambda: shown(w, first) or p.poll() is not None, f"{name}'s window opens", 30)
    win = w.xdo("search", "--name", f"^{TITLE}$").split()
    if win:
        w.xdo("windowfocus", win[0])
    return p


def stop(p):
    if p:
        p.terminate()
        try:
            p.wait(5)
        except subprocess.TimeoutExpired:
            p.kill()


def udp_ports(pid):
    """The UDP ports a process has open on loopback."""
    r = subprocess.run(["ss", "-lunpH"], capture_output=True, text=True, timeout=10)
    return {line.split()[3].rsplit(":", 1)[1] for line in r.stdout.splitlines()
            if f"pid={pid}," in line and line.split()[3].startswith("127.0.0.1:")}


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    root = Path(tempfile.mkdtemp(prefix="cp", dir=scene.TMP))
    people, xvfbs, windows = [], [], []
    try:
        ana, new = Person(root, "Ana"), Person(root, "New")
        people = [ana, new]
        ana.cli("init", "--yes", "--name", "Ana")
        until(lambda: ana.ask({"cmd": "status"}).get("mounted"), "Ana mounts")
        for d in (ANA_DISPLAY, NEW_DISPLAY):
            xvfbs.append(subprocess.Popen(["Xvfb", d, "-screen", "0", "1120x720x24", "-nolisten", "tcp"],
                                          stderr=subprocess.DEVNULL))
        time.sleep(0.8)
        A = Win(ANA_DISPLAY, root / "places-ana.json", xdo_on(ANA_DISPLAY), OUT)
        N = Win(NEW_DISPLAY, root / "places-new.json", xdo_on(NEW_DISPLAY), OUT)

        # The new device: its window shows a code, Advanced closed.
        windows.append(window(root, N, new.sock, "new", "I already use Cardinal Contact on another device"))
        guardians.tap(N, "I already use Cardinal Contact on another device", TITLE)
        guardians.tap(N, "This device's name", TITLE)
        key(N, "ctrl+a")
        type_text(N, "Ana's laptop")
        guardians.tap(N, "Show the code", TITLE)
        until(lambda: new.ask({"cmd": "pair-status"}).get("state") == "showing", "the code shows", 15)
        code = new.ask({"cmd": "pair-status"})["code"]
        check("the new device's window shows the code",
              guardians.until_true(lambda: code in lines(N), 10))
        check("its addresses wait under a closed Advanced",
              shown(N, "Advanced") and GIVE not in lines(N))
        time.sleep(0.5)
        N.shot("gtk2-14-show-closed.png")
        guardians.tap(N, "Advanced", TITLE)
        check("Advanced, opened, says what the addresses are for",
              guardians.until_true(lambda: GIVE in lines(N), 10) or print("  ", lines(N)))
        addrs = [l for l in lines(N) if re.fullmatch(r"\d+\.\d+\.\d+\.\d+:\d+|\[[0-9a-f:]+\]:\d+", l)]
        ports = udp_ports(new.proc.pid)
        check("each address on a line of its own: where the new device listens, on the code's own port",
              addrs and all(a.rsplit(":", 1)[0] == "127.0.0.1" and a.rsplit(":", 1)[1] in ports
                            for a in addrs) or print("  shown:", addrs, "ports:", ports))
        time.sleep(0.4)
        N.shot("gtk2-14-show-open.png")

        # Ana's device, which does not look on the local network.
        windows.append(window(root, A, ana.sock, "ana", "New chat"))
        guardians.tap(A, "Your devices", TITLE)
        check("Your devices keeps the address under a closed Advanced",
              guardians.until_true(lambda: shown(A, "Advanced"), 10)
              and not shown(A, AT_FIELD) and AT_SAYS not in lines(A))
        guardians.tap(A, "4-amber-harbor-quiet", TITLE)
        type_text(A, code)
        time.sleep(0.4)
        A.shot("gtk2-14-type-closed.png")
        guardians.tap(A, "Add", TITLE)
        # The service's own refusal, asked the same of it directly.
        direct = ana.ask({"cmd": "pair-type", "code": code})
        why = direct.get("error") or ""
        print(f"  the service's refusal: {why!r}", flush=True)
        # In the node's words since 6bb0e37: no command named.
        check("the service refuses a code with no address, saying where the address is shown",
              direct.get("ok") is False and "address shown with the code" in why
              and "cardinal2 pair" not in why)
        check("and the window says it as said",
              guardians.until_true(lambda: why in lines(A), 20) or print("  ", lines(A)))
        time.sleep(0.4)
        A.shot("gtk2-14-type-refused.png")
        check("nobody is added, and the new device still shows its code",
              len(ana.ask({"cmd": "status"}).get("devices") or []) == 1
              and new.ask({"cmd": "pair-status"}).get("state") == "showing")

        guardians.tap(A, "Advanced", TITLE)
        check("Advanced, opened, offers the other device's address",
              guardians.until_true(lambda: shown(A, AT_FIELD), 10) and AT_SAYS in lines(A))
        guardians.tap(A, AT_FIELD, TITLE)
        type_text(A, scene.reachable(addrs) or "")
        time.sleep(0.4)
        A.shot("gtk2-14-type-open.png")
        guardians.tap(A, "Add", TITLE)
        until(lambda: new.ask({"cmd": "status"}).get("identity"), "the new device joins", 60)
        check("typed with the shown address, the new device joins Ana's",
              new.ask({"cmd": "status"}).get("identity") == ana.ask({"cmd": "status"}).get("identity"))
        until(lambda: len(ana.ask({"cmd": "status"}).get("devices") or []) == 2, "Ana lists it", 30)
        check("Ana's service lists two devices, the new one as named",
              any(d.get("name") == "Ana's laptop" for d in ana.ask({"cmd": "status"})["devices"]))
        check("Ana's window says it is added",
              guardians.until_true(lambda: "Ana's laptop is added." in lines(A), 15) or print("  ", lines(A)))
        time.sleep(0.4)
        A.shot("gtk2-14-type-added.png")
        check("both windows stay up", all(w.poll() is None for w in windows))
    finally:
        for w in windows:
            stop(w)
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
