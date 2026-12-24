#!/usr/bin/env python3
"""The window, driven by real clicks and keys, and judged by the daemon.

What the person did is checked against what the service holds, never against
what the window shows, so a window that only looks right fails. Uses xdotool
from ../.tools (unpacked, not installed). Same isolation as scene.py.
"""
import os
import shutil
import subprocess
import sys
import tempfile
import time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
sys.argv = sys.argv[:1]
import scene
from scene import CLIENT, Person, until
import guardians
from words import Win

TOOLS = scene.HERE.parent / ".tools/root"
DISPLAY = scene.xdisplay(":98")
# The window says where its buttons are, by their words (scripts/words.py).
W = None


def tap(words, nth=0, secs=20):
    guardians.tap(W, words, nth=nth, secs=secs)


def xdo(*args):
    env = {**os.environ, "DISPLAY": DISPLAY, "LD_LIBRARY_PATH": str(TOOLS / "usr/lib/x86_64-linux-gnu")}
    r = subprocess.run([str(TOOLS / "usr/bin/xdotool"), *map(str, args)], env=env,
                       capture_output=True, text=True, timeout=10)
    return r.stdout.strip()


def click(at):
    xdo("mousemove", at[0], at[1], "click", 1)
    time.sleep(0.35)


def type_text(text):
    xdo("type", "--delay", "6", text)
    time.sleep(0.2)


def key(name):
    xdo("key", name)
    time.sleep(0.2)


results = []


