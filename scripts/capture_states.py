#!/usr/bin/env python3
"""Replies of real services in states the drives seldom bring about, for the
test that reads every captured reply the old way, by name, and typed
(src/same_reading.rs): the fields a reply may leave out, there. No window
is started; services of CARDINAL_BIN on this computer, and two of
CARDINAL_OLD_BIN (v0.1.18, a release the later ones cannot read):

- Ana meets Bo by a QR code (`accept` with `via`), and Cy and Dee;
- Cy turns read markers off, and marks Ana's message read;
- Ana introduces Bo to Cy, with a note, and both take it up;
- Choir: Ana's, with Bo, Cy and Dee; Dee, no contact of Bo's, asks to
  connect with him through it, and he takes it up;
- a second device of Ana's (her laptop) follows Choir when her phone takes
  Dee out and makes Bo a reader: moved by another of her devices, to OK;
- what Ana copies on her phone, on her laptop;
- a file of Bo's in Ana's folder of him, changed and deleted: its history
  and the deleted;
- Bo offers to host Ana, she accepts, and he ends it;
- Fay and Gus meet on v0.1.18, and Gus is updated: Fay's device cannot be
  read;
- `status` as it seldom is: before a device is set up; showing a code to
  pair, and typing one; fetching files slowly; copies checked; on a network
  it knows, answered and named; and one of a person's devices on v0.1.18
  after the other is updated;
- what the window asks of a group and of a contact, as it asks it: Band,
  Ana's, which Bo declines and Cy joins (and joins again); Dee added by
  name; the always-on device not shared there, and shared with none to
  share; Cy made an admin by id, then a reader by name, then taken out by
  name; the note of the move seen; what waits posted again; a group made
  for a call and kept as an ordinary one; Dee asks to connect with Cy
  through Band, and asks again; Ana introduces Bo to Dee by name; Bo leaves Band,
  Ana leaves it with Dee to look after it, anyway, and comes back; Ana
  calls Bo another name and then what he calls himself, gives him a
  picture and takes it away, regards him, asks about her always-on
  devices for him, refuses him and takes it back;
- what the window does with a message: Ana sends Bo a file with a few
  words, Bo saves the file, reacts and takes his reaction back; Ana
  changes her words and takes the message back; the same in Duo, a group
  of the two; and Ana introduces Cy and Bo to Dee by name, which Dee
  declines;
- what the window does with files: Ana makes a folder, adds a file to it
  twice, renames it, saves it out as it is and as its first version was,
  brings that version back, keeps a copy of a file Bo shared, shares the
  folder with Bo (with words and without), deletes a file of one name
  twice and brings back each, by its id, and what cannot be done of each.

After each step every request the window makes that only reads is asked
of each, as it is and with pages small enough to need `next` (`limit`);
and each request a step makes is kept with its reply. Each reply kept once,
as the drives keep them: a line of the request's name, its message and the
reply, in hex.

    CARDINAL_BIN=…/cardinal CARDINAL_OLD_BIN=…/cardinal CARDINAL_TMP=/tmp \\
        scripts/capture_states.py tests/replies/states-<day>.txt

CAPTURE_ONLY names the steps to take, by words of what each says (`groups
as the window changes them`), comma-separated; the four meeting first is
always done.
"""
import os
import re
import shutil
import subprocess
import sys
import tempfile
import time
import traceback
from pathlib import Path

# Where the replies go: taken before the drives' modules, which take the
# arguments for themselves.
OUT = sys.argv[1] if len(sys.argv) > 1 else None
sys.argv = sys.argv[:1]
sys.path.insert(0, str(Path(__file__).resolve().parent))
import api  # noqa: E402
import copies  # noqa: E402
import scene  # noqa: E402
from scene import Person, until  # noqa: E402

OLD_BIN = os.environ.get("CARDINAL_OLD_BIN")
ONLY = [w.strip() for w in os.environ.get("CAPTURE_ONLY", "").split(",") if w.strip()]


