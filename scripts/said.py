#!/usr/bin/env python3
"""What the window says of things a real service is hard to bring to on
purpose: changes in the folder that could not be saved, some of them
undone, and a yes that
waits for an always-on device that cannot be reached; someone found on the
local network, with an always-on device named to them and one a no keeps
out, under "Is this your network?"; and settings with read markers off. A stand-in answers
the window here, not a service, with records whole, as a service of
the 2 line (0.2.0, interface 5) sends them, and nothing is judged: the
screenshots are for a person to read. One thing is: a stand-in of another
interface (the 1 line's 4) or before the 2 line's first version, whose
replies this window cannot read, is told plainly that it speaks something
this window doesn't, with nothing of updating (D132), and asked nothing
more. And of what the simplified interface brought (D102 to D113): a group
that moved on to something this software cannot follow ("This app can't
follow Garden club: it uses a format this app doesn't read", D112, D132),
a contact whose identity it cannot check, a
device of the person's on software it cannot sync with (D113), a
program asking to see one of two calendars (D105), the approvals by what
each covers, an old one covering nothing among them, and what `watch`
tells of invitations (D109, D110), which the window is judged to say,
and whose Open is judged to open the conversation the event names. Last,
what is said after a service was stopped short: the files it was saving,
and new recovery words it can no longer read, with I wrote them down.
Same isolation as scene.py.

    scripts/said.py [shots-directory]
"""
import json
import os
import shutil
import socket
import subprocess
import sys
import tempfile
import threading
import time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
out_arg = sys.argv[1] if len(sys.argv) > 1 else None
sys.argv = sys.argv[:1]
import drive
import guardians
from drive import shot, xdo
from words import Win
import scene
from scene import CLIENT
import api

OUT = Path(out_arg or scene.HERE / "shots")
# What is no longer used is no longer sent (node 554f174), and the tables
# the stand-in speaks by say so: no `public` on a group or its reach (D102),
# and no `family` on an approval (D105).
CHOIR = {"group": "cd34" * 16, "name": "Choir", "members": 3, "admin": False,
         "introductions": False, "unread": 0, "last": None, "did_not_stand": [],
         "did_not_stand_changes": [], "held_back": 0, "not_posted": 0,
         "reach": {"shared": False, "ask": False, "who": ["Eve"], "what": ["203.0.113.9:7171"],
                   "added": [], "waiting": True, "said_no": False, "set": False}}
SAM = {"id": "5a11" * 4, "name": "Sam", "trusted": True, "introductions": True, "connected": True,
       "relayed": False, "nearby": True, "unread": 0, "last": None, "own": False,
       "reach": {"shared": True, "said_no": False, "waiting": False, "named": ["Attic"]}}
NETWORK = {"known": True, "router": "02:00:5e:00:00:01", "name": None, "answered": False,
           "mine": False, "ask": True, "routers": True}
SAYS = {
    "hello": {"api": 5, "version": "0.2.0"},
    "status": {"identity": "57a9d157a9d157a9", "not_saved": 3, "not_saved_undone": 1, "devices": [],
               "network": NETWORK,
               "router": {"on": True, "this_device": True, "everywhere": True, "network": NETWORK,
                          "named": []},
               "bluetooth": {"mode": "off", "on": False, "channels_in": 0, "recognized": 0, "seen": 0,
                             "windows": 0},
               "carrying_calls": 0, "conditions": {"helps": True, "metered": False}, "conflicts": 0,
               "files_ready": True, "home": "/home/stand-in/.local/share/cardinal2",
               "inspection": {"on": False}, "left_behind": [], "listen": "0.0.0.0:7171",
               "name": "stand-in", "old": {"keep": "week"}, "peers": [], "pending_changes": False,
               "progress": {"bytes_fetched": 0, "bytes_pending": 0, "bytes_wanted": 0,
                            "files_pending": 0, "rate": 0},
               "read_markers": False, "removed": False, "retention": "a week", "spaces": [],
               "uptime_s": 60, "more": False, "redial": {"alone": False, "helps": True},
               "always_on": []},
    "conversations": {"conversations": [SAM], "more": False},
    "read-markers": {"on": False},
    "groups": {"groups": [CHOIR], "offers": [], "more": False},
    "introductions": {"introductions": [], "more": False},
    "recovery-sheet": {"hosts": [{"name": "Attic", "key": "a771" * 16},
                                {"name": "Shed", "key": "5bed" * 16}]},
    "call": {"call": None},
    "messages": {"messages": [], "more": False},
    "group-members": {"group": "cd34" * 16, "name": "Choir", "more": False, "members": [
        {"name": "You", "you": True, "role": "member", "id": "0001" * 4, "contact": False,
         "introduce": False, "left": False},
        {"name": "Bo", "contact": True, "role": "owner", "id": "b0b0" * 4, "you": False,
         "introduce": False, "left": False},
        {"name": "Eve", "shown": "Eve", "role": "member", "id": "e0e0" * 4, "you": False,
         "contact": False, "introduce": False, "left": False}]},
}


