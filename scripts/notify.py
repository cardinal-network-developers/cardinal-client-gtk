#!/usr/bin/env python3
"""The window as a messaging app: closed, it keeps running and tells of new
messages and calls as desktop notifications; started again, the one already
running shows itself. Judged by what the services hold and by what reached a
stand-in notification server, which shows nothing: the run has a session
bus of its own (scene.py), on which this script's own server owns
org.freedesktop.Notifications, notes each notification, and invokes an
action as a person's click on it would, with the ActionInvoked signal.
Same isolation as scene.py; sounds go to a stand-in that notes them.

    scripts/notify.py [shots-directory]
"""
import json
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
import scene
from scene import CLIENT, Person, until
import guardians
from words import Win

TOOLS = scene.HERE.parent / ".tools/root"
OUT = Path(out_arg or scene.HERE / "shots")
DISPLAY = scene.xdisplay(":92")
results = []

# Where things are in a 1120x720 window with Yaru, no window manager.
CLOSE = (1092, 29)      # the header bar's close button, top right

# A notification server that shows nothing. It notes what it is sent, one
# JSON line each, and on Test.Invoke says an action was clicked.
FAKE = r'''
import json, sys
from gi.repository import Gio, GLib
log = open(sys.argv[1], "a", buffering=1)
XML = """<node>
<interface name="org.freedesktop.Notifications">
  <method name="Notify"><arg type="s" direction="in"/><arg type="u" direction="in"/>
    <arg type="s" direction="in"/><arg type="s" direction="in"/><arg type="s" direction="in"/>
    <arg type="as" direction="in"/><arg type="a{sv}" direction="in"/><arg type="i" direction="in"/>
    <arg type="u" direction="out"/></method>
  <method name="CloseNotification"><arg type="u" direction="in"/></method>
  <method name="GetCapabilities"><arg type="as" direction="out"/></method>
  <method name="GetServerInformation"><arg type="s" direction="out"/><arg type="s" direction="out"/>
    <arg type="s" direction="out"/><arg type="s" direction="out"/></method>
  <signal name="NotificationClosed"><arg type="u"/><arg type="u"/></signal>
  <signal name="ActionInvoked"><arg type="u"/><arg type="s"/></signal>
</interface>
<interface name="test.Fake">
  <method name="Invoke"><arg type="u" direction="in"/><arg type="s" direction="in"/></method>
</interface>
</node>"""
PATH = "/org/freedesktop/Notifications"
IFACE = "org.freedesktop.Notifications"
state = {"next": 1, "open": set()}

def call(conn, sender, path, iface, method, params, inv):
    if method == "Notify":
        app, replaces, icon, summary, body, actions, hints, timeout = params.unpack()
        nid = replaces if replaces in state["open"] else state["next"]
        if nid == state["next"]:
            state["next"] += 1
        state["open"].add(nid)
        hints = {k: v for k, v in hints.items() if k != "image-data"}
        log.write(json.dumps({"op": "notify", "id": nid, "replaces": replaces, "app": app,
                              "summary": summary, "body": body,
                              "actions": dict(zip(actions[0::2], actions[1::2])),
                              "hints": hints}, default=str) + "\n")
        inv.return_value(GLib.Variant("(u)", (nid,)))
    elif method == "CloseNotification":
        nid, = params.unpack()
        log.write(json.dumps({"op": "close", "id": nid}) + "\n")
        if nid in state["open"]:
            state["open"].discard(nid)
            conn.emit_signal(None, PATH, IFACE, "NotificationClosed", GLib.Variant("(uu)", (nid, 3)))
        inv.return_value(None)
    elif method == "GetCapabilities":
        inv.return_value(GLib.Variant("(as)", (["actions", "body"],)))
    elif method == "GetServerInformation":
        inv.return_value(GLib.Variant("(ssss)", ("stand-in", "test", "1", "1.2")))
    elif method == "Invoke":
        nid, action = params.unpack()
        log.write(json.dumps({"op": "invoke", "id": nid, "action": action}) + "\n")
        conn.emit_signal(None, PATH, IFACE, "ActionInvoked", GLib.Variant("(us)", (nid, action)))
        # As a desktop does, the notification goes once clicked.
        state["open"].discard(nid)
        conn.emit_signal(None, PATH, IFACE, "NotificationClosed", GLib.Variant("(uu)", (nid, 2)))
        inv.return_value(None)

def acquired(conn, name):
    log.write(json.dumps({"op": "ready"}) + "\n")

node = Gio.DBusNodeInfo.new_for_xml(XML)
def bus_acquired(conn, name):
    for i in node.interfaces:
        conn.register_object(PATH, i, call, None, None)
Gio.bus_own_name(Gio.BusType.SESSION, "org.freedesktop.Notifications",
                 Gio.BusNameOwnerFlags.NONE, bus_acquired, acquired, None)
GLib.MainLoop().run()
'''