class Kept:
    """The replies kept so far, each different one once."""

    def __init__(self, out):
        self.out = Path(out)
        self.seen = set()
        if self.out.exists():
            for line in self.out.read_text().splitlines():
                self.seen.add(tuple(line.split("\t")[1:3]))
        self.new = 0

    def ask(self, p, req):
        """One message out and its reply back, kept; the reply by name."""
        _, msg = api.encode_request(req)
        with api.connect(p.sock, 30) as s:
            s.send(msg)
            got = s.recv(api.MAX_MESSAGE + 1)
        key = (msg.hex(), got.hex())
        if key not in self.seen:
            self.seen.add(key)
            self.new += 1
            with open(self.out, "a") as f:
                f.write(f"{req['cmd']}\t{key[0]}\t{key[1]}\n")
        return api.decode_reply(api.BY_NAME[req["cmd"]], got)

    def look(self, p):
        """Every request the window makes that only reads, of `p`."""
        def ask(**r):
            try:
                return self.ask(p, r)
            except Exception as e:  # noqa: BLE001
                print(f"  {p.name} {r['cmd']}: {e}")
                return api.Rec()
        for cmd in ("hello", "me", "pair-status", "read-markers", "call", "clip", "guardians", "guarding",
                    "recover", "recovery-sheet", "router", "bluetooth", "network", "hosting", "status"):
            ask(cmd=cmd)
        for cmd in ("introductions", "space-usage", "conflicts", "conversations", "contacts", "groups"):
            ask(cmd=cmd)
            ask(cmd=cmd, limit=1)
        for c in ask(cmd="contacts").get("contacts") or []:
            who = bytes.fromhex(c["identity"])
            ask(cmd="messages", who=who)
            ask(cmd="messages", who=who, limit=2)
            ask(cmd="contact-status", who=who)
        for g in ask(cmd="groups").get("groups") or []:
            group = bytes.fromhex(g["group"])
            ask(cmd="messages", group=group)
            ask(cmd="messages", group=group, limit=2)
            ask(cmd="group-members", group=group)
            ask(cmd="group-members", group=group, limit=1)
            ask(cmd="group-leaving", group=group)
        top = ask(cmd="files", path="")
        ask(cmd="files", path="", limit=1)
        for f in (top.get("files") or [])[:6]:
            if f.get("folder"):
                inside = ask(cmd="files", path=f["name"])
                ask(cmd="deleted", path=f["name"])
                for g in (inside.get("files") or [])[:8]:
                    path = f"{f['name']}/{g['name']}"
                    inner = ask(cmd="files", path=path)
                    ask(cmd="deleted", path=path)
                    for h in (inner.get("files") or [])[:6]:
                        if not h.get("folder"):
                            ask(cmd="history", path=f"{path}/{h['name']}")
                            ask(cmd="history", path=f"{path}/{h['name']}", limit=1)


def pair(new, old):
    """`new`, set up nowhere yet, shows a code, and `old`, one of the
    person's devices, types it: `status` and `pair-status` of both kept
    while they pair."""
    shower = subprocess.Popen([new.bin, "pair"], env=new.env, stdout=subprocess.PIPE,
                              stderr=subprocess.STDOUT, text=True)
    code = at = None
    while code is None or at is None:
        line = shower.stdout.readline()
        if not line:
            raise RuntimeError("pair ended early")
        line = line.strip()
        if line.startswith("cardinal pair "):
            code = line.removeprefix("cardinal pair ").split()[0]
        m = re.search(r"--at \S*:(\d+)", line)
        if m:
            at = f"127.0.0.1:{m.group(1)}"
    return shower, code, at


def fresh(root, name, bin_=None):
    """A person on a new device, set up and mounted."""
    p = person(root, name, bin_)
    p.cli("init", "--yes", "--name", name)
    if bin_ is None:
        until(lambda: p.ask({"cmd": "status"}).get("mounted"), f"{name} mounts", 60)
    return p


def person(root, name, bin_=None):
    """A service of its own; of `bin_` where it is given."""
    was = scene.BIN
    scene.BIN = bin_ or was
    try:
        p = Person(root, name)
    finally:
        scene.BIN = was
    p.bin = bin_ or was
    p.cli = lambda *args, p=p: run(p, *args)
    return p


def run(p, *args):
    r = subprocess.run([p.bin, *args], env=p.env, capture_output=True, text=True, timeout=60)
    if r.returncode:
        raise RuntimeError(f"{p.name} {args}: {r.stdout}{r.stderr}")
    return r.stdout


def contact(p, other):
    """The contact `p` has for `other`, by what it calls them."""
    for c in p.ask({"cmd": "contacts"}).get("contacts") or []:
        if c["name"].lower().startswith(other.name.lower()):
            return c
    return None


def meet(kept, a, b, via=None):
    """`b` takes up `a`'s invitation, by the interface as the window does."""
    code = a.ask({"cmd": "invite", "address": f"127.0.0.1:{a.port}", "name": a.name})["code"]
    kept.ask(b, {"cmd": "accept", "code": code, "name": a.name, "via": via})
    until(lambda: (contact(a, b) or {}).get("connected"), f"{a.name} meets {b.name}", 40)
    until(lambda: (contact(b, a) or {}).get("connected"), f"{b.name} meets {a.name}", 40)


