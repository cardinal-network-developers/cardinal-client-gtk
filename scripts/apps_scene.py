"""For the drives of Apps (scripts/apps*.py): people with a service each, on
loopback, each with a home of its own; applications' spaces they share; and
this window for any of them, on a display of its own. Nothing here touches
anybody's own Cardinal.

What a screen reader sees is what these drives use: a thing is found by its
role and its name (AT-SPI), and then clicked and typed at with real events
(xdotool). So a drive that passes has found names and roles as well.

CARDINAL2_BIN is the service's program, CARDINAL_GTK this window, DISPLAY_NO the
display (171), PORTS a block such as 16000-17499, OUT where pictures go.
"""
import json
import os
import shutil
import socket
import subprocess
import sys
import tempfile
import time
from pathlib import Path

HERE = Path(__file__).resolve().parents[1]
# the library: the looks, the applications and what is in the pictures
LIB = Path(os.environ.get("LOOK_LIB", HERE.parent / "node/crates/look"))
BIN = os.environ.get("CARDINAL2_BIN", str(HERE.parent / "node/target/release/cardinal2"))
CONTACT = os.environ.get("CARDINAL_GTK", str(HERE / "target/release/cardinal2-gtk"))
DISPLAY = ":" + os.environ.get("DISPLAY_NO", "171")
# the pictures in the recipes, which are not this repository's to give
PHOTOS = Path(os.environ.get("LOOK_PHOTOS", HERE.parent / "looks/photos"))
OUT = Path(os.environ.get("OUT", HERE / "shots"))
SIZES = {"phone": (390, 800), "small": (360, 640), "laptop": (1180, 800), "narrow": (360, 640)}


def own_bus():
    """Runs this script again on a session bus of its own, with the
    accessibility bus on it, unless it is on one already."""
    if os.environ.get("LOOK_BUS") != "1":
        env = {k: v for k, v in os.environ.items() if k not in ("WAYLAND_DISPLAY", "DBUS_SESSION_BUS_ADDRESS")}
        env.update(LOOK_BUS="1", DISPLAY=DISPLAY)
        os.execvpe("dbus-run-session", ["dbus-run-session", "--", *sys.orig_argv], env)


# ---- The base encoding, and the application interface ----

def encode(v, out=None):
    out = bytearray() if out is None else out

    def varint(n):
        while n > 0x7F:
            out.append(n & 0x7F | 0x80)
            n >>= 7
        out.append(n)
    if isinstance(v, int):
        varint((v << 3) if v >= 0 else (-1 - v) << 3 | 1)
    elif isinstance(v, bytes):
        varint(len(v) << 3 | 2)
        out += v
    elif isinstance(v, str):
        varint(len(v.encode()) << 3 | 3)
        out += v.encode()
    elif isinstance(v, list):
        varint(len(v) << 3 | 4)
        for x in v:
            encode(x, out)
    else:
        varint(len(v) << 3 | 5)
        for k in sorted(v):
            varint(k)
            encode(v[k], out)
    return bytes(out)


def decode(b):
    at = 0

    def varint():
        nonlocal at
        n = shift = 0
        while True:
            c = b[at]
            at += 1
            n |= (c & 0x7F) << shift
            shift += 7
            if c < 0x80:
                return n

    def value():
        nonlocal at
        h = varint()
        t, n = h & 7, h >> 3
        if t < 2:
            return n if t == 0 else -1 - n
        if t < 4:
            at += n
            got = bytes(b[at - n:at])
            return got if t == 2 else got.decode()
        return [value() for _ in range(n)] if t == 4 else {varint(): value() for _ in range(n)}
    return value()


TYPES = ["text", "integer", "boolean", "bytes", "time", "node", "member", "file", "record"]


def document(app):
    """apps/<app>.json as the program encodes it."""
    d = json.loads((LIB / f"apps/{app}.json").read_text())
    kinds = [{1: k["kind"], 2: k["name"], 3: k["within"],
              5: [{1: f["key"], 2: f["name"], 3: TYPES.index(f["type"]) + 1} for f in k["fields"]]} for k in d["kinds"]]
    return d, encode({0: 14, 1: d["name"], 2: d["sentence"], 4: {1: 1, 2: 1}, 5: kinds, 6: d["words"]})


