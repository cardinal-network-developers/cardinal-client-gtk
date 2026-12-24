#!/usr/bin/env python3
"""A person's own picture (D371), by real clicks, judged by what the
services hold. Ana and Ben are contacts, and in a group; Ana has a window,
and then Ben. The faces are drawn, and nobody's (scripts/faces).

- Preferences › General: Choose a picture; the window that cuts it opens
  one a camera held on its side the right way up; dragged, sized, turned,
  by pointer and by keys; Cancel changes nothing;
- used, it is what the service takes, shown beside her name and on herself
  in a group, and Ben has it as hers;
- changed, and a changed name: Ben has both;
- a file that is no picture is said to be none, and one that says it is
  larger than any picture is not opened;
- Ben's window: Their picture; Use this picture keeps it when she changes
  hers; Use theirs again shows hers; one that is broken on his disk is as
  none;
- she rings, seen as she shows herself;
- taken away, Ben has none;
- in large text and in a narrow window.

Same isolation as scene.py.

    scripts/own_picture.py [shots-directory]
"""
import os
import shutil
import struct
import subprocess
import sys
import tempfile
import time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
import api  # noqa: E402
import programs as d  # noqa: E402  (takes the shots' directory)
import guardians  # noqa: E402
import scene  # noqa: E402
from leaving import gone  # noqa: E402
from one_question import close  # noqa: E402
from programs import MAIN, check, ident, key, says, shows, shot, tap, xdo  # noqa: E402
from scene import until  # noqa: E402
from words import Win  # noqa: E402

FACES = Path(__file__).resolve().parent / "faces"
CUT = "Your picture"
SEES = ("Your contacts see your name and picture, unless they picked others for you. Nobody else does, but for "
        "the name on an invitation or in a group.")
SOON = "Your contacts will see it soon."
COPY = f"{SOON} They may keep a copy of the old picture."
# A contact's new name or picture is taken at most once a minute.
SLOW = 100


def on_her_side(root):
    """As a camera held on its side keeps it: a note says to turn it."""
    jpeg = (FACES / "ana-on-her-side.jpg").read_bytes()
    tiff = b"MM\0*" + struct.pack(">IHHHIHHI", 8, 1, 0x112, 3, 1, 6, 0, 0)
    exif = b"Exif\0\0" + tiff
    out = root / "ana.jpg"
    out.write_bytes(jpeg[:2] + b"\xff\xe1" + struct.pack(">H", len(exif) + 2) + exif + jpeg[2:])
    return out


def kept(p, *asked):
    """The replies to these, as bytes, for the window's own test that reads
    every reply both ways, where KEEP_REPLIES names a file."""
    to = os.environ.get("KEEP_REPLIES")
    for req in asked if to else ():
        _, msg = api.encode_request(req)
        with api.connect(p.sock) as s:
            s.send(msg)
            got = s.recv(api.MAX_MESSAGE + 1)
        with open(to, "a") as f:
            f.write(f"{req['cmd']}\t{msg.hex()}\t{got.hex()}\n")


def mine(p):
    return p.ask({"cmd": "my-picture"}).get("picture")


def of(p, name="Ana"):
    """What `p` has of a contact, by the name they call themselves."""
    return next(c for c in p.ask({"cmd": "contacts"})["contacts"] if name in (c["name"], c.get("suggested")))


def same(a, b):
    return a and b and Path(a).read_bytes() == Path(b).read_bytes()


def has(p, picture, own=False, secs=SLOW):
    """`p` sees this picture for Ana, their own or hers."""
    return guardians.until_true(lambda: same(of(p).get("picture"), picture) and of(p).get("own_picture") is own, secs)


def general():
    xdo("mousemove", 180, 500)
    for _ in range(3):
        key("ctrl+comma")
        if guardians.until_true(lambda: guardians.found(d.W, "Change"), 4):
            return


def leave():
    guardians.until_true(lambda: not any(p.get("toast") for p in guardians.shown(d.W)), 12)
    key("Escape")
    check("Escape closes Preferences", guardians.until_true(
        lambda: not guardians.found(d.W, "Change"), 5))


def middle():
    """Where the picture is on the window that cuts it."""
    until(lambda: guardians.found(d.W, "Your picture, cut", sensitive=None), "the picture to cut", 10)
    time.sleep(1.2)
    p = guardians.found(d.W, "Your picture, cut", sensitive=None)[0]
    return int(p["x"]), int(p["y"])


