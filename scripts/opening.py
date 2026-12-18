#!/usr/bin/env python3
"""How long a conversation takes to open in the window, from the click on
its row to the first of its messages painted, and to everything settled;
and that it stays under a generous limit. Same isolation as scene.py.

    scripts/opening.py            the drive's check: a conversation of 700
    OPENING_LONG=3000 scripts/opening.py
                                  measured: every run says where the time went

OPENING_KEEP names a directory to make the conversations in once, and use
them again from there. CARDINAL_CLIENT picks the window.
"""
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile
import threading
import time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
sys.argv = sys.argv[:1]
import history
import scene
from scene import Person, until

TOOLS = scene.HERE.parent / ".tools/root"
DISPLAY = scene.xdisplay(":89")
CLIENT = os.environ.get("CARDINAL_CLIENT", scene.CLIENT)
LONG = int(os.environ.get("OPENING_LONG") or 700)
SHORT = int(os.environ.get("OPENING_SHORT") or 150)
KEEP = os.environ.get("OPENING_KEEP")
# The most the first messages may take, in milliseconds, with a window and a
# service built for debugging on a busy machine: what is seen there takes an
# eighth of it.
LIMIT = float(os.environ.get("OPENING_LIMIT") or 500)

results = []


def check(what, ok):
    results.append((what, bool(ok)))
    print(("PASS  " if ok else "FAIL  ") + what, flush=True)


def xdo(*args):
    env = {**os.environ, "DISPLAY": DISPLAY, "LD_LIBRARY_PATH": str(TOOLS / "usr/lib/x86_64-linux-gnu")}
    return subprocess.run([str(TOOLS / "usr/bin/xdotool"), *map(str, args)], env=env,
                          capture_output=True, text=True, timeout=10).stdout.strip()


def ms():
    return time.monotonic() * 1e3


class Window:
    """The window, and what it says of when things happen (src/times.rs)."""

    VIEW = re.compile(r"^view below=(-?\d+) .* pinned=(\w+) above=(-?\d+)$")
    LINE = re.compile(r"^T ([\d.]+) ([\d.]+) (.*)$")

    def __init__(self, sock, data, **more):
        env = {**os.environ, "DISPLAY": DISPLAY, "GDK_BACKEND": "x11", "GSK_RENDERER": "cairo",
               "CARDINAL2_SOCKET": str(sock), "NO_AT_BRIDGE": "1", "XDG_DATA_HOME": str(data / "data"),
               "XDG_CACHE_HOME": str(data / "cache"), "CARDINAL_UI_ALWAYS_ACTIVE": "1",
               "CARDINAL_UI_TIMES": "1", "CARDINAL_UI_REPORT": "1", **more}
        env.pop("WAYLAND_DISPLAY", None)
        self.proc = subprocess.Popen([CLIENT], env=env, stdout=subprocess.DEVNULL,
                                     stderr=subprocess.PIPE, text=True, errors="replace")
        self.said = []  # (when it ended, how long it took, what)
        self.other = []
        self.view = None  # the last said of where the view is
        self.thread = threading.Thread(target=self.read, daemon=True)
        self.thread.start()

    def read(self):
        for line in self.proc.stderr:
            m = self.LINE.match(line)
            if m:
                self.said.append((float(m[1]), float(m[2]), m[3]))
            elif v := self.VIEW.match(line):
                self.view = {"below": int(v[1]), "pinned": v[2] == "true", "above": int(v[3])}
            else:
                self.other.append(line.rstrip())

    def settled(self, quiet=0.8, most=60):
        """Waits until nothing but the cursor's blinking has happened for
        `quiet` seconds."""
        end = time.time() + most
        while time.time() < end:
            real = [w for w, took, what in self.said[-400:]
                    if not what.startswith("frame") or took > 15]
            if real and ms() - real[-1] > quiet * 1e3:
                return
            time.sleep(0.05)
        print("  (it never settled)", flush=True)

    def since(self, t):
        return [x for x in list(self.said) if x[0] >= t]

    def stop(self):
        self.proc.terminate()
        try:
            self.proc.wait(5)
        except subprocess.TimeoutExpired:
            self.proc.kill()


