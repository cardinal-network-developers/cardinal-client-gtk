#!/usr/bin/env python3
"""What can be done with a message in the window, done by real clicks and keys,
and judged by what the other person's service holds: react, reply, edit, and
take back (confirmed); its actions from the keyboard (the Menu key and
Shift+F10); the conversation's text size from the keyboard (Ctrl+plus,
Ctrl+0), kept per device; files each way. Same isolation as scene.py.
"""
import os
import shutil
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
DISPLAY = scene.xdisplay(":94")
# The window says where its buttons and lines are, by their words
# (scripts/words.py).
W = None


def tap(words, window="Cardinal Contact", nth=0):
    guardians.tap(W, words, window, nth=nth)


def place(words, label=True):
    """Where the line `words` is in the conversation (not the list of
    chats, whose preview may say the same), once two reports agree."""
    end = time.time() + 20
    last = None
    while time.time() < end:
        hits = [p for p in guardians.found(W, words, "Cardinal Contact", sensitive=None, label=label)
                if p["x"] > 330]
        if hits:
            at = (int(hits[0]["x"]), int(hits[0]["y"]))
            if at == last:
                return at
            last = at
            time.sleep(0.5)
            continue
        time.sleep(0.2)
    shot(f"stopped-{words[:12]}.png")
    raise TimeoutError(f"nothing shows {words!r}")


results = []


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


def from_(at, offset):
    return (at[0] + offset[0], at[1] + offset[1])


