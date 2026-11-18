#!/usr/bin/env python3
"""Who a person says they are, and what they call others (D71), by real
clicks: setting up with a person's name, which is not the device's; that
name shown under Your devices and changed there; a contact called by
another name, then by their own again with Clear name; and a picture that
came in the conversation used as theirs, shown in the list of people.
Judged by what the services hold, with screenshots to read. Same isolation
as scene.py.

    scripts/names.py [shots-directory]
"""
import os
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
import scene
from scene import CLIENT, Person, until

TOOLS = scene.HERE.parent / ".tools/root"
OUT = Path(out_arg or scene.HERE / "shots")
DISPLAY = ":93"
results = []

# Where things are in a 1120x720 window with Yaru, no window manager.
NAME_FIELD = (560, 390)
FIRST_DEVICE = (560, 438)
WRITTEN_DOWN = (560, 516)
FIRST_WORD = (560, 343)
SECOND_WORD = (560, 416)
DEVICES = (97, 613)
CHANGE_ME = (1050, 392)     # Change, by Your name, below the one device
CONVERSATION = (150, 140)
ABOUT = (1085, 79)
CLEAR_NAME = (848, 625)     # in the panel, below Introduce to…
PICTURE = (414, 276)        # the picture Bo sends, the only message
USE_AS_PICTURE = (360, 524)  # in the picture's menu
FILES = (69, 572)
FILE_ROW = (650, 318)       # the second row of the top of Files, after People
FILE_USE_FOR = (733, 459)   # Use as picture for…, in its menu
FIRST_PICK = (31, 136)      # in the window that picks people, at the screen's corner
PICK_DONE = (310, 427)
FACE = (46, 140)            # the first person's picture in the list


def check(what, ok):
    results.append((what, bool(ok)))
    print(("PASS  " if ok else "FAIL  ") + what, flush=True)


def xdo(*args):
    env = {**os.environ, "DISPLAY": DISPLAY, "LD_LIBRARY_PATH": str(TOOLS / "usr/lib/x86_64-linux-gnu")}
    r = subprocess.run([str(TOOLS / "usr/bin/xdotool"), *map(str, args)], env=env,
                       capture_output=True, text=True, timeout=10)
    return r.stdout.strip()


def click(at, button=1):
    xdo("mousemove", at[0], at[1], "click", button)
    time.sleep(0.5)


def type_text(text):
    xdo("type", "--delay", "6", text)
    time.sleep(0.2)


def key(name):
    xdo("key", name)
    time.sleep(0.25)


def shot(name):
    subprocess.run(["import", "-display", DISPLAY, "-window", "root", str(OUT / name)], timeout=20)


def colourful(picture, box):
    """Whether a box of a screenshot holds colour, as a photo does, and not
    only greys, as an initial on its circle does."""
    x, y, w, h = box
    r = subprocess.run(["convert", str(picture), "-crop", f"{w}x{h}+{x}+{y}", "-colorspace", "HCL",
                        "-channel", "G", "-separate", "-format", "%[fx:maxima]", "info:"],
                       capture_output=True, text=True, timeout=20)
    return float(r.stdout or 0) > 0.35


def window(root, sock, extra):
    env = {**os.environ, "DISPLAY": DISPLAY, "GDK_BACKEND": "x11", "GSK_RENDERER": "cairo",
           "CARDINAL_SOCKET": str(sock), "NO_AT_BRIDGE": "1", "GTK_THEME": "Yaru",
           "CARDINAL_UI_ALWAYS_ACTIVE": "1", "XDG_DATA_HOME": str(root / "data"),
           "XDG_CACHE_HOME": str(root / "cache"), "XDG_CONFIG_HOME": str(root / "config"),
           "CARDINAL_UI_OPENED": str(root / "opened.txt"), **extra}
    env.pop("WAYLAND_DISPLAY", None)
    p = subprocess.Popen([CLIENT], env=env, stdout=subprocess.DEVNULL,
                         stderr=open(root / "window.log", "ab"))
    time.sleep(2.5)
    return p


def stop(p):
    if p:
        p.terminate()
        try:
            p.wait(5)
        except subprocess.TimeoutExpired:
            p.kill()


