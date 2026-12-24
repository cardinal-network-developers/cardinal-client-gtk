#!/usr/bin/env python3
"""Who a person says they are, and what they call others (D71), by real
clicks: setting up with a person's name, which is not the device's; that
name shown in Preferences' Profile and changed there; a contact called by
another name, then by their own again with Use their own name; and a picture that
came in the conversation used as theirs, shown in the list of people.
Then whose each name is (D141, D143, D148, clients.md "Names"): renaming
someone in Your name for them is kept, and they are told nothing; the list
leads with the person's own name, a check mark, and the name they give
themselves beneath; Introduce as is kept; the names sheet says each name
with whose it is; someone who calls themselves what Ana calls Bo is warned
of, as Same name as, in the list and on every message of his in a group,
which leads with Introduce as; once both are shown by one name, each
message says whose it is (`author`, D283) and the window tells the two
apart; and People you have seen lists both.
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
import guardians
import scene
from scene import CLIENT, Person, until
from words import Win

TOOLS = scene.HERE.parent / ".tools/root"
OUT = Path(out_arg or scene.HERE / "shots")
DISPLAY = scene.xdisplay(":93")
results = []

# The window says where its buttons and lines are, by their words
# (scripts/words.py).
W = None


def tap(words, window="Cardinal Contact", nth=0):
    guardians.tap(W, words, window, nth=nth)


def place(words, label=True, where=None):
    """Where `words` show, once two reports agree: a line by default."""
    end = time.time() + 20
    last = None
    while time.time() < end:
        hits = [p for p in guardians.found(W, words, "Cardinal Contact", sensitive=None, label=label)
                if where is None or where(p)]
        if hits:
            at = (int(hits[0]["x"]), int(hits[0]["y"]))
            if at == last:
                return at
            last = at
            time.sleep(0.5)
            continue
        time.sleep(0.2)
    shot(f"stopped-{words[:12]}.png")
    raise SystemExit(f"nothing shows {words!r}")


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
           "CARDINAL2_SOCKET": str(sock), "NO_AT_BRIDGE": "1",
           "CARDINAL_UI_ALWAYS_ACTIVE": "1", "XDG_DATA_HOME": str(root / "data"),
           "XDG_CACHE_HOME": str(root / "cache"), "XDG_CONFIG_HOME": str(root / "config"),
           "CARDINAL_UI_OPENED": str(root / "opened.txt"),
           "CARDINAL_UI_PLACES": str(root / "places.json"), **extra}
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
        global W
        W = Win(DISPLAY, root / "places.json", xdo, OUT)
        guardians.call.OUT = OUT
        client = window(root, ana.sock, {})

        # Set up in the window, with the person's name.
        shot("names-gtk-1-setup.png")
        tap("Your name")
        type_text("Ana Lima")
        tap("This is my first device")
        time.sleep(0.8)
        tap("I have written them down")
        time.sleep(0.6)
        again = ana.ask({"cmd": "setup-begin"})
        tap("Word", nth=0)
        type_text(again["words"][again["ask"][0]])
        tap("Word", nth=1)
        type_text(again["words"][again["ask"][1]])
        key("Return")
        until(lambda: ana.ask({"cmd": "status"})["identity"] is not None, "setup finishes", 15)
        check("the name typed at setup is the person's", ana.ask({"cmd": "me"})["name"] == "Ana Lima")
        machine = Path("/etc/hostname").read_text().strip() or socket.gethostname()
        devices = [d["name"] for d in ana.ask({"cmd": "devices"})["devices"]]
        check(f"and the device is named after the machine ({machine})", devices == [machine])
        until(lambda: ana.ask({"cmd": "status"}).get("mounted"), "Ana mounts")

        # Your devices: the machine's name; the person's is in Preferences'
        # Profile (design language §3).
        tap("Your devices")
        time.sleep(1.2)
        shot("names-gtk-2-devices.png")
        key("ctrl+comma")
        until(lambda: "Ana Lima" in guardians.lines(W, "Cardinal Contact"), "Profile shows the person's name", 10)
        tap("Change")
        time.sleep(0.8)
        key("ctrl+a")
        type_text("Ana")
        key("Return")
        until(lambda: ana.ask({"cmd": "me"})["name"] == "Ana", "the name changed", 10)
        check("Change, by Your name, changes the person's name", True)
        check("and not the device's", [d["name"] for d in ana.ask({"cmd": "devices"})["devices"]] == [machine])
        time.sleep(1)
        check("and says her contacts will see it soon", guardians.until_true(
            lambda: any("Your contacts will see it soon." in p["words"] for p in guardians.shown(W)), 5))
        shot("names-gtk-3-changed.png")
        # The note takes an Escape of its own.
        guardians.until_true(lambda: not any(p.get("toast") for p in guardians.shown(W)), 12)
        key("Escape")
        time.sleep(0.6)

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
        tap("Bobby")
        time.sleep(2.5)
        tap("Details")
        time.sleep(1)
        shot("names-gtk-4-about.png")
        tap("Use their own name")
        until(lambda: contact(ana).get("own") is False, "the name cleared", 10)
        c = contact(ana)
        check("Use their own name shows the name Bo gave himself, as his", c.get("name") == "Bo Builder")
        time.sleep(1)
        shot("names-gtk-5-cleared.png")

        # The picture he sent, as his.
        tap("Details")
        time.sleep(0.6)
        click(place("bo.jpg", label=False), 3)
        time.sleep(0.8)
        shot("names-gtk-6-picture-menu.png")
        tap("Use as picture for Bo Builder")
        until(lambda: contact(ana).get("picture"), "the picture set", 10)
        pic = contact(ana)["picture"]
        check("Use as picture for Bo Builder sets it, as a file here", Path(pic).is_file())
        time.sleep(1.5)
        shot("names-gtk-7-list.png")
        row_y = place("Bo Builder", label=False, where=lambda p: p["x"] < 330)[1]
        check("and the list of chats shows it in place of his initial",
              colourful(OUT / "names-gtk-7-list.png", (44 - 12, row_y - 12, 24, 24)))

        # One of Ana's own pictures, from Files, for whom she chooses.
        subprocess.run(["convert", "-size", "200x200", "gradient:#1a9a3a-#e8c020", str(root / "green.jpg")],
                       check=True, timeout=20)
        ana.ask({"cmd": "put", "from": str(root / "green.jpg"), "to": ""})
        was = contact(ana)["picture"]
        tap("Files")
        time.sleep(1.5)
        click(place("green.jpg"), 3)
        time.sleep(0.8)
        shot("names-gtk-8-file-menu.png")
        tap("Use as picture for…")
        time.sleep(1)
        shot("names-gtk-9-for-whom.png")
        tap("Bo Builder", "Use as picture for…")
        tap("Use", "Use as picture for…")
        until(lambda: contact(ana).get("picture") not in (None, was), "the picture from Files set", 10)
        check("Use as picture for… in Files sets the picture of whom is chosen",
              Path(contact(ana)["picture"]).is_file())

        # Whose each name is (D141). Your name for them: Robert, kept by
        # the service; Bo is told nothing.
        bo_saw = contact(bo)
        tap("Bo Builder")
        time.sleep(1.5)
        tap("Details")
        time.sleep(1)
        tap("Your name for them")
        key("ctrl+a")
        type_text("Robert")
        key("Return")
        until(lambda: contact(ana).get("name") == "Robert" and contact(ana).get("own"), "renamed", 10)
        check("Your name for them renames Bo, and the service keeps it",
              (contact(ana)["name"], contact(ana)["own"]) == ("Robert", True))
        time.sleep(1.5)
        check("and Bo is told nothing: his own record of Ana is as it was",
              {k: contact(bo).get(k) for k in ("name", "own", "suggested")}
              == {k: bo_saw.get(k) for k in ("name", "own", "suggested")})
        shown = guardians.lines(W, "Cardinal Contact")
        check("the list leads with Robert, the name Bo gives himself beneath, in quotation marks",
              "Robert" in shown and "Calls themselves “Bo Builder”" in shown)
        check("and a contact carries the check mark (by a glyph, not a colour)", "✓" in shown)
        # Introduce as: what Ana calls him to others (D143).
        tap("Introduce as")
        key("ctrl+a")
        type_text("Bob from the shop")
        key("Return")
        until(lambda: contact(ana).get("public_name") == "Bob from the shop", "Introduce as kept", 10)
        check("Introduce as is kept by the service as the public name", True)
        time.sleep(1)
        shot("names-gtk-10-introduce-as.png")
        # The names sheet: each name with whose it is.
        tap("Names")
        time.sleep(1.5)
        shown = guardians.lines(W, "Cardinal Contact")
        shot("names-gtk-11-names-sheet.png")
        check("the names sheet says Saved as, Introduce as and Calls themselves, each with its name",
              all(w in shown for w in ("Saved as", "Robert", "Introduce as", "Bob from the shop",
                                       "Calls themselves", "“Bo Builder”", "Your contact")))
        tap("Done")
        guardians.until_true(lambda: "Saved as" not in guardians.lines(W, "Cardinal Contact"), 10)
        time.sleep(0.5)
        # Cy calls himself Robert, which is what Ana calls Bo: taken up
        # with no name of hers, he is shown by his own, and both are warned
        # of (D141).
        cy = Person(root, "Cy")
        people.append(cy)
        cy.cli("init", "--yes", "--name", "Robert")
        until(lambda: cy.ask({"cmd": "status"}).get("mounted"), "Cy mounts")
        code = cy.ask({"cmd": "invite", "address": f"127.0.0.1:{cy.port}"})["code"]
        took = ana.ask({"cmd": "accept", "code": code})
        check("taken up with no name, Cy is shown by the name he gives himself, as his, and warned of",
              took.get("own") is False and took.get("name") == "Robert" and bool(took.get("same_name")))
        until(lambda: any(c.get("not_contact") is None and c["name"] == "Robert" and not c["own"]
                          for c in ana.ask({"cmd": "contacts"})["contacts"]), "Ana lists Cy", 20)
        until(lambda: "“Robert”" in guardians.lines(W, "Cardinal Contact"), "the list shows Cy", 20)
        shown = guardians.lines(W, "Cardinal Contact")
        shot("names-gtk-12-same-name.png")
        check("the list leads with Cy's own name in quotation marks", "“Robert”" in shown)
        check("and says Same name as, beside both",
              len([w for w in shown if w.startswith("Same name as")]) >= 2)
        # A group: Bo leads with Introduce as; his message says so, with
        # the warning in brackets, and the name he gives himself beneath.
        # Ana calls Cy Rob first: a message says only the name its writer
        # is shown by, so two shown as Robert could not be told apart in
        # it (node 1 of the report).
        cy_id = next(c["identity"] for c in ana.ask({"cmd": "contacts"})["contacts"] if not c["own"])
        ana.ask({"cmd": "contact", "who": bytes.fromhex(cy_id), "name": "Rob"})
        bo_id = next(c["identity"] for c in ana.ask({"cmd": "contacts"})["contacts"]
                     if c.get("suggested") == "Bo Builder")
        porch = ana.ask({"cmd": "group-create", "name": "Porch",
                         "people": [bytes.fromhex(bo_id), bytes.fromhex(cy_id)]})["group"]
        for p in (bo, cy):
            until(lambda: any(o["group"] == porch for o in p.ask({"cmd": "groups"})["offers"]),
                  f"{p.name} is offered Porch", 90)
            p.ask({"cmd": "group-join", "group": bytes.fromhex(porch)})
        until(lambda: len([m for m in bo.ask({"cmd": "group-members", "group": bytes.fromhex(porch)})
                           ["members"] if not m.get("left")]) >= 3, "Bo sees Porch whole", 40)
        bo.ask({"cmd": "say", "group": bytes.fromhex(porch), "text": "hello porch"})
        until(lambda: any(m["text"] == "hello porch" for m in
                          ana.ask({"cmd": "messages", "group": bytes.fromhex(porch)})["messages"]),
              "Ana has Bo's message", 40)
        tap("Porch")
        time.sleep(2.5)
        shown = guardians.lines(W, "Cardinal Contact")
        shot("names-gtk-13-group-message.png")
        led = [w for w in shown if w.startswith("Bob from the shop")]
        check("in the group, Bo's message leads with Introduce as", bool(led))
        check("with the same-name warning beside it, in brackets",
              any("(Same name as" in w for w in led))
        check("and the name he gives himself beneath it, in quotation marks", "“Bo Builder”" in shown)
        # People you have seen: Ana's contacts, marked.
        tap("Menu")
        time.sleep(0.6)
        tap("People you have seen")
        time.sleep(1.5)
        shown = guardians.lines(W, "Cardinal Contact")
        shot("names-gtk-14-people-seen.png")
        check("People you have seen lists Ana's contacts, each with the check mark",
              "Robert" in shown and "Rob" in shown and shown.count("✓") >= 2)
        tap("Done")
        # D283: Ana gives Cy no name of hers again, so the service shows
        # both as Robert; each message says whose it is (`author`), and the
        # window tells them apart.
        ana.ask({"cmd": "contact", "who": bytes.fromhex(cy_id), "name": ""})
        until(lambda: next(c for c in ana.ask({"cmd": "contacts"})["contacts"]
                           if c["identity"] == cy_id)["name"] == "Robert", "Cy is Robert again", 20)
        cy.ask({"cmd": "say", "group": bytes.fromhex(porch), "text": "hello from cy"})
        both = lambda: [m for m in ana.ask({"cmd": "messages", "group": bytes.fromhex(porch)})["messages"]  # noqa: E731
                        if m["text"] in ("hello porch", "hello from cy")]
        until(lambda: len(both()) == 2, "Ana has Cy's message", 40)
        ms = both()
        check("the service shows both by one name, each with its writer (`author`, D283)",
              len({m.get("from") for m in ms}) == 1 and len({m.get("author") for m in ms}) == 2
              and all(m.get("author") for m in ms))
        tap("Porch")
        time.sleep(2.5)
        shown = guardians.lines(W, "Cardinal Contact")
        shot("names-gtk-13b-same-name-apart.png")
        check("and the window tells them apart: Bo's leads with Introduce as, Cy's with his own, quoted",
              guardians.until_true(lambda: any(w.startswith("Bob from the shop")
                                               for w in guardians.lines(W, "Cardinal Contact"))
                                   and any(w.startswith("“Robert”") for w in guardians.lines(W, "Cardinal Contact")), 15))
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