# What the simplified interface brought (api 4 on the 1 line), on the same
# stand-in, in the 2 line's words (D132).
GARDEN = dict(CHOIR, group="9a2d" * 16, name="Garden club",
              ended="This app can't follow Garden club: it uses a format this app doesn't read")
BEN_ID = "be11" * 4
BEN = {"identity": BEN_ID, "name": "Ben", "own": True, "trusted": True, "introductions": True,
       "connected": False, "relayed": False, "nearby": False, "refused": False, "category": "",
       "unreadable": "This app can't check Ben's identity: it uses a format this app doesn't read"}
BEN_CHAT = dict(SAM, id=BEN_ID, name="Ben", connected=False, nearby=False, own=True)
THIS = {"key": "7415" * 4, "name": "laptop", "online": True, "power": "root", "this": True}
PHONE = {"key": "9405" * 4, "name": "phone", "online": True, "power": "admin", "this": False,
         "old_software": True}
CHOIR_DATES, SHIFTS = "c401" * 16, "5417" * 16
QUESTION = {"asks": "space", "id": 7, "name": "Calendar", "program": "/usr/bin/cardinal-calendar",
            "what": "Calendar wants to see something of yours: Choir dates, Ben's shifts. Only the one you "
                    "pick. Any program on this device could read all of your Cardinal data.",
            "spaces": [{"name": "Choir dates", "space": CHOIR_DATES},
                       {"name": "Ben's shifts", "space": SHIFTS}]}
APPROVAL = {"change": True, "covers": "Garden", "id": "a001" * 8,
            "name": "Calendar", "program": "/usr/bin/cardinal-calendar", "revoked": False,
            "this_device": True, "space": "6a2d" * 16}
APPROVALS = [APPROVAL,
             dict(APPROVAL, change=False, covers="Choir dates", id="a002" * 8,
                  space=CHOIR_DATES, this_device=False, device="phone"),
             dict(APPROVAL, change=False, covers="Choir dates", id="a003" * 8,
                  space=CHOIR_DATES, name="Planner", program="/usr/bin/planner", revoked=True),
             {k: v for k, v in dict(APPROVAL, covers="nothing: it was made for every space of an "
                                    "application, and covers none now",
                                    id="a004" * 8).items() if k != "space"}]
SAYS_4 = dict(
    SAYS,
    hello={"api": 5, "version": "0.2.0"},
    status=dict(SAYS["status"], devices=[THIS, PHONE]),
    devices={"devices": [THIS, PHONE], "more": False},
    conversations={"conversations": [SAM, BEN_CHAT], "more": False},
    contacts={"contacts": [BEN], "more": False},
    groups={"groups": [CHOIR, GARDEN], "offers": [], "more": False},
    **{"app-questions": {"questions": [QUESTION], "more": False},
       "approvals": {"approvals": APPROVALS, "more": False}},
)
# What `watch` tells of invitations, after its first event (D109, D110),
# each naming the contact by the start of their identity, as the lists do:
# Sam reached again, and Ben, new, who calls himself Benny.
TOLD = [api.encode({0: 2, 1: bytes.fromhex(SAM["id"]), 2: "Sam"}),
        api.encode({0: 3, 1: bytes.fromhex(BEN_ID), 2: "Ben", 3: "Benny", 4: "Ben"})]