def shot(name):
    subprocess.run(["import", "-display", DISPLAY, "-window", "root", str(OUT / name)], timeout=20)


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    root = tempfile.mkdtemp(prefix="cm", dir=scene.TMP)
    people, xvfb, client = [], None, None
    try:
        ana, ben = Person(root, "Ana"), Person(root, "Ben")
        people = [ana, ben]
        for p in people:
            p.cli("init", "--yes", "--name", p.name)
            until(lambda: p.ask({"cmd": "status"}).get("mounted"), f"{p.name} mounts")
        code = ana.ask({"cmd": "invite", "address": f"127.0.0.1:{ana.port}", "name": "Ana"})["code"]
        ben.cli("accept", code, "--name", "Ana")
        until(lambda: ana.ask({"cmd": "contacts"})["contacts"], "met")
        ben.cli("say", "Ana", "lunch?")
        until(lambda: ana.ask({"cmd": "messages", "who": "Ben"})["messages"], "it arrives")
        said = lambda: ben.ask({"cmd": "messages", "who": "Ana"})["messages"]
        lunch = said()[0]["id"]

        xvfb = subprocess.Popen(["Xvfb", DISPLAY, "-screen", "0", "1120x720x24", "-nolisten", "tcp"],
                                stderr=subprocess.DEVNULL)
        time.sleep(0.6)
        env = {**os.environ, "DISPLAY": DISPLAY, "GDK_BACKEND": "x11", "GSK_RENDERER": "cairo",
               "CARDINAL2_SOCKET": str(ana.sock), "NO_AT_BRIDGE": "1", "XDG_DATA_HOME": str(Path(root) / "data"), "XDG_CACHE_HOME": str(Path(root) / "cache"),
               "CARDINAL_UI_ALWAYS_ACTIVE": "1", "CARDINAL_UI_OPEN": "person:Ben",
               "CARDINAL_UI_PICK": str(Path(root) / "plans.pdf"),
               "CARDINAL_UI_SAVE_DIR": str(Path(root) / "saved"),
               "CARDINAL_UI_PLACES": str(Path(root) / "places.json")}
        global W
        W = Win(DISPLAY, Path(root) / "places.json", xdo, OUT)
        guardians.call.OUT = OUT
        env.pop("WAYLAND_DISPLAY", None)
        client = subprocess.Popen([CLIENT], env=env, stdout=subprocess.DEVNULL,
                                  stderr=subprocess.PIPE, text=True)
        time.sleep(2)
        win = xdo("search", "--name", "^Cardinal Contact$").split()
        if win:
            xdo("windowfocus", win[0])
        shot("messages-1.png")

        # From the keyboard: the message takes the keyboard, and the Menu
        # key, or Shift+F10, opens what can be done with it.
        click(place("lunch?"))
        xdo("key", "shift+F10")
        check("Shift+F10 on a message opens its actions",
              guardians.until_true(lambda: guardians.found(W, "Reply", "Cardinal Contact"), 5))
        shot("messages-1b-keyboard-menu.png")
        xdo("key", "Escape")
        guardians.until_true(lambda: not guardians.found(W, "Reply", "Cardinal Contact"), 5)
        click(place("lunch?"))
        xdo("key", "Menu")
        check("and so does the Menu key",
              guardians.until_true(lambda: guardians.found(W, "Reply", "Cardinal Contact"), 5))
        xdo("key", "Escape")
        guardians.until_true(lambda: not guardians.found(W, "Reply", "Cardinal Contact"), 5)

        # The conversation's text size, from the keyboard, kept per device.
        kept = Path(root) / "data/cardinal2-gtk/text-size"
        xdo("key", "ctrl+plus")
        check("Ctrl+plus makes the conversation's text larger, and says so",
              guardians.until_true(lambda: "Text size 115%" in guardians.lines(W, "Cardinal Contact"), 5))
        check("kept on this device", guardians.until_true(
            lambda: kept.exists() and kept.read_text().strip() == "115", 5))
        shot("messages-1c-text-115.png")
        xdo("key", "ctrl+0")
        check("Ctrl+0 gives the system's size back",
              guardians.until_true(lambda: kept.read_text().strip() == "100", 5))

        click(place("lunch?"), 3)
        shot("messages-2-menu.png")
        tap("👍")
        until(lambda: any(r["text"] == "👍" for r in said()[0]["reactions"]), "the reaction", 10)
        check("a reaction from the menu reaches the other person", True)
        time.sleep(0.8)
        shot("messages-2b-reacted.png")

        click(place("lunch?"), 3)
        tap("Reply")
        xdo("type", "--delay", "6", "yes")
        xdo("key", "Return")
        until(lambda: len(said()) == 2, "the reply", 10)
        check("a reply names what it answers", said()[1]["reply_to"] == lunch)
        time.sleep(0.8)
        shot("messages-3-reply.png")
        click(place("yes"), 3)
        shot("messages-4-own-menu.png")
        tap("Edit")
        xdo("key", "ctrl+a")
        xdo("type", "--delay", "6", "yes, at noon")
        xdo("key", "Return")
        until(lambda: said()[1]["text"] == "yes, at noon", "the edit", 10)
        check("an edit from the window reaches the other person", said()[1]["edited"] is True)
        time.sleep(0.8)
        shot("messages-5-edited.png")

        click(place("yes, at noon"), 3)
        tap("Delete for everyone")
        check("Delete for everyone asks first", guardians.until_true(
            lambda: "Delete for everyone?" in guardians.lines(W, "Cardinal Contact"), 5) and len(said()) == 2)
        shot("messages-5b-delete-asks.png")
        tap("Delete")
        until(lambda: len(said()) == 1, "the delete", 10)
        check("taking a message back takes it from the other person too", True)
        time.sleep(0.8)
        tap("👍")
        until(lambda: not said()[0]["reactions"], "the reaction taken back", 10)
        check("clicking one's own reaction takes it back", True)
        time.sleep(0.8)
        shot("messages-6-after.png")

        # Files, each way.
        notes = Path(root) / "notes.txt"
        notes.write_bytes(b"what we said\n" * 5000)
        (Path(root) / "saved").mkdir()
        ben.ask({"cmd": "say", "who": "Ana", "text": "the notes", "attach": [str(notes)]})
        until(lambda: len(ana.ask({"cmd": "messages", "who": "Ben"})["messages"]) == 2, "the file", 10)
        time.sleep(1)
        shot("messages-7-file.png")
        tap("Save")
        saved = Path(root) / "saved" / "notes.txt"
        until(lambda: saved.exists(), "the file saved", 15)
        check("saving a file from the window gives it whole", saved.read_bytes() == notes.read_bytes())

        plans = Path(root) / "plans.pdf"
        plans.write_bytes(bytes(range(256)) * 2000)
        for _ in range(3):
            tap("Add a photo or file")
            if guardians.until_true(lambda: guardians.found(W, "File", "Cardinal Contact"), 3):
                break
        tap("File")
        xdo("type", "--delay", "6", "the plans")
        xdo("key", "Return")
        sent = lambda: [m for m in said() if m["text"] == "the plans" and m["attachments"]]
        until(sent, "the plans", 15)
        got = Path(root) / "got.pdf"
        ben.ask({"cmd": "save-attachment", "who": "Ana", "id": sent()[0]["id"], "index": 0, "to": str(got)})
        check("a file attached in the window reaches the other person", got.read_bytes() == plans.read_bytes())
        time.sleep(0.8)
        shot("messages-8-sent-file.png")
    except (TimeoutError, SystemExit) as e:
        check(f"timed out: {e}", False)
    finally:
        if client:
            client.terminate()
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