def report(what, w, t):
    """Where the time from `t` went, as a dict of milliseconds."""
    all_ = w.since(t)
    out = {"what": what}
    drawn = [x for x in all_ if x[2].startswith("draw-chat")]
    if not drawn:
        out["first_paint"] = float("inf")
        return out
    first = drawn[0]
    painted = [x for x in all_ if x[2].startswith("frame") and x[0] > first[0]]
    out["drawn_at"] = first[0] - first[1] - t
    out["first_draw"] = first[1]
    out["first_paint"] = painted[0][0] - t if painted else float("inf")
    rows = [int(x[2].split()[1]) for x in all_ if x[2].startswith("rows") and x[0] <= out["first_paint"] + t]
    out["rows_first"] = sum(rows)
    real = [x for x in all_ if not x[2].startswith("frame") or x[1] > 15]
    out["settled"] = real[-1][0] - t
    asked = [x for x in all_ if x[2].startswith("asked")]
    before = [x for x in asked if x[0] <= first[0]]
    out["requests_first"] = len(before)
    out["asking_first"] = sum(x[1] for x in before)
    out["requests"] = len(asked)
    out["asking"] = sum(x[1] for x in asked)
    out["draw_chat"] = sum(x[1] for x in drawn)
    out["draw_people"] = sum(x[1] for x in all_ if x[2] == "draw-people")
    frames = [(x[1], float(re.search(r"layout=([\d.-]+)", x[2])[1])) for x in all_ if x[2].startswith("frame")]
    out["frames"] = sum(f[0] for f in frames)
    out["layout"] = sum(f[1] for f in frames)
    out["worst_frame"] = max((f[0] for f in frames), default=0)
    out["loads"] = sum(1 for x in all_ if x[2] == "load")
    by = {}
    for x in asked:
        n = x[2].split()[1]
        by.setdefault(n, []).append(x[1])
    out["by_request"] = {n: [round(y, 1) for y in v] for n, v in by.items()}
    return out


def show(r):
    print(f"-- {r['what']}", flush=True)
    for k, v in r.items():
        if k not in ("what", "by_request"):
            print(f"   {k:<15} {v:9.1f}" if isinstance(v, float) else f"   {k:<15} {v:>7}")
    for n, v in r.get("by_request", {}).items():
        print(f"      {n:<18} {v}")
    sys.stdout.flush()


def people(root):
    """Ana, and those she knows: Ben with a long conversation, Cy with a
    shorter one, Dee and Eli with a little."""
    ana, ben, cy, dee, eli = all_ = [Person(root, n) for n in ("Ana", "Ben", "Cy", "Dee", "Eli")]
    for p in all_:
        p.cli("init", "--yes", "--name", p.name)
        until(lambda: p.ask({"cmd": "status"}).get("mounted"), f"{p.name} mounts")
    for other in all_[1:]:
        code = ana.ask({"cmd": "invite", "address": f"127.0.0.1:{ana.port}", "name": "Ana"})["code"]
        other.cli("accept", code, "--name", "Ana")
        until(lambda: any(c["name"] == other.name for c in ana.ask({"cmd": "contacts"})["contacts"]), "met")
    for other, n, seed in ((dee, 10, 4), (eli, 20, 5), (cy, SHORT, 3), (ben, LONG, 2)):
        began = time.time()
        history.write(ana, other, n, seed, say=lambda s: print(f"  {other.name}: {s}", flush=True), most=1800)
        history.arrived(ana, other.name, n)
        history.arrived(other, "Ana", n)
        print(f"  {n} messages with {other.name} in {time.time() - began:.0f} s", flush=True)
    return all_