# Files the service was saving as it stopped (`status` `recovered_files`),
# and new recovery words whose key is gone (`recover` `words_unreadable`),
# in the service's own words.
UNREADABLE = "This device can no longer read your new recovery words"
SAYS_AFTER = dict(
    SAYS_4,
    status=dict(SAYS_4["status"], recovered_files=2, not_saved=0, not_saved_undone=0),
    recover={"under_way": False, "words_unreadable": UNREADABLE},
)
AFTER_FILES = "2 files were being saved when Cardinal stopped. What it had of them is in your "


def serve(listener, says=SAYS, told=()):
    def one(conn):
        with conn:
            while True:
                msg = conn.recv(api.MAX_MESSAGE + 1)
                if not msg:
                    return
                req = api.decode_request(msg)
                if req is None:
                    conn.send(api.error_reply(3, "this stand-in has no such request"))
                    continue
                cmd = req["cmd"]
                if cmd == "watch":
                    conn.send(api.encode_reply(cmd, {}))
                    conn.send(api.event(1))
                    for event in told:
                        time.sleep(1)
                        conn.send(event)
                    time.sleep(3600)
                    return
                conn.send(api.encode_reply(cmd, says.get(cmd, {})))

    while True:
        try:
            conn, _ = listener.accept()
        except OSError:
            return
        threading.Thread(target=one, args=(conn,), daemon=True).start()


