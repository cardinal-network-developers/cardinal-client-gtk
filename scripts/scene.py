#!/usr/bin/env python3
"""Real daemons, real people, this client on a virtual display, screenshots.

Nothing here touches a person's own Cardinal: every daemon gets its own home
and socket under a temporary directory, and the binary is chosen by path.

    scripts/scene.py [shots-directory]

CARDINAL_BIN picks the daemon, GTK_THEMES the themes to shoot, and
CARDINAL_TMP where the temporary directory is made (/tmp if not given).
"""
import os
import shutil
import socket
import subprocess
import sys
import tempfile
import time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import api  # noqa: E402

HERE = Path(__file__).resolve().parent.parent
BIN = os.environ.get("CARDINAL_BIN", str(HERE.parent / "node/target/debug/cardinal"))
CLIENT = str(HERE / "target/debug/cardinal-gtk")
SHOTS = Path(sys.argv[1] if len(sys.argv) > 1 else HERE / "shots")
THEMES = os.environ.get("GTK_THEMES", "Yaru,Yaru-dark,Adwaita,HighContrast").split(",")
SIZE = "1120x720"
# Where each run makes its temporary directory. Short, since a socket's path is.
TMP = os.environ.get("CARDINAL_TMP", "/tmp")

# A session bus of the run's own, which starts no services: the window posts
# notifications and is one application on its bus, and neither may reach the
# desktop of the person running the tests. Nor does a test window make a sound.
BUS = """<busconfig>
  <type>session</type>
  <listen>unix:tmpdir={tmp}</listen>
  <auth>EXTERNAL</auth>
  <policy context="default">
    <allow send_destination="*" eavesdrop="true"/>
    <allow eavesdrop="true"/>
    <allow own="*"/>
  </policy>
</busconfig>
"""


def private_bus():
    """Runs this script again on a bus of its own, unless it already is."""
    if os.environ.get("CARDINAL_PRIVATE_BUS") == "1":
        # The bus has read its configuration by now.
        shutil.rmtree(os.environ.pop("CARDINAL_BUS_CONF", "/nonexistent"), ignore_errors=True)
        return
    conf = Path(tempfile.mkdtemp(prefix="cb", dir=TMP)) / "bus.conf"
    conf.write_text(BUS.format(tmp=TMP))
    os.environ["CARDINAL_PRIVATE_BUS"] = "1"
    os.environ["CARDINAL_BUS_CONF"] = str(conf.parent)
    os.environ.setdefault("CARDINAL_UI_SOUND", "none")
    # Nor is there an accessibility bus to look for on it.
    os.environ.setdefault("GTK_A11Y", "none")
    for v in ("WAYLAND_DISPLAY", "DBUS_SESSION_BUS_ADDRESS"):
        os.environ.pop(v, None)
    os.execvp("dbus-run-session", ["dbus-run-session", f"--config-file={conf}", "--", *sys.orig_argv])


private_bus()


def xdisplay(name):
    """The X display `name` (":98"), moved by DRIVE_DISPLAY_OFFSET (default
    0): two runs on one machine, each with an offset of its own, then use
    displays of their own."""
    return f":{int(name[1:]) + int(os.environ.get('DRIVE_DISPLAY_OFFSET') or 0)}"


def free_port():
    s = socket.socket()
    s.bind(("127.0.0.1", 0))
    p = s.getsockname()[1]
    s.close()
    return p


class Person:
    def __init__(self, root, name):
        self.name = name
        self.home = Path(root) / name
        self.home.mkdir()
        self.mount = self.home / "files"
        self.mount.mkdir()
        self.port = free_port()
        self.sock = self.home / "s"
        self.env = {
            **os.environ,
            "CARDINAL_HOME": str(self.home),
            "CARDINAL_SOCKET": str(self.sock),
            "HOME": str(self.home),
            # No real router is looked at or asked: none is seen unless a
            # test names one, and a router asked is on loopback, where
            # nothing answers.
            "CARDINAL_TEST_ROUTER_MAC": os.environ.get("CARDINAL_TEST_ROUTER_MAC", "none"),
            "CARDINAL_TEST_GATEWAY": os.environ.get("CARDINAL_TEST_GATEWAY", "127.0.0.1:9"),
            # Nothing is said on this machine's networks: a service up to
            # 0.1.28 advertises a pairing code by multicast DNS even with
            # --no-discovery. Nor are releases looked for on the internet:
            # asked through loopback, where nothing answers.
            "CARDINAL_TEST_MDNS_INTERFACE": "127.0.0.1",
            "ALL_PROXY": "http://127.0.0.1:9",
        }
        self.proc = subprocess.Popen(
            [BIN, "daemon", "--no-discovery", "--listen", f"127.0.0.1:{self.port}", "--mount", str(self.mount)],
            env=self.env,
            stdout=open(self.home / "log", "wb"),
            stderr=subprocess.STDOUT,
        )
        until(self.sock.exists, f"{name} starts")

    def cli(self, *args):
        r = subprocess.run([BIN, *args], env=self.env, capture_output=True, text=True, timeout=30)
        if r.returncode:
            raise SystemExit(f"{self.name} {args}: {r.stdout}{r.stderr}")
        return r.stdout

    def ask(self, req):
        """The service's whole answer, by the tables' names (scripts/api.py)."""
        return api.ask(self.sock, req)

    def stop(self):
        self.proc.terminate()
        try:
            self.proc.wait(10)
        except subprocess.TimeoutExpired:
            self.proc.kill()


