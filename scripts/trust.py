#!/usr/bin/env python3
"""What a window MUST tell, in states a real service is not brought to on
purpose: no request makes an identity contested or frozen (only two root
replacements do, or guardians who decide both ways, which honest guardian
software never does), and a member is left out of a space's newest key
only for being one of those. A stand-in answers the window here, as a
service of the 2 line sends its records, each whole, and the window is
judged by what it shows and by what it asks of the stand-in:

- beneath the chats, that what the person writes waits (their own
  identity contested), in the service's words, and a space they own with
  someone in it who can no longer be trusted;
- above the chats, a space this device cannot read what is new in, with
  since when, and Let everyone in again, which asks `refresh` of it; every
  member who says they cannot read one, with the yes only where the
  service says the person may give it, and why not where not; "1 person you
  refused is in Choir", whose OK asks `group-refused-seen`; and a group
  handed on, in the service's words, with Stay in it, which joins it;
- in the list, Can no longer be trusted and Contested; in a conversation,
  the service's words, and D199's of a device met that was removed;
- in a group, a member who can no longer be trusted, with Take them out
  for its owner (asking `group-remove` by their id), beside their name in
  Details, and a frozen owner whom nobody can take out; a group moved by
  someone who can no longer be trusted, and Put here by on a message it
  carried that this person's devices could not check;
- under This device, its secrets on a disk that is not encrypted;
- what `watch` tells (events 4 to 7): Saved as, in passing; an invitation
  refused, a key refused and two moves at once, each a card until OK.

Same isolation as scene.py.

    scripts/trust.py [shots-directory]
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
import api
import drive
import guardians
from drive import shot, xdo
from words import Win
import scene
from scene import CLIENT

OUT = Path(out_arg or scene.HERE / "shots")
NOW = int(time.time() * 1000)

# ---- Records made whole: each field a reply must carry, at its least ----

EXPORT = api._rendered(api._tokens(api.TABLE.read_text()))
RECORDS = {r["name"]: r["fields"] for r in EXPORT["records"]}
REPLIES = {r["name"]: r.get("reply", []) for r in EXPORT["requests"]}


def least(f):
    t = f["type"]
    if t["is"] in ("uint", "int", "kind"):
        return 0
    if t["is"] == "bytes":
        return "00" * t.get("size", 0)
    if t["is"] == "text":
        return (f.get("known") or [""])[0]
    if t["is"] == "bool":
        return False
    if t["is"] == "list":
        return []
    if t["is"] == "record":
        return whole(t["record"], {})
    return ""


def filled(fields, d):
    out = dict(d)
    for f in fields:
        if f["gone"]:
            continue
        name, t = f["name"], f["type"]
        if name not in out:
            if not f["optional"]:
                out[name] = least(f)
            continue
        if out[name] is None:
            continue
        if t["is"] == "record":
            out[name] = whole(t["record"], out[name])
        elif t["is"] == "list" and t["item"]["is"] == "record":
            out[name] = [whole(t["item"]["record"], x) for x in out[name]]
    return out


def whole(record, d):
    return filled(RECORDS[record], d)


def reply(cmd, d):
    return api.encode_reply(cmd, filled(REPLIES[cmd], d))


# ---- What the stand-in says ----

CHOIR, ORCHARD, BAND, BAND_WAS = "cd34" * 16, "0c4a" * 16, "ba4d" * 16, "ba4e" * 16
BOOK = "b00c" * 16
RECIPES = "4ec1be55" + "00" * 28
EVE, HAL = "e0e0" * 4, "4a14" * 4
BO, CY, SAM = "b0b0" * 4, "c1c1" * 4, "5a11" * 4
# The service's words, as node 792078d says them (D275).
WAITS = ("You are contested: two people hold your recovery words and each replaced them; your "
         "guardians are to decide which is you. What you write and offer waits until they do")
BO_SAID = ("Bo can no longer be trusted: what comes from their devices may not be from them. The "
           "way on is for Bo to start again, recognized in person")
CY_SAID = ("Cy is contested: two people hold their recovery words and each replaced them; their "
           "guardians are to decide which is Cy")
EVE_SAID = ("Eve can no longer be trusted: what comes from their devices may not be from them. The "
            "way on is for Eve to start again, recognized in person")
WHY_NOT = "only someone who writes in Book club can do that"
REFUSED_TOLD = "“Zed” used your invitation: nothing was made, and nothing went back to them"


def conversation(id_, name, untrusted=None, **more):
    return {"id": id_, "name": name, "untrusted": untrusted, "own": True, "trusted": True, **more,
            "last": {"mine": False, "text": "hello", "time": NOW - 60_000}}


def contact(id_, name, **more):
    return {"identity": id_, "name": name, "own": True, "category": "", **more}


GROUPS = {
    "groups": [
        {"group": CHOIR, "name": "Choir", "members": 4, "admin": True, "role": "owner",
         "frozen": [{"id": EVE, "name": "Eve", "owner": False, "added": ["Fay"]}],
         "refused": 1, "refused_added": NOW - 30_000,
         "last": {"mine": False, "text": "see you sunday", "time": NOW - 120_000, "from": "Dee"}},
        {"group": ORCHARD, "name": "Orchard", "members": 3, "role": "member",
         "moved_by_frozen": True, "moved": {"by": "Hal", "taken_out": [], "roles": []},
         "carried_by": "Hal",
         "frozen": [{"id": HAL, "name": "Hal", "owner": True, "added": []}],
         "last": {"mine": False, "text": "the old plan", "time": NOW - 180_000, "from": "Hal"}},
    ],
    "offers": [{"from": "Ivy", "group": BAND, "members": 3, "name": "Band",
                "handed_on": "Ivy handed Band to Jo", "was": BAND_WAS}],
}
MEMBERS = [
    {"name": "You", "you": True, "role": "owner", "id": "57a9" * 4},
    {"name": "Dee", "contact": True, "role": "member", "id": "dee0" * 4},
    {"name": "Eve", "role": "member", "id": EVE, "untrusted": EVE_SAID, "frozen": True},
]
LOCKED = {
    "you": [{"epoch": "e0" * 16, "name": "Recipes", "since": NOW - 300_000, "space": RECIPES}],
    "notices": [
        {"name": "Dee", "identity": "dee0" * 16, "space": CHOIR, "space_name": "Choir",
         "epoch": "e1" * 16, "current": True, "may_rotate": True, "owner": True,
         "said_at": NOW - 240_000, "started_by": "c1c1" * 16, "started_by_name": "Cy",
         "started_at": NOW - 600_000},
        {"name": "Fay", "identity": "fa40" * 16, "space": BOOK, "space_name": "Book club",
         "epoch": "e2" * 16, "current": True, "may_rotate": False, "owner": False,
         "contested": True, "why_not": WHY_NOT},
    ],
}
STATUS = {
    "identity": "57a9d157a9d157a9", "name": "stand-in", "files_ready": True,
    "home": "/home/stand-in/.local/share/cardinal2", "listen": "0.0.0.0:7171",
    "retention": "a week", "uptime_s": 60, "redial": {"alone": False, "helps": True},
    "conditions": {"helps": True, "metered": False}, "bluetooth": {"mode": "off"},
    "devices": [{"key": "7415" * 4, "name": "laptop", "online": True, "power": "root", "this": True}],
    "writes_wait": WAITS,
    # members' notices `locked-out` lists (D276)
    "locked_out_notices": 2,
    "secrets": {"why": "missing", "why_words": "there is no Secret Service (desktop keyring) in "
                "this session", "disk": "not encrypted"},
    "spaces": [
        {"id": RECIPES[:16], "kind": "other", "entries": 9, "valid": 9,
         "locked_out": "e0" * 16, "locked_out_since": NOW - 300_000, "name": "Recipes"},
        {"id": "a110" * 4, "kind": "other", "entries": 4, "valid": 4,
         "succeed_without": ["Gus"], "name": "Allotment"},
    ],
}
CARRIED = {"id": "0d" * 16, "text": "the old plan", "from": "Hal", "mine": False,
           "time": NOW - 180_000, "carried": True}


class StandIn:
    """Answers the window, keeps what it asked, and tells, once `go` is
    set, what `watch` tells."""

    def __init__(self, path):
        self.asked = []
        self.go = threading.Event()
        self.refused_seen = False
        self.listener = socket.socket(socket.AF_UNIX, socket.SOCK_SEQPACKET)
        self.listener.bind(str(path))
        self.listener.listen()
        threading.Thread(target=self.serve, daemon=True).start()

    def says(self, req):
        cmd = req["cmd"]
        if cmd == "hello":
            return {"api": 5, "version": "0.2.0"}
        if cmd == "status":
            return STATUS
        if cmd == "conversations":
            # which of the two, as `contacts` says it (D276)
            return {"conversations": [conversation(BO, "Bo", BO_SAID, frozen=True),
                                      conversation(CY, "Cy", CY_SAID, contested=True),
                                      conversation(SAM, "Sam")]}
        if cmd == "contacts":
            return {"contacts": [contact(BO, "Bo", untrusted=BO_SAID, frozen=True),
                                 contact(CY, "Cy", untrusted=CY_SAID, contested=True),
                                 contact(SAM, "Sam", met_device_removed=True)]}
        if cmd == "groups":
            g = json.loads(json.dumps(GROUPS))
            if self.refused_seen:
                g["groups"][0].pop("refused_added")
            return g
        if cmd == "group-members":
            return {"group": req.get("group") or CHOIR, "name": "Choir", "members": MEMBERS}
        if cmd == "messages":
            return {"messages": [CARRIED] if req.get("group") == ORCHARD else []}
        if cmd == "locked-out":
            return LOCKED
        if cmd == "refresh":
            space = req.get("space") or ""
            return {"epoch": "e3" * 16, "left_out": ["Eve"],
                    "space": CHOIR if space.startswith(CHOIR[:16]) else RECIPES}
        if cmd == "group-refused-seen":
            self.refused_seen = True
        if cmd == "group-join":
            return {"name": "Band"}
        return {}

    def one(self, conn):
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
                if cmd not in ("hello", "status", "watch"):
                    self.asked.append(req)
                if cmd == "watch":
                    conn.send(reply(cmd, {}))
                    conn.send(api.event(1))
                    if not req.get("window"):
                        time.sleep(3600)
                        return
                    self.go.wait(3600)
                    try:
                        for e in TOLD:
                            time.sleep(0.5)
                            conn.send(e)
                    except OSError:
                        return
                    time.sleep(3600)
                    return
                try:
                    conn.send(reply(cmd, self.says(req)))
                except (KeyError, TypeError) as e:
                    print(f"  stand-in: {cmd}: {e}", flush=True)
                    conn.send(api.error_reply(3, f"this stand-in cannot say {cmd}"))

    def serve(self):
        while True:
            try:
                conn, _ = self.listener.accept()
            except OSError:
                return
            threading.Thread(target=self.one, args=(conn,), daemon=True).start()

    def asked_for(self, cmd):
        return [r for r in self.asked if r["cmd"] == cmd]


# Events 4 to 7, as `watch` tells them, each naming someone by the start of
# their identity.
TOLD = [
    api.encode({0: 4, 1: bytes.fromhex(SAM), 2: "Robert"}),
    api.encode({0: 5, 1: bytes.fromhex("2ed0" * 4), 2: REFUSED_TOLD}),
    api.encode({0: 6, 1: bytes.fromhex(CY), 2: "Cy", 3: bytes(32), 4: 2}),
    api.encode({0: 7, 1: bytes.fromhex(BO), 2: "Bo"}),
]
KEY_REFUSED = ("One of Cy's devices listed something this app refused, so what that device writes in "
               "some of your conversations is not accepted here.")
MOVED_AT_ONCE = ("You and Bo both moved your conversation at once, in ways that don't fit together. "
                 "Nothing changed: either of you may move it again.")

results = []


def check(what, ok):
    results.append((what, bool(ok)))
    print(f"{'ok  ' if ok else 'FAIL'} {what}", flush=True)


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    root = Path(tempfile.mkdtemp(prefix="ct", dir=scene.TMP))
    xvfb, client, standin = None, None, None
    try:
        # A Unix socket's path is short: from inside the folder where it
        # is too long whole.
        os.chdir(root)
        sock = "s" if len(str(root / "s")) > 100 else str(root / "s")
        standin = StandIn(sock)
        xvfb = subprocess.Popen(["Xvfb", drive.DISPLAY, "-screen", "0", "1120x720x24", "-nolisten", "tcp"],
                                stderr=subprocess.DEVNULL)
        time.sleep(0.6)
        places, said = root / "places.json", root / "said.txt"
        env = {**os.environ, "DISPLAY": drive.DISPLAY, "GDK_BACKEND": "x11", "GSK_RENDERER": "cairo",
               "CARDINAL2_SOCKET": sock, "NO_AT_BRIDGE": "1",
               "XDG_DATA_HOME": str(root / "data"), "XDG_CACHE_HOME": str(root / "cache"),
               "CARDINAL_UI_ALWAYS_ACTIVE": "1", "CARDINAL_UI_OPEN": "",
               "CARDINAL_UI_PLACES": str(places), "CARDINAL_UI_SAID": str(said)}
        env.pop("WAYLAND_DISPLAY", None)
        client = subprocess.Popen([CLIENT], env=env, cwd=root, stdout=subprocess.DEVNULL,
                                  stderr=subprocess.PIPE, text=True)
        w = Win(drive.DISPLAY, places, xdo, OUT)
        lines = lambda: guardians.lines(w, "Cardinal Contact")
        shows = lambda text, secs=15: guardians.until_true(lambda: text in lines(), secs)
        starts = lambda text, secs=15: guardians.until_true(
            lambda: any(x.startswith(text) for x in lines()), secs)
        found = lambda words: guardians.found(w, words, "Cardinal Contact")
        # Beneath the chats, one line holds what is so, a sentence a line.
        within = lambda text, secs=15: guardians.until_true(
            lambda: any(text in x.split("\n") for x in lines()), secs)
        if not guardians.until_true(lambda: found("New chat"), 30):
            check("the window opens on the stand-in", False)
            return 1
        win = xdo("search", "--name", "^Cardinal Contact$").split()
        if win:
            xdo("windowfocus", win[0])

        # Beneath the chats, and above them.
        check("what the person writes waits, in the service's words (writes_wait, D146)",
              within(WAITS + "."))
        check("a space they own with someone who can no longer be trusted (succeed_without)",
              within("Gus can no longer be trusted, in Allotment, which you own. Take them out: "
                     "until then, whoever holds their devices can still write there."))
        check("a space this device cannot read what is new in, which and since when (D144)",
              starts("You can't read what is new in Recipes since "))
        check("a member who says they cannot read a space, and since when",
              starts("Dee can't read what is new in Choir, since "))
        check("and who last changed who can read it", starts("Cy last changed who can read it"))
        check("one the person may not answer says why, and that a new one leaves them out",
              shows("Only someone who writes in Book club can do that.")
              and starts("Fay is contested: two people hold their recovery words."))
        check("the yes is offered for the space this device cannot read and the notice it may "
              "answer, and no other", len(found("Let everyone in again")) == 2)
        check("someone refused added to a group, named by nobody (D179)",
              shows("1 person you refused is in Choir."))
        check("a group handed on, in the service's words, with Stay in it",
              shows("Ivy handed Band to Jo.") and found("Stay in it"))
        check("in the list: Can no longer be trusted, and Contested",
              shows("Can no longer be trusted") and shows("Contested"))
        time.sleep(0.5)
        shot(OUT / "trust-1-chats.png")

        # The answers, each asking what it should of the stand-in.
        guardians.tap(w, "OK", "Cardinal Contact")
        check("OK on it says it was seen (group-refused-seen, of Choir)",
              guardians.until_true(lambda: any(r.get("group") == CHOIR
                                               for r in standin.asked_for("group-refused-seen")), 10))
        check("and it is no longer told",
              guardians.until_true(lambda: "1 person you refused is in Choir." not in lines(), 10))
        guardians.tap(w, "Let everyone in again", "Cardinal Contact")
        check("Let everyone in again, on the person's word, asks refresh of that space",
              guardians.until_true(lambda: any((r.get("space") or "").startswith(RECIPES[:16])
                                               for r in standin.asked_for("refresh")), 10))
        check("and says whom it left out", guardians.until_true(
            lambda: said.exists() and "Everyone in Recipes can read it again, but Eve."
            in said.read_text().splitlines(), 10))
        time.sleep(1)
        guardians.tap(w, "Let everyone in again", "Cardinal Contact", nth=1)
        check("and on a member's notice, of the space they cannot read",
              guardians.until_true(lambda: any(r.get("space") == CHOIR
                                               for r in standin.asked_for("refresh")), 10))
        check("nothing else asks refresh", len(standin.asked_for("refresh")) == 2)
        guardians.tap(w, "Stay in it", "Cardinal Contact")
        check("Stay in it joins the group handed on",
              guardians.until_true(lambda: any(r.get("group") == BAND
                                               for r in standin.asked_for("group-join")), 10))

        # A conversation with someone frozen, and one met through a device
        # since removed.
        guardians.tap(w, "Bo", "Cardinal Contact")
        check("a conversation with someone frozen says what the service says",
              shows(BO_SAID + "."))
        guardians.tap(w, "Sam", "Cardinal Contact")
        check("one whose device met was removed says D199's sentence",
              shows("Sam's devices say the one you met was removed. Meet Sam again to talk."))
        time.sleep(0.5)
        shot(OUT / "trust-2-sam.png")

        # Choir, which this person owns: Eve can no longer be trusted.
        guardians.tap(w, "Choir", "Cardinal Contact")
        check("a member who can no longer be trusted, in clients.md's words",
              shows("Eve can no longer be trusted. They added Fay."))
        check("people refused in it, still counted", shows("1 person you refused is in Choir."))
        time.sleep(0.5)
        shot(OUT / "trust-3-choir.png")
        guardians.tap(w, "Take them out", "Cardinal Contact")
        time.sleep(0.8)
        shot(OUT / "trust-4-take-them-out.png")
        guardians.tap(w, "Take out", "Cardinal Contact")
        check("Take them out, to the owner, asks group-remove of Choir, by their id",
              guardians.until_true(lambda: any(r.get("group") == CHOIR and r.get("who") == EVE
                                               for r in standin.asked_for("group-remove")), 10))
        guardians.tap(w, "Details", "Cardinal Contact")
        check("beside their name in Details, the service's words", shows(EVE_SAID))
        time.sleep(0.5)
        shot(OUT / "trust-5-choir-details.png")
        guardians.tap(w, "Details", "Cardinal Contact")

        # Orchard: moved by an owner who can no longer be trusted, and what
        # it carried.
        guardians.tap(w, "Orchard", "Cardinal Contact")
        check("a frozen owner: nobody can take them out, any of them can start again",
              shows("Hal can no longer be trusted. Nobody can take them out. Any of you can start "
                    "again in a new group."))
        check("and no Take them out", not found("Take them out"))
        check("a group moved by an owner who can no longer be trusted (clients.md)",
              shows("Hal moved Orchard here, and can no longer be trusted."))
        check("what it held before, put here by someone, unchecked",
              shows("What Orchard held before you came was put here by Hal; your devices could not "
                    "check it."))
        check("and on the message it carried, Put here by (clients.md)",
              shows("Put here by Hal; your devices could not check it"))
        time.sleep(0.5)
        shot(OUT / "trust-6-orchard.png")

        # This device's secrets.
        guardians.tap(w, "Your devices", "Cardinal Contact")
        check("This device says its secrets are on a disk that is not encrypted (D147)",
              shows("Cardinal Contact keeps this device's secrets in files only your account can read: there "
                    "is no Secret Service (desktop keyring) in this session. The disk they are on is "
                    "not encrypted: encrypting it protects them."))
        time.sleep(0.5)
        shot(OUT / "trust-7-devices.png")

        # What watch tells.
        standin.go.set()
        check("event 4: Saved as, in passing", guardians.until_true(
            lambda: said.exists() and "Saved as Robert." in said.read_text().splitlines(), 15))
        check("event 5: an invitation refused, in the service's words, until OK",
              shows(REFUSED_TOLD + "."))
        check("event 6: a key refused, until OK (MUST)", shows(KEY_REFUSED))
        check("event 7: two moves at once, nothing changed, either may move again (MUST, D219)",
              shows(MOVED_AT_ONCE))
        time.sleep(0.5)
        shot(OUT / "trust-8-told.png")
        guardians.tap(w, "OK", "Cardinal Contact")
        check("OK takes one away", guardians.until_true(lambda: REFUSED_TOLD + "." not in lines(), 10)
              and KEY_REFUSED in lines() and MOVED_AT_ONCE in lines())
        check("the window stays up", client.poll() is None)
    except SystemExit as stopped:
        check(f"stopped: {stopped.code}", False)
    finally:
        if client:
            client.terminate()
            try:
                client.wait(5)
            except subprocess.TimeoutExpired:
                client.kill()
        if xvfb:
            xvfb.terminate()
        if standin:
            standin.listener.close()
        os.chdir(scene.HERE)
        shutil.rmtree(root, ignore_errors=True)
    failed = [w for w, ok in results if not ok]
    print(f"{len(results) - len(failed)} passed, {len(failed)} failed")
    return 1 if failed or not results else 0


if __name__ == "__main__":
    sys.exit(main())
