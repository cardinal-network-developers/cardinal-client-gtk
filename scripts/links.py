#!/usr/bin/env python3
"""`cardinal:` links (clients.md: a link fills in the field, and connects
nobody by itself), given to the window as this computer's desktop gives
them, with `gio open`:

- the first start writes the window's desktop entry with the line that says
  it opens these links, and has the desktop read it; Cardinal 0.1's own
  entry stays as it is, and nothing is chosen for the person
  (`mimeapps.list`);
- a link opened with the window running, closed, and with none running, is
  in the field of Use an invitation and connects nobody; Connect then does;
- one from Cardinal 0.1 (CARDINAL_0_1_BIN, 0.1.31 or earlier), whose device is
  on, is told in the service's words (D313), and nobody is added;
- one sent in a conversation is a card which this window opens itself;
- on a device with no owner yet it waits in the field until it has one;
- an entry this window wrote before it opened links is brought up to date,
  with what the person changed in it kept; one whose command they changed
  stays as it is; and where another program opens these links, the window
  does not say that it does.

Everything of the desktop's is under a temporary directory: HOME and every
XDG directory of a person's own. Same isolation as scene.py besides.

    CARDINAL_0_1_BIN=... scripts/links.py [shots-directory]
"""
import os
import re
import shutil
import socket
import subprocess
import sys
import tempfile
import time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
out_arg = sys.argv[1] if len(sys.argv) > 1 else None
sys.argv = sys.argv[:1]
import guardians
import program
import scene
from guardians import until_true
from scene import CLIENT, Person, until
from words import Win

TOOLS = scene.HERE.parent / ".tools/root"
OUT = Path(out_arg or scene.HERE / "shots")
DISPLAY = scene.xdisplay(":72")
MAIN = "Cardinal Contact"
V0_1_BIN = os.environ.get("CARDINAL_0_1_BIN")
FROM_0_1 = "That is from Cardinal 0.1. Both devices need Cardinal Contact."
INTRO = "There are no usernames here. You meet by passing an invitation."
APP = ("network.cardinal.Client2", "/network/cardinal/Client2")
ENTRY = "network.cardinal.Client2.desktop"
SCHEME = "x-scheme-handler/cardinal"
CLAIM = f"MimeType={SCHEME};"
# As the 0.1 window writes its own.
OF_0_1 = ("[Desktop Entry]\nType=Application\nName=Cardinal\nComment=Messages, calls and files with the people "
          "you know\nExec=/bin/false\nIcon=mail-send-receive\nTerminal=false\n"
          "Categories=Network;InstantMessaging;\nStartupNotify=true\n")
W = None
results = []


def check(what, ok):
    results.append((what, bool(ok)))
    print(("PASS  " if ok else "FAIL  ") + what, flush=True)


def xdo(*args):
    env = {**os.environ, "DISPLAY": DISPLAY, "LD_LIBRARY_PATH": str(TOOLS / "usr/lib/x86_64-linux-gnu")}
    r = subprocess.run([str(TOOLS / "usr/bin/xdotool"), *map(str, args)], env=env,
                       capture_output=True, text=True, timeout=10)
    return r.stdout.strip()


def tap(words, window=MAIN, secs=20):
    guardians.tap(W, words, window, secs=secs)


def lines():
    return guardians.lines(W, MAIN)


def says(line, secs=15):
    return until_true(lambda: any(line in l for l in lines()), secs)


def shot(name):
    time.sleep(0.6)
    W.shot(name)