def again(root, person):
    """A person whose home is there already: the same port, started again."""
    ports = json.loads((root / "ports.json").read_text())
    p = object.__new__(Person)
    p.name, p.home = person, root / person
    p.mount, p.sock, p.port = p.home / "files", p.home / "s", ports[person]
    p.env = {**os.environ, "CARDINAL2_HOME": str(p.home), "CARDINAL2_SOCKET": str(p.sock), "HOME": str(p.home),
             "CARDINAL2_TEST_ROUTER_MAC": "none", "CARDINAL2_TEST_GATEWAY": "127.0.0.1:9",
             "CARDINAL2_TEST_MDNS_INTERFACE": "127.0.0.1", "ALL_PROXY": "http://127.0.0.1:9"}
    start(p)
    return p


def start(p):
    p.sock.unlink(missing_ok=True)
    p.proc = subprocess.Popen(
        [scene.BIN, "daemon", "--no-discovery", "--listen", f"127.0.0.1:{p.port}", "--mount", str(p.mount)],
        env=p.env, stdout=open(p.home / "log", "ab"), stderr=subprocess.STDOUT)
    until(p.sock.exists, f"{p.name} starts")


def reading(w, ben):
    """Scrolled back with the wheel: what is read stays in view as older
    messages come above it, and as new ones come below."""
    check("opened, it is at the newest message", w.view["below"] <= 2 and w.view["pinned"])
    xdo("mousemove", 700, 300)

    def up(n):
        for _ in range(n):
            xdo("click", 4)
            time.sleep(0.03)
        time.sleep(0.3)

    up(6)
    w.settled(quiet=0.4)
    was = dict(w.view)
    check("the wheel lets go of the newest message", was["below"] > 100 and not was["pinned"])
    ben.ask({"cmd": "say", "who": "Ana", "text": "And one more, while she reads further up."})
    time.sleep(1.5)
    w.settled()
    now = dict(w.view)
    check(f"a message arriving leaves what is read where it is ({was} {now})",
          abs(now["above"] - was["above"]) <= 2 and now["below"] > was["below"])
    # To the top of what there is, and the page before it comes.
    seen = w.said and len(w.said)
    end = time.time() + 60
    while time.time() < end and w.view["above"] > 0:
        up(5)
    below = w.view["below"]
    w.settled()
    asked = [x for x in w.said[seen:] if x[2].startswith("draw-chat")]
    until(lambda: any(int(x[2].split()[1]) > 120 for x in w.said[seen:] if x[2].startswith("draw-chat")),
          "the page before comes", 20)
    w.settled(quiet=1.5)
    now = dict(w.view)
    check(f"older messages come above, and what was read stays in view ({below} {now}, {len(asked)} draws)",
          now["above"] > 500 and abs(now["below"] - below) <= 40)