def contact(p):
    return (p.ask({"cmd": "contacts"})["contacts"] or [{}])[0]


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    root = Path(tempfile.mkdtemp(prefix="cn", dir=scene.TMP))
    people, xvfb, client = [], None, None
    try:
        ana, bo = Person(root, "Ana"), Person(root, "Bo")
        people = [ana, bo]
        bo.cli("init", "--yes", "--name", "Bo Builder")
        until(lambda: bo.ask({"cmd": "status"}).get("mounted"), "Bo mounts")

        xvfb = subprocess.Popen(["Xvfb", DISPLAY, "-screen", "0", "1120x720x24", "-nolisten", "tcp"],
                                stderr=subprocess.DEVNULL)
        time.sleep(0.6)
        client = window(root, ana.sock, {})

        # Set up in the window, with the person's name.
        shot("names-gtk-1-setup.png")
        click(NAME_FIELD)
        type_text("Ana Lima")
        click(FIRST_DEVICE)
        time.sleep(0.8)
        click(WRITTEN_DOWN)
        time.sleep(0.6)
        again = ana.ask({"cmd": "setup-begin"})
        click(FIRST_WORD)
        type_text(again["words"][again["ask"][0]])
        click(SECOND_WORD)
        type_text(again["words"][again["ask"][1]])
        key("Return")
        until(lambda: ana.ask({"cmd": "status"})["identity"] is not None, "setup finishes", 15)
        check("the name typed at setup is the person's", ana.ask({"cmd": "me"})["name"] == "Ana Lima")
        machine = Path("/etc/hostname").read_text().strip() or socket.gethostname()
        devices = [d["name"] for d in ana.ask({"cmd": "devices"})["devices"]]
        check(f"and the device is named after the machine ({machine})", devices == [machine])
        until(lambda: ana.ask({"cmd": "status"}).get("mounted"), "Ana mounts")

        # Your devices: the machine's name, and the person's below.
        click(DEVICES)
        time.sleep(1.2)
        shot("names-gtk-2-devices.png")
        click(CHANGE_ME)
        time.sleep(0.8)
        key("ctrl+a")
        type_text("Ana")
        key("Return")
        until(lambda: ana.ask({"cmd": "me"})["name"] == "Ana", "the name changed", 10)
        check("Change, by Your name, changes the person's name", True)
        check("and not the device's", [d["name"] for d in ana.ask({"cmd": "devices"})["devices"]] == [machine])
        time.sleep(1)
        shot("names-gtk-3-changed.png")

        # Bo invites; Ana calls him Bobby.
        code = bo.ask({"cmd": "invite", "address": f"127.0.0.1:{bo.port}"})["code"]
        ana.ask({"cmd": "accept", "code": code, "name": "Bobby"})
        until(lambda: bo.ask({"cmd": "contacts"})["contacts"], "Bo lists Ana")
        check("Bo hears Ana's own name", contact(bo).get("suggested") == "Ana")
        c = contact(ana)
        check("Ana's own name for Bo is hers, and his is kept", (c.get("name"), c.get("own"), c.get("suggested"))
              == ("Bobby", True, "Bo Builder"))

        # A picture from Bo.
        subprocess.run(["convert", "-size", "320x320", "gradient:#d13b2a-#2a6fdb", str(root / "bo.jpg")],
                       check=True, timeout=20)
        bo.ask({"cmd": "say", "who": "Ana", "text": "me", "attach": [str(root / "bo.jpg")]})
        until(lambda: ana.ask({"cmd": "conversations"})["conversations"][0]["unread"], "the picture arrives", 15)
        click(CONVERSATION)
        time.sleep(2.5)
        click(ABOUT)
        time.sleep(1)
        shot("names-gtk-4-about.png")
        click(CLEAR_NAME)
        until(lambda: contact(ana).get("own") is False, "the name cleared", 10)
        c = contact(ana)
        check("Clear name shows the name Bo gave himself, as his", c.get("name") == "Bo Builder")
        time.sleep(1)
        shot("names-gtk-5-cleared.png")

        # The picture he sent, as his.
        click(PICTURE, 3)
        time.sleep(0.8)
        shot("names-gtk-6-picture-menu.png")
        click(USE_AS_PICTURE)
        until(lambda: contact(ana).get("picture"), "the picture set", 10)
        pic = contact(ana)["picture"]
        check("Use as picture for Bo Builder sets it, as a file here", Path(pic).is_file())
        time.sleep(1.5)
        shot("names-gtk-7-list.png")
        check("and the list of people shows it in place of his initial",
              colourful(OUT / "names-gtk-7-list.png", (FACE[0] - 12, FACE[1] - 12, 24, 24)))

        # One of Ana's own pictures, from Files, for whom she chooses.
        subprocess.run(["convert", "-size", "200x200", "gradient:#1a9a3a-#e8c020", str(root / "green.jpg")],
                       check=True, timeout=20)
        ana.ask({"cmd": "put", "from": str(root / "green.jpg"), "to": ""})
        was = contact(ana)["picture"]
        click(FILES)
        time.sleep(1.5)
        click(FILE_ROW, 3)
        time.sleep(0.8)
        shot("names-gtk-8-file-menu.png")
        click(FILE_USE_FOR)
        time.sleep(1)
        shot("names-gtk-9-for-whom.png")
        click(FIRST_PICK)
        click(PICK_DONE)
        until(lambda: contact(ana).get("picture") not in (None, was), "the picture from Files set", 10)
        check("Use as picture for… in Files sets the picture of whom is chosen",
              Path(contact(ana)["picture"]).is_file())
    finally:
        stop(client)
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