def first_run(root, out, env):
    """A person with no command line sets up in the window."""
    fresh = Person(root, "Fresh")
    client = subprocess.Popen([CLIENT], env={**env, "CARDINAL2_SOCKET": str(fresh.sock)},
                              stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    try:
        time.sleep(2)
        win = xdo("search", "--name", "^Cardinal Contact$").split()
        if win:
            xdo("windowfocus", win[0])
        shot(out / "first-run-1.png")
        check("a device with no owner opens on setup", fresh.ask({"cmd": "status"})["identity"] is None)
        tap("Your name")
        type_text("Maria")
        tap("This is my first device")
        time.sleep(0.8)
        # no picture of the words
        check("nothing is saved before the words are proved", fresh.ask({"cmd": "status"})["identity"] is None)
        tap("I have written them down")
        time.sleep(0.6)
        shot(out / "first-run-3.png")
        # The words on screen are for the person. A second `setup-begin` gives
        # this script a set of its own, which the service then holds the window
        # to, so what it types can be checked.
        again = fresh.ask({"cmd": "setup-begin"})
        tap("Word", 0)
        type_text("wrongword")
        tap("Word", 1)
        type_text("wrongword")
        key("Return")
        time.sleep(0.8)
        shot(out / "first-run-4.png")
        check("wrong words save nothing", fresh.ask({"cmd": "status"})["identity"] is None)
        tap("Word", 0)
        key("ctrl+a")
        type_text(again["words"][again["ask"][0]])
        tap("Word", 1)
        key("ctrl+a")
        type_text(again["words"][again["ask"][1]])
        key("Return")
        until(lambda: fresh.ask({"cmd": "status"})["identity"] is not None, "setup finishes", 10)
        check("the right words finish setup", True)
        check("the name typed is the person's", fresh.ask({"cmd": "me"})["name"] == "Maria")
        check("and not the device's", fresh.ask({"cmd": "status"})["name"] != "Maria")
        time.sleep(1)
        shot(out / "first-run-5.png")
    finally:
        client.terminate()
        client.wait(5)
        fresh.stop()


def joining(root, out, env, ana):
    """A new device of Ana's, from its welcome page, shows a code; Ana's
    device types it and chooses that it joins as an admin. The new device
    says the power it joins at, which its service then holds."""
    new = Person(root, "Second")
    said = Path(root) / "second-said"
    client = subprocess.Popen([CLIENT], env={**env, "CARDINAL2_SOCKET": str(new.sock),
                                             "CARDINAL_UI_SAID": str(said)},
                              stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    try:
        time.sleep(2)
        win = xdo("search", "--name", "^Cardinal Contact$").split()
        if win:
            xdo("windowfocus", win[0])
        tap("I already use Cardinal Contact on another device")
        time.sleep(0.8)
        tap("This device's name")
        key("ctrl+a")
        type_text("second")
        tap("Show the code")
        until(lambda: new.ask({"cmd": "pair-status"}).get("state") == "showing", "the code shows", 15)
        showing = new.ask({"cmd": "pair-status"})
        code = showing["code"]
        time.sleep(0.5)
        shot(out / "joining-1-code.png")
        # Typed at an address the code's own list gives (D316): the one on
        # loopback, where the new device's service listens, as given.
        at = scene.reachable(showing.get("addrs"))
        check("the new device's window shows a code to type, at an address its list gives",
              bool(code) and at or print("  addrs:", showing.get("addrs")))
        typer = subprocess.Popen([scene.BIN, "pair", code, "--admin", "--at", at or ""],
                                 env=ana.env, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        seen = None
        end = time.time() + 30
        while time.time() < end and seen is None:
            st = new.ask({"cmd": "pair-status"})
            if st.get("state") in ("joining", "joined") and st.get("power"):
                seen = st["power"]
            time.sleep(0.05)
        check("the new device's service says it joins as an admin, as the typing side chose", seen == "admin")
        until(lambda: new.ask({"cmd": "status"}).get("identity"), "the new device joins", 30)
        typer.wait(30)
        until(lambda: said.exists() and "as an admin" in said.read_text(), "the window says the power", 10)
        check("the new device's window says it joined as an admin", True)
        time.sleep(0.5)
        shot(out / "joining-2-joined.png")
        mine = [d for d in new.ask({"cmd": "status"}).get("devices", []) if d.get("this")]
        check("and it holds that power", mine and mine[0].get("power") == "admin")
    finally:
        client.terminate()
        client.wait(5)
        new.stop()


def check(what, ok):
    results.append((what, bool(ok)))
    print(("PASS  " if ok else "FAIL  ") + what, flush=True)


def read_qr_now(picture):
    shot(picture)
    return read_qr(picture)


def contact(p, name):
    v = p.ask({"cmd": "contacts", "all": True})["contacts"]
    return next((c for c in v if c["name"] == name), {})


def shot(out):
    subprocess.run(["import", "-display", DISPLAY, "-window", "root", str(out)], timeout=20)


READ_QR = scene.HERE / "target/debug/examples/read_qr"


def read_qr(picture):
    """What the QR codes in a screenshot hold, read as a camera would."""
    grey = subprocess.run(["convert", str(picture), "-colorspace", "gray", "pgm:-"],
                          capture_output=True, timeout=20, check=True).stdout
    r = subprocess.run([str(READ_QR)], input=grey, capture_output=True, timeout=20, check=True)
    return r.stdout.decode().split()


def main():
    root = tempfile.mkdtemp(prefix="cd", dir=scene.TMP)
    people, xvfb, client = [], None, None
    out = Path(os.environ.get("DRIVE_SHOTS", scene.HERE / "shots"))
    out.mkdir(parents=True, exist_ok=True)
    try:
        ana, ben, sam, zoe, lea = (Person(root, n) for n in ("Ana", "Ben", "Sam", "Zoe", "Lea"))
        people = [ana, ben, sam, zoe, lea]
        for p in people:
            p.cli("init", "--yes", "--name", p.name)
            until(lambda: p.ask({"cmd": "status"}).get("mounted"), f"{p.name} mounts")
        for other in (sam, ben):
            code = ana.ask({"cmd": "invite", "address": f"127.0.0.1:{ana.port}", "name": "Ana"})["code"]
            other.cli("accept", code, "--name", "Ana")
        until(lambda: len(ana.ask({"cmd": "conversations"})["conversations"]) == 2, "contacts")
        sam.cli("say", "Ana", "first")
        time.sleep(0.4)
        ben.cli("say", "Ana", "second")
        until(lambda: sum(c["unread"] for c in ana.ask({"cmd": "conversations"})["conversations"]) == 2, "unread")

        xvfb = subprocess.Popen(["Xvfb", DISPLAY, "-screen", "0", "1120x720x24", "-nolisten", "tcp"],
                                stderr=subprocess.DEVNULL)
        time.sleep(0.6)
        places = Path(root) / "places.json"
        env = {**os.environ, "DISPLAY": DISPLAY, "GDK_BACKEND": "x11", "GSK_RENDERER": "cairo",
               "CARDINAL2_SOCKET": str(ana.sock), "NO_AT_BRIDGE": "1", "XDG_DATA_HOME": str(Path(root) / "data"), "XDG_CACHE_HOME": str(Path(root) / "cache"),
               "CARDINAL_UI_ALWAYS_ACTIVE": "1", "CARDINAL_UI_PLACES": str(places)}
        global W
        W = Win(DISPLAY, places, xdo, out)
        guardians.call.OUT = out
        env.pop("WAYLAND_DISPLAY", None)
        first_run(root, out, env)
        joining(root, out, env, ana)
        client = subprocess.Popen([CLIENT], env=env, stdout=subprocess.DEVNULL, stderr=subprocess.PIPE, text=True)
        time.sleep(2)
        win = xdo("search", "--name", "^Cardinal Contact$").split()
        check("the window opens", win)
        if win:
            xdo("windowfocus", win[0])
        time.sleep(0.3)

        # The newest conversation is first: Ben said something last.
        first = ana.ask({"cmd": "conversations"})["conversations"][0]["name"]
        check("the most recent conversation is first", first == "Ben")
        tap("Ben")
        time.sleep(0.8)
        names = {c["name"]: c["unread"] for c in ana.ask({"cmd": "conversations"})["conversations"]}
        check("opening a conversation marks only it read", names["Ben"] == 0 and names["Sam"] == 1)
        until(lambda: sam and ben.ask({"cmd": "messages", "who": "Ana"})["messages"][0]["state"] == "read",
              "ben sees read", 10)
        check("the other person sees it was read", True)

        type_text("hello from the window")
        key("Return")
        until(lambda: any(m["text"] == "hello from the window"
                          for m in ben.ask({"cmd": "messages", "who": "Ana"})["messages"]),
              "the typed message arrives", 10)
        check("a typed message reaches the other person", True)

        tap("Details")
        time.sleep(0.6)
        shot(out / "drive-about.png")
        # How they are reached is one level down, in Details › Connection.
        tap("Connection")
        time.sleep(0.6)
        shot(out / "drive-connection.png")
        check("Details › Connection says how they are reached",
              any(l.startswith("Connected") or l.startswith("Not connected")
                  for l in guardians.lines(W, "Cardinal Contact")))
        tap("Through always-on devices only")
        until(lambda: contact(ana, "Ben").get("trusted") is False, "regard changes", 5)
        check("choosing always-on devices only is kept by the service", True)
        tap("Directly")
        until(lambda: contact(ana, "Ben").get("trusted") is True, "regard changes back", 5)
        check("choosing directly is kept by the service", True)
        # Closed and opened again, Details is back at its top.
        tap("Details")
        time.sleep(0.6)
        tap("Details")
        time.sleep(0.6)

        tap("Your name for them")
        key("ctrl+a")
        type_text("Benjamin")
        key("Return")
        until(lambda: contact(ana, "Benjamin"), "renaming", 5)
        check("renaming someone is kept by the service", True)
        told = ben.ask({"cmd": "conversations"})["conversations"][0]["name"]
        check("the one renamed is told nothing", told == "Ana")
        tap("Your name for them")
        key("ctrl+a")
        type_text("Ben")
        key("Return")
        until(lambda: contact(ana, "Ben"), "renaming back", 5)
        check("and renaming back", True)

        # Picked out to be typed over, the name stays picked out while the
        # page is drawn anew under it: what is typed takes its place.
        tap("Your name for them")
        key("ctrl+a")
        ben.cli("say", "Ana", "while the name is typed")
        until(lambda: any(m["text"] == "while the name is typed"
                          for m in ana.ask({"cmd": "messages", "who": "Ben"})["messages"]), "Ben's message", 10)
        time.sleep(1.5)
        type_text("Benedict")
        key("Return")
        check("a name typed while something arrives is the name kept",
              guardians.until_true(lambda: contact(ana, "Benedict"), 5)
              or print("  the names now:", [c["name"] for c in ana.ask({"cmd": "contacts"})["contacts"]]))
        tap("Your name for them")
        key("ctrl+a")
        type_text("Ben")
        key("Return")
        until(lambda: contact(ana, "Ben"), "renaming back once more", 5)

        tap("Refuse Ben…")
        time.sleep(0.6)
        shot(out / "drive-refuse.png")
        check("refusing asks first", contact(ana, "Ben").get("refused") is False)
        tap("Refuse")
        until(lambda: contact(ana, "Ben").get("refused") is True, "refusal", 5)
        check("refusing is kept by the service", True)
        time.sleep(0.6)
        shot(out / "drive-refused.png")
        names = [c["name"] for c in ana.ask({"cmd": "conversations"})["conversations"]]
        check("a refused person leaves the list", names == ["Sam"])
        tap("Undo")
        until(lambda: contact(ana, "Ben").get("refused") is False, "undo", 5)
        check("undo brings them back", True)
        ana.cli("contact", "Ben", "refuse")
        time.sleep(0.3)

        code = zoe.ask({"cmd": "invite", "address": f"127.0.0.1:{zoe.port}", "name": "Zoe"})["code"]
        tap("New chat")
        time.sleep(0.5)
        tap("Use an invitation")
        time.sleep(0.5)
        tap("cardinal:")
        type_text(code)
        tap("Connect")
        until(lambda: any(c["name"] == "Zoe" for c in ana.ask({"cmd": "conversations"})["conversations"]),
              "invitation used in the window", 15)
        check("an invitation pasted in the window connects two people", True)

        tap("Advanced")
        tap("203.0.113.9:7171")
        type_text(f"127.0.0.1:{ana.port}")
        tap("Invite someone")
        until(lambda: ana.ask({"cmd": "invitations"})["invitations"], "an invitation made in the window", 10)
        check("the QR code waits to be asked for", not read_qr_now(out / "drive-invitation.png"))
        tap("Show QR code")
        time.sleep(0.6)
        seen = read_qr_now(out / "drive-qr.png")
        read = len(seen) == 1 and seen[0].startswith("cardinal:")
        check("the QR code shown holds an invitation", read)
        if read:
            lea.cli("accept", seen[0], "--name", "Ana")
            until(lambda: any(c["name"] == "Lea" for c in ana.ask({"cmd": "conversations"})["conversations"]),
                  "the scanned invitation used", 15)
        check("an invitation read off the screen connects two people", read)

        code_before = len(ana.ask({"cmd": "conversations"})["conversations"])
        check("the list holds the new people", code_before == 3)
        tap("Files")
        time.sleep(0.6)
        shot(out / "drive-files.png")

        sam.cli("say", "Ana", "are you there?")
        time.sleep(1)
        shot(out / "drive-news.png")
        check("news arrives with nobody asking", ana.ask({"cmd": "conversations"})["conversations"][0]["name"] == "Sam")

        # No network is seen here (scene.py), so nothing asks about one, and
        # nothing above the page moved what was clicked before.
        check("no network seen, nothing asked", ana.ask({"cmd": "network"})["ask"] is False)
        tap("Menu")
        check("the main menu offers Preferences",
              guardians.until_true(lambda: guardians.found(W, "Preferences", "Cardinal Contact"), 5))
        key("Escape")
        key("ctrl+comma")
        time.sleep(1.2)
        shot(out / "drive-settings.png")
        markers = ana.ask({"cmd": "read-markers"})
        if markers.get("ok") is False:
            check("no read-marker switch where the service has none", True)
        else:
            tap("Let others see when I've read their messages")
            until(lambda: ana.ask({"cmd": "read-markers"})["on"] is False, "read markers off", 10)
            check("Preferences, from the menu, turns read markers off", True)
            tap("Let others see when I've read their messages")
            until(lambda: ana.ask({"cmd": "read-markers"})["on"] is True, "read markers on", 10)
            check("and on", True)

        ana.proc.terminate()
        ana.proc.wait(10)
        time.sleep(2.5)
        shot(out / "drive-service-gone.png")
        check("the window survives the service going away", client.poll() is None)
    finally:
        if client:
            client.terminate()
            try:
                _, err = client.communicate(timeout=5)
                for line in err.splitlines():
                    if "panicked" in line or "CRITICAL" in line:
                        print("client:", line)
                        results.append((line, False))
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