def answers(p, req):
    """The service's answer, or nothing while it cannot be asked."""
    try:
        return p.ask(req)
    except (OSError, ValueError):
        return api.Rec()


def take_up(kept, *ps):
    """Every introduction waiting for any of `ps`, taken up: true, to go on
    waiting for what follows."""
    for p in ps:
        for i in p.ask({"cmd": "introductions"}).get("introductions") or []:
            kept.ask(p, {"cmd": "introduction-accept", "id": bytes.fromhex(i["id"])})
    return True


def ident(p, other):
    return bytes.fromhex(contact(p, other)["identity"])


def step(what, f):
    """A step, whose failure leaves what was kept before it."""
    if ONLY and not any(w in what for w in ONLY):
        return
    print(f"-- {what}", flush=True)
    try:
        f()
    except (Exception, SystemExit) as e:  # noqa: BLE001
        print(f"   {what} stopped: {e}")
        traceback.print_exc()


def main():
    if OUT is None:
        raise SystemExit(__doc__)
    out = OUT
    kept = Kept(out)
    root = Path(tempfile.mkdtemp(dir=scene.TMP, prefix="cs"))
    people = []
    try:
        ana, bo, cy, dee = (fresh(root, n) for n in ("Ana", "Bo", "Cy", "Dee"))
        people += [ana, bo, cy, dee]
        look = lambda: [kept.look(p) for p in people]  # noqa: E731
        meet(kept, ana, bo, via="qr")
        meet(kept, ana, cy)
        meet(kept, ana, dee)
        look()
        state = {}

        def read_markers():
            kept.ask(cy, {"cmd": "read-markers", "on": False})
            kept.ask(ana, {"cmd": "say", "who": ident(ana, cy), "text": "are you there?"})
            until(lambda: cy.ask({"cmd": "messages", "who": ident(cy, ana)})["messages"], "Cy hears Ana", 40)
            kept.ask(cy, {"cmd": "mark-read", "who": ident(cy, ana)})
            kept.ask(cy, {"cmd": "read-markers"})
            kept.ask(cy, {"cmd": "read-markers", "on": True})
        step("read markers off", read_markers)

        def introduce():
            kept.ask(ana, {"cmd": "introduce", "who": ident(ana, bo), "to": ident(ana, cy),
                           "note": "you both sing"})
            # One of the two is asked to meet the other.
            until(lambda: any(p.ask({"cmd": "introductions"})["introductions"] for p in (bo, cy)),
                  "Bo or Cy is introduced", 60)
            look()
            until(lambda: take_up(kept, bo, cy) and (contact(cy, bo) or {}).get("connected"),
                  "Cy meets Bo", 90)
            look()
        step("an introduction", introduce)

        def choir():
            people_ = [ident(ana, p) for p in (bo, cy, dee)]
            g = kept.ask(ana, {"cmd": "group-create", "name": "Choir", "people": people_})["group"]
            state["choir"] = g
            for p in (bo, cy, dee):
                until(lambda: any(o["group"] == g for o in p.ask({"cmd": "groups"})["offers"]),
                      f"{p.name} is offered Choir", 40)
                kept.ask(p, {"cmd": "group-join", "group": bytes.fromhex(g)})
            for p in people:
                kept.ask(p, {"cmd": "say", "group": bytes.fromhex(g), "text": f"{p.name} sings"})
            until(lambda: len(ana.ask({"cmd": "messages", "group": bytes.fromhex(g)})["messages"]) >= 4,
                  "Ana hears the choir", 60)
            look()
            # Dee is no contact of Bo's: she asks, through Choir.
            members = dee.ask({"cmd": "group-members", "group": bytes.fromhex(g)})["members"]
            bo_id = next(m["id"] for m in members if m["name"].lower().startswith("bo"))
            kept.ask(dee, {"cmd": "group-connect", "group": bytes.fromhex(g), "who": bytes.fromhex(bo_id),
                           "note": "from the choir"})
            until(lambda: bo.ask({"cmd": "introductions"})["introductions"], "Bo is asked through Choir", 60)
            look()
            until(lambda: take_up(kept, bo, dee) and contact(dee, bo) is not None
                  and contact(bo, dee) is not None, "Dee meets Bo", 90)
            look()
        step("Choir, and connecting through it", choir)

        def laptop():
            lap = person(root, "AnaLaptop")
            people.append(lap)
            copies.pair(ana, lap)
            until(lambda: lap.ask({"cmd": "status"}).get("identity"), "Ana's laptop joins", 60)
            g = state["choir"]
            until(lambda: any(x["group"] == g for x in lap.ask({"cmd": "groups"})["groups"]),
                  "the laptop holds Choir", 90)
            look()
            members = ana.ask({"cmd": "group-members", "group": bytes.fromhex(g)})["members"]
            of = lambda n: bytes.fromhex(next(m["id"] for m in members if m["name"].lower().startswith(n)))  # noqa: E731
            second = kept.ask(ana, {"cmd": "group-remove", "group": bytes.fromhex(g), "who": of("dee")})["group"]
            until(lambda: any(x["group"] == second for x in lap.ask({"cmd": "groups"})["groups"]),
                  "the laptop follows", 90)
            look()
            third = kept.ask(ana, {"cmd": "group-role", "group": bytes.fromhex(second), "who": of("bo"),
                                   "role": "reader"})["group"]
            until(lambda: any(x["group"] == third and x.get("to_confirm")
                              for x in lap.ask({"cmd": "groups"})["groups"]), "the laptop is asked its OK", 90)
            look()
            # The laptop's OK, to exactly the moves it shows, and where each went.
            for x in lap.ask({"cmd": "groups"})["groups"]:
                if x.get("to_confirm"):
                    shown = [m for m in x["to_confirm"] if m.get("group")]
                    req = {"cmd": "group-confirm-move", "group": bytes.fromhex(x["group"]),
                           "moves": [bytes.fromhex(m["group"]) for m in shown]}
                    if all(m.get("to") for m in shown):
                        req["to"] = [bytes.fromhex(m["to"]) for m in shown]
                    kept.ask(lap, req)
            look()
            # What the phone copies, on the laptop.
            kept.ask(ana, {"cmd": "clip-copy", "text": "the choir sings at eight"})
            until(lambda: lap.ask({"cmd": "clip"}).get("text"), "the laptop has the copy", 30)
            kept.ask(lap, {"cmd": "clip"})
            kept.ask(ana, {"cmd": "clip"})
            state["laptop"] = lap
        step("Ana's laptop, and Choir moved by her phone", laptop)

        def files():
            plan = root / "plan.txt"
            for i, words in enumerate(("the plan\n", "the plan, again\n", "the plan, at last\n")):
                plan.write_text(words)
                kept.ask(bo, {"cmd": "put", "from": str(plan), "to": "People/Ana"})
                time.sleep(1.2)
            gone = root / "gone.txt"
            gone.write_text("not for long\n")
            kept.ask(bo, {"cmd": "put", "from": str(gone), "to": "People/Ana"})
            kept.ask(ana, {"cmd": "put", "from": str(gone), "to": ""})
            until(lambda: any(f["name"] == "gone.txt" for f in
                              ana.ask({"cmd": "files", "path": "People/Bo"}).get("files") or []),
                  "Bo's files reach Ana", 60)
            kept.ask(bo, {"cmd": "remove", "path": "People/Ana/gone.txt"})
            kept.ask(ana, {"cmd": "remove", "path": "gone.txt"})
            until(lambda: ana.ask({"cmd": "deleted", "path": "People/Bo"}).get("files"), "Ana sees it deleted", 60)
            kept.ask(ana, {"cmd": "history", "path": "People/Bo/plan.txt"})
            kept.ask(ana, {"cmd": "deleted", "path": "People/Bo"})
            kept.ask(ana, {"cmd": "deleted", "path": ""})
            look()
        step("files changed and deleted", files)

        def hosting():
            kept.ask(bo, {"cmd": "hosting"})
            kept.ask(bo, {"cmd": "host-offer", "who": ident(bo, ana), "envelopes": 500, "relay_mb": 64})
            until(lambda: any((h.get("name") or "").lower().startswith("bo")
                              for h in ana.ask({"cmd": "hosting"}).get("hosting") or []), "Ana is offered", 60)
            look()
            kept.ask(ana, {"cmd": "host-accept", "who": ident(ana, bo)})
            time.sleep(3)
            look()
            kept.ask(bo, {"cmd": "host-end", "who": ident(bo, ana)})
            time.sleep(3)
            look()
        step("Bo hosts Ana", hosting)

        def status_states():
            quick = {"CARDINAL_TEST_CHECK_INTERVAL_MS": "1500", "CARDINAL_TEST_CHECK_MIN_AGE_MS": "2000"}
            saved = dict(os.environ)
            os.environ.update({**quick, "CARDINAL_TEST_BLOB_DELAY_MS": "2000",
                               "CARDINAL_TEST_ROUTER_MAC": "02:00:5e:00:00:01"})
            try:
                kai = person(root, "Kai")
                lou = person(root, "Lou")
            finally:
                os.environ.clear()
                os.environ.update(saved)
            people.extend([kai, lou])
            # Before it is set up.
            until(lambda: answers(kai, {"cmd": "status"}).get("ok"), "Kai answers", 30)
            kept.look(kai)
            kai.cli("init", "--yes", "--name", "Kai")
            until(lambda: kai.ask({"cmd": "status"}).get("mounted"), "Kai mounts", 60)
            for i in range(3):
                (kai.mount / f"photo-{i}.bin").write_bytes(os.urandom(600_000))
            kept.ask(kai, {"cmd": "status"})
            kai.cli("flush")
            kept.look(kai)
            # The network: known by its router, answered and named.
            kept.ask(kai, {"cmd": "network"})
            kept.ask(kai, {"cmd": "network", "mine": True, "name": "Home"})
            kept.ask(kai, {"cmd": "status"})
            # A second device of Kai's: Lou shows a code, Kai types it.
            shower, code, at = pair(lou, kai)
            for p in (lou, kai):
                kept.ask(p, {"cmd": "status"})
                kept.ask(p, {"cmd": "pair-status"})
            typer = subprocess.Popen([kai.bin, "pair", code, "--at", at], env=kai.env,
                                     stdout=subprocess.DEVNULL, stderr=subprocess.STDOUT)
            end = time.time() + 60
            while time.time() < end and (shower.poll() is None or typer.poll() is None):
                for p in (lou, kai):
                    answers(p, {"cmd": "status"}) and kept.ask(p, {"cmd": "status"})
                    answers(p, {"cmd": "pair-status"}) and kept.ask(p, {"cmd": "pair-status"})
                time.sleep(0.3)
            # Lou fetches, slowly; Kai checks the copies.
            end = time.time() + 40
            while time.time() < end:
                for p in (lou, kai):
                    if answers(p, {"cmd": "status"}).get("ok"):
                        kept.ask(p, {"cmd": "status"})
                time.sleep(1)
            kept.look(kai)
            kept.look(lou)
            # A failed pairing: a code no device shows.
            r = subprocess.run([kai.bin, "pair", "cardinal:nonsense", "--at", at], env=kai.env,
                               capture_output=True, text=True, timeout=60)
            print("   a pairing that cannot be:", r.returncode)
            kept.ask(kai, {"cmd": "status"})
            kept.ask(kai, {"cmd": "pair-status"})
            if OLD_BIN:
                # One of a person's devices on v0.1.18, the other updated.
                hal, ian = fresh(root, "Hal", OLD_BIN), person(root, "Ian", OLD_BIN)
                people.extend([hal, ian])
                time.sleep(2)
                shower, code, at = pair(ian, hal)
                hal.cli("pair", code, "--at", at)
                shower.wait(60)
                time.sleep(3)
                ian.stop()
                ian.sock.unlink(missing_ok=True)
                ian.bin = scene.BIN
                ian.proc = subprocess.Popen(
                    [scene.BIN, "daemon", "--no-discovery", "--listen", f"127.0.0.1:{ian.port}",
                     "--mount", str(ian.mount)],
                    env=ian.env, stdout=open(ian.home / "log-updated", "wb"), stderr=subprocess.STDOUT)
                until(lambda: answers(ian, {"cmd": "status"}).get("mounted"), "Ian updated", 60)
                (hal.mount / "after.txt").write_text("after\n")
                hal.cli("flush")

                def told():
                    st = answers(ian, {"cmd": "status"})
                    return any(d.get("unreadable") for d in st.get("devices") or [])
                until(told, "Hal's device is unreadable", 150)
                kept.look(ian)
        step("status as it seldom is", status_states)

        def unreadable():
            if not OLD_BIN:
                raise RuntimeError("CARDINAL_OLD_BIN is not set")
            fay, gus = fresh(root, "Fay", OLD_BIN), fresh(root, "Gus", OLD_BIN)
            people.extend([fay, gus])
            time.sleep(2)
            said = fay.cli("invite", "--address", f"127.0.0.1:{fay.port}", "--name", "Fay")
            gus.cli("accept", re.search(r"cardinal:\S+", said).group(0))
            until(lambda: "gus" in fay.cli("contacts").lower(), "Fay lists Gus", 40)
            # Gus is updated: this release's service on his data.
            gus.stop()
            gus.sock.unlink(missing_ok=True)
            gus.bin = scene.BIN
            gus.proc = subprocess.Popen(
                [scene.BIN, "daemon", "--no-discovery", "--listen", f"127.0.0.1:{gus.port}",
                 "--mount", str(gus.mount)],
                env=gus.env, stdout=open(gus.home / "log-updated", "wb"), stderr=subprocess.STDOUT)
            until(lambda: answers(gus, {"cmd": "status"}).get("mounted"), "Gus updated", 60)
            fay.cli("say", "Gus", "after")
            answers(gus, {"cmd": "say", "who": "Fay", "text": "after"})
            until(lambda: (contact(gus, fay) or {}).get("unreadable"), "Fay's device is unreadable", 150)
            kept.look(gus)
        step("a contact on a release this one cannot read", unreadable)

        def groups_changed():
            # Band: Ana's, with Bo and Cy, by their ids, as a call's group
            # is made; Bo says no, and Cy joins without sharing, and again.
            band = kept.ask(ana, {"cmd": "group-create", "name": "Band",
                                  "people": [ident(ana, bo), ident(ana, cy)]})["group"]
            gb = bytes.fromhex(band)
            for p in (bo, cy):
                until(lambda: any(o["group"] == band for o in p.ask({"cmd": "groups"})["offers"]),
                      f"{p.name} is offered Band", 40)
            kept.ask(bo, {"cmd": "group-decline", "group": gb})
            kept.ask(cy, {"cmd": "group-join", "group": gb, "reach": False})
            kept.ask(cy, {"cmd": "group-join", "group": gb})
            # Dee, by what Ana calls her, as Add people asks.
            dee_name = contact(ana, dee)["name"]
            kept.ask(ana, {"cmd": "group-add", "group": gb, "people": [dee_name]})
            until(lambda: any(o["group"] == band for o in dee.ask({"cmd": "groups"})["offers"]),
                  "Dee is offered Band", 40)
            kept.ask(dee, {"cmd": "group-join", "group": gb})
            until(lambda: len(dee.ask({"cmd": "group-members", "group": gb})["members"]) >= 3,
                  "Dee sees who is in Band", 40)
            look()
            # Dee asks to connect with Cy through Band, and again: asked
            # already. By the name the group shows him by, as the window asks.
            for m in dee.ask({"cmd": "group-members", "group": gb})["members"]:
                if m["name"].lower().startswith("cy") and not m.get("contact"):
                    for _ in range(2):
                        kept.ask(dee, {"cmd": "group-connect", "group": gb,
                                       "who": m.get("shown") or m["name"]})
            # Not shared there; and shared, with no always-on device to share.
            kept.ask(ana, {"cmd": "group-reach", "group": gb, "share": False})
            kept.ask(ana, {"cmd": "group-reach", "group": gb, "share": True})
            # Cy: made an admin by id, a reader by the name shown, then taken
            # out by it; each moves Band on.
            members = ana.ask({"cmd": "group-members", "group": gb})["members"]
            cy_m = next(m for m in members if m["name"].lower().startswith("cy"))
            kept.ask(ana, {"cmd": "group-role", "group": gb, "who": bytes.fromhex(cy_m["id"]),
                           "role": "admin"})
            now = lambda: next(g["group"] for g in ana.ask({"cmd": "groups"})["groups"]  # noqa: E731
                               if g["name"] == "Band")
            second = kept.ask(ana, {"cmd": "group-role", "group": bytes.fromhex(now()),
                                    "who": cy_m["name"], "role": "reader"}).get("group") or now()
            third = kept.ask(ana, {"cmd": "group-remove", "group": bytes.fromhex(second),
                                   "who": cy_m["name"]}).get("group") or now()
            gb = bytes.fromhex(third)
            look()
            kept.ask(ana, {"cmd": "group-moved-seen", "group": gb})
            kept.ask(ana, {"cmd": "group-post-again", "group": gb})
            look()
            # A group made for a call, kept as an ordinary one.
            call = kept.ask(ana, {"cmd": "group-create", "name": "Ana, Bo, Dee", "for_call": True,
                                  "people": [ident(ana, bo), ident(ana, dee)]})["group"]
            look()
            kept.ask(ana, {"cmd": "group-set", "group": bytes.fromhex(call), "name": "Trio",
                           "for_call": False})
            # By the names Ana calls them, as Introduce asks.
            kept.ask(ana, {"cmd": "introduce", "who": contact(ana, bo)["name"], "to": dee_name})
            # Leaving: Bo, who had declined; Dee, after joining; and Ana, the
            # owner, choosing who looks after it, anyway, and back again.
            kept.ask(dee, {"cmd": "group-leaving", "group": gb})
            kept.ask(dee, {"cmd": "group-leave", "group": gb})
            leaving = kept.ask(ana, {"cmd": "group-leaving", "group": gb})
            members = ana.ask({"cmd": "group-members", "group": gb})["members"]
            admins = [bytes.fromhex(m["id"]) for m in members if not m.get("you") and not m.get("left")]
            kept.ask(ana, {"cmd": "group-leave", "group": gb, "admins": admins[:1], "anyway": True})
            look()
            for r in ana.ask({"cmd": "groups"}).get("rejoin") or []:
                kept.ask(ana, {"cmd": "group-rejoin", "group": r["group"]})
            print("   leaving said:", {k: v for k, v in leaving.items() if k != "ok"})
            look()
            # What Ana calls Bo, his picture, how she regards him.
            who = ident(ana, bo)
            picture = root / "bo.png"
            picture.write_bytes(bytes.fromhex(
                "89504e470d0a1a0a0000000d49484452000000010000000108060000001f15c489"
                "0000000d49444154789c6360f8ff3f0005fe02fea72d9b4b0000000049454e44ae426082"))
            kept.ask(ana, {"cmd": "contact", "who": who, "name": "Bobby"})
            kept.ask(ana, {"cmd": "contact", "who": who, "picture": str(picture)})
            look()
            kept.ask(ana, {"cmd": "contact", "who": who, "name": ""})
            kept.ask(ana, {"cmd": "contact", "who": who, "picture": ""})
            for setting in ("hosts-only", "trust", "name-hosts", "no-hosts"):
                kept.ask(ana, {"cmd": "contact", "who": who, "setting": setting})
            kept.ask(ana, {"cmd": "contact", "who": who, "setting": "no-host", "host": "attic"})
            kept.ask(ana, {"cmd": "contact", "who": who, "setting": "refuse"})
            look()
            kept.ask(ana, {"cmd": "contact", "who": who, "setting": "unrefuse"})
            look()
        step("groups as the window changes them", groups_changed)

        def messages_changed():
            note = root / "note.txt"
            note.write_text("the words\n")
            duo = kept.ask(ana, {"cmd": "group-create", "name": "Duo", "people": [ident(ana, bo)]})["group"]
            until(lambda: any(o["group"] == duo for o in bo.ask({"cmd": "groups"})["offers"]),
                  "Bo is offered Duo", 40)
            kept.ask(bo, {"cmd": "group-join", "group": bytes.fromhex(duo)})
            for where in ({"who": ident(ana, bo)}, {"group": bytes.fromhex(duo)}):
                theirs = {"who": ident(bo, ana)} if "who" in where else where
                kept.ask(ana, {"cmd": "say", **where, "text": "a file for you", "attach": [str(note)]})

                def arrived():
                    ms = bo.ask({"cmd": "messages", **theirs})["messages"]
                    return [m for m in ms if m.get("attachments")]
                until(arrived, "Bo has the file", 60)
                m = bytes.fromhex(arrived()[-1]["id"])
                to = root / f"saved-{len(where)}-{where.get('group', b'').hex()[:4]}.txt"
                kept.ask(bo, {"cmd": "save-attachment", **theirs, "id": m, "index": 0, "to": str(to)})
                kept.ask(bo, {"cmd": "save-attachment", **theirs, "id": m, "index": 5, "to": str(to)})
                kept.ask(bo, {"cmd": "react", **theirs, "id": m, "text": "👍"})
                kept.ask(bo, {"cmd": "react", **theirs, "id": m, "text": ""})
                kept.ask(ana, {"cmd": "edit-message", **where, "id": m, "text": "a file, for you"})
                kept.ask(bo, {"cmd": "edit-message", **theirs, "id": m, "text": "not mine"})
                look()
                kept.ask(ana, {"cmd": "delete-message", **where, "id": m})
                kept.ask(ana, {"cmd": "delete-message", **where, "id": m})
            look()
            # Ana introduces Cy and Bo to Dee, by name: Dee, asked to meet
            # each, has two waiting, a page each; and says no.
            for who in (cy, bo):
                kept.ask(ana, {"cmd": "introduce", "who": contact(ana, who)["name"],
                               "to": contact(ana, dee)["name"]})
            until(lambda: len(dee.ask({"cmd": "introductions"})["introductions"]) >= 2,
                  "Dee is asked to meet two", 60)
            look()
            for p in (cy, dee):
                for i in p.ask({"cmd": "introductions"}).get("introductions") or []:
                    kept.ask(p, {"cmd": "introduction-decline", "id": bytes.fromhex(i["id"])})
                    kept.ask(p, {"cmd": "introduction-decline", "id": bytes.fromhex(i["id"])})
            look()
        step("messages as the window changes them", messages_changed)

        def files_changed():
            src = root / "src"
            src.mkdir(exist_ok=True)
            plan = src / "plan.txt"
            kept.ask(ana, {"cmd": "mkdir", "path": "Trip"})
            kept.ask(ana, {"cmd": "mkdir", "path": "Trip"})
            for words in ("the plan\n", "the plan, again\n"):
                plan.write_text(words)
                kept.ask(ana, {"cmd": "put", "from": str(plan), "to": "Trip"})
                time.sleep(1.2)
            kept.ask(ana, {"cmd": "put", "from": str(src / "none.txt"), "to": "Trip"})
            kept.ask(ana, {"cmd": "move", "from": "Trip/plan.txt", "to": "Trip/the plan.txt"})
            kept.ask(ana, {"cmd": "move", "from": "Trip/gone.txt", "to": "Trip/x.txt"})
            out = root / "out"
            out.mkdir(exist_ok=True)
            kept.ask(ana, {"cmd": "save", "path": "Trip/the plan.txt", "to": str(out / "plan.txt")})
            kept.ask(ana, {"cmd": "save", "path": "Trip/the plan.txt", "to": str(out / "plan-1.txt"),
                           "version": 1})
            kept.ask(ana, {"cmd": "save", "path": "Trip/none.txt", "to": str(out / "none.txt")})
            kept.ask(ana, {"cmd": "history", "path": "Trip/the plan.txt"})
            kept.ask(ana, {"cmd": "restore", "path": "Trip/the plan.txt", "version": 1})
            kept.ask(ana, {"cmd": "restore", "path": "Trip/the plan.txt", "version": 99})
            kept.ask(ana, {"cmd": "history", "path": "Trip/the plan.txt"})
            kept.ask(ana, {"cmd": "history", "path": "Trip/the plan.txt", "limit": 1})
            # Bo shares a file with Ana; she keeps a copy of it in her own.
            shared = src / "notes.txt"
            shared.write_text("notes\n")
            kept.ask(bo, {"cmd": "put", "from": str(shared), "to": "People/Ana"})
            until(lambda: any(f["name"] == "notes.txt" for f in
                              ana.ask({"cmd": "files", "path": "People/Bo"}).get("files") or []),
                  "Bo's notes reach Ana", 60)
            kept.ask(ana, {"cmd": "copy", "from": "People/Bo/notes.txt", "to": ""})
            kept.ask(ana, {"cmd": "copy", "from": "People/Bo/nothing.txt", "to": ""})
            # Shared with Bo, by the start of his id as text, as the window does.
            who = contact(ana, bo)["identity"][:16]
            kept.ask(ana, {"cmd": "share", "who": who, "paths": ["Trip"]})
            kept.ask(ana, {"cmd": "share", "who": who, "paths": ["Trip/the plan.txt"],
                           "text": "the plan"})
            kept.ask(ana, {"cmd": "share", "who": who, "paths": ["Nowhere"], "text": ""})
            # One name deleted twice; each brought back, by its id.
            for words in ("first\n", "second\n"):
                (src / "list.txt").write_text(words)
                kept.ask(ana, {"cmd": "put", "from": str(src / "list.txt"), "to": "Trip"})
                kept.ask(ana, {"cmd": "remove", "path": "Trip/list.txt"})
            kept.ask(ana, {"cmd": "remove", "path": "Trip/list.txt"})
            gone = ana.ask({"cmd": "deleted", "path": "Trip"}).get("files") or []
            kept.ask(ana, {"cmd": "deleted", "path": "Trip"})
            kept.ask(ana, {"cmd": "deleted", "path": "Trip", "limit": 1})
            for g in [g for g in gone if g["name"] == "list.txt"]:
                kept.ask(ana, {"cmd": "undelete", "path": "Trip/list.txt", "id": bytes.fromhex(g["id"])})
            kept.ask(ana, {"cmd": "undelete", "path": "Trip/never.txt"})
            kept.ask(ana, {"cmd": "conflicts"})
            look()
        step("files as the window changes them", files_changed)
    finally:
        for p in people:
            p.stop()
        shutil.rmtree(root, ignore_errors=True)
    print(f"{kept.new} replies kept anew in {out}")


if __name__ == "__main__":
    main()