class Program:
    """A program of the scripts' own at a service: it starts the spaces."""

    def __init__(self, person, app):
        self.doc, doc = document(app)
        self.s = socket.socket(socket.AF_UNIX, socket.SOCK_SEQPACKET)
        self.s.settimeout(60)
        self.s.setsockopt(socket.SOL_SOCKET, socket.SO_SNDBUF, 512 * 1024)
        self.s.connect(str(person.home / "s-apps"))
        said = self.ask({0: 1, 1: "Seed", 2: [doc]})
        self.app = said[4][0]
        if self.app not in said.get(8, []):
            # asked of the person once, and new spaces of it ask nothing then
            self.send({0: 3, 2: True, 3: self.app})
            person.answer()
            r = self.recv()
            assert r.get(3), r
        self.kinds = {k["name"]: k for k in self.doc["kinds"]}

    def send(self, r):
        self.s.send(encode(r))

    def recv(self):
        r = decode(self.s.recv(256 * 1024 + 1))
        assert r[0] == 0, r
        return r

    def ask(self, r):
        self.send(r)
        return self.recv()

    def pages(self, r, after, more):
        out, at = [], 0
        while True:
            got = self.ask({**r, after: at, after + 1: 200})
            out += got.get(2, [])
            if not got.get(more):
                return out
            at = got[more + 1]

    def make(self, space, kind, within=b"\0" * 16, **fields):
        """A `create` of a kind, its fields by their names."""
        k = self.kinds[kind]
        keys = {f["name"]: f["key"] for f in k["fields"]}
        return {0: 32, 1: k["kind"], 2: within, 3: "", 4: {keys[n]: v for n, v in fields.items() if v not in (None, "")}}

    def write(self, space, ops):
        return self.ask({0: 8, 1: space, 2: ops}).get(2, [])

    def things(self, space, kind):
        """Things of a kind as dicts by their fields' names, with `id`."""
        k = self.kinds[kind]
        names = {f["key"]: f["name"] for f in k["fields"]}
        out = []
        for n in self.pages({0: 7, 1: space, 3: k["kind"]}, 5, 4):
            out.append({"id": n[1], "made": n.get(9), **{names[f[1]]: f.get(2, f.get(3)) for f in n.get(5, [])}})
        return out

    def members(self, space):
        return {m.get(2) or m.get(6): m[1] for m in self.pages({0: 6, 1: space}, 2, 3)}


# ---- People ----

_ports = None


def port():
    global _ports
    lo, hi = map(int, os.environ.get("PORTS", "16000-17499").split("-"))
    _ports = lo + os.getpid() * 37 % (hi - lo) if _ports is None else _ports + 1
    while True:
        try:
            for kind in (socket.SOCK_STREAM, socket.SOCK_DGRAM):
                with socket.socket(socket.AF_INET, kind) as s:
                    s.bind(("127.0.0.1", _ports))
            return _ports
        except OSError:
            _ports = _ports + 1 if _ports < hi else lo


def until(f, what, secs=40):
    end = time.time() + secs
    while time.time() < end:
        got = f()
        if got:
            return got
        time.sleep(0.03)
    raise SystemExit(f"timed out: {what}")


class Person:
    def __init__(self, root, name):
        self.name, self.home, self.port = name, Path(root) / name, port()
        self.home.mkdir()
        self.env = {**os.environ, "CARDINAL2_HOME": str(self.home), "CARDINAL2_SOCKET": str(self.home / "s"), "HOME": str(self.home),
                    "CARDINAL2_TEST_ROUTER_MAC": "none", "CARDINAL2_TEST_GATEWAY": "127.0.0.1:9",
                    "CARDINAL2_TEST_MDNS_INTERFACE": "127.0.0.1", "ALL_PROXY": "http://127.0.0.1:9"}
        self.log = open(self.home / "log", "wb")
        self.serve()
        self.cli("init", "--yes", "--name", name)

    def serve(self):
        self.proc = subprocess.Popen([BIN, "daemon", "--no-discovery", "--no-mount", "--listen", f"127.0.0.1:{self.port}"],
                                     env=self.env, stdout=self.log, stderr=self.log)
        until((self.home / "s-apps").exists, f"{self.name}'s service starts")

    def cli(self, *args):
        r = subprocess.run([BIN, *map(str, args)], env=self.env, capture_output=True, text=True, timeout=40)
        if r.returncode:
            raise SystemExit(f"{self.name} {args}: {r.stdout}{r.stderr}")
        return r.stdout

    def answer(self, *args):
        """Says yes to the one question that waits, as in Cardinal's window."""
        q = until(lambda: next((l for l in self.cli("approve").splitlines() if l[:1].isdigit()), None), f"a question for {self.name}")
        self.cli("approve", q.split(".")[0], *args)
        return q

    def stop(self):
        self.proc.terminate()
        try:
            self.proc.wait(10)
        except subprocess.TimeoutExpired:
            self.proc.kill()