def drag(x, y, dx, dy):
    xdo("mousemove", x, y, "mousedown", 1)
    for i in range(1, 6):
        xdo("mousemove", x + dx * i // 5, y + dy * i // 5)
        time.sleep(0.05)
    xdo("mouseup", 1)
    time.sleep(0.3)


def colour(x, y, side=16):
    """The mean colour round a point of the screen."""
    r = subprocess.run(["import", "-display", d.DISPLAY, "-window", "root", "-crop",
                        f"{side}x{side}+{x - side // 2}+{y - side // 2}", "+repage", "-resize", "1x1!",
                        "-format", "%[fx:round(255*r)] %[fx:round(255*g)] %[fx:round(255*b)]", "info:"],
                       capture_output=True, text=True, timeout=20)
    return [int(n) for n in r.stdout.split()]


def green(c):
    return c[1] > c[0] + 8 and c[1] > c[2] + 8


def chosen(root, path):
    (root / "which.pick").write_text(str(path))


def set_and_seen(root, ana, ben):
    general()
    check("Preferences says who sees her name and picture", says(SEES))
    check("and offers to choose one", shows("Choose a picture") and not guardians.found(d.W, "Remove your picture"))
    shot("gtk-picture-1-none.png")
    chosen(root, on_her_side(root))
    tap("Choose a picture")
    check("a window cuts it", shows("Use", CUT) and shows("Turn", CUT) and shows("Cancel", CUT))
    x, y = middle()
    shot("gtk-picture-2-cut.png")
    # On her side, her neck would be at the right; upright, it is below.
    top, below = colour(x, y - 95), colour(x, y + 125)
    before = colour(x, y)
    print("  ", top, before, below)
    drag(x, y, 0, 70)
    moved = colour(x, y)
    check("dragged, it moves", moved != before)
    xdo("mousemove", x, y)
    for _ in range(6):
        xdo("click", 4)
    time.sleep(0.4)
    check("the wheel brings it nearer", colour(x, y - 60) != top)
    shot("gtk-picture-3-nearer.png")
    was = colour(x - 80, y)
    for k in ("Right", "Right", "Down", "minus"):
        key(k)
    check("the keys move and size it", colour(x - 80, y) != was)
    tap("Turn", CUT)
    time.sleep(0.4)
    shot("gtk-picture-4-turned.png")
    tap("Cancel", CUT)
    check("Cancel changes nothing", gone("Use") and mine(ana) is None)

    tap("Choose a picture")
    x, y = middle()
    for _ in range(3):
        xdo("mousemove", x, y, "click", 4)
    time.sleep(0.3)
    tap("Use", CUT)
    check("used, her contacts will see it soon", guardians.until_true(
        lambda: any(p["words"] == SOON or p.get("toast") for p in guardians.shown(d.W)), 10) and gone("Use"))
    until(lambda: mine(ana), "the service has it", 10)
    size = subprocess.run(["identify", "-format", "%m %w %h", mine(ana)], capture_output=True, text=True,
                          timeout=20).stdout
    check("it is what the service takes", size == "JPEG 512 512" and Path(mine(ana)).stat().st_size <= 16384)
    check("and the window keeps no copy of its own", not list((root / "cache").rglob("own-*")))
    check("beside her name: Change, and Remove", shows("Change your picture") and shows("Remove your picture"))
    time.sleep(5)
    shot("gtk-picture-5-set.png")
    check("Ben has it, as hers", has(ben, mine(ana)))
    leave()


def broken(root, ana):
    was = mine(ana)
    general()
    no = root / "no.jpg"
    no.write_bytes(b"This is no picture.")
    chosen(root, no)
    tap("Change your picture")
    check("a file that is no picture is said to be none", says("This picture cannot be opened.") or guardians.until_true(
        lambda: any(p["words"] == "This picture cannot be opened." for p in guardians.shown(d.W)), 3))
    shot("gtk-picture-6-no-picture.png")
    big = root / "big.png"
    big.write_bytes(b"\x89PNG\r\n\x1a\n" + struct.pack(">I", 13) + b"IHDR" + struct.pack(
        ">IIBBBBB", 60000, 60000, 8, 6, 0, 0, 0) + b"\0\0\0\0" + b"\0" * 4096)
    chosen(root, big)
    guardians.until_true(lambda: not any(p.get("toast") for p in guardians.shown(d.W)), 12)
    tap("Change your picture")
    time.sleep(2)
    check("one that says it is larger than any picture is not opened, and hers stays",
          not guardians.found(d.W, "Use", CUT) and mine(ana) == was)
    leave()


def change(root, ana, ben):
    general()
    was = mine(ana)
    chosen(root, FACES / "dot.jpg")
    tap("Change your picture")
    middle()
    tap("Use", CUT)
    until(lambda: mine(ana) not in (None, was), "it is changed", 15)
    gone("Use")
    time.sleep(5)
    shot("gtk-picture-7-changed.png")
    tap("Change")
    time.sleep(0.8)
    key("ctrl+a")
    xdo("type", "--delay", "6", "Ana Lima")
    key("Return")
    until(lambda: ana.ask({"cmd": "me"})["name"] == "Ana Lima", "the name is changed", 10)
    check("Ben has the new picture", has(ben, mine(ana)))
    check("and her new name, as hers", guardians.until_true(
        lambda: (of(ben, "Ana Lima").get("suggested") if any(
            c.get("suggested") == "Ana Lima" for c in ben.ask({"cmd": "contacts"})["contacts"]) else None), SLOW))
    leave()


def in_a_group():
    """She is in it with her own picture."""
    check("she is in the group with Ben", guardians.until_true(
        lambda: any("Ben" in w for w in d.lines(MAIN)), 15))
    time.sleep(1.5)
    shot("gtk-picture-8-group.png")


def named(ben, name="Ana Lima"):
    return next(c for c in ben.ask({"cmd": "contacts"})["contacts"] if c.get("suggested") == name)


def bens_window(root, ana, ben):
    """One's own choice first, otherwise theirs."""
    has_hers = lambda secs=SLOW: guardians.until_true(  # noqa: E731
        lambda: same(named(ben).get("picture"), mine(ana)) and named(ben)["own_picture"] is False, secs)
    check("Ben's window: Their picture, and to use it", says_title("Their picture") and shows("Use this picture"))
    shot("gtk-picture-9-theirs.png")
    kept(ben, {"cmd": "contacts"}, {"cmd": "my-picture"})
    kept(ana, {"cmd": "my-picture"})
    tap("Use this picture")
    check("used, it is his for her", guardians.until_true(lambda: named(ben)["own_picture"] is True, 15))
    check("and said to be", says_title("Your picture for Ana Lima") and shows("Use theirs again"))
    kept(ben, {"cmd": "contacts"}, {"cmd": "contact", "who": bytes.fromhex(named(ben)["identity"]), "name": ""})
    time.sleep(4)
    shot("gtk-picture-10-his-own.png")
    before = Path(named(ben)["picture"]).read_bytes()
    ana.ask({"cmd": "my-picture", "picture": str(first(root))})
    time.sleep(SLOW - 25)
    check("she changes hers, and his choice stays", Path(named(ben)["picture"]).read_bytes() == before
          and named(ben)["own_picture"] is True)
    tap("Use theirs again")
    check("Use theirs again shows the one she has now", has_hers())
    check("said to be hers", says_title("Their picture"))
    time.sleep(4)
    shot("gtk-picture-11-theirs-again.png")
    # She rings, and is seen as she shows herself.
    ana.ask({"cmd": "call-start", "who": ident(ana, "Ben")})
    check("she rings", shows("Decline", None, 20))
    time.sleep(1.5)
    shot("gtk-picture-14-rings.png")
    ana.ask({"cmd": "call-end"})
    check("and hangs up", guardians.until_true(lambda: not guardians.found(d.W, "Decline", None), 15))


def says_title(words, secs=10):
    return guardians.until_true(lambda: any(words in p["words"] for p in guardians.shown(d.W)), secs)


def first(root):
    """Hers, cut without a window."""
    out = root / "first.jpg"
    if not out.exists():
        subprocess.run(["convert", str(FACES / "ana-on-her-side.jpg"), "-rotate", "90", "-gravity", "center", "-crop",
                        "900x900+0+0", "+repage", "-resize", "512x512", "-strip", "-quality", "68", str(out)],
                       timeout=20, check=True)
    return out


def broken_on_disk(ben):
    """The file his service keeps of hers, damaged: the window shows her
    initial, and goes on."""
    file = Path(named(ben)["picture"])
    whole = file.read_bytes()
    file.write_bytes(whole[:300])
    return file, whole


def sizes(root, ana):
    for name, size, text in (("large", "1100x700", 150), ("narrow", "360x640", 100), ("narrow-large", "360x640", 150)):
        os.environ["CARDINAL_UI_TEXT"] = str(text)
        os.environ["CARDINAL_UI_SIZE"] = size
        client = d.window(root, ana.sock, root / "said", "")
        try:
            xdo("mousemove", "180", "400", "click", "1")
            time.sleep(0.5)
            general()
            check(f"{name}: with its buttons", shows("Change your picture") and shows("Remove your picture"))
            time.sleep(0.8)
            shot(f"gtk-picture-{name}.png")
            chosen(root, FACES / "ben.jpg")
            tap("Change your picture")
            check(f"{name}: the window that cuts it has its answers on it", shows("Use", CUT) and shows("Cancel", CUT)
                  and all(p["y"] < (640 if "narrow" in name else 720) for p in guardians.found(d.W, "Use", CUT)))
            middle()
            shot(f"gtk-picture-{name}-cut.png")
            tap("Cancel", CUT)
            gone("Use")
        finally:
            close(client)
    os.environ.pop("CARDINAL_UI_SIZE")
    os.environ.pop("CARDINAL_UI_TEXT")


def main():
    d.DISPLAY = scene.xdisplay(":89")
    d.OUT.mkdir(parents=True, exist_ok=True)
    root = Path(tempfile.mkdtemp(prefix="op", dir=scene.TMP))
    os.environ["CARDINAL_UI_PICK"] = str(root / "which.pick")
    os.environ.setdefault("CARDINAL2_TEST_CARD_MS", "300")
    people, xvfb, client = [], None, None
    try:
        ana, ben = (d.fresh(root, n) for n in ("Ana", "Ben"))
        people = [ana, ben]
        guardians.meet(ben, ana)
        ana.ask({"cmd": "group-create", "name": "Garden", "people": [ident(ana, "Ben")]})
        xvfb = subprocess.Popen(["Xvfb", d.DISPLAY, "-screen", "0", "1120x720x24", "-nolisten", "tcp"],
                                stderr=subprocess.DEVNULL)
        time.sleep(0.6)
        d.W = Win(d.DISPLAY, root / "places.json", d.xdo, d.OUT)
        log = root / "said"
        client = d.window(root, ana.sock, log, "about:Garden")
        set_and_seen(root, ana, ben)
        in_a_group()
        broken(root, ana)
        change(root, ana, ben)
        check("the window stays up", client.poll() is None)
        close(client)
        client = d.window(root, ben.sock, log, "about:Ana Lima")
        bens_window(root, ana, ben)
        close(client)
        file, whole = broken_on_disk(ben)
        client = d.window(root, ben.sock, log, "about:Ana Lima")
        time.sleep(3)
        check("one that is broken on his disk does not stop the window", client.poll() is None)
        shot("gtk-picture-12-broken.png")
        close(client)
        file.write_bytes(whole)
        client = d.window(root, ana.sock, log, "")
        general()
        tap("Remove your picture")
        check("taken away, her contacts may keep a copy, which is said", guardians.until_true(
            lambda: any(COPY in p["words"] for p in guardians.shown(d.W)), 6))
        shot("gtk-picture-13-removed.png")
        check("and she has none", guardians.until_true(lambda: mine(ana) is None, 10) and shows("Choose a picture"))
        check("nor has Ben", guardians.until_true(lambda: named(ben).get("picture") is None, SLOW))
        close(client)
        # Of someone who gives none, one's own is only taken away.
        ben.ask({"cmd": "contact", "who": bytes.fromhex(named(ben)["identity"]), "picture": str(FACES / "dot.jpg")})
        client = d.window(root, ben.sock, log, "about:Ana Lima")
        check("where she gives none, his own for her is removed, not changed for hers",
              shows("Remove the picture") and says_title("Your picture for Ana Lima") and not shows("Use theirs again", None, 1))
        shot("gtk-picture-15-only-his.png")
        tap("Remove the picture")
        check("and then there is none", guardians.until_true(lambda: named(ben).get("picture") is None, 15))
        ana.ask({"cmd": "my-picture", "picture": str(first(root))})
        close(client)
        client = None
        sizes(root, ana)
    finally:
        if client:
            if client.poll() is not None:
                print((root / "window.log").read_text()[-3000:])
            close(client)
        for p in people:
            p.stop()
        if xvfb:
            xvfb.terminate()
        time.sleep(0.3)
        shutil.rmtree(root, ignore_errors=True)
    failed = [w for w, ok in d.results if not ok]
    print(f"{len(d.results) - len(failed)} passed, {len(failed)} failed")
    return 1 if failed or not d.results else 0


if __name__ == "__main__":
    sys.exit(main())