def main():
    made = KEEP and (Path(KEEP) / "ports.json").exists()
    root = Path(KEEP) if KEEP else Path(tempfile.mkdtemp(prefix="co", dir=scene.TMP))
    root.mkdir(exist_ok=True)
    all_, xvfb, w = [], None, None
    try:
        if made:
            all_ = [again(root, n) for n in ("Ana", "Ben", "Cy", "Dee", "Eli")]
        else:
            all_ = people(root)
            (root / "ports.json").write_text(json.dumps({p.name: p.port for p in all_}))
        ana, ben = all_[0], all_[1]
        xvfb = subprocess.Popen(["Xvfb", DISPLAY, "-screen", "0", "1120x720x24", "-nolisten", "tcp"],
                                stderr=subprocess.DEVNULL)
        time.sleep(0.6)
        until(lambda: ana.ask({"cmd": "status"}).get("mounted"), "mounted")
        # Where the rows are, from a window of its own: saying so takes time.
        places = root / "places.json"
        places.unlink(missing_ok=True)
        data = Path(tempfile.mkdtemp(prefix="od", dir=scene.TMP))
        w = Window(ana.sock, data, CARDINAL_UI_PLACES=str(places))

        def rows():
            try:
                said = json.loads(places.read_text())
            except (OSError, ValueError):
                return None
            found = {p["words"]: (int(p["x"]), int(p["y"])) for p in said
                     if p.get("words") in ("Ben", "Cy", "Dee", "Eli") and p["x"] < 330}
            return found if len(found) == 4 else None

        until(rows, "the rows are shown")
        time.sleep(1)
        at = rows()
        w.stop()
        # The service fresh, so that the first opening is its first too.
        ana.stop()
        start(ana)
        until(lambda: ana.ask({"cmd": "status"}).get("mounted"), "mounted again")
        shutil.rmtree(data / "cache", ignore_errors=True)
        w = Window(ana.sock, data)
        until(lambda: any(x[2] == "draw-people" for x in w.said), "the window shows the chats")
        w.settled()
        found = xdo("search", "--name", "^Cardinal Contact$").split()
        if found:
            xdo("windowfocus", found[0])
        time.sleep(0.5)

        def opened(name, what):
            xdo("mousemove", at[name][0], at[name][1] + 3)
            time.sleep(0.4)
            xdo("mousemove", *at[name])
            time.sleep(0.4)
            t = ms()
            xdo("click", 1)
            # A window held up says nothing until it is free again.
            end = time.time() + 30
            while time.time() < end and report(what, w, t)["first_paint"] == float("inf"):
                time.sleep(0.2)
            w.settled()
            r = report(what, w, t)
            show(r)
            if os.environ.get("OPENING_RAW"):
                for x in w.since(t):
                    if not x[2].startswith("frame") or x[1] > 4:
                        print(f"      {x[0] - t:9.1f} {x[1]:8.1f} {x[2]}")
            return r

        def paint(r, what):
            check(f"{what} shows its messages within {LIMIT:.0f} ms ({r['first_paint']:.0f} ms)",
                  r["first_paint"] <= LIMIT)
            # Whatever the machine: a page of rows all at once is what took long.
            check(f"{what} draws few rows before they are painted ({r.get('rows_first')})", r.get("rows_first", 0) <= 40)

        rs = []
        r = opened("Ben", f"first opening, {LONG} messages, after the service started")
        paint(r, "a long conversation opened for the first time")
        rs.append(r)
        rs.append(opened("Cy", f"first opening, {SHORT} messages"))
        r = opened("Ben", f"second opening, {LONG} messages")
        paint(r, "a long conversation opened again")
        rs.append(r)
        r = opened("Cy", f"second opening, {SHORT} messages")
        paint(r, "switching to a shorter one")
        rs.append(r)
        opened("Ben", "back to the long one")
        w.settled(quiet=1.5)
        t = ms()
        ben.ask({"cmd": "say", "who": "Ana", "text": "One more, while it is open."})
        time.sleep(1.5)
        end = time.time() + 30
        while time.time() < end and report("", w, t)["first_paint"] == float("inf"):
            time.sleep(0.2)
        w.settled()
        r = report("a message arriving while it is open", w, t)
        show(r)
        rs.append(r)
        check(f"a message arriving has only itself and its neighbours drawn ({r.get('rows_first')})",
              r.get("rows_first", 0) <= 6)
        check(f"a message arriving is shown within {2 * LIMIT:.0f} ms ({r['first_paint']:.0f} ms)",
              r["first_paint"] <= 2 * LIMIT)
        if os.environ.get("OPENING_RAW"):
            Path(os.environ["OPENING_RAW"]).write_text("".join(f"{a:.1f} {b:.1f} {c}\n" for a, b, c in w.said))
        reading(w, ben)
        if os.environ.get("OPENING_OUT"):
            Path(os.environ["OPENING_OUT"]).write_text(json.dumps(rs, indent=1))
        bad = [l for l in w.other if "CRITICAL" in l or "panicked" in l]
        check(f"nothing is wrong in the window's log ({len(bad)})", not bad)
        for l in bad[:5]:
            print("   ", l)
    finally:
        if w:
            w.stop()
        for p in all_:
            p.stop()
        if xvfb:
            xvfb.terminate()
        time.sleep(0.3)
        if not KEEP:
            shutil.rmtree(root, ignore_errors=True)
    passed = sum(ok for _, ok in results)
    print(f"{passed} passed, {len(results) - passed} failed")
    return 0 if passed == len(results) else 1


if __name__ == "__main__":
    sys.exit(main())