def until(f, what, secs=30):
    end = time.time() + secs
    while time.time() < end:
        if f():
            return
        time.sleep(0.05)
    raise SystemExit(f"timed out: {what}")


def shoot(display, env, out, settle=1.6):
    p = subprocess.Popen([CLIENT], env=env, stdout=subprocess.DEVNULL, stderr=subprocess.PIPE, text=True)
    time.sleep(settle)
    subprocess.run(["import", "-display", display, "-window", "root", str(out)], check=True, timeout=20)
    p.terminate()
    try:
        _, err = p.communicate(timeout=5)
    except subprocess.TimeoutExpired:
        p.kill()
        _, err = p.communicate()
    for line in err.splitlines():
        if "CRITICAL" in line or "panicked" in line:
            print("  client:", line)


def main():
    SHOTS.mkdir(parents=True, exist_ok=True)
    root = tempfile.mkdtemp(prefix="cg", dir=TMP)
    people = []
    xvfb = None
    try:
        ana, ben, sam = (Person(root, n) for n in ("Ana", "Ben", "Sam"))
        people = [ana, ben, sam]
        for p in people:
            p.cli("init", "--yes", "--name", p.name)
            until(lambda: p.ask({"cmd": "status"}).get("mounted"), f"{p.name} mounts")
        for other, hosts_only in ((ben, True), (sam, False)):
            code = ana.ask({"cmd": "invite", "address": f"127.0.0.1:{ana.port}",
                            "name": "Ana", "hosts_only": hosts_only})["code"]
            other.cli("accept", code, "--name", "Ana")
        until(lambda: len(ana.ask({"cmd": "conversations"})["conversations"]) == 2, "contacts")

        sam.cli("say", "Ana", "Are you two still good for Sunday dinner?")
        time.sleep(0.5)
        ana.cli("say", "Sam", "Yes. I can bring bread.")
        time.sleep(0.5)
        sam.cli("say", "Ana", "Here are the plans I mentioned. Ignore the second page.")
        until(lambda: any(c["unread"] for c in ana.ask({"cmd": "conversations"})["conversations"]), "news")

        (ana.mount / "Documents").mkdir()
        (ana.mount / "Recipes").mkdir()
        (ana.mount / "Documents/Budget.txt").write_text("rent\n" * 2000)
        (ana.mount / "Recipes/Bread.md").write_text("Flour, water, salt.\n")
        (ana.mount / "Notes.txt").write_text("Call the plumber.\n")
        ana.cli("flush")

        display = xdisplay(":97")
        xvfb = subprocess.Popen(["Xvfb", display, "-screen", "0", f"{SIZE}x24", "-nolisten", "tcp"],
                                stderr=subprocess.DEVNULL)
        time.sleep(0.6)
        base = {
            **os.environ,
            "DISPLAY": display,
            "GDK_BACKEND": "x11",
            "GSK_RENDERER": "cairo",
            "CARDINAL_SOCKET": str(ana.sock),
            "CARDINAL_UI_ALWAYS_ACTIVE": "1",
            "NO_AT_BRIDGE": "1", "XDG_DATA_HOME": str(ana.home / "data"),
        }
        base.pop("WAYLAND_DISPLAY", None)
        views = {
            "chat": "person:Sam",
            "about": "about:Ben",
            "files": "files",
            "devices": "devices",
            "add": "add",
        }
        for theme in THEMES:
            env = {**base, "GTK_THEME": theme}
            for name, open_at in views.items():
                out = SHOTS / f"{theme}-{name}.png"
                print("shooting", out.name, flush=True)
                shoot(display, {**env, "CARDINAL_UI_OPEN": open_at}, out)
        # Reading it on screen tells the other side.
        said = sam.ask({"cmd": "messages", "who": "Ana"})["messages"]
        print("sam's messages:", [m["state"] for m in said if m["mine"]])
        return 0
    finally:
        if xvfb:
            xvfb.terminate()
        for p in people:
            p.stop()
        time.sleep(0.3)
        shutil.rmtree(root, ignore_errors=True)


if __name__ == "__main__":
    sys.exit(main())