class Desk:
    """A login of its own: its HOME and XDG directories, and the window on
    `sock`'s service, the one of this drive's bus."""

    def __init__(self, root, name, sock):
        self.home = root / name
        self.apps = self.home / "data" / "applications"
        self.apps.mkdir(parents=True)
        (self.home / "config").mkdir()
        self.entry = self.apps / ENTRY
        self.log = self.home / "window.log"
        self.env = {**os.environ, "DISPLAY": DISPLAY, "GDK_BACKEND": "x11", "GSK_RENDERER": "cairo",
                    "HOME": str(self.home), "XDG_DATA_HOME": str(self.home / "data"),
                    "XDG_CACHE_HOME": str(self.home / "cache"), "XDG_CONFIG_HOME": str(self.home / "config"),
                    "XDG_STATE_HOME": str(self.home / "state"),
                    "CARDINAL2_SOCKET": str(sock), "CARDINAL_UI_UNIQUE": "1", "NO_AT_BRIDGE": "1",
                    "CARDINAL_UI_ALWAYS_ACTIVE": "1", "CARDINAL_UI_PLACES": str(W.places)}
        for v in ("WAYLAND_DISPLAY", "XDG_CURRENT_DESKTOP", "GTK_USE_PORTAL"):
            self.env.pop(v, None)

    def run(self, *args):
        r = subprocess.run(list(args), env=self.env, capture_output=True, text=True, timeout=30)
        return r.stdout + r.stderr

    def start(self):
        W.places.unlink(missing_ok=True)
        with open(self.log, "ab") as log:
            p = subprocess.Popen([CLIENT], env=self.env, stdout=log, stderr=log)
        until(lambda: guardians.shown(W, MAIN) or p.poll() is not None, "the window opens", 30)
        time.sleep(1)
        return p

    def open(self, link):
        """As a browser, a letter or a file manager does. A window started by
        it goes on writing where it did: a file."""
        with open(self.log, "ab") as log:
            r = subprocess.run(["gio", "open", link], env=self.env, stdout=log, stderr=log, timeout=30)
        if r.returncode:
            print("  gio open:", self.log.read_text(errors="replace")[-300:], flush=True)

    def opens_with(self):
        """The entry the desktop opens these links with, or None."""
        said = self.run("gio", "mime", SCHEME)
        m = re.search(r"Default application for .*: (\S+)", said)
        return m and m.group(1)

    def running(self):
        """The process that is this login's window, or None."""
        said = self.run("gdbus", "call", "--session", "--dest", "org.freedesktop.DBus", "--object-path", "/",
                        "--method", "org.freedesktop.DBus.GetConnectionUnixProcessID", APP[0])
        m = re.search(r"uint32 (\d+)", said)
        return m and int(m.group(1))

    def quit(self):
        self.run("gdbus", "call", "--session", "--dest", APP[0], "--object-path", APP[1],
                 "--method", "org.gtk.Actions.Activate", "quit", "[]", "{}")
        until(lambda: not self.running(), "the window ends", 15)


def fresh(root, name, init=True):
    p = Person(root, name)
    if init:
        p.cli("init", "--yes", "--name", name)
        until(lambda: p.ask({"cmd": "status"}).get("mounted"), f"{name} mounts", 60)
    return p


def invitation(p):
    return p.ask({"cmd": "invite", "address": f"127.0.0.1:{p.port}", "name": p.name})["code"]


def called(p):
    return sorted(c["name"] for c in p.ask({"cmd": "contacts"})["contacts"] or [])


def in_the_field():
    """Use an invitation is the page shown, with nothing said under it."""
    return says(INTRO) and not says("Connecting", 0.5) and not says("Connected", 0.5)


def of_0_1(root):
    """An invitation Cardinal 0.1 makes, in a home of its own, every one of
    0.1's settings named, so that it never runs on this computer's own
    service; and that service, which has to be on to say what it is."""
    home = root / "Yan"
    home.mkdir()
    env = {"PATH": "/usr/bin:/bin", "HOME": str(home), "CARDINAL_HOME": str(home / "data"),
           "CARDINAL_SOCKET": str(home / "s"), "CARDINAL_TEST_MDNS_INTERFACE": "127.0.0.1",
           "CARDINAL_TEST_ROUTER_MAC": "none", "CARDINAL_TEST_GATEWAY": "127.0.0.1:9",
           "ALL_PROXY": "http://127.0.0.1:9"}
    with socket.socket() as s:
        s.bind(("127.0.0.1", 0))
        port = s.getsockname()[1]
    with open(home / "log", "wb") as log:
        p = subprocess.Popen([V0_1_BIN, "daemon", "--no-discovery", "--no-mount", "--listen", f"127.0.0.1:{port}"],
                             env=env, stdout=log, stderr=log)
    try:
        until((home / "s").exists, "Cardinal 0.1 starts")

        def cli(*args):
            return subprocess.run([V0_1_BIN, *args], env=env, capture_output=True, text=True, timeout=60).stdout
        cli("init", "--yes", "--name", "Yan", "--device-name", "yan-laptop")
        return cli("invite", "--address", f"127.0.0.1:{port}").strip().splitlines()[-1].strip(), p
    except BaseException:
        p.terminate()
        raise