def meet(a, b):
    code = a.cli("invite", "--address", f"127.0.0.1:{a.port}", "--name", a.name).strip()
    b.cli("accept", code, "--name", a.name)
    until(lambda: b.name.lower() in a.cli("contacts").lower(), f"{a.name} lists {b.name}")


def share(a, others, app, data, look=None, take=True):
    """A space of `a`'s with what is in data/<data>.json, shared with others,
    who take it, or are only offered it. Answers the program and the space's
    handle there."""
    d = json.loads((LIB / f"data/{data}.json").read_text()) if isinstance(data, str) else data
    p = Program(a, app)
    space = p.ask({0: 4, 1: p.app, 2: d["name"]})[2]
    for o in others:
        p.send({0: 11, 1: space})
        a.answer("--with", o.name, "--role", "writer")
        p.recv()
        until(lambda: d["name"] in o.cli("apps", "offers"), f"{o.name} is offered it")
        if take:
            o.cli("apps", "join", d["name"])
    who = p.members(space)
    me = next(iter(who.values()))
    if look:
        p.write(space, [p.make(space, "look", look=(LIB / f"looks/{look}.json").read_text())])
    files = {}
    for n in d["nodes"]:
        fill(p, space, n, who, me, files)
    return p, space


def fill(p, space, n, who, me, files, within=b"\0" * 16):
    kinds = {f["name"]: f["type"] for f in p.kinds[n["kind"]]["fields"]}
    fields = {}
    for name, ty in kinds.items():
        v = n.get(name)
        if ty == "member":
            v = who.get(v, me) if v else None
        if ty == "file" and v:
            if v not in files:
                files[v] = p.ask({0: 9, 1: space, 2: str(PHOTOS / v)})[2]
            v = files[v]
        fields[name] = v
    time.sleep(0.002)  # so that they are in this order by when they were made
    made = p.write(space, [p.make(space, n["kind"], within, **fields)])[0]
    for x in n.get("in", []):
        fill(p, space, x, who, me, files, made)


# ---- The window ----

def xdo(*args):
    return subprocess.run(["xdotool", *map(str, args)], env={**os.environ, "DISPLAY": DISPLAY}, capture_output=True, text=True, timeout=20).stdout.strip()


class Screen:
    def __init__(self, w=2400, h=1000):
        self.proc = subprocess.Popen(["Xvfb", DISPLAY, "-screen", "0", f"{w}x{h}x24", "-nolisten", "tcp"], stderr=subprocess.DEVNULL)
        until(lambda: Path(f"/tmp/.X11-unix/X{DISPLAY[1:]}").exists(), "the display")
        import gi
        gi.require_version("Atspi", "2.0")
        from gi.repository import Atspi
        self.atspi = Atspi

    def stop(self):
        self.proc.terminate()
        self.proc.wait(10)


