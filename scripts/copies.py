#!/usr/bin/env python3
"""What Your devices says of a second device that keeps everything: still
copying while it fetches, counted once it passes checks, and missing
pieces after it loses its disk; and how this device keeps its secrets,
with whether their disk is encrypted (D147). Two real daemons that check every 1.5 s
and count content older than 2 s, as the node's own test of copies runs
them; the first serves pieces slowly, so a check sees the second copying.
The words are judged off the screen, by a person reading the screenshots;
the states, by what the service says. Same isolation as scene.py.

    scripts/copies.py [shots-directory]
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
out_arg = sys.argv[1] if len(sys.argv) > 1 else None
sys.argv = sys.argv[:1]
import drive
from drive import shot, xdo
import guardians
import scene
from scene import BIN, CLIENT, Person, until
from words import Win

OUT = Path(out_arg or scene.HERE / "shots")
results = []
QUICK = {"CARDINAL2_TEST_CHECK_INTERVAL_MS": "1500", "CARDINAL2_TEST_CHECK_MIN_AGE_MS": "2000"}


def check(what, ok):
    results.append((what, bool(ok)))
    print(("PASS  " if ok else "FAIL  ") + what, flush=True)


def content(n, seed):
    x = (0x9E3779B97F4A7C15 ^ seed) & (2**64 - 1)
    out = bytearray()
    while len(out) < n:
        x ^= (x << 13) & (2**64 - 1)
        x ^= x >> 7
        x ^= (x << 17) & (2**64 - 1)
        out += x.to_bytes(8, "little")
    return bytes(out[:n])


def person(root, name, **more):
    saved = dict(os.environ)
    os.environ.update({**QUICK, **more})
    try:
        return Person(root, name)
    finally:
        os.environ.clear()
        os.environ.update(saved)


def start(p):
    p.proc = subprocess.Popen(
        [BIN, "daemon", "--no-discovery", "--listen", f"127.0.0.1:{p.port}", "--mount", str(p.mount)],
        env={**p.env, **QUICK}, stdout=open(p.home / "log", "ab"), stderr=subprocess.STDOUT)
    until(lambda: p.ask({"cmd": "status"}).get("ok") if p.sock.exists() else False, f"{p.name} starts", 30)


def pair(a, b, admin=False):
    """B shows a code, and A types it; with `admin`, B joins as an admin."""
    shower = subprocess.Popen([BIN, "pair"], env=b.env, stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
                              text=True)
    code = at = None
    while code is None or at is None:
        line = shower.stdout.readline()
        if not line:
            raise SystemExit("pair ended early")
        line = line.strip()
        if line.startswith("cardinal2 pair "):
            code = line.removeprefix("cardinal2 pair ").split()[0]
        m = re.search(r"--at \S*:(\d+)", line)
        if m:
            at = f"127.0.0.1:{m.group(1)}"
    a.cli("pair", code, "--at", at, *(["--admin"] if admin else []))
    shower.wait(60)


def state_of(p, _name):
    """The state of the other device, which is called after this computer."""
    hs = (p.ask({"cmd": "status"}).get("copies") or {}).get("holders") or []
    return next((h.get("state") for h in hs if not h.get("this")), None)


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    root = Path(tempfile.mkdtemp(prefix="cc", dir=scene.TMP))
    people, xvfb, client = [], None, None
    try:
        alpha = person(root, "Alpha", CARDINAL2_TEST_BLOB_DELAY_MS="3000")
        people.append(alpha)
        alpha.cli("init", "--yes", "--name", "alpha")
        until(lambda: alpha.ask({"cmd": "status"}).get("mounted"), "alpha mounts")
        (alpha.mount / "photo.bin").write_bytes(content(2 << 20, 1))
        alpha.cli("flush")
        until(lambda: (alpha.ask({"cmd": "status"}).get("copies") or {}).get("count") == 1,
              "alpha counts itself", 30)

        xvfb = subprocess.Popen(["Xvfb", drive.DISPLAY, "-screen", "0", "1120x720x24", "-nolisten", "tcp"],
                                stderr=subprocess.DEVNULL)
        time.sleep(0.6)
        env = {**os.environ, "DISPLAY": drive.DISPLAY, "GDK_BACKEND": "x11", "GSK_RENDERER": "cairo",
               "CARDINAL2_SOCKET": str(alpha.sock), "NO_AT_BRIDGE": "1",
               "XDG_DATA_HOME": str(root / "data"), "XDG_CACHE_HOME": str(root / "cache"),
               "CARDINAL_UI_ALWAYS_ACTIVE": "1", "CARDINAL_UI_OPEN": "devices",
               "CARDINAL_UI_PLACES": str(root / "places.json")}
        env.pop("WAYLAND_DISPLAY", None)
        client = subprocess.Popen([CLIENT], env=env, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        time.sleep(2)
        win = xdo("search", "--name", "^Cardinal Contact$").split()
        if win:
            xdo("windowfocus", win[0])
        shot(OUT / "copies-1-alone.png")
        # How this device keeps its secrets, and whether the disk they are
        # on is encrypted, which a window tells its person (D147): as the
        # service says it here, the disk not encrypted or not known to be.
        disk = (alpha.ask({"cmd": "status"}).get("secrets") or {}).get("disk")
        screen = Win(drive.DISPLAY, root / "places.json", xdo, OUT)
        secrets = lambda: [x for x in guardians.lines(screen, "Cardinal Contact")
                           if x.startswith("Cardinal Contact keeps this device's secrets in files")
                           or x.startswith("This device's secrets are kept safe by")]
        check("This device says how its secrets are kept",
              guardians.until_true(lambda: len(secrets()) == 1, 20))
        told = {"not encrypted": "The disk they are on is not encrypted: encrypting it protects them.",
                "encrypted": "The disk they are on is encrypted."}
        said = (secrets() or [""])[0]
        check(f"and that the disk they are on is {disk or 'not known to be encrypted'}",
              said.endswith(told.get(disk, "encrypting it protects them.")) or said.startswith("This device"))

        beta = person(root, "Beta")
        people.append(beta)
        pair(alpha, beta)
        seen = []

        def note():
            st = state_of(alpha, "beta")
            if not seen or seen[-1] != st:
                seen.append(st)
                hs = (alpha.ask({"cmd": "status"}).get("copies") or {}).get("holders") or []
                print("beta:", st, [(h.get("name"), h.get("state")) for h in hs], flush=True)
            return st
        until(lambda: note() == "copying", "alpha finds beta still copying", 60)
        check("a device that has never passed a check is still copying", True)
        time.sleep(6)
        shot(OUT / "copies-2-still-copying.png")
        until(lambda: state_of(alpha, "beta") == "passed", "alpha counts beta", 90)
        check("and is counted once it passes", True)
        time.sleep(6)
        shot(OUT / "copies-3-counted.png")

        # Beta loses its disk: it passed before, so it is missing pieces.
        beta.stop()
        shutil.rmtree(beta.home / "blobs")
        start(beta)
        until(lambda: state_of(alpha, "beta") == "missing", "alpha finds pieces missing on beta", 60)
        check("a device that passed and now does not is missing pieces", True)
        time.sleep(6)
        shot(OUT / "copies-4-missing-pieces.png")
        check("the window stays up", client.poll() is None)
    finally:
        if client:
            client.terminate()
            try:
                client.wait(5)
            except subprocess.TimeoutExpired:
                client.kill()
        if xvfb:
            xvfb.terminate()
        for p in people:
            p.stop()
        time.sleep(0.3)
        shutil.rmtree(root, ignore_errors=True)
    failed = [w for w, ok in results if not ok]
    print(f"{len(results) - len(failed)} passed, {len(failed)} failed")
    return 1 if failed or not results else 0


if __name__ == "__main__":
    sys.exit(main())