def opened(root, desk, ana, ben, cy, dot):
    """The entry of the first start, then links however the window is."""
    old = desk.apps / "network.cardinal.Client.desktop"
    old.write_text(OF_0_1)
    client = desk.start()
    entry = desk.entry.read_text()
    check("the first start writes an entry that says it opens cardinal: links", CLAIM in entry.splitlines())
    check("with the link after the program", f"Exec={CLIENT} %u" in entry.splitlines() or print(entry))
    check("and the desktop opens them with it", until_true(lambda: desk.opens_with() == ENTRY, 10))
    check("nothing is chosen for the person", not list(desk.home.rglob("mimeapps.list")))
    check("Cardinal 0.1's own entry is as it was", old.read_text() == OF_0_1)

    desk.open(invitation(ben))
    check("a link opened brings the window to Use an invitation", in_the_field())
    check("the window running took it", client.poll() is None and desk.running() == client.pid)
    time.sleep(5)
    check("and connects nobody by itself", called(ana) == [] and called(ben) == [] and in_the_field())
    shot("links-1-in-the-field.png")
    tap("Connect")
    check("Connect then does", until_true(lambda: called(ana) == ["Ben"] and called(ben) == ["Ana"], 40))
    check("which shows that the link was in the field, whole", says("Connected."))

    # Closed: it goes on running, and comes back.
    tap("Close")
    gone = until_true(lambda: not xdo("search", "--onlyvisible", "--name", f"^{MAIN}$"), 10)
    desk.open(invitation(cy))
    back = until_true(lambda: bool(xdo("search", "--onlyvisible", "--name", f"^{MAIN}$")), 10)
    check("closed, the window comes back with the link", gone and back and in_the_field())

    # A second link takes the place of the first.
    link = invitation(dot)
    desk.open(link)
    time.sleep(2)
    tap("Connect")
    check("the last link opened is the one in the field",
          until_true(lambda: called(ana) == ["Ben", "Dot"], 40) and called(cy) == [])

    # None running: the desktop starts it.
    desk.quit()
    client.wait(10)
    W.places.unlink(missing_ok=True)
    desk.open(invitation(cy))
    until(lambda: guardians.shown(W, MAIN), "the desktop starts the window", 30)
    check("with none running the desktop starts it, with the link in the field",
          in_the_field() and desk.running() != client.pid)
    time.sleep(5)
    check("and nobody is connected", called(cy) == [] and called(ana) == ["Ben", "Dot"])
    shot("links-2-started-by-it.png")
    tap("Connect")
    check("until Connect", until_true(lambda: "Cy" in called(ana), 40))
    check("starting again changes nothing in the entry", desk.entry.read_text() == entry)


def from_0_1(root, desk, ana):
    before = called(ana)
    code, theirs = of_0_1(root)
    try:
        check("Cardinal 0.1 made an invitation", code.startswith("cardinal:"))
        desk.open(code)
        check("a link from Cardinal 0.1 is in the field as any", in_the_field())
        tap("Connect")
        check("and is told in the service's words", says(FROM_0_1, 60) or print("  ", lines()))
        shot("links-3-from-0-1.png")
        check("and nobody is added", called(ana) == before)
    finally:
        theirs.terminate()
        theirs.wait(10)


def in_a_chat(ana, ben, eve):
    """A program of Ben's proposes a link to an invitation, which he sends."""
    code = invitation(eve)
    prog = program.Program(ben)
    try:
        prog.send({0: program.PROPOSE, 1: f"Meet Eve {code}", 2: program.LINK_KIND, 3: {1: "Meet Eve", 3: code}})
        q = program.question(ben, "propose")
        ben.ask({"cmd": "app-answer", "id": q["id"], "yes": True,
                 "space": bytes.fromhex(next(s["space"] for s in q["spaces"] if s["name"] == "Ana"))})
        prog.recv()
    finally:
        prog.close()
    until(lambda: any("Meet Eve" in m["text"] for m in ana.ask(
        {"cmd": "messages", "who": next(bytes.fromhex(c["identity"]) for c in ana.ask({"cmd": "contacts"})["contacts"]
                                        if c["name"] == "Ben")})["messages"]), "Ben's link reaches Ana", 40)
    tap("Ben")
    check("an invitation sent as a link is a card, which this window opens",
          until_true(lambda: guardians.found(W, "Open Meet Eve", MAIN), 20) and says(f"Opens in {MAIN}"))
    shot("links-4-in-a-chat.png")
    tap("Open Meet Eve")
    check("Open brings it to Use an invitation", in_the_field())
    time.sleep(4)
    check("and connects nobody", called(eve) == [] and "Eve" not in called(ana))
    tap("Connect")
    check("until Connect", until_true(lambda: "Eve" in called(ana), 40))


def no_owner(root, ben):
    """A link opened on a device nobody owns yet."""
    fay = fresh(root, "Fay", init=False)
    try:
        desk = Desk(root, "desk-fay", fay.sock)
        desk.start()
        desk.open(invitation(ben))
        time.sleep(2)
        check("with no owner yet, the window goes on asking how to begin", not lines() or INTRO not in " ".join(lines()))
        shot("links-5-no-owner.png")
        fay.cli("init", "--yes", "--name", "Fay")
        check("and once it has one, the link is there in the field", in_the_field())
        check("and has connected nobody", called(fay) == [])
        tap("Connect")
        check("and works", until_true(lambda: called(fay) == ["Ben"], 40))
        desk.quit()
    finally:
        fay.stop()