class Window:
    def __init__(self, screen, person, size="phone", at=(0, 0), text=1.0, still=False, args=(), dark=False):
        self.screen, self.person, self.at = screen, person, at
        self.size = SIZES.get(size, size)
        conf = person.home / "config/gtk-4.0"
        conf.mkdir(parents=True, exist_ok=True)
        (conf / "settings.ini").write_text(f"[Settings]\ngtk-enable-animations={0 if still else 1}\n")
        env = {**person.env, "DISPLAY": DISPLAY, "GDK_BACKEND": "x11", "GSK_RENDERER": os.environ.get("GSK_RENDERER", "cairo"), "XDG_CONFIG_HOME": str(person.home / "config"), "XDG_DATA_HOME": str(person.home / "data"),
               "XDG_RUNTIME_DIR": str(person.home), "CARDINAL2_APP_SOCKET": str(person.home / "s-apps"), "GTK_A11Y": "atspi", "ADW_DISABLE_PORTAL": "1", "GTK_USE_PORTAL": "0", "GDK_DEBUG": "no-portals",
               # a file dialog that looks at this disk, and does not go looking for others on the network
               "GIO_USE_VFS": "local", "GIO_USE_VOLUME_MONITOR": "unix"}
        # started again, as from an icon, it is the one there is; and its notes
        # pass though it is never in front
        env.update(CARDINAL_UI_UNIQUE="1", CARDINAL_UI_SIZE=f"{self.size[0]}x{self.size[1]}", CARDINAL_UI_ALWAYS_ACTIVE="1",
                   CARDINAL_UI_DARK="1" if dark else "0")
        env.pop("CARDINAL2_BIN", None)
        self.env = env
        cmd = [CONTACT, *args]
        subprocess.run(["xrdb", "-merge", "-"], input=f"Xft.dpi: {96 * text:.0f}\n", text=True, env={**os.environ, "DISPLAY": DISPLAY}, timeout=10)
        self.began = time.time()
        self.err = open(person.home / "window.log", "ab")
        self.proc = subprocess.Popen(cmd, env=env, stdout=self.err, stderr=self.err)
        self.id = until(lambda: (xdo("search", "--onlyvisible", "--pid", self.proc.pid).split() or [None])[-1], "the window")
        xdo("windowsize", self.id, *self.size)
        xdo("windowmove", self.id, *at)
        xdo("windowfocus", self.id)

    # what a screen reader sees
    def app(self):
        A = self.screen.atspi
        d = A.get_desktop(0)
        for i in range(d.get_child_count()):
            try:
                a = d.get_child_at_index(i)
                if a and a.get_process_id() == self.proc.pid:
                    return a
            except Exception:
                pass
        return None

    def all(self):
        """Everything shown with a role and a name: (role, name, box, itself), in order."""
        A, out = self.screen.atspi, []

        def go(n, deep):
            try:
                n.clear_cache_single()
                s = n.get_state_set()
                if deep > 1 and not s.contains(A.StateType.SHOWING):
                    return
                role, name = n.get_role_name().replace("push button", "button"), n.get_name() or ""
                r = n.get_component_iface() and n.get_extents(A.CoordType.WINDOW)
                out.append((role, name, r and (r.x, r.y, r.width, r.height), n))
                for i in range(n.get_child_count()):
                    c = n.get_child_at_index(i)
                    if c:
                        go(c, deep + 1)
            except Exception:
                pass
        a = self.app()
        if a:
            go(a, 0)
        return out

    def first(self, is_it):
        """The first for which `is_it(role, name)`, without walking all of a long list."""
        A = self.screen.atspi

        def go(n):
            try:
                n.clear_cache_single()
                role, name = n.get_role_name().replace("push button", "button"), n.get_name() or ""
                if is_it(role, name):
                    r = n.get_extents(A.CoordType.WINDOW)
                    return role, name, (r.x, r.y, r.width, r.height), n
                return next((got for i in range(n.get_child_count()) if (c := n.get_child_at_index(i)) and (got := go(c))), None)
            except Exception:
                return None
        a = self.app()
        return a and go(a)

    def find(self, name, role=None, nth=0, secs=15, all=True):
        if not all:
            return until(lambda: self.first(lambda r, n: n == name and role in (None, r)), f"{role} called {name!r} in {self.person.name}'s window", secs)

        def look():
            got = [x for x in self.all() if x[1] == name and (role is None or x[0] == role) and x[2] and x[2][2] > 0]
            return got[nth] if len(got) > nth else None
        return until(look, f"{role or 'something'} called {name!r} in {self.person.name}'s window; there is {[x[:2] for x in self.all() if x[1]][:60]}", secs)

    def has(self, name, role=None):
        return any(x[1] == name and (role is None or x[0] == role) for x in self.all())

    def middle(self, found):
        x, y, w, h = found[2]
        return self.at[0] + x + w // 2, self.at[1] + y + h // 2

    def seen(self, name, role=None, nth=0):
        """Where it is, once the page has been turned to it with the wheel."""
        for _ in range(30):
            x, y = self.middle(self.find(name, role, nth))
            top, foot = self.at[1] + 48, self.at[1] + self.size[1] - 84
            on_bar = role in ("button", "toggle button", "entry") and y < top
            if top <= y <= foot or on_bar or x > self.at[0] + self.size[0] - 80 and y > foot:
                break
            xdo("mousemove", self.at[0] + self.size[0] // 2, self.at[1] + 300, "click", 5 if y > foot else 4)
            time.sleep(0.25)
        return x, y

    def tap(self, name, role=None, nth=0, button=1):
        self.click(*self.seen(name, role, nth), button)

    def choose(self, item):
        """An item of the menu that is open, by the keyboard."""
        it = self.find(item, "menu item")[3]
        for _ in range(16):
            if it.get_state_set().contains(self.screen.atspi.StateType.FOCUSED):
                return xdo("key", "Return")
            xdo("key", "Down")
            time.sleep(0.1)
            it.clear_cache_single()
        raise SystemExit(f"the keyboard never comes to {item!r}")

    def sheet(self, thing, title="What", role="label"):
        """The sheet of a thing, by a tap on its name."""
        self.tap(thing, role)
        self.find("Delete", "button")
        return self.find(title, "text")

    def no_sheet(self):
        until(lambda: not self.has("Delete", "button") and not self.has("Add", "button"), "the sheet is gone")

    def pick(self, look):
        """Another look, from the menu."""
        self.tap("More", "toggle button")
        self.choose(look)

    def worn(self):
        """The look the menu has a mark at."""
        A = self.screen.atspi
        self.tap("More", "toggle button")
        self.find("Look")
        time.sleep(0.3)
        it = [x[1] for x in self.all() if x[0] == "menu item" and x[3].get_state_set().contains(A.StateType.CHECKED)]
        self.key("Escape")
        until(lambda: not any(x[0] == "menu item" for x in self.all()), "the menu is gone")
        return it[0] if it else None

    def click(self, x, y, button=1):
        xdo("windowfocus", self.id)
        xdo("mousemove", x, y, "click", button)

    def key(self, *names):
        xdo("windowfocus", self.id)
        xdo("key", *names)

    def focused(self):
        A = self.screen.atspi
        xdo("windowfocus", "--sync", self.id)
        time.sleep(0.05)
        return next((x[:2] for x in reversed(self.all()) if x[3].get_state_set().contains(A.StateType.FOCUSED)), None)

    def tab_to(self, role, name):
        """Goes there as somebody without a mouse does."""
        for _ in range(90):
            if self.focused() == (role, name):
                return
            self.key("Tab")
            time.sleep(0.03)
        raise SystemExit(f"Tab never comes to the {role} {name!r}")

    def type(self, text):
        xdo("windowfocus", self.id)
        xdo("type", "--delay", 12, text)

    def shot(self, name):
        OUT.mkdir(parents=True, exist_ok=True)
        (x, y), (w, h) = self.at, self.size
        subprocess.run(["import", "-display", DISPLAY, "-window", "root", "-crop", f"{w}x{h}+{x}+{y}", "+repage", str(OUT / f"{name}.png")], timeout=30, check=True)

    def close(self):
        self.proc.terminate()
        try:
            self.proc.wait(10)
        except subprocess.TimeoutExpired:
            self.proc.kill()


class Scene:
    """`with Scene("Ana", "Ben") as s:` two people who know each other."""

    def __init__(self, *names):
        self.names = names

    def __enter__(self):
        own_bus()
        self.root = tempfile.mkdtemp(prefix="lk", dir=os.environ.get("LOOK_TMP", "/tmp"))
        self.people, self.windows, self.screen = [], [], None
        try:
            self.people = [Person(self.root, n) for n in self.names]
            for o in self.people[1:]:
                meet(self.people[0], o)
            self.screen = Screen()
        except BaseException:
            self.__exit__()
            raise
        return self

    def window(self, *args, **kw):
        w = Window(self.screen, *args, **kw)
        self.windows.append(w)
        return w

    def __exit__(self, *_):
        for w in self.windows:
            w.close()
        for p in self.people:
            p.stop()
        if self.screen:
            self.screen.stop()
        if os.environ.get("KEEP"):
            print("kept", self.root)
        else:
            shutil.rmtree(self.root, ignore_errors=True)