def simplified(root, env):
    """The stand-in of what api 4 brought: pictures of each, and what the
    window says of what `watch` told."""
    listener = socket.socket(socket.AF_UNIX, socket.SOCK_SEQPACKET)
    listener.bind(str(root / "s4"))
    listener.listen()
    threading.Thread(target=serve, args=(listener, SAYS_4, TOLD), daemon=True).start()
    log = root / "said-4"
    places = root / "places-4.json"
    env = {**env, "CARDINAL2_SOCKET": str(root / "s4"), "CARDINAL_UI_SAID": str(log),
           "CARDINAL_UI_PLACES": str(places)}
    checks = []
    try:
        for opening, picture in (("person:Garden club", "said-4-cannot-follow.png"),
                                 ("about:Ben", "said-4-cannot-check.png"),
                                 ("devices", "said-4-other-software.png"),
                                 ("settings", "said-4-programs.png")):
            client = subprocess.Popen([CLIENT], env={**env, "CARDINAL_UI_OPEN": opening},
                                      stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
            try:
                time.sleep(3)
                if opening == "settings":
                    guardians.tap(Win(drive.DISPLAY, places, drive.xdo, OUT), "Programs")
                    time.sleep(1)
                shot(OUT / picture)
                print(OUT / picture)
                checks.append((f"the window stays up for {picture}", client.poll() is None))
            finally:
                client.terminate()
                client.wait(5)
        said = log.read_text().splitlines() if log.exists() else []
        checks.append(("what watch tells of an invitation to a contact is said (D109)",
                       "Reached Sam again." in said))
        checks.append(("and of one meant for someone else's name (D110)",
                       "You meant this for Ben. They call themselves Benny." in said))
        checks.append(("Open, on what watch told, opens the conversation it names, matched "
                       "by the start of the identity as the lists give it",
                       opens_told(env, places)))
        return checks
    finally:
        listener.close()


def after_a_stop(root, env):
    """What a service says after it was stopped short: the files it was
    saving, at the foot of the chats, and new recovery words it can no
    longer read, above them, until the person says they are on paper."""
    asked = []

    class Noting(dict):
        def get(self, cmd, default=None):
            asked.append(cmd)
            return dict.get(self, cmd, default)

    listener = socket.socket(socket.AF_UNIX, socket.SOCK_SEQPACKET)
    listener.bind(str(root / "after"))
    listener.listen()
    threading.Thread(target=serve, args=(listener, Noting(SAYS_AFTER)), daemon=True).start()
    places = root / "places-after.json"
    client = subprocess.Popen([CLIENT], env={**env, "CARDINAL2_SOCKET": str(root / "after"),
                                             "CARDINAL_UI_PLACES": str(places), "CARDINAL_UI_OPEN": ""},
                              stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    w = Win(drive.DISPLAY, places, drive.xdo, OUT)
    main = "Cardinal Contact"
    try:
        files = guardians.until_true(lambda: any(
            x.startswith(AFTER_FILES) and "\u201c(recovered)\u201d in the name." in x
            for x in guardians.lines(w, main)), 20)
        words = guardians.until_true(lambda: UNREADABLE + "." in guardians.lines(w, main)
                                     and guardians.found(w, "I wrote them down", main), 10)
        time.sleep(0.5)
        shot(OUT / "said-after-a-stop.png")
        print(OUT / "said-after-a-stop.png")
        if not (files and words):
            print("  the window said:", guardians.lines(w, main))
        if words:
            guardians.tap(w, "I wrote them down", main)
        told = guardians.until_true(lambda: "recover-words-written" in asked, 10)
        return [("files being saved as the service stopped are said, and how to tell them", files),
                ("new recovery words that cannot be read are said, with I wrote them down", words),
                ("which tells the service they are on paper", told)]
    finally:
        client.terminate()
        client.wait(5)
        listener.close()


def opens_told(env, places):
    """The window on the chats, where nothing is open: Open on the note of
    the new contact (told last) opens the conversation with Ben."""
    places.unlink(missing_ok=True)
    client = subprocess.Popen([CLIENT], env={**env, "CARDINAL_UI_OPEN": ""},
                              stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    w = Win(drive.DISPLAY, places, drive.xdo, OUT)
    try:
        if not guardians.until_true(lambda: guardians.found(w, "New chat", "Cardinal Contact"), 20):
            return False
        nothing_open = not guardians.found(w, "Details", "Cardinal Contact")
        meant = "You meant this for Ben. They call themselves Benny."
        if not guardians.until_true(lambda: meant in guardians.lines(w, "Cardinal Contact"), 10):
            print("  no note of the new contact; the window said:", guardians.lines(w, "Cardinal Contact"))
            return False
        guardians.tap(w, "Open", "Cardinal Contact", secs=5)
        opened = guardians.until_true(lambda: guardians.found(w, "Details", "Cardinal Contact"), 10)
        time.sleep(0.5)
        shot(OUT / "said-4-opened-from-note.png")
        print(OUT / "said-4-opened-from-note.png")
        shown = guardians.lines(w, "Cardinal Contact")
        ben = "Ben" in shown and "Not connected" in shown
        if not (nothing_open and opened and ben):
            print("  nothing open first:", nothing_open, "opened:", opened, "shows:", shown)
        return nothing_open and opened and ben and client.poll() is None
    finally:
        client.terminate()
        client.wait(5)


# What the window says, in place of everything, to a service it cannot read.
NOT_READ = "Cardinal Contact's service on this computer speaks something this window doesn't."


def told_not_read(root, env, hello, name):
    """A stand-in whose `hello` says `hello`: the window says only that it
    speaks something this window doesn't, as a line that can be selected,
    nothing of updating, and asks it nothing past `hello`."""
    old = dict(SAYS, hello=hello)
    asked = []
    listener = socket.socket(socket.AF_UNIX, socket.SOCK_SEQPACKET)
    listener.bind(str(root / name))
    listener.listen()
    counting = dict(old)

    class Noting(dict):
        def get(self, cmd, default=None):
            asked.append(cmd)
            return counting.get(cmd, default)

    threading.Thread(target=serve, args=(listener, Noting()), daemon=True).start()
    places = root / f"places-{name}.json"
    client = subprocess.Popen([CLIENT], env={**env, "CARDINAL2_SOCKET": str(root / name),
                                             "CARDINAL_UI_PLACES": str(places), "CARDINAL_UI_OPEN": ""},
                              stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    try:
        said, end = [], time.time() + 20
        while time.time() < end and NOT_READ not in said:
            time.sleep(0.5)
            try:
                said = [p["words"] for p in json.loads(places.read_text()) if p.get("label")]
            except (OSError, ValueError):
                pass
        time.sleep(1)
        shot(OUT / f"said-not-read-{name}.png")
        print(OUT / f"said-not-read-{name}.png")
        told = NOT_READ in said and not any("pdate" in w or "older" in w for w in said)
        if not told:
            print("  the window said:", said)
        if set(asked) - {"hello", "watch"}:
            print("  asked past hello:", sorted(set(asked)))
        return told and not set(asked) - {"hello", "watch"}
    finally:
        client.terminate()
        try:
            client.wait(5)
        except subprocess.TimeoutExpired:
            client.kill()
        listener.close()


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    root = Path(tempfile.mkdtemp(prefix="cs", dir=scene.TMP))
    xvfb, client = None, None
    listener = socket.socket(socket.AF_UNIX, socket.SOCK_SEQPACKET)
    try:
        listener.bind(str(root / "s"))
        listener.listen()
        threading.Thread(target=serve, args=(listener,), daemon=True).start()
        xvfb = subprocess.Popen(["Xvfb", drive.DISPLAY, "-screen", "0", "1120x720x24", "-nolisten", "tcp"],
                                stderr=subprocess.DEVNULL)
        time.sleep(0.6)
        env = {**os.environ, "DISPLAY": drive.DISPLAY, "GDK_BACKEND": "x11", "GSK_RENDERER": "cairo",
               "CARDINAL2_SOCKET": str(root / "s"), "NO_AT_BRIDGE": "1",
               "XDG_DATA_HOME": str(root / "data"), "XDG_CACHE_HOME": str(root / "cache"),
               "CARDINAL_UI_ALWAYS_ACTIVE": "1", "CARDINAL_UI_OPEN": "about:Choir"}
        env.pop("WAYLAND_DISPLAY", None)
        ok = True
        for opening, picture in (("about:Choir", "said-not-saved-and-waiting.png"),
                                 ("about:Sam", "said-nearby-and-named.png"),
                                 ("settings", "said-settings-read-markers-off.png")):
            client = subprocess.Popen([CLIENT], env={**env, "CARDINAL_UI_OPEN": opening},
                                      stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
            time.sleep(3)
            win = xdo("search", "--name", "^Cardinal Contact$").split()
            if win:
                xdo("windowfocus", win[0])
            if opening == "about:Sam":
                # What Sam is told of the always-on devices is last in About.
                xdo("mousemove", 946, 400)
                for _ in range(12):
                    xdo("click", 5)
                time.sleep(0.5)
            shot(OUT / picture)
            print(OUT / picture)
            ok = ok and client.poll() is None
            client.terminate()
            client.wait(5)
        client = None
        # Nothing on the pictures is judged; that the window stayed up for
        # every one is, and is counted as one check, for the drives' table.
        checks = [("the window stayed up for every picture", ok)]
        checks.append(("a service of the 1 line's interface is said to speak something else, "
                       "nothing of updating",
                       told_not_read(root, env, {"api": 4, "version": "0.1.31"}, "line1")))
        checks.append(("and one of interface 5 before 0.2.0",
                       told_not_read(root, env, {"api": 5, "version": "0.2.0-rc1"}, "rc")))
        checks.extend(simplified(root, env))
        checks.extend(after_a_stop(root, env))
        for words, good in checks:
            print(f"{'ok  ' if good else 'FAIL'} {words}")
        failed = sum(1 for _, good in checks if not good)
        print(f"{len(checks) - failed} passed, {failed} failed")
        return 1 if failed else 0
    finally:
        if client:
            client.terminate()
            try:
                client.wait(5)
            except subprocess.TimeoutExpired:
                client.kill()
        if xvfb:
            xvfb.terminate()
        listener.close()
        shutil.rmtree(root, ignore_errors=True)


if __name__ == "__main__":
    sys.exit(main())
