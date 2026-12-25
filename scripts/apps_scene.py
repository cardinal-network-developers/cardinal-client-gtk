"""For the drives of Apps (scripts/apps*.py): this window for any of the
people of node/crates/look/scripts/people.py, on a display of its own.
Nothing here touches anybody's own Cardinal.

What a screen reader sees is what these drives use: a thing is found by its
role and its name (AT-SPI), and then clicked and typed at with real events
(xdotool). So a drive that passes has found names and roles as well.

CARDINAL_GTK is this window, DISPLAY_NO the display (171), OUT where pictures go.
"""
import json
import os
import shutil
import subprocess
import sys
import tempfile
import time
from pathlib import Path

HERE = Path(__file__).resolve().parents[1]
LIB = Path(os.environ.get("CARDINAL_NODE", HERE.parent / "node")) / "crates/look"
sys.path.insert(0, str(LIB / "scripts"))
from people import Person, meet, until  # noqa: E402

CONTACT = os.environ.get("CARDINAL_GTK", str(HERE / "target/release/cardinal2-gtk"))
DISPLAY = ":" + os.environ.get("DISPLAY_NO", "171")
OUT = Path(os.environ.get("OUT", HERE / "shots"))
SIZES = {"phone": (390, 800), "small": (360, 640), "laptop": (1180, 800), "narrow": (360, 640)}


def own_bus():
    """Runs this script again on a session bus of its own, with the
    accessibility bus on it, unless it is on one already."""
    if os.environ.get("LOOK_BUS") != "1":
        env = {k: v for k, v in os.environ.items() if k not in ("WAYLAND_DISPLAY", "DBUS_SESSION_BUS_ADDRESS")}
        env.update(LOOK_BUS="1", DISPLAY=DISPLAY)
        os.execvpe("dbus-run-session", ["dbus-run-session", "--", *sys.orig_argv], env)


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
    def __init__(self, screen, person, size="phone", at=(0, 0), text=1.0, still=False, args=(), dark=False, beside=False):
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
        if beside:
            # or it would be the one that is open on this bus, which is somebody else's
            env.pop("CARDINAL_UI_UNIQUE")
        env["CARDINAL_UI_OPENED"] = str(person.home / "opened")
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
            xdo("mousemove", x if role == "list item" else self.at[0] + self.size[0] // 2, self.at[1] + 300, "click", 5 if y > foot else 4)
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

    def pick_file(self, path):
        """A path, in the file dialog that was just asked for."""
        self.find("Choose a picture or file", secs=20)
        time.sleep(1)
        # a window of its own, and nobody here to put it in front
        ids = xdo("search", "--onlyvisible", "--pid", self.proc.pid).split()
        xdo("windowfocus", "--sync", next(i for i in reversed(ids) if i != self.id))
        # its field for a path, as by hand
        xdo("key", "slash")
        time.sleep(0.3)
        xdo("key", "ctrl+a")
        xdo("type", "--delay", 12, str(path))
        time.sleep(0.5)
        # and not what it would have it be
        xdo("key", "shift+End", "Delete")
        time.sleep(0.3)
        xdo("key", "Return")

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