def check(what, ok):
    results.append((what, bool(ok)))
    print(("PASS  " if ok else "FAIL  ") + what, flush=True)


def xdo(*args):
    env = {**os.environ, "DISPLAY": DISPLAY, "LD_LIBRARY_PATH": str(TOOLS / "usr/lib/x86_64-linux-gnu")}
    r = subprocess.run([str(TOOLS / "usr/bin/xdotool"), *map(str, args)], env=env,
                       capture_output=True, text=True, timeout=10)
    return r.stdout.strip()


def click(at):
    xdo("mousemove", at[0], at[1], "click", 1)
    time.sleep(0.4)


def shot(name):
    subprocess.run(["import", "-display", DISPLAY, "-window", "root", str(OUT / name)], timeout=20)


def key(name):
    xdo("key", name)
    time.sleep(0.25)


# The window says where its buttons are, by their words (scripts/words.py).
W = None


def tap(words):
    guardians.tap(W, words, "Cardinal Contact")


def shown():
    """Whether the window is on the screen."""
    return bool(xdo("search", "--onlyvisible", "--name", "^Cardinal Contact$"))


class Server:
    def __init__(self, root):
        self.log = Path(root) / "notifications.jsonl"
        self.log.touch()
        self.proc = subprocess.Popen(["/usr/bin/python3", "-c", FAKE, str(self.log)],
                                     stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        until(lambda: any(e["op"] == "ready" for e in self.events()), "the notification server")

    def events(self):
        return [json.loads(line) for line in self.log.read_text().splitlines() if line.strip()]

    def notes(self, since=0):
        return [e for e in self.events()[since:] if e["op"] == "notify"]

    def closed(self, nid, since=0):
        return any(e["op"] == "close" and e["id"] == nid for e in self.events()[since:])

    def mark(self):
        return len(self.events())

    def invoke(self, nid, action):
        subprocess.run(["gdbus", "call", "--session", "--dest", "org.freedesktop.Notifications",
                        "--object-path", "/org/freedesktop/Notifications",
                        "--method", "test.Fake.Invoke", str(nid), action],
                       capture_output=True, timeout=10)

    def stop(self):
        self.proc.terminate()
        self.proc.wait(5)


def action(note, label):
    return next((k for k, v in note["actions"].items() if v == label), None)


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    root = tempfile.mkdtemp(prefix="cn", dir=scene.TMP)
    people, procs, xvfb, server = [], [], None, None
    sounds = Path(root) / "sounds"
    player = Path(root) / "play"
    player.write_text(f"#!/bin/sh\necho \"$*\" >> {sounds}\n")
    player.chmod(0o755)
    try:
        server = Server(root)
        ana, sam = Person(root, "Ana"), Person(root, "Sam")
        people = [ana, sam]
        for p in people:
            p.cli("init", "--yes", "--name", p.name)
            until(lambda: p.ask({"cmd": "status"}).get("mounted"), f"{p.name} mounts")
        code = ana.ask({"cmd": "invite", "address": f"127.0.0.1:{ana.port}", "name": "Ana"})["code"]
        sam.cli("accept", code, "--name", "Ana")
        until(lambda: ana.ask({"cmd": "contacts"})["contacts"] and
              ana.ask({"cmd": "contacts"})["contacts"][0]["connected"], "connected")
        sam_id = ana.ask({"cmd": "conversations"})["conversations"][0]["id"]

        def unread():
            return ana.ask({"cmd": "conversations"})["conversations"][0]["unread"]

        def sam_says(text):
            n = len(ana.ask({"cmd": "messages", "who": sam_id})["messages"])
            sam.cli("say", "Ana", text)
            until(lambda: len(ana.ask({"cmd": "messages", "who": sam_id})["messages"]) > n, "it arrives")

        # Written before the window ever ran: not told of.
        sam_says("From before")

        xvfb = subprocess.Popen(["Xvfb", DISPLAY, "-screen", "0", "1120x720x24", "-nolisten", "tcp"],
                                stderr=subprocess.DEVNULL)
        time.sleep(0.6)
        env = {**os.environ, "DISPLAY": DISPLAY, "GDK_BACKEND": "x11", "GSK_RENDERER": "cairo",
               "CARDINAL2_SOCKET": str(ana.sock), "CARDINAL_UI_UNIQUE": "1", "NO_AT_BRIDGE": "1",
               "XDG_DATA_HOME": str(ana.home / "data"), "XDG_CACHE_HOME": str(ana.home / "cache"), "XDG_CONFIG_HOME": str(ana.home / "config"),
               "CARDINAL_UI_ALWAYS_ACTIVE": "1", "GTK_A11Y": "none",
               "CARDINAL_UI_SOUND": str(player),
               # A call answered here sends a tone, and opens no sound device.
               "CARDINAL_UI_AUDIO": f"tone:440:{root}/heard.json",
               "CARDINAL_UI_PLACES": str(Path(root) / "places.json")}
        env.pop("WAYLAND_DISPLAY", None)
        global W
        W = Win(DISPLAY, Path(root) / "places.json", xdo, OUT)
        guardians.call.OUT = OUT

        def start(*args):
            p = subprocess.Popen([CLIENT, *args], env=env, stdout=subprocess.DEVNULL,
                                 stderr=subprocess.PIPE, text=True)
            procs.append(p)
            return p

        client = start()
        until(shown, "the window shows", 10)
        time.sleep(2.5)
        shot("notify-1-window.png")
        check("the backlog at first start is not told of", server.notes() == [])
        check("a desktop entry is made where there is none, so GNOME can name the app",
              (ana.home / "data/applications/network.cardinal.Client2.desktop").exists())

        # Closed, it goes on.
        click(CLOSE)
        until(lambda: not shown(), "the window goes", 5)
        time.sleep(0.5)
        check("closing the window hides it, and the program keeps running", client.poll() is None)

        mark = server.mark()
        sam_says("Lunch at noon?")
        until(lambda: server.notes(mark), "a notification", 10)
        first = server.notes(mark)[0]
        print("notified:", json.dumps(first))
        check("a message from Sam is told of, with his name and what he said",
              first["summary"] == "Sam" and first["body"].split("\n")[0] == "Lunch at noon?")
        check("it offers Mark as read and Open", set(first["actions"].values()) >= {"Mark as read", "Open"}
              and "default" in first["actions"])
        check("it is a message, from this app", first["hints"].get("category") == "im.received"
              and first["hints"].get("desktop-entry") == "network.cardinal.Client2")
        until(lambda: sounds.exists() and "message-new-instant" in sounds.read_text(), "a sound", 5)
        check("with the sound theme's new message sound", True)

        mark = server.mark()
        sam_says("Or one?")
        until(lambda: server.notes(mark), "a second notification", 10)
        second = server.notes(mark)[0]
        check("a second message replaces the first notification",
              second["replaces"] == first["id"] and second["id"] == first["id"])
        check("and says the newest, and how many", second["body"].startswith("Or one?")
              and second["body"].endswith("new messages"))

        mark = server.mark()
        server.invoke(second["id"], action(second, "Mark as read"))
        until(lambda: unread() == 0, "marked read", 10)
        check("Mark as read marks it read", True)
        check("the program is still running, with no window", client.poll() is None and not shown())
        time.sleep(1)
        check("and nothing new is told", server.notes(mark) == [])

        mark = server.mark()
        sam_says("Bring the map")
        until(lambda: server.notes(mark), "a third notification", 10)
        third = server.notes(mark)[0]
        mark = server.mark()
        ana.ask({"cmd": "mark-read", "who": sam_id})
        until(lambda: server.closed(third["id"], mark), "withdrawn", 10)
        check("read elsewhere, the notification is withdrawn", True)

        mark = server.mark()
        sam_says("Are you there?")
        until(lambda: server.notes(mark), "a fourth notification", 10)
        fourth = server.notes(mark)[0]
        server.invoke(fourth["id"], "default")
        until(shown, "the window comes back", 10)
        until(lambda: unread() == 0, "read on the screen", 10)
        time.sleep(0.8)
        shot("notify-2-opened.png")
        check("clicking a notification opens the window on that conversation, which reads it", True)

        mark = server.mark()
        sam_says("Good, see you")
        until(lambda: unread() == 0, "read on the screen again", 10)
        time.sleep(1.5)
        check("a message in the conversation open in front is not told of", server.notes(mark) == [])

        # Started again, the one running shows itself.
        click(CLOSE)
        until(lambda: not shown(), "the window goes again", 5)
        again = start("--background")
        check("started again at login, it leaves the one running as it is",
              again.wait(10) == 0 and not shown())
        again = start()
        check("started again, it hands over and ends", again.wait(10) == 0)
        until(shown, "the window shows again", 10)
        check("and the window already running shows itself", client.poll() is None)

        # Open at login, in Preferences › General.
        autostart = ana.home / "config/autostart/network.cardinal.Client2.desktop"
        key("ctrl+comma")
        time.sleep(1.2)
        shot("notify-3-menu.png")
        tap("Open at login")
        until(autostart.exists, "an entry to open at login", 5)
        entry = autostart.read_text()
        check("Open at login writes an autostart entry that starts with no window",
              "--background" in entry.split("Exec=", 1)[1].splitlines()[0])
        tap("Open at login")
        until(lambda: not autostart.exists(), "no entry to open at login", 5)
        check("and switched off, removes it", True)
        key("Escape")
        time.sleep(0.6)

        # A ring, offering video as every ring from a client that can do
        # video does: offered is not asked for, so it says nothing of video.
        click(CLOSE)
        until(lambda: not shown(), "hidden for the call", 5)
        mark = server.mark()
        sam.ask({"cmd": "call-start", "who": sam.ask({"cmd": "conversations"})["conversations"][0]["id"],
                 "format_names": ["voice 1", "video vp8 1"]})
        until(lambda: server.notes(mark), "the ring", 10)
        ring = server.notes(mark)[0]
        print("ring:", json.dumps(ring))
        check("a call rings as a notification: Sam is calling",
              ring["summary"] == "Sam is calling")
        check("a ring offering video says nothing of video: 'Cardinal Contact call'",
              ring["body"] == "Cardinal Contact call" and "video" not in ring["summary"])
        check("urgent, with Answer and Decline", int(ring["hints"].get("urgency", 0)) == 2 and
              set(ring["actions"].values()) >= {"Answer", "Decline"})
        until(lambda: "phone-incoming-call" in sounds.read_text(), "the ring sound", 5)
        check("with the sound theme's ring", True)
        mark = server.mark()
        server.invoke(ring["id"], action(ring, "Decline"))
        until(lambda: sam.ask({"cmd": "call"})["call"] is None, "declined", 10)
        check("Decline ends the call", ana.ask({"cmd": "call"})["call"] is None)
        time.sleep(1.5)
        check("and a call declined is not missed",
              not any("Missed" in n["summary"] for n in server.notes(mark)))

        mark = server.mark()
        sam.ask({"cmd": "call-start", "who": sam.ask({"cmd": "conversations"})["conversations"][0]["id"]})
        until(lambda: server.notes(mark), "the second ring", 10)
        ring2 = server.notes(mark)[0]
        time.sleep(1)
        sam.ask({"cmd": "call-end"})
        until(lambda: server.closed(ring2["id"], mark), "the ring withdrawn", 10)
        check("a ring that ends is withdrawn", True)
        until(lambda: any(n["summary"] == "Missed call from Sam" for n in server.notes(mark)), "missed", 10)
        missed = next(n for n in server.notes(mark) if n["summary"] == "Missed call from Sam")
        check("one not answered is told of as missed, with Call back",
              "Call back" in missed["actions"].values())

        # Answer, from the notification.
        mark = server.mark()
        sam.ask({"cmd": "call-start", "who": sam.ask({"cmd": "conversations"})["conversations"][0]["id"]})
        until(lambda: server.notes(mark), "the third ring", 10)
        ring3 = [n for n in server.notes(mark) if n["summary"] == "Sam is calling"][0]
        server.invoke(ring3["id"], action(ring3, "Answer"))
        until(lambda: (ana.ask({"cmd": "call"})["call"] or {}).get("state") == "live", "answered", 10)
        check("Answer takes the call, and shows the window", shown())
        time.sleep(1)
        shot("notify-4-answered.png")
        sam.ask({"cmd": "call-end"})
        until(lambda: ana.ask({"cmd": "call"})["call"] is None, "hung up", 10)
        time.sleep(1.5)
        check("a call answered is not missed",
              not any("Missed" in n["summary"] for n in server.notes(mark)))

        # The one who calls hears it ring too, until it is answered.
        ana.ask({"cmd": "call-start", "who": ana.ask({"cmd": "conversations"})["conversations"][0]["id"]})
        until(lambda: "phone-outgoing-calling" in sounds.read_text(), "the ringing tone", 10)
        check("whoever calls hears it ring", True)
        ana.ask({"cmd": "call-end"})
        until(lambda: ana.ask({"cmd": "call"})["call"] is None, "the call given up", 10)

        # What was told of is not told again after a restart.
        click(CLOSE)
        until(lambda: not shown(), "hidden before quitting", 5)
        mark = server.mark()
        sam_says("One more thing")
        until(lambda: server.notes(mark), "the last notification", 10)
        again = start()
        until(shown, "shown to quit", 10)
        # Shown, it reads what it shows: quit before that, the message would
        # still be new, and rightly counted with the next.
        until(lambda: not any(c["unread"] for c in ana.ask({"cmd": "conversations"})["conversations"]),
              "read once shown", 20)
        xdo("windowfocus", xdo("search", "--onlyvisible", "--name", "^Cardinal Contact$").split()[0])
        xdo("key", "ctrl+q")
        check("Quit (Ctrl+Q) ends the program", client.wait(10) == 0)
        mark = server.mark()
        client = start("--background")
        time.sleep(4)
        check("started at login it shows no window, and keeps running",
              not shown() and client.poll() is None)
        check("and what was told of before is not told again",
              not any(n["body"].startswith("One more thing") for n in server.notes(mark)))
        mark = server.mark()
        sam_says("After the restart")
        until(lambda: server.notes(mark), "a notification after the restart", 10)
        check("while what is new is", server.notes(mark)[0]["body"] == "After the restart"
              or print("  told of:", server.notes(mark)))
    finally:
        for p in procs:
            if p.poll() is None:
                p.terminate()
            try:
                _, err = p.communicate(timeout=6)
                for line in (err or "").splitlines():
                    if "CRITICAL" in line or "panicked" in line or "WARNING" in line:
                        print("client:", line[:160])
            except subprocess.TimeoutExpired:
                p.kill()
                p.wait()
        if xvfb:
            xvfb.terminate()
            xvfb.wait(5)
        for p in people:
            p.stop()
        if server:
            server.stop()
        time.sleep(0.3)
        shutil.rmtree(root, ignore_errors=True)
    failed = [w for w, ok in results if not ok]
    print(f"{len(results) - len(failed)} passed, {len(failed)} failed")
    return 1 if failed or not results else 0


if __name__ == "__main__":
    sys.exit(main())