def entries(root, sock):
    """What the window does with the entries it finds."""
    def began(name, entry=None, other=None, chosen=None):
        """The entry after a start, and how the desktop opens links."""
        desk = Desk(root, name, sock)
        if entry:
            desk.entry.write_text(entry)
        if other:
            (desk.apps / "other.desktop").write_text(other)
            desk.run("update-desktop-database", str(desk.apps))
        if chosen:
            (desk.home / "config" / "mimeapps.list").write_text(chosen)
        desk.start()
        time.sleep(1.5)
        now, by = desk.entry.read_text(), desk.opens_with()
        kept = not chosen or (desk.home / "config" / "mimeapps.list").read_text() == chosen
        left = [f.name for f in desk.apps.iterdir() if f.name.endswith(".new")]
        desk.quit()
        return now, by, kept and not left

    before = OF_0_1.replace("Name=Cardinal\n", "Name=Cardinal Contact\n").replace("/bin/false", CLIENT)
    now, by, _ = began("desk-before", before)
    check("an entry from before is brought up to date",
          now == before.replace(f"Exec={CLIENT}\n", f"Exec={CLIENT} %u\n{CLAIM}\n") and by == ENTRY)
    theirs = before.replace("Name=Cardinal Contact", "Name=Chat").replace("mail-send-receive", "face-smile") \
        + "Keywords=family;\n"
    now, by, _ = began("desk-theirs", theirs)
    check("with what the person changed in it kept",
          now == theirs.replace(f"Exec={CLIENT}\n", f"Exec={CLIENT} %u\n{CLAIM}\n") and by == ENTRY)
    theirs = before.replace(f"Exec={CLIENT}", f"Exec=env GTK_THEME=Adwaita {CLIENT}")
    now, by, _ = began("desk-command", theirs)
    check("one whose command the person changed stays as it is", now == theirs and by is None)
    theirs = before.replace(f"Exec={CLIENT}", f"Exec={CLIENT} %u")
    now, by, _ = began("desk-taken-out", theirs)
    check("so does one the person took the line out of", now == theirs and by is None)

    other = f"[Desktop Entry]\nType=Application\nName=Other\nExec=/bin/true %u\n{CLAIM}\n"
    now, by, _ = began("desk-other", None, other)
    check("where another program opens these links, the window does not say that it does",
          CLAIM not in now and by == "other.desktop")
    now, by, _ = began("desk-other-before", before, other)
    check("nor in an entry from before", now == before and by == "other.desktop")
    now, by, kept = began("desk-chosen", before, other,
                          f"[Default Applications]\n{SCHEME}=other.desktop\n")
    check("nor where the person chose another, whose choice stays", now == before and by == "other.desktop" and kept)


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    root = Path(tempfile.mkdtemp(prefix="li", dir=scene.TMP))
    people, xvfb = [], None
    try:
        names = ("Ana", "Ben", "Cy", "Dot", "Eve")
        for n in names:
            people.append(fresh(root, n))
        ana, ben, cy, dot, eve = people
        xvfb = subprocess.Popen(["Xvfb", DISPLAY, "-screen", "0", "1120x720x24", "-nolisten", "tcp"],
                                stderr=subprocess.DEVNULL)
        time.sleep(0.6)
        global W
        W = Win(DISPLAY, root / "places.json", xdo, OUT)
        desk = Desk(root, "desk-ana", ana.sock)
        opened(root, desk, ana, ben, cy, dot)
        if V0_1_BIN:
            from_0_1(root, desk, ana)
        else:
            print("CROSS-VERSION SKIPPED a link from Cardinal 0.1 (D313; CARDINAL_0_1_BIN)", flush=True)
        in_a_chat(ana, ben, eve)
        desk.quit()
        no_owner(root, ben)
        entries(root, ana.sock)
    finally:
        # The bus is this drive's own: whatever window is on it is its.
        if W:
            pid = Desk.running(type("Bus", (), {"run": lambda self, *a: subprocess.run(
                list(a), capture_output=True, text=True, timeout=30).stdout})())
            if pid:
                os.kill(pid, 15)
        for log in root.glob("*/window.log"):
            for line in log.read_text(errors="replace").splitlines():
                if "CRITICAL" in line or "panicked" in line or "WARNING" in line:
                    print("client:", log.parent.name, line[:200])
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
