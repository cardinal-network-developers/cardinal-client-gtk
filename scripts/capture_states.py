#!/usr/bin/env python3
"""Replies of real services in states the drives seldom bring about, for the
test that reads every captured reply the old way, by name, and typed
(src/same_reading.rs): the fields a reply may leave out, there. No window
is started; services of CARDINAL2_BIN on this computer, and, where it is
given, two of CARDINAL_OLD_BIN (a release the later ones cannot read; the
2 line has none yet, so those steps say CROSS-VERSION SKIPPED):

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
  twice and brings back each, by its id, and what cannot be done of each;
- guardians and a recovery: Hal, on a phone and a laptop, asks Ivy, Jo
  and Max; Ivy and Jo accept (and Nia, unasked), and he names them
  (without his words, error 5, with the wrong ones, and with Max, who has
  not accepted yet, first);
  he changes them to Ivy and Max (who accept, Ivy again, first), which his
  laptop is told his phone asked for (`device`), says the change is not him, and Ivy and
  Jo confirm it after the wait; his laptop takes Nia out of Hearth and his
  phone OKs it; a stranger starts a recovery of him with Ivy's
  invitation, his phone says it is not him and Ivy never confirms it
  (Max, shown it later with a warning, says so too);
  both his devices are lost; his new device, with Ivy beside him, makes
  an invitation for her (taken up first without saying whom for), takes
  Max's, and both agree and confirm; Finish, asking nothing of when they
  were lost (D212);
  and the move his old devices confirmed is listed, asked to be undone
  (refused, on node 4320b4e) and dismissed; the laptop he no longer has,
  the phone he still has, and steps set aside (`recover-steps`, D296);
- setting up: the words, asked back wrong and then right; then always
  on, which the recovery sheet names;
- someone refused added to a group: Bo makes Duet with Ana, who refuses
  Cy, and then adds Cy; Ana's device says so until she has seen it
  (`group-refused-seen`, D179);
- a lost device removed and reviewed: Kim's phone writes to Bo while her
  laptop is away, and is lost; the laptop removes it (`remove-device`,
  lost), says whom she guards (`lost_held`) and how many spaces wait
  (`reviews_waiting`); the review, Not me and Keep all
  (`review-keep`); Bo's messages unconfirmed, then not hers (D212, D243,
  D247);
- settings as the window changes them: Ana's name, read markers, her
  network, a copy for her devices, history emptied (of all, of one space,
  of none) and kept for a while (and not, and wrong), her device renamed
  (and one that is none), invitations made, taken up wrong, a code typed
  wrong, a new device showing a code to pair, named and not; and Ana's
  offer to host Bo after a message of hers, which he takes up and she
  ends;
- the simplified interface (api 4, node `simplify`): Ana's invitation
  meant for Bo, which Bo, her contact already, takes up (`again`); one
  meant for Evelyn, which Eve takes up, a new contact; programs asking:
  the calendar (`cardinal-calendar`, beside CARDINAL2_BIN) starts two
  calendars of Ana's, she shares both with Bo, who joins both and allows
  his calendar program to see one he picks (`applications`, with the
  `spaces` of each), says no to it once, and revokes an approval; and, with
  CARDINAL_OLD_BIN (v0.1.29 here), one of a person's devices on it after
  the other is updated, which cannot sync with it (`old_software`);
- asked of the always-on device: Hana, who has one, makes Orchard sharing
  it and Shed not (`group-create` `reach`), leaves each and rejoins it
  (`shared`, `waiting`, D278), turns introducing unasked off in Orchard,
  where Ivo's request to meet Jo then waits for her (`requests`), and she
  introduces them by hand; Ivo asks her to put him back in touch with Jo
  (`group-connect` `via`), and Jo is told Ivo is a contact (D257); and
  Ivo's calendar shares a space with her, which she takes up sharing it
  (`app-offers`, `app-join` `reach`);
- names and same names (D141, D143, D148): Pia knows Quin, Rae, Sol, who
  calls himself Rae too, and Tom, who calls himself Quin; she takes Sol's
  invitation without a name (`accept`'s `own`, `suggested`, `same_name`),
  introduces Quin as Quin from work (`public_name`), calls Sol that for a
  moment (`contact`'s `same_name`), makes Porch with Quin, Rae and Sol and
  adds Tom (`same_name` of each); she introduces Quin to Rae as "Quin",
  whom Rae knows only as Tom's name in Porch, and both take it up; Tom to
  Rae, who leaves it waiting; Sol asks her to introduce him to Rae, which
  waits for her (`requests`, `asker`); everyone's `contacts` with `seen`
  and `names` of each;
- contested, frozen and locked out, by the test switches (node 792078d's
  debug builds, D276): Una's service contests her and Wes's freezes him
  as each checks their words, and Vic, who made Yard with both, lists
  which; Xan's leaves Yul out of a new key for Loft, and counts his
  notice;
- a conversation moved (D206, D225): Zia and Abe meet in suite 1 and
  talk; Zia moves their conversation to suite 2 (`contact-move`, refused
  first for a suite that replaces nothing, and again once moved), Abe's
  device takes it, and they talk in the new part (`messages`' `parts`,
  the old with its cut); Zia moves Shore, hers, to suite 2 (`group-move`,
  refused first to Abe, who does not own it); and Zia's device says it
  starts before anyone signs in, and not, and starts its journal afresh
  (`starts-at-boot`, `journal-replace`);
- a computer set to stay on (D376), with a stand-in for `loginctl`: it
  goes on at logout (`stays_on`), lingering that was on before is left on
  (`note`), the computer refuses, and a host that would stop at logout says
  so (`stops_at_logout`);
- a request answered and refused, a space declined (D282-D286): Kai's
  Den, with Lea and Mo, who each write there (`author`); Lea asks to
  meet Mo, Kai's yes is the request's own, and it says she introduced
  them, then that Mo said no (`introduced`, `refused`); Lea's calendar
  shares a space with Kai, who says no to it (`app-decline`);
- a group handed on and started fresh (D293-D295, D305): Ola's phone
  writes in Barn, which she starts fresh (`group-start-fresh`), and
  everyone is told it was (`fresh`); she previews removing the phone, and
  this device (refused), then removes it (`carried`), and puts aside the
  note of whom the move left out (`group-not-added-seen`); she asks Pip to take Barn on, withdraws it, asks Sam,
  who says no, and Pip again, who takes it on (`group-hand-on`,
  `group-take-on`, `take_on`, `asked_take_on`);
- programs ask to change a space and propose a message (D318-D321): Kai's
  program starts Club and Shed and shares both with Lia, who joins both
  (`app-taken`); it asks to make her a reader and to take her out, each
  answered no (`who`); it proposes two links to her conversation, with a
  file, and a letter to Porch, a group (`propose`'s `text`, `files`,
  `kind`, `fields`, `group`; `basic-nodes`); Lia revokes Shed for her
  programs and leaves it (`app-taken-revoke`, `app-leave`); Kai leaves
  Club, which he owns, asked whom to make its admin first;
- contacts from a shared space (D324): Ned's Attic and Loft with Ora and
  Pat, not each other's contacts; Ora invites Pat from Attic, withdraws it
  and invites her again (`space-invite`, `mine`); Pat finds it (`told`,
  `shared`), says no (`declined`), and accepts a newer one from the list;
- handing on and stepping out (round 1220c): Rex's program shares Boats
  and Oars with Sue and Val and asks to hand each on (`hand-on`); Sue takes
  Boats on (`take_on_from`, `owner_leaves`, `app-take-on`), Val is offered
  it handed on (`handed_on`), says no to Oars and leaves it (`left`).
- an application's members and a replaced invitation (round 1220d): Tom's
  program shares Deck with Uma and Wes, not each other's contacts; Uma
  lists its members (`app-members`), invites Wes by id, and again; Wes uses
  the first, refused at once as no longer taken, then the newer; Tom
  leaves Deck, asked whom to make its admin (`choose_admins`), and names
  Uma by her id.
- a chat newly here, and a contact's device on the sheet: Fern meets Kit and
  makes a group with him, each with nothing said in it (`since`); he keeps
  a copy of her things on a device reached from outside, which her
  recovery sheet names as his (`who`).
- a program asked about once (D366): Nora's Lists, refused twice
  (`refused`), then allowed (`approval-set`); on her laptop, let see one
  (`app-answer` `spaces`), then change it (`given`), starting one of its
  own (`under`), and turned to all, off and on again.

After each step every request the window makes that only reads is asked
of each, as it is and with pages small enough to need `next` (`limit`);
and each request a step makes is kept with its reply. Each reply kept once,
as the drives keep them: a line of the request's name, its message and the
reply, in hex.

    CARDINAL2_BIN=…/cardinal2 CARDINAL_TMP=/tmp \\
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
        for cmd in ("introductions", "space-usage", "conflicts", "conversations", "contacts", "groups",
                    "space-invitations"):
            ask(cmd=cmd)
            ask(cmd=cmd, limit=1)
        # Everyone seen, and every name each is known by (D148, D141).
        for c in ask(cmd="contacts", seen=True).get("contacts") or []:
            who = bytes.fromhex(c["identity"])
            ask(cmd="names", who=who)
            ask(cmd="names", who=who, limit=1)
        ask(cmd="contacts", seen=True, limit=1)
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
            for m in ask(cmd="group-members", group=group).get("members") or []:
                if not m.get("you"):
                    ask(cmd="names", who=bytes.fromhex(m["id"]), group=group)
            ask(cmd="group-leaving", group=group)
        # Who is in each application's space taken here, and not left
        # (`app-members`, node 7bfa902).
        for t in ask(cmd="app-taken").get("taken") or []:
            if not t.get("left"):
                ask(cmd="app-members", space=bytes.fromhex(t["space"]))
                ask(cmd="app-members", space=bytes.fromhex(t["space"]), limit=1)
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
        if line.startswith("cardinal2 pair "):
            code = line.removeprefix("cardinal2 pair ").split()[0]
        m = re.search(r"--at \S*:(\d+)", line)
        if m:
            at = f"127.0.0.1:{m.group(1)}"
    return shower, code, at


def fresh_words(root, name):
    """A person on a new device, set up and mounted, and their 24 words."""
    p = person(root, name)
    said = p.cli("init", "--yes", "--name", name)
    until(lambda: p.ask({"cmd": "status"}).get("mounted"), f"{name} mounts", 60)
    numbered = {int(n): w for n, w in re.findall(r"\b(\d+)\.\s+([a-z]+)", said)}
    return p, " ".join(numbered[i] for i in range(1, 25))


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
            quick = {"CARDINAL2_TEST_CHECK_INTERVAL_MS": "1500", "CARDINAL2_TEST_CHECK_MIN_AGE_MS": "2000"}
            saved = dict(os.environ)
            os.environ.update({**quick, "CARDINAL2_TEST_BLOB_DELAY_MS": "2000",
                               "CARDINAL2_TEST_ROUTER_MAC": "02:00:5e:00:00:01"})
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
                # The 2 line has no earlier release yet, and never meets 1
                # line software (D194).
                print("   CROSS-VERSION SKIPPED: no CARDINAL_OLD_BIN")
                return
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

        def guardians_and_recovery():
            # Hal, on a phone and a laptop; Ivy and Jo his first guardians,
            # Max asked and accepting later, Nia in a group of his.
            hal, words = fresh_words(root, "Hal")
            lap = person(root, "HalLaptop")
            people.extend([hal, lap])
            copies.pair(hal, lap)
            until(lambda: lap.ask({"cmd": "status"}).get("identity"), "Hal's laptop joins", 60)
            ivy, jo, mx, nia = (fresh(root, n) for n in ("Ivy", "Jo", "Max", "Nia"))
            people.extend([ivy, jo, mx, nia])
            for g in (ivy, jo, mx, nia):
                meet(kept, hal, g)
            meet(kept, ivy, nia)
            named = lambda g: contact(hal, g)["name"]  # noqa: E731
            sees = lambda f, what, secs=60: until(lambda: (time.sleep(0.3), f())[1], what, secs)  # noqa: E731
            guarded = lambda g: next((x for x in g.ask({"cmd": "guarding"})["guarding"]  # noqa: E731
                                      if x["name"].lower() == "hal"), None)
            # Asked, and the answers.
            for g in (ivy, jo, mx):
                kept.ask(hal, {"cmd": "guardians-ask", "who": named(g)})
            kept.ask(hal, {"cmd": "guardians-ask", "who": "Nobody"})
            for g in (ivy, jo, mx):
                sees(lambda: "Hal" in g.ask({"cmd": "guarding"})["asked"], f"{g.name} is asked")
            for p in (hal, ivy, mx):
                kept.look(p)
            kept.ask(ivy, {"cmd": "guarding-caution", "who": "Hal"})
            for g in (ivy, jo):
                kept.ask(g, {"cmd": "guarding-accept", "who": "Hal"})
            kept.ask(ivy, {"cmd": "guarding-accept", "who": "Hal"})
            kept.ask(nia, {"cmd": "guarding-accept", "who": "Hal"})
            # Nia, who was not asked, accepts all the same.
            sees(lambda: {named(ivy), named(jo)} <= set(hal.ask({"cmd": "guardians"})["ready"]),
                 "Hal sees Ivy and Jo accepted")
            for p in (hal, ivy):
                kept.look(p)
            # Chosen: without the words (error 5), with the wrong ones, with
            # someone who did not accept, then as they should be.
            first = [named(ivy), named(jo)]
            kept.ask(hal, {"cmd": "guardians-set", "who": first, "threshold": 2, "delay": 4})
            kept.ask(hal, {"cmd": "guardians-set", "who": first, "threshold": 2, "delay": 4,
                           "words": "these are not the words"})
            kept.ask(hal, {"cmd": "guardians-set", "who": first + [named(mx)], "threshold": 2,
                           "delay": 4, "words": words})
            sees(lambda: kept.ask(hal, {"cmd": "guardians-set", "who": first, "threshold": 2, "delay": 4,
                                        "words": words}).get("ok"), "Hal names Ivy and Jo")
            for g in (ivy, jo):
                sees(lambda: guarded(g), f"{g.name} guards Hal")
                hal.cli("say", named(g), "you guard me now")
                sees(lambda: guarded(g)["account_copy"], f"{g.name} holds Hal's account", 90)
            for p in (hal, ivy, jo):
                kept.look(p)
            # A change, to Ivy and Max: Max accepts first; Hal says it is
            # not him, and then the guardians in office confirm it.
            # Someone named again accepts again first.
            kept.ask(hal, {"cmd": "guardians-set", "who": [named(ivy), named(mx)], "threshold": 2,
                           "delay": 4})
            for g in (mx, ivy):
                kept.ask(g, {"cmd": "guarding-accept", "who": "Hal"})
            kept.look(hal)
            sees(lambda: kept.ask(hal, {"cmd": "guardians-set", "who": [named(ivy), named(mx)],
                                        "threshold": 2, "delay": 4}).get("ok"), "Hal asks for the change")
            sees(lambda: hal.ask({"cmd": "guardians"})["changes"], "the change waits")
            sees(lambda: guarded(ivy)["changes"], "Ivy is shown the change")
            # His laptop is told which of his devices asked (`device`, D305).
            sees(lambda: any(c.get("device") for c in lap.ask({"cmd": "guardians"})["changes"]),
                 "Hal's laptop is told his phone asked")
            for p in (hal, lap, ivy, jo, mx):
                kept.look(p)
            change = hal.ask({"cmd": "guardians"})["changes"][0]["fingerprint"]
            kept.ask(hal, {"cmd": "guardians-object", "fingerprint": change})
            kept.ask(hal, {"cmd": "guardians-object", "fingerprint": "no such words at all"})
            sees(lambda: guarded(ivy)["changes"][0]["objected"], "Ivy hears Hal objected")
            for p in (hal, ivy):
                kept.look(p)
            kept.ask(ivy, {"cmd": "guarding-confirm-change", "who": "Hal", "understood": False})
            for g in (ivy, jo):
                sees(lambda: kept.ask(g, {"cmd": "guarding-confirm-change", "who": "Hal",
                                          "fingerprint": change, "understood": True}).get("ok"),
                     f"{g.name} confirms the change", 60)
                kept.look(g)
            sees(lambda: sorted(hal.ask({"cmd": "guardians"})["names"]) == sorted([named(ivy), named(mx)]),
                 "Hal's guardians are Ivy and Max", 60)
            sees(lambda: jo.ask({"cmd": "guarding"})["no_longer_needed"], "Jo is no longer needed", 60)
            hal.cli("say", named(mx), "you guard me now")
            sees(lambda: (guarded(mx) or {}).get("account_copy"), "Max holds Hal's account", 90)
            for p in (hal, ivy, jo, mx):
                kept.look(p)

            # A group of Hal's, moved by his laptop and OK'd by his phone,
            # before both are lost (D84).
            g1 = kept.ask(lap, {"cmd": "group-create", "name": "Hearth",
                                "people": [named(ivy), named(nia)]})["group"]
            for p in (ivy, nia):
                sees(lambda: any(o["group"] == g1 for o in p.ask({"cmd": "groups"})["offers"]),
                     f"{p.name} is offered Hearth")
                kept.ask(p, {"cmd": "group-join", "group": bytes.fromhex(g1)})
            stands = lambda p, g: any(x["group"] == g and not x.get("ended")  # noqa: E731
                                      for x in p.ask({"cmd": "groups"})["groups"])
            sees(lambda: stands(nia, g1) and stands(hal, g1), "Hearth stands")
            members = lap.ask({"cmd": "group-members", "group": bytes.fromhex(g1)})["members"]
            nia_id = next(m["id"] for m in members if m["name"].lower().startswith("nia"))
            g2 = kept.ask(lap, {"cmd": "group-remove", "group": bytes.fromhex(g1),
                                "who": bytes.fromhex(nia_id)})["group"]
            sees(lambda: any(x["group"] == g2 and x.get("to_confirm") for x in hal.ask({"cmd": "groups"})["groups"]),
                 "the phone is asked its OK")
            kept.ask(hal, {"cmd": "group-confirm-move", "group": bytes.fromhex(g2),
                           "moves": [bytes.fromhex(g1)], "to": [bytes.fromhex(g2)]})
            sees(lambda: stands(ivy, g2), "Ivy follows")
            time.sleep(3)
            # What the laptop writes after this is for the review (D212):
            # nothing says when the devices were lost.
            time.sleep(1.2)
            late = root / "late.txt"
            late.write_text("written after the loss\n")
            kept.ask(lap, {"cmd": "put", "from": str(late), "to": ""})
            time.sleep(2)

            # A recovery that is not Hal: his phone says so, and Ivy never
            # confirms it.
            not_him = person(root, "NotHal")
            people.append(not_him)
            sees(lambda: answers(not_him, {"cmd": "status"}).get("ok"), "the stranger's device answers", 30)
            code = kept.ask(ivy, {"cmd": "guarding-invite", "who": "Hal"})["code"]
            kept.ask(ivy, {"cmd": "guarding-invite", "who": "Nobody"})
            kept.ask(not_him, {"cmd": "recover-start", "code": "cardinal:not-an-invitation"})
            fp_a = kept.ask(not_him, {"cmd": "recover-start", "code": code})["fingerprint"]
            kept.look(not_him)
            shown_to = lambda g, fp: any(r["fingerprint"] == fp for r in (guarded(g) or {}).get("recoveries", []))  # noqa: E731
            sees(lambda: shown_to(ivy, fp_a), "Ivy sees the stranger's recovery")
            sees(lambda: any(r["fingerprint"] == fp_a for r in hal.ask({"cmd": "guardians"})["recoveries"]),
                 "Hal's phone hears of it")
            for p in (hal, ivy):
                kept.look(p)
            kept.ask(hal, {"cmd": "guardians-object", "fingerprint": fp_a})
            sees(lambda: next(r for r in guarded(ivy)["recoveries"] if r["fingerprint"] == fp_a)["objected"],
                 "Ivy hears it is not Hal")
            kept.ask(ivy, {"cmd": "guarding-never", "who": "Hal", "fingerprint": fp_a})
            kept.ask(ivy, {"cmd": "guarding-never", "who": "Nobody", "fingerprint": fp_a})
            for p in (hal, ivy, not_him):
                kept.look(p)
            not_him.stop()
            people.remove(not_him)
            hal.stop()
            lap.stop()
            people.remove(hal)
            people.remove(lap)

            # Hal's new device, with Ivy beside him first, then Max's
            # invitation.
            new = person(root, "HalNew")
            people.append(new)
            sees(lambda: answers(new, {"cmd": "status"}).get("ok"), "the new device answers", 30)
            kept.look(new)
            kept.ask(new, {"cmd": "recover-start"})
            here = kept.ask(new, {"cmd": "recover-invite"})["code"]
            kept.look(new)
            kept.ask(ivy, {"cmd": "accept", "code": here})
            kept.ask(ivy, {"cmd": "accept", "code": here, "for": "Nobody"})
            kept.ask(ivy, {"cmd": "accept", "code": here, "for": "Hal"})
            sees(lambda: new.ask({"cmd": "recover"}).get("identity"), "the new device knows whom")
            sees(lambda: new.ask({"cmd": "recover"}).get("asked"), "Ivy's device proposes it")
            fp = new.ask({"cmd": "recover"})["fingerprint"]
            kept.look(new)
            code = kept.ask(mx, {"cmd": "guarding-invite", "who": "Hal"})["code"]
            kept.ask(new, {"cmd": "recover-start", "code": code})
            sees(lambda: new.ask({"cmd": "recover"}).get("guardians") == 2, "the new device meets both")
            # Each guarding kept as it comes: one who never said so of the
            # stranger's is shown that one alone, with a warning, until they
            # say never to confirm it.
            seen_by = lambda g, fp: any(  # noqa: E731
                r["fingerprint"] == fp for x in kept.ask(g, {"cmd": "guarding"})["guarding"]
                if x["name"].lower() == "hal" for r in x["recoveries"])
            for g in (ivy, mx):
                sees(lambda: seen_by(g, fp) or seen_by(g, fp_a), f"{g.name} sees a recovery of Hal", 90)
                if not shown_to(g, fp):
                    kept.look(g)
                    kept.ask(g, {"cmd": "guarding-never", "who": "Hal", "fingerprint": fp_a})
                sees(lambda: shown_to(g, fp), f"{g.name} sees Hal's recovery", 90)
                kept.look(g)
            kept.look(new)
            kept.ask(ivy, {"cmd": "guarding-caution", "who": "Hal"})
            kept.ask(ivy, {"cmd": "guarding-endorse", "who": "Hal", "fingerprint": "five words not heard right",
                           "understood": True})
            kept.ask(ivy, {"cmd": "guarding-endorse", "who": "Hal", "fingerprint": fp, "understood": False})
            kept.ask(ivy, {"cmd": "guarding-endorse", "who": "Hal", "fingerprint": fp, "understood": True})
            kept.look(ivy)
            kept.look(new)
            kept.ask(mx, {"cmd": "guarding-endorse", "who": "Hal", "fingerprint": fp, "understood": True})
            sees(lambda: new.ask({"cmd": "recover"}).get("endorsed") == 2, "both agreed")
            for p in (ivy, mx, new):
                kept.look(p)
            kept.ask(ivy, {"cmd": "guarding-confirm", "who": "Hal", "fingerprint": fp, "understood": True})
            for g in (ivy, mx):
                sees(lambda: kept.ask(g, {"cmd": "guarding-confirm", "who": "Hal", "fingerprint": fp,
                                          "understood": True}).get("ok"), f"{g.name} confirms", 60)
                kept.look(g)
            sees(lambda: (lambda v: v.get("in_effect") and v.get("held"))(new.ask({"cmd": "recover"})),
                 "in effect, the account back", 90)
            kept.look(new)
            kept.ask(new, {"cmd": "recover-finish"})
            kept.look(new)
            # What the person sets aside of steps 5 to 7, and the devices
            # they no longer have or still have, held in the account (D296):
            # the laptop no longer had, the phone still had, step 6 set
            # aside and taken up again, step 7 set aside; and what cannot
            # be said.
            sees(lambda: new.ask({"cmd": "recover"}).get("pair_again"), "devices to pair again", 60)
            try:
                until(lambda: new.ask({"cmd": "recover"}).get("set_aside") is not None,
                      "the account holds the steps", 90)
            except SystemExit as e:
                print(f"   {e}")
            again = new.ask({"cmd": "recover"})["pair_again"]
            for d, had in zip(again, (False, True)):
                try:
                    kept.ask(new, {"cmd": "recover-steps", "device": bytes.fromhex(d["key"]), "had": had})
                except Exception as e:  # noqa: BLE001
                    print(f"   recover-steps: {e}")
            for st, aside in ((6, True), (6, False), (7, True), (4, True)):
                try:
                    kept.ask(new, {"cmd": "recover-steps", "step": st, "set_aside": aside})
                except Exception as e:  # noqa: BLE001
                    print(f"   recover-steps: {e}")
            kept.ask(new, {"cmd": "recover-steps", "device": bytes(8)})
            kept.look(new)
            for p in (ivy, mx):
                kept.look(p)
            # What the old devices confirmed stands, listed to undo.
            ivy_at, new_at = f"127.0.0.1:{ivy.port}", f"127.0.0.1:{new.port}"

            def listed():
                answers(new, {"cmd": "contacts"})
                try:
                    new.cli("contacts", "ivy", "--look", "--at", ivy_at)
                    ivy.cli("contacts", "Hal", "--look", "--at", new_at)
                except (RuntimeError, SystemExit):
                    pass
                time.sleep(1)
                return new.ask({"cmd": "recover"}).get("kept_changes")
            # On cardinal2 (node 984613c) none is listed here: what the old
            # devices did is for the review (D212). Said, and the rest goes on.
            try:
                until(listed, "the kept change is listed", 150)
                kept.look(new)
                until(lambda: listed() and stands(new, g2), "the new device holds Hearth", 150)
            except SystemExit as e:
                print(f"   {e}")
            kept.look(new)
            kept.ask(new, {"cmd": "recover-undo", "to": bytes(32)})
            # Undone once the new device holds the group itself. (On node
            # 4320b4e it is refused here, as held and then as nothing left
            # to undo, Nia not having heard of the recovery: each refusal
            # is kept, and the rest goes on.)
            try:
                until(lambda: listed() is not None
                      and kept.ask(new, {"cmd": "recover-undo", "to": bytes.fromhex(g2)}).get("ok"),
                      "the change is undone", 120)
            except SystemExit as e:
                print(f"   {e}")
            kept.look(new)
            kept.ask(new, {"cmd": "recover-kept-seen", "to": []})
            kept.ask(new, {"cmd": "recover-kept-seen", "to": [bytes.fromhex(g2)]})
            kept.look(new)
            # What the review asks (piece 3): the spaces to review, and the
            # people seen, those only the old journal noted marked (D258).
            kept.ask(new, {"cmd": "review"})
            kept.ask(new, {"cmd": "contacts", "seen": True})
        step("guardians and a recovery", guardians_and_recovery)

        def setting_up():
            pat = person(root, "Pat")
            people.append(pat)
            until(lambda: answers(pat, {"cmd": "status"}).get("ok"), "Pat answers", 30)
            begun = kept.ask(pat, {"cmd": "setup-begin"})
            kept.ask(pat, {"cmd": "setup-finish", "name": "Pat", "answers": ["wrong", "words"]})
            begun = kept.ask(pat, {"cmd": "setup-begin"})
            asked = [begun["words"][i] for i in begun["ask"]]
            kept.ask(pat, {"cmd": "setup-finish", "name": "Pat", "answers": asked})
            kept.ask(pat, {"cmd": "setup-begin"})
            kept.look(pat)
            # Always on: the recovery sheet names it.
            until(lambda: answers(pat, {"cmd": "status"}).get("identity"), "Pat is set up", 30)
            kept.ask(pat, {"cmd": "host", "addresses": [f"127.0.0.1:{pat.port}"]})
            kept.ask(pat, {"cmd": "recovery-sheet"})
            kept.look(pat)
        step("setting up", setting_up)

        def refused_added():
            # Bo meets Cy, makes Duet with Ana, who refuses Cy; then he adds
            # Cy: Ana's device says someone she refused is in it, until she
            # says she has seen it (D179).
            if contact(bo, cy) is None:
                meet(kept, bo, cy)
            g = kept.ask(bo, {"cmd": "group-create", "name": "Duet", "people": [ident(bo, ana)]})["group"]
            until(lambda: any(o["group"] == g for o in ana.ask({"cmd": "groups"})["offers"]),
                  "Ana is offered Duet", 40)
            kept.ask(ana, {"cmd": "group-join", "group": bytes.fromhex(g)})
            cy_id = ident(ana, cy)
            kept.ask(ana, {"cmd": "contact", "who": cy_id, "setting": "refuse"})
            kept.ask(bo, {"cmd": "group-add", "group": bytes.fromhex(g), "people": [ident(bo, cy)]})
            duet = lambda: next((x for x in ana.ask({"cmd": "groups"})["groups"] if x["group"] == g), {})
            until(lambda: duet().get("refused_added"), "Ana hears Cy was added to Duet", 60)
            kept.look(ana)
            kept.ask(ana, {"cmd": "group-refused-seen", "group": bytes.fromhex(g)})
            kept.look(ana)
            kept.ask(ana, {"cmd": "contact", "who": cy_id, "setting": "unrefuse"})
        step("someone refused added to a group", refused_added)

        def lost_and_reviewed():
            # Kim has a laptop and a phone, knows Bo and guards Lu. While the
            # laptop is away the phone writes to Bo; then it is lost, and
            # the laptop removes it before it hears of that: whom she guards
            # (lost_held), the count (reviews_waiting), the review, Not me
            # from here and Keep all, and Bo's messages unconfirmed, then
            # not hers (D212, D243, D247).
            kim = fresh(root, "Kim")
            kim_bo, lu = fresh(root, "KimBo"), fresh(root, "Lu")
            phone = person(root, "KimPhone")
            people.extend([kim, kim_bo, lu, phone])
            copies.pair(kim, phone)
            until(lambda: phone.ask({"cmd": "status"}).get("mounted"), "Kim's phone joins", 60)
            meet(kept, kim, kim_bo)
            meet(kept, kim, lu)
            bo_name = contact(kim, kim_bo)["name"]
            kim_name = contact(kim_bo, kim)["name"]
            kept.ask(lu, {"cmd": "guardians-ask", "who": contact(lu, kim)["name"]})
            until(lambda: kim.ask({"cmd": "guarding"})["asked"], "Kim is asked by Lu", 40)
            kept.ask(kim, {"cmd": "guarding-accept", "who": contact(kim, lu)["name"]})
            until(lambda: phone.ask({"cmd": "say", "who": bo_name, "text": "from the phone"}).get("ok"),
                  "the phone talks to Bo", 60)
            kept.ask(kim_bo, {"cmd": "say", "who": kim_name, "text": "hi"})
            texts = lambda p, who: [m["text"] for m in p.ask({"cmd": "messages", "who": who})["messages"]]  # noqa: E731
            until(lambda: "from the phone" in texts(kim_bo, kim_name) and "hi" in texts(phone, bo_name),
                  "each knows the other's device", 60)
            kim.stop()
            phone.stop()
            phone.sock.unlink(missing_ok=True)
            copies.start(phone)
            for t in ("mine", "not mine"):
                phone.ask({"cmd": "say", "who": bo_name, "text": t})
            at = f"127.0.0.1:{kim_bo.port}"
            until(lambda: (subprocess.run([phone.bin, "contacts", bo_name, "--look", "--at", at], env=phone.env,
                                          capture_output=True, timeout=30), "not mine" in texts(kim_bo, kim_name))[1],
                  "Bo has what the phone wrote", 120)
            phone.stop()
            kim_bo.stop()
            kim.sock.unlink(missing_ok=True)
            copies.start(kim)
            key = next(d["key"] for d in kim.ask({"cmd": "status"})["devices"] if not d.get("this"))
            kept.ask(kim, {"cmd": "remove-device", "who": bytes.fromhex(key), "lost": True})
            kept.look(kim)
            kim_bo.sock.unlink(missing_ok=True)
            copies.start(kim_bo)
            look_bo = lambda: subprocess.run([kim.bin, "contacts", bo_name, "--look", "--at", at],  # noqa: E731
                                             env=kim.env, capture_output=True, timeout=30)
            listed = lambda: next((s for s in kim.ask({"cmd": "review"})["spaces"]  # noqa: E731
                                   if any(m["text"] == "not mine" for m in s["latest"])), None)
            until(lambda: (look_bo(), listed())[1], "the review lists what the phone wrote", 120)
            until(lambda: all(m.get("unconfirmed") for m in kim_bo.ask({"cmd": "messages", "who": kim_name})["messages"]
                              if m["text"] in ("mine", "not mine")), "Bo sees them unconfirmed", 90)
            for p in (kim, kim_bo):
                kept.look(p)
            kept.ask(kim, {"cmd": "review"})
            kept.ask(kim, {"cmd": "review", "limit": 1})
            space = listed()
            not_mine = next(m["id"] for m in space["latest"] if m["text"] == "not mine")
            kept.ask(kim, {"cmd": "review-keep", "space": bytes.fromhex(space["space"]),
                           "not_me": [bytes.fromhex(not_mine)]})
            # what was reviewed once is not again, and the rest kept whole
            kept.ask(kim, {"cmd": "review-keep", "space": bytes.fromhex(space["space"])})
            for s in kim.ask({"cmd": "review"})["spaces"]:
                if s["held"]:
                    kept.ask(kim, {"cmd": "review-keep", "space": bytes.fromhex(s["space"])})
            kept.ask(kim, {"cmd": "review"})
            until(lambda: (look_bo(), any(m.get("not_theirs") for m in kim_bo.ask(
                {"cmd": "messages", "who": kim_name})["messages"]))[1], "Bo sees not mine is not hers", 90)
            for p in (kim, kim_bo):
                kept.look(p)
        step("a lost device removed and reviewed", lost_and_reviewed)

        def settings_changed():
            # What the window asks of the service's settings, as it asks it.
            kept.ask(ana, {"cmd": "me", "name": "Ana Lee"})
            kept.ask(ana, {"cmd": "me"})
            kept.ask(ana, {"cmd": "me", "name": "Ana"})
            kept.ask(ana, {"cmd": "read-markers", "on": False})
            kept.ask(ana, {"cmd": "read-markers"})
            kept.ask(ana, {"cmd": "read-markers", "on": True})
            kept.ask(ana, {"cmd": "network", "mine": True})
            kept.ask(ana, {"cmd": "network", "mine": False})
            kept.ask(ana, {"cmd": "clip-copy", "text": "for my other devices"})
            # Freeing space: all history, one space's, and one that is none.
            for p in (ana, bo):
                (root / "note.txt").write_text("a note, twice\n")
                kept.ask(p, {"cmd": "put", "from": str(root / "note.txt"), "to": ""})
                (root / "note.txt").write_text("a note, changed\n")
                kept.ask(p, {"cmd": "put", "from": str(root / "note.txt"), "to": ""})
            spaces = ana.ask({"cmd": "space-usage"})["spaces"]
            kept.ask(ana, {"cmd": "space-usage"})
            kept.ask(ana, {"cmd": "space-usage", "limit": 1})
            kept.ask(ana, {"cmd": "history-empty", "space": bytes.fromhex(spaces[0]["space"])})
            kept.ask(ana, {"cmd": "history-empty", "space": bytes(32)})
            kept.ask(ana, {"cmd": "history-empty"})
            kept.ask(bo, {"cmd": "history-empty"})
            for keep in ("30", "1", "0", "a while"):
                kept.ask(ana, {"cmd": "keep-old", "keep": keep})
            kept.ask(ana, {"cmd": "space-usage"})
            # A device of Ana's renamed, by its key as Your devices holds it,
            # and one that is none.
            this = next(d for d in ana.ask({"cmd": "status"})["devices"] if d.get("this"))
            kept.ask(ana, {"cmd": "device-rename", "device": bytes.fromhex(this["key"]), "name": "Ana's phone"})
            kept.ask(ana, {"cmd": "device-rename", "device": bytes(8), "name": "nobody's"})
            # Invitations, made and taken up wrong; a pairing shown and typed
            # wrong.
            kept.ask(ana, {"cmd": "invite", "hosts_only": False})
            kept.ask(ana, {"cmd": "invite", "hosts_only": True, "address": f"127.0.0.1:{ana.port}"})
            kept.ask(bo, {"cmd": "accept", "code": "cardinal:not-an-invitation"})
            kept.ask(bo, {"cmd": "accept", "code": ""})
            kept.ask(ana, {"cmd": "pair-type", "code": "ABCD-EFGH"})
            kept.ask(ana, {"cmd": "pair-type", "code": "ABCD-EFGH", "admin": True})
            pat = person(root, "Quin")
            people.append(pat)
            until(lambda: answers(pat, {"cmd": "status"}).get("ok"), "Quin answers", 30)
            kept.ask(pat, {"cmd": "pair-show", "device": "Quin's laptop"})
            kept.ask(pat, {"cmd": "pair-status"})
            kept.ask(pat, {"cmd": "pair-show"})
            kept.ask(pat, {"cmd": "pair-status"})
            # An offer to host, after a message: placed after it.
            kept.ask(ana, {"cmd": "say", "who": ident(ana, bo), "text": "shall I keep your messages?"})
            until(lambda: bo.ask({"cmd": "messages", "who": ident(bo, ana)})["messages"], "Bo hears Ana", 40)
            kept.ask(ana, {"cmd": "host-offer", "who": ident(ana, bo), "envelopes": 256, "relay_mb": 50})
            until(lambda: any(h.get("after") for h in bo.ask({"cmd": "hosting"})["hosting"]),
                  "Bo is offered, after her message", 60)
            for p in (ana, bo):
                kept.ask(p, {"cmd": "hosting"})
            kept.ask(bo, {"cmd": "host-accept", "who": ident(bo, ana)})
            kept.ask(ana, {"cmd": "host-end", "who": ident(ana, bo)})
            look()
        step("settings as the window changes them", settings_changed)

        def simplified():
            at = f"127.0.0.1:{ana.port}"
            # Bo, Ana's contact already, takes up an invitation of hers
            # meant for him: they are back in touch (D109, D110).
            code = kept.ask(ana, {"cmd": "invite", "address": at, "name": "Ana",
                                  "meant_for": "Bo"})["code"]
            kept.ask(bo, {"cmd": "accept", "code": code})
            # Eve takes up one meant for Evelyn: a new contact of Ana's.
            eve = fresh(root, "Eve")
            people.append(eve)
            code = kept.ask(ana, {"cmd": "invite", "address": at, "name": "Ana",
                                  "meant_for": "Evelyn"})["code"]
            kept.ask(eve, {"cmd": "accept", "code": code, "name": "Ana"})
            until(lambda: (contact(ana, eve) or {}).get("connected"), "Ana meets Eve", 40)
            kept.look(ana)
            kept.look(eve)
            # Programs: the calendar asks, as a person's window answers.
            cal = Path(scene.BIN).with_name("cardinal-calendar")

            def calendar(p, *args):
                # beside the control socket, `s`, as the service puts it
                env = {**p.env, "CARDINAL2_APP_SOCKET": str(p.sock.with_name(p.sock.name + "-apps"))}
                return subprocess.Popen([str(cal), *args], env=env, stdout=subprocess.PIPE,
                                        stderr=subprocess.STDOUT, text=True)

            def question(p):
                got = []

                def asked():
                    got[:] = kept.ask(p, {"cmd": "app-questions"}).get("questions") or []
                    return got
                until(asked, f"{p.name} is asked", 40)
                kept.ask(p, {"cmd": "app-questions", "limit": 1})
                return got[0]

            def done(prog):
                out, _ = prog.communicate(timeout=60)
                if prog.returncode:
                    raise RuntimeError(f"cardinal-calendar: {out}")
                return out

            # Both started at once: one question for the program (D366).
            started = [calendar(ana, "new", name) for name in ("Ana's calendar", "Choir dates")]
            q = question(ana)
            kept.ask(ana, {"cmd": "app-answer", "id": q["id"], "yes": True})
            for s in started:
                done(s)
            # Both shared at once: two questions wait, more than a page of
            # one.
            both = [calendar(ana, "share", name) for name in ("Ana's calendar", "Choir dates")]
            until(lambda: len(kept.ask(ana, {"cmd": "app-questions"}).get("questions") or []) == 2,
                  "Ana is asked twice", 40)
            kept.ask(ana, {"cmd": "app-questions", "limit": 1})
            for q in kept.ask(ana, {"cmd": "app-questions"})["questions"]:
                kept.ask(ana, {"cmd": "app-answer", "id": q["id"], "yes": True,
                               "people": [ident(ana, bo)], "role": "reader"})
            for sharing in both:
                done(sharing)
            offers = []

            def both_offered():
                offers[:] = bo.ask({"cmd": "app-offers"}).get("offers") or []
                return len(offers) >= 2
            until(both_offered, "Bo is offered both", 60)
            for o in offers:
                bo.ask({"cmd": "app-join", "space": bytes.fromhex(o["space"])})
            # His calendar program asks for his: no, then the second alone.
            approving = calendar(bo, "approve")
            q = question(bo)
            kept.ask(bo, {"cmd": "app-answer", "id": q["id"], "yes": False})
            approving.communicate(timeout=60)  # told no, it ends unsuccessful
            approving = calendar(bo, "approve")
            q = question(bo)
            picked = bytes.fromhex(q["applications"][0]["spaces"][-1]["space"])
            kept.ask(bo, {"cmd": "app-answer", "id": q["id"], "yes": True, "spaces": [picked]})
            done(approving)
            for p in (ana, bo):
                kept.ask(p, {"cmd": "approvals"})
                kept.ask(p, {"cmd": "approvals", "limit": 1})
            first = kept.ask(ana, {"cmd": "approvals"})["approvals"][0]
            kept.ask(ana, {"cmd": "approval-revoke", "id": bytes.fromhex(first["id"])})
            kept.ask(ana, {"cmd": "approvals"})
            if OLD_BIN:
                # One of a person's devices on the release before, the other
                # updated: it runs software this one cannot sync with (D113).
                olga, pia = fresh(root, "Olga", OLD_BIN), person(root, "Pia", OLD_BIN)
                people.extend([olga, pia])
                time.sleep(2)
                shower, code, at = pair(pia, olga)
                olga.cli("pair", code, "--at", at)
                shower.wait(60)
                time.sleep(3)
                pia.stop()
                pia.sock.unlink(missing_ok=True)
                pia.bin = scene.BIN
                pia.proc = subprocess.Popen(
                    [scene.BIN, "daemon", "--no-discovery", "--listen", f"127.0.0.1:{pia.port}",
                     "--mount", str(pia.mount)],
                    env=pia.env, stdout=open(pia.home / "log-updated", "wb"), stderr=subprocess.STDOUT)
                until(lambda: answers(pia, {"cmd": "status"}).get("mounted"), "Pia updated", 60)
                (olga.mount / "after.txt").write_text("after\n")
                olga.cli("flush")

                def old():
                    st = answers(pia, {"cmd": "status"})
                    return any(d.get("old_software") for d in st.get("devices") or [])
                until(old, "Olga's device runs older software", 150)
                kept.look(pia)
        step("the simplified interface", simplified)

        def asked_of_the_host():
            # Hana has an always-on device: she is asked about it as she
            # makes a group, yes for one and no for another (D166, D182),
            # and as she takes up a program's space Ivo shares with her;
            # she leaves the group she said yes to and rejoins it, asked
            # nothing (D278). She does not introduce unasked in Orchard
            # (D167): Ivo's request to meet Jo there waits for her, and she
            # introduces them by hand; then Ivo asks her to put him back in
            # touch with Jo (D244, D256), and Jo is told it is a contact
            # (D257).
            hana, ivo, jo = (fresh(root, n) for n in ("Hana", "Ivo", "Jo"))
            people.extend([hana, ivo, jo])
            meet(kept, hana, ivo)
            meet(kept, hana, jo)
            kept.ask(hana, {"cmd": "host", "addresses": [f"127.0.0.1:{hana.port}"]})
            kept.look(hana)
            both = [ident(hana, ivo), ident(hana, jo)]
            orchard = kept.ask(hana, {"cmd": "group-create", "name": "Orchard", "people": both,
                                      "reach": True})["group"]
            shed = kept.ask(hana, {"cmd": "group-create", "name": "Shed", "people": both[:1],
                                   "reach": False})["group"]
            for p, gs in ((ivo, (orchard, shed)), (jo, (orchard,))):
                for g in gs:
                    until(lambda: any(o["group"] == g for o in p.ask({"cmd": "groups"})["offers"]),
                          f"{p.name} is offered a group of Hana's", 40)
                    kept.ask(p, {"cmd": "group-join", "group": bytes.fromhex(g)})
            kept.ask(hana, {"cmd": "group-set", "group": bytes.fromhex(orchard), "introduce_unasked": False})
            kept.look(hana)
            members = ivo.ask({"cmd": "group-members", "group": bytes.fromhex(orchard)})["members"]
            jo_id = next(m["id"] for m in members if m["name"].lower().startswith("jo"))
            kept.ask(ivo, {"cmd": "group-connect", "group": bytes.fromhex(orchard),
                           "who": bytes.fromhex(jo_id), "note": "from the orchard"})
            asked = lambda: hana.ask({"cmd": "introductions"}).get("requests")  # noqa: E731
            until(asked, "Hana is asked to introduce Ivo to Jo", 60)
            kept.look(hana)
            kept.ask(hana, {"cmd": "introduce", "who": ident(hana, ivo), "to": ident(hana, jo)})
            until(lambda: jo.ask({"cmd": "introductions"})["introductions"], "Jo is asked", 60)
            kept.look(jo)
            until(lambda: take_up(kept, jo) and (contact(ivo, jo) or {}).get("connected"),
                  "Ivo meets Jo", 90)
            kept.look(ivo)
            # Put back in touch: Hana is asked, and Jo hears it is a contact.
            kept.ask(ivo, {"cmd": "group-connect", "via": ident(ivo, hana), "who": ident(ivo, jo)})
            until(asked, "Hana is asked to put Ivo back in touch with Jo", 60)
            kept.look(hana)
            kept.ask(hana, {"cmd": "introduce", "who": ident(hana, ivo), "to": ident(hana, jo)})
            again = lambda: [i for i in jo.ask({"cmd": "introductions"})["introductions"]  # noqa: E731
                             if i.get("contact")]
            until(again, "Jo hears Ivo wants to reach Jo again", 60)
            kept.look(jo)
            take_up(kept, jo)
            # Shed, which Hana said no to, left and rejoined.
            members = hana.ask({"cmd": "group-members", "group": bytes.fromhex(shed)})["members"]
            admins = [bytes.fromhex(m["id"]) for m in members if not m.get("you") and not m.get("left")]
            kept.ask(hana, {"cmd": "group-leave", "group": bytes.fromhex(shed), "admins": admins[:1],
                            "anyway": True})
            kept.ask(hana, {"cmd": "group-rejoin", "group": shed})
            # Orchard, which she said yes to, the same.
            members = hana.ask({"cmd": "group-members", "group": bytes.fromhex(orchard)})["members"]
            admins = [bytes.fromhex(m["id"]) for m in members if not m.get("you") and not m.get("left")]
            kept.ask(hana, {"cmd": "group-leave", "group": bytes.fromhex(orchard), "admins": admins[:1],
                            "anyway": True})
            kept.ask(hana, {"cmd": "group-rejoin", "group": orchard})
            kept.look(hana)
            # A program's space: Ivo's calendar, shared with Hana, taken up
            # with her answer.
            cal = Path(scene.BIN).with_name("cardinal-calendar")
            if not cal.exists():
                print(f"   no {cal}: the program's space is not captured")
                return
            env = {**ivo.env, "CARDINAL2_APP_SOCKET": str(ivo.sock.with_name(ivo.sock.name + "-apps"))}
            for args in (("new", "Picking days"), ("share", "Picking days")):
                prog = subprocess.Popen([str(cal), *args], env=env, stdout=subprocess.PIPE,
                                        stderr=subprocess.STDOUT, text=True)
                until(lambda: ivo.ask({"cmd": "app-questions"}).get("questions"), "Ivo is asked", 40)
                q = ivo.ask({"cmd": "app-questions"})["questions"][0]
                answer = {"cmd": "app-answer", "id": q["id"], "yes": True}
                if args[0] == "share":
                    answer.update(people=[ident(ivo, hana)], role="writer")
                kept.ask(ivo, answer)
                out, _ = prog.communicate(timeout=60)
                if prog.returncode:
                    raise RuntimeError(f"cardinal-calendar: {out}")
            offered = lambda: kept.ask(hana, {"cmd": "app-offers"}).get("offers")  # noqa: E731
            until(offered, "Hana is offered Picking days", 60)
            kept.ask(hana, {"cmd": "app-offers", "limit": 1})
            o = offered()[0]
            kept.ask(hana, {"cmd": "app-join", "space": bytes.fromhex(o["space"]), "reach": True})
            kept.ask(hana, {"cmd": "app-offers"})
        step("asked of the always-on device", asked_of_the_host)

        def names_and_same_names():
            # Two who call themselves Rae, and two Quin: Sol and Tom set up
            # with names that are others'.
            pia, quin, rae = (fresh(root, n) for n in ("Pia", "Quin", "Rae"))
            people.extend([pia, quin, rae])
            sol, tom = person(root, "Sol"), person(root, "Tom")
            people.extend([sol, tom])
            for p, n in ((sol, "Rae"), (tom, "Quin")):
                p.cli("init", "--yes", "--name", n)
                until(lambda: p.ask({"cmd": "status"}).get("mounted"), f"{p.name} mounts", 60)

            def idof(p):
                return bytes.fromhex(p.ask({"cmd": "status"})["identity"])[:8]

            def knows(a, b):
                return any(bytes.fromhex(c["identity"]) == idof(b) and c.get("connected")
                           for c in a.ask({"cmd": "contacts"}).get("contacts") or [])

            def take(b, a, name=None):
                """`b` takes up `a`'s invitation, giving `name`, or none."""
                code = a.ask({"cmd": "invite", "address": f"127.0.0.1:{a.port}"})["code"]
                req = {"cmd": "accept", "code": code}
                if name:
                    req["name"] = name
                kept.ask(b, req)
                until(lambda: knows(a, b) and knows(b, a), f"{b.name} meets {a.name}", 40)

            take(pia, quin, "Quin")
            take(pia, rae, "Rae")
            # No name of hers: shown as he calls himself, Rae, as Rae is.
            take(pia, sol)
            take(pia, tom, "Tom")
            kept.ask(pia, {"cmd": "contact", "who": idof(quin), "public_name": "Quin from work"})
            kept.ask(pia, {"cmd": "contact", "who": idof(sol), "name": "Quin from work"})
            kept.ask(pia, {"cmd": "contact", "who": idof(sol), "name": ""})
            kept.look(pia)
            porch = kept.ask(pia, {"cmd": "group-create", "name": "Porch",
                                   "people": [idof(quin), idof(rae), idof(sol)]})["group"]
            g = bytes.fromhex(porch)

            def join(p):
                until(lambda: any(o["group"] == porch for o in p.ask({"cmd": "groups"})["offers"]),
                      f"{p.name} is offered Porch", 40)
                kept.ask(p, {"cmd": "group-join", "group": g})

            for p in (quin, rae, sol):
                join(p)
            kept.ask(pia, {"cmd": "group-add", "group": g, "people": [idof(tom)]})
            join(tom)
            kept.ask(pia, {"cmd": "group-set", "group": g, "introduce_unasked": False})
            until(lambda: len([m for m in rae.ask({"cmd": "group-members", "group": g})["members"]
                               if not m.get("left")]) >= 5, "Rae sees everyone in Porch", 60)
            kept.look(rae)
            # Pia introduces Quin to Rae as "Quin", a name Rae knows as
            # Porch's for Tom; both say yes.
            kept.ask(pia, {"cmd": "introduce", "who": idof(quin), "to": idof(rae), "name": "Quin"})
            until(lambda: rae.ask({"cmd": "introductions"})["introductions"], "Rae is asked", 60)
            kept.look(rae)
            until(lambda: take_up(kept, quin, rae) and knows(rae, quin), "Rae meets Quin", 90)
            kept.look(rae)
            # Tom, introduced to Rae as Tommy, waits for her.
            kept.ask(pia, {"cmd": "introduce", "who": idof(tom), "to": idof(rae), "name": "Tommy"})
            until(lambda: any(i.get("name") == "Tommy"
                              for i in rae.ask({"cmd": "introductions"})["introductions"]),
                  "Rae is asked about Tom", 60)
            # Sol asks Pia to introduce him to Rae, by Porch's name for her.
            members = sol.ask({"cmd": "group-members", "group": g})["members"]
            rae_id = next(m["id"] for m in members if bytes.fromhex(m["id"]) == idof(rae))
            kept.ask(sol, {"cmd": "group-connect", "group": g, "who": bytes.fromhex(rae_id)})
            until(lambda: pia.ask({"cmd": "introductions"}).get("requests"),
                  "Pia is asked to introduce Sol to Rae", 60)
            for p in (pia, quin, rae, sol, tom):
                kept.look(p)
        step("names and same names", names_and_same_names)

        def by_the_switches():
            # Node 792078d's debug switches (D276): Una's service set to
            # contest and Wes's to freeze, each checks their words; Vic,
            # who made Yard with both, lists which, as contact,
            # conversation and member; and Xan's service, set to leave Yul
            # out, starts a new key for their group: Yul finds himself
            # locked out, and Xan's `status` counts his notice.
            vic = fresh(root, "Vic")
            una, una_words = fresh_words(root, "Una")
            wes, wes_words = fresh_words(root, "Wes")
            people.extend([vic, una, wes])
            meet(kept, vic, una)
            meet(kept, vic, wes)
            g = kept.ask(vic, {"cmd": "group-create", "name": "Yard",
                               "people": [ident(vic, una), ident(vic, wes)]})["group"]
            for p in (una, wes):
                until(lambda: any(o["group"] == g for o in p.ask({"cmd": "groups"})["offers"]),
                      f"{p.name} is offered Yard", 40)
                kept.ask(p, {"cmd": "group-join", "group": bytes.fromhex(g)})
            until(lambda: len([m for m in vic.ask({"cmd": "group-members", "group": bytes.fromhex(g)})["members"]
                               if not m.get("left")]) == 3, "Yard is whole", 60)
            for p, how, words in ((una, "contested", una_words), (wes, "frozen", wes_words)):
                p.stop()
                p.sock.unlink(missing_ok=True)
                p.env["CARDINAL2_TEST_CONTEST"] = how
                p.proc = subprocess.Popen(
                    [p.bin, "daemon", "--no-discovery", "--listen", f"127.0.0.1:{p.port}", "--mount",
                     str(p.mount)], env=p.env, stdout=open(p.home / "log", "ab"), stderr=subprocess.STDOUT)
                until(lambda: answers(p, {"cmd": "status"}).get("identity"), f"{p.name} starts again", 30)
                r = subprocess.run([p.bin, "recovery", "check"], input=f"{words}\n", env=p.env,
                                   capture_output=True, text=True, timeout=60)
                if r.returncode:
                    raise RuntimeError(f"{p.name} recovery check: {r.stdout}{r.stderr}")
                until(lambda: p.ask({"cmd": "status"}).get("writes_wait"), f"{p.name} is {how}", 30)
            until(lambda: (contact(vic, una) or {}).get("contested") and (contact(vic, wes) or {}).get("frozen"),
                  "Vic learns which", 60)
            for p in (vic, una, wes):
                kept.look(p)
            yul = fresh(root, "Yul")
            people.append(yul)
            his = yul.ask({"cmd": "status"})["identity"]
            xan = person(root, "Xan")
            xan.stop()
            xan.sock.unlink(missing_ok=True)
            xan.env["CARDINAL2_TEST_LEAVE_OUT"] = his
            xan.proc = subprocess.Popen(
                [xan.bin, "daemon", "--no-discovery", "--listen", f"127.0.0.1:{xan.port}", "--mount",
                 str(xan.mount)], env=xan.env, stdout=open(xan.home / "log", "ab"), stderr=subprocess.STDOUT)
            until(lambda: answers(xan, {"cmd": "status"}).get("ok") is not False and xan.sock.exists(),
                  "Xan starts", 30)
            xan.cli("init", "--yes", "--name", "Xan")
            people.append(xan)
            meet(kept, xan, yul)
            g2 = kept.ask(xan, {"cmd": "group-create", "name": "Loft", "people": [ident(xan, yul)]})["group"]
            until(lambda: any(o["group"] == g2 for o in yul.ask({"cmd": "groups"})["offers"]),
                  "Yul is offered Loft", 40)
            kept.ask(yul, {"cmd": "group-join", "group": bytes.fromhex(g2)})
            until(lambda: any(m.get("reach") for m in xan.ask({"cmd": "group-members", "group": bytes.fromhex(g2)})["members"]
                              if not m.get("you")), "Xan sees Yul joined", 60)
            kept.ask(xan, {"cmd": "refresh", "space": bytes.fromhex(g2)})
            kept.ask(xan, {"cmd": "say", "group": bytes.fromhex(g2), "text": "only me now"})
            yul.stop()
            yul.sock.unlink(missing_ok=True)
            yul.proc = subprocess.Popen(
                [yul.bin, "daemon", "--no-discovery", "--listen", f"127.0.0.1:{yul.port}", "--mount",
                 str(yul.mount)], env=yul.env, stdout=open(yul.home / "log", "ab"), stderr=subprocess.STDOUT)
            until(lambda: any(sp.get("locked_out") for sp in answers(yul, {"cmd": "status"}).get("spaces") or []),
                  "Yul finds himself locked out", 90)
            until(lambda: xan.ask({"cmd": "status"}).get("locked_out_notices") == 1, "Xan counts his notice", 90)
            for p in (xan, yul):
                kept.look(p)
                kept.ask(p, {"cmd": "locked-out"})
        step("contested, frozen and locked out, by the test switches", by_the_switches)

        def moved():
            # Zia and Abe meet in suite 1 and talk; Zia moves their
            # conversation to suite 2 (`contact-move`), Abe's device takes
            # it, and they talk in the new part: `messages`' `parts`, the
            # old one with its cut (D225). Zia makes Shore in suite 1 with
            # Abe and moves it (`group-move`); what cannot be moved is
            # refused (a suite that replaces nothing, a group not hers).
            zia, abe = fresh(root, "Zia"), fresh(root, "Abe")
            people.extend([zia, abe])
            code = kept.ask(zia, {"cmd": "invite", "address": f"127.0.0.1:{zia.port}", "name": "Zia",
                                  "suite": 1})["code"]
            kept.ask(abe, {"cmd": "accept", "code": code, "name": "Zia"})
            until(lambda: (contact(zia, abe) or {}).get("connected"), "Zia meets Abe", 40)
            abe_id, zia_id = ident(zia, abe), ident(abe, zia)
            kept.ask(abe, {"cmd": "say", "who": zia_id, "text": "before the move"})
            until(lambda: zia.ask({"cmd": "messages", "who": abe_id}).get("messages"), "Zia reads it", 40)
            for p in (zia, abe):
                kept.look(p)
            kept.ask(zia, {"cmd": "contact-move", "who": abe_id, "suite": 3})
            kept.ask(zia, {"cmd": "contact-move", "who": abe_id, "suite": 2})
            until(lambda: (contact(abe, zia) or {}).get("suite") == 2, "Abe's device takes the move", 90)
            kept.ask(zia, {"cmd": "contact-move", "who": abe_id, "suite": 2})
            for p in (zia, abe):
                kept.look(p)
            kept.ask(abe, {"cmd": "say", "who": zia_id, "text": "after the move"})
            until(lambda: len(zia.ask({"cmd": "messages", "who": abe_id}).get("messages") or []) == 2,
                  "Zia reads it in the new part", 60)
            g = kept.ask(zia, {"cmd": "group-create", "name": "Shore", "people": [abe_id],
                               "suite": 1})["group"]
            until(lambda: any(o["group"] == g for o in abe.ask({"cmd": "groups"})["offers"]),
                  "Abe is offered Shore", 40)
            kept.ask(abe, {"cmd": "group-join", "group": bytes.fromhex(g)})
            kept.ask(abe, {"cmd": "group-move", "group": bytes.fromhex(g), "suite": 2})
            kept.ask(zia, {"cmd": "group-move", "group": bytes.fromhex(g), "suite": 2})
            until(lambda: any(x.get("suite") == 2 and x["name"] == "Shore"
                              for x in abe.ask({"cmd": "groups"})["groups"]),
                  "Abe follows Shore to suite 2", 90)
            for p in (zia, abe):
                kept.look(p)
            # This device's settings (piece 8): starting before anyone signs
            # in, said and asked (no keyring here: the secrets stay files),
            # and the journal started afresh (D249).
            kept.ask(zia, {"cmd": "starts-at-boot"})
            kept.ask(zia, {"cmd": "starts-at-boot", "on": True})
            kept.ask(zia, {"cmd": "starts-at-boot", "on": False})
            kept.ask(zia, {"cmd": "journal-replace"})
            kept.look(zia)
        step("a conversation moved", moved)

        def staying_on():
            # Lux's service stands for the installed one: `loginctl` is a
            # stand-in, and this login is neither asked nor changed. Set to
            # stay on, it goes on at logout (`stays_on`); her login lingered
            # before, so off leaves it (`note`); refused; and a host that
            # would stop at logout says it (`stops_at_logout`).
            login = root / "login"
            login.mkdir()
            at = login / "loginctl"
            at.write_text(f"""#!/bin/sh
cd '{login}' || exit 1
case "$2" in show-user) [ -e lingers ] && echo yes || echo no; exit;; esac
if [ -e no ]; then echo 'Could not enable linger: Access denied' >&2; exit 1; fi
case "$2" in enable-linger) : >lingers;; disable-linger) rm -f lingers;; esac
""")
            at.chmod(0o755)
            lux = Person(root, "Lux", env={"CARDINAL2_LOGINCTL": str(at)})
            people.append(lux)
            lux.cli("init", "--yes", "--name", "Lux")
            (login / "lingers").touch()
            kept.ask(lux, {"cmd": "starts-at-boot", "on": True})
            kept.ask(lux, {"cmd": "starts-at-boot"})
            kept.ask(lux, {"cmd": "starts-at-boot", "on": False})
            (login / "lingers").unlink()
            (login / "no").touch()
            kept.ask(lux, {"cmd": "starts-at-boot", "on": True})
            (login / "no").unlink()
            lux.cli("host", "--address", f"127.0.0.1:{lux.port}")
            until(lambda: lux.ask({"cmd": "status"}).get("stops_at_logout"), "Lux is told", 30)
            kept.ask(lux, {"cmd": "status"})
            kept.ask(lux, {"cmd": "starts-at-boot", "on": True})
            kept.ask(lux, {"cmd": "status"})
        step("a computer set to stay on", staying_on)

        def answered_and_declined():
            # Kai looks after Den, with Lea and Mo, and does not introduce
            # unasked; both write there, so each message says whose it is
            # (`author`, D283). Lea asks to meet Mo; Kai's yes is the
            # request's own (`introduction-accept`, D284), and the request
            # says she introduced them (`introduced`) until Mo says no, and
            # then that Mo said no (`refused`, D286). Lea's calendar shares
            # a space with Kai, who says no to it (`app-decline`, D282).
            kai, lea, mo = (fresh(root, n) for n in ("Kai", "Lea", "Mo"))
            people.extend([kai, lea, mo])
            meet(kept, kai, lea)
            meet(kept, kai, mo)
            den = kept.ask(kai, {"cmd": "group-create", "name": "Den",
                                 "people": [ident(kai, lea), ident(kai, mo)]})["group"]
            for p in (lea, mo):
                until(lambda: any(o["group"] == den for o in p.ask({"cmd": "groups"})["offers"]),
                      f"{p.name} is offered Den", 40)
                kept.ask(p, {"cmd": "group-join", "group": bytes.fromhex(den)})
            kept.ask(kai, {"cmd": "group-set", "group": bytes.fromhex(den), "introduce_unasked": False})
            for p in (lea, mo, kai):
                kept.ask(p, {"cmd": "say", "group": bytes.fromhex(den), "text": f"{p.name} is here"})
            until(lambda: len(kai.ask({"cmd": "messages", "group": bytes.fromhex(den)})["messages"]) >= 3,
                  "Kai has all three", 60)
            kept.look(kai)
            members = lea.ask({"cmd": "group-members", "group": bytes.fromhex(den)})["members"]
            mo_id = next(m["id"] for m in members if m["name"].lower().startswith("mo"))
            kept.ask(lea, {"cmd": "group-connect", "group": bytes.fromhex(den),
                           "who": bytes.fromhex(mo_id), "note": "from the den"})
            requests = lambda: kai.ask({"cmd": "introductions"}).get("requests") or []  # noqa: E731
            until(requests, "Kai is asked to introduce Lea to Mo", 60)
            kept.look(kai)
            kept.ask(kai, {"cmd": "introduction-accept", "id": bytes.fromhex(requests()[0]["id"])})
            until(lambda: any(r.get("introduced") for r in requests()), "the request says so", 30)
            kept.look(kai)
            until(lambda: mo.ask({"cmd": "introductions"})["introductions"], "Mo is asked", 60)
            kept.look(mo)
            for i in mo.ask({"cmd": "introductions"})["introductions"]:
                kept.ask(mo, {"cmd": "introduction-decline", "id": bytes.fromhex(i["id"])})
            until(lambda: any(r.get("refused") for r in requests()), "Kai hears Mo said no", 90)
            kept.look(kai)
            kept.ask(kai, {"cmd": "introduction-accept", "id": bytes.fromhex(requests()[0]["id"])})
            cal = Path(scene.BIN).with_name("cardinal-calendar")
            if not cal.exists():
                print(f"   no {cal}: the space declined is not captured")
                return
            env = {**lea.env, "CARDINAL2_APP_SOCKET": str(lea.sock.with_name(lea.sock.name + "-apps"))}
            for args in (("new", "Den days"), ("share", "Den days")):
                prog = subprocess.Popen([str(cal), *args], env=env, stdout=subprocess.PIPE,
                                        stderr=subprocess.STDOUT, text=True)
                until(lambda: lea.ask({"cmd": "app-questions"}).get("questions"), "Lea is asked", 40)
                q = lea.ask({"cmd": "app-questions"})["questions"][0]
                answer = {"cmd": "app-answer", "id": q["id"], "yes": True}
                if args[0] == "share":
                    answer.update(people=[ident(lea, kai)], role="writer")
                kept.ask(lea, answer)
                out, _ = prog.communicate(timeout=60)
                if prog.returncode:
                    raise RuntimeError(f"cardinal-calendar: {out}")
            offered = lambda: kept.ask(kai, {"cmd": "app-offers"}).get("offers")  # noqa: E731
            until(offered, "Kai is offered Den days", 60)
            space = bytes.fromhex(offered()[0]["space"])
            kept.ask(kai, {"cmd": "app-decline", "space": space})
            kept.ask(kai, {"cmd": "app-decline", "space": space})
            kept.ask(kai, {"cmd": "app-offers"})
            kept.look(kai)
        step("a request answered and refused, a space declined", answered_and_declined)

        def handed_on_and_fresh():
            # Ola, on a laptop and a phone, makes Barn with Pip, Rio and Sam;
            # her phone writes there, and a message of hers is deleted. She
            # starts Barn fresh (`group-start-fresh`, D294), then removes the
            # phone: what of it the fresh start carried (`carried`, D295).
            # She asks Pip to take Barn on, withdraws it, asks Sam, who says
            # no, and asks Pip again, who takes it on (`group-hand-on`,
            # `group-take-on`, `take_on`, `asked_take_on`, D293, D298).
            ola, pip, rio, sam = (fresh(root, n) for n in ("Ola", "Pip", "Rio", "Sam"))
            phone = person(root, "OlaPhone")
            people.extend([ola, pip, rio, sam, phone])
            copies.pair(ola, phone)
            until(lambda: phone.ask({"cmd": "status"}).get("mounted"), "Ola's phone joins", 60)
            for p in (pip, rio, sam):
                meet(kept, ola, p)
            barn = kept.ask(ola, {"cmd": "group-create", "name": "Barn",
                                  "people": [ident(ola, p) for p in (pip, rio, sam)]})["group"]
            for p in (pip, rio, sam):
                until(lambda: any(o["group"] == barn for o in p.ask({"cmd": "groups"})["offers"]),
                      f"{p.name} is offered Barn", 40)
                kept.ask(p, {"cmd": "group-join", "group": bytes.fromhex(barn)})
            texts = lambda p, g: [m["text"] for m in p.ask({"cmd": "messages", "group": bytes.fromhex(g)})["messages"]]  # noqa: E731
            until(lambda: phone.ask({"cmd": "say", "group": bytes.fromhex(barn), "text": "from the phone"}).get("ok"),
                  "the phone writes in Barn", 60)
            kept.ask(ola, {"cmd": "say", "group": bytes.fromhex(barn), "text": "a slip"})
            until(lambda: "from the phone" in texts(ola, barn), "the laptop has what the phone wrote", 60)
            slip = next(m["id"] for m in ola.ask({"cmd": "messages", "group": bytes.fromhex(barn)})["messages"]
                        if m["text"] == "a slip")
            kept.ask(ola, {"cmd": "delete-message", "group": bytes.fromhex(barn), "id": bytes.fromhex(slip)})
            fresh_barn = kept.ask(ola, {"cmd": "group-start-fresh", "group": bytes.fromhex(barn)})["group"]
            kept.ask(pip, {"cmd": "group-start-fresh", "group": bytes.fromhex(barn)})
            for p in (pip, rio, sam):
                until(lambda: any(g["group"] == fresh_barn for g in p.ask({"cmd": "groups"})["groups"]),
                      f"{p.name} follows the fresh start", 90)
            # Each told it was a fresh start (`fresh`, D305).
            for p in (ola, pip, rio):
                kept.look(p)
            phone.stop()
            key = next(d["key"] for d in ola.ask({"cmd": "status"})["devices"] if not d.get("this"))
            # What removing it would leave, first (`preview`, D305).
            kept.ask(ola, {"cmd": "remove-device", "who": bytes.fromhex(key), "preview": True})
            this = next(d["key"] for d in ola.ask({"cmd": "status"})["devices"] if d.get("this"))
            kept.ask(ola, {"cmd": "remove-device", "who": bytes.fromhex(this), "preview": True})
            kept.ask(ola, {"cmd": "remove-device", "who": bytes.fromhex(key), "lost": False})
            # The note of whom a move left out, put aside with none (D305).
            kept.ask(ola, {"cmd": "group-not-added-seen", "group": bytes.fromhex(fresh_barn)})
            g = bytes.fromhex(fresh_barn)
            pat_id, sam_id = ident(ola, pip), ident(ola, sam)
            kept.ask(ola, {"cmd": "group-hand-on", "group": g, "who": pat_id, "ask": True})
            kept.ask(rio, {"cmd": "group-hand-on", "group": g, "who": pat_id, "ask": True})
            asked = lambda p: next((x.get("take_on") for x in p.ask({"cmd": "groups"})["groups"]  # noqa: E731
                                    if x["group"] == fresh_barn), None)
            until(lambda: asked(pip), "Pip is asked to take Barn on", 60)
            for p in (ola, pip, rio):
                kept.look(p)
            kept.ask(ola, {"cmd": "group-hand-on", "group": g, "who": pat_id, "ask": False})
            until(lambda: not asked(pip), "the ask is withdrawn", 60)
            kept.ask(pip, {"cmd": "group-take-on", "group": g, "yes": True})
            kept.ask(ola, {"cmd": "group-hand-on", "group": g, "who": sam_id, "ask": True})
            until(lambda: asked(sam), "Sam is asked", 60)
            kept.ask(sam, {"cmd": "group-take-on", "group": g, "yes": False})
            kept.look(sam)
            kept.look(ola)
            kept.ask(ola, {"cmd": "group-hand-on", "group": g, "who": pat_id, "ask": True})
            until(lambda: asked(pip), "Pip is asked again", 60)
            kept.ask(pip, {"cmd": "group-take-on", "group": g, "yes": True})
            handed = lambda: any(o.get("was") == fresh_barn for o in rio.ask({"cmd": "groups"})["offers"])  # noqa: E731
            until(handed, "Barn is handed on to Pip", 120)
            for p in (ola, pip, rio, sam):
                kept.look(p)
        step("a group handed on and started fresh", handed_on_and_fresh)

        def programs_change_and_propose():
            # What programs ask of the person since node round-1220a
            # (D318-D321): Kai's program (scripts/program.py) starts Club
            # and Shed and shares both with Lia, who joins both
            # (`app-taken`, pages and all); it asks to make Lia a reader
            # and to take her out (`who`), each answered no; it proposes a
            # link to Lia's conversation, with a file, and a letter to
            # Porch, a group (`text`, `files`, `kind`, `fields`, `group`),
            # each sent where Kai picks (`basic-nodes`); Lia revokes Shed
            # for her programs and leaves it (`app-taken-revoke`,
            # `app-leave`); Kai leaves Club, which he owns, asked whom to
            # make its admin first.
            import program
            kai, lia = fresh(root, "Kai"), fresh(root, "Lia")
            people.extend([kai, lia])
            meet(kept, kai, lia)
            prog = program.Program(kai)
            spaces = {}
            for name in ("Club", "Shed"):
                spaces[name] = program.start(kai, prog, name)
                program.share(kai, prog, spaces[name], ident(kai, lia), "writer")
            offers = []

            def both_offered():
                offers[:] = lia.ask({"cmd": "app-offers"}).get("offers") or []
                return len(offers) >= 2
            until(both_offered, "Lia is offered both", 60)
            for o in offers:
                kept.ask(lia, {"cmd": "app-join", "space": bytes.fromhex(o["space"])})
            kept.ask(lia, {"cmd": "app-taken"})
            kept.ask(lia, {"cmd": "app-taken", "limit": 1})
            club = spaces["Club"]
            hl = prog.member(club, "Lia")
            for asked in ({0: program.SET_ROLE, 1: club, 2: hl, 3: "reader"},
                          {0: program.UNSHARE, 1: club, 2: hl}):
                prog.send(asked)
                q = program.question(kai, None)
                kept.ask(kai, {"cmd": "app-questions"})
                kept.ask(kai, {"cmd": "app-answer", "id": q["id"], "yes": False})
                prog.recv()
            kept.ask(kai, {"cmd": "group-create", "name": "Porch", "people": [ident(kai, lia)]})
            invite = root / "invite.txt"
            invite.write_text("Saturday at six\n")
            for title in ("Party", "Picnic"):
                uri = f"cardinal-guests:open?{title.lower()}=1"
                prog.send({0: program.PROPOSE, 1: f"{title} on Saturday {uri}", 2: program.LINK_KIND,
                           3: {1: title, 2: prog.app, 3: uri}, 4: [str(invite)]})
                q = program.question(kai, "propose")
                kept.ask(kai, {"cmd": "app-questions"})
                to = next(sp for sp in q["spaces"] if not sp.get("group"))
                kept.ask(kai, {"cmd": "app-answer", "id": q["id"], "yes": True,
                               "space": bytes.fromhex(to["space"])})
                prog.recv()
            prog.send({0: program.PROPOSE, 1: "Bring a chair.", 2: program.LETTER_KIND,
                       3: {1: "About Saturday"}})
            q = program.question(kai, "propose")
            kept.ask(kai, {"cmd": "app-questions"})
            porch = next(sp for sp in q["spaces"] if sp.get("group"))
            kept.ask(kai, {"cmd": "app-answer", "id": q["id"], "yes": True,
                           "space": bytes.fromhex(porch["space"])})
            prog.recv()
            for p, who in ((kai, ident(kai, lia)), (lia, ident(lia, kai))):
                until(lambda: len(p.ask({"cmd": "basic-nodes", "space": who,
                                         "kind": program.LINK_KIND}).get("nodes") or []) >= 2,
                      f"{p.name} has both links", 60)
                kept.ask(p, {"cmd": "basic-nodes", "space": who, "kind": program.LINK_KIND})
                kept.ask(p, {"cmd": "basic-nodes", "space": who, "kind": program.LINK_KIND, "limit": 1})
            kept.ask(kai, {"cmd": "basic-nodes", "space": "Porch", "kind": program.LETTER_KIND})
            shed = next(t for t in lia.ask({"cmd": "app-taken"})["taken"] if t["name"] == "Shed")
            kept.ask(lia, {"cmd": "app-taken-revoke", "id": bytes.fromhex(shed["id"])})
            kept.ask(lia, {"cmd": "app-taken"})
            kept.ask(lia, {"cmd": "app-leave", "space": bytes.fromhex(shed["space"])})
            kept.ask(lia, {"cmd": "app-leave", "space": bytes.fromhex(shed["space"])})
            kept.ask(lia, {"cmd": "app-taken"})
            mine = next(u["space"] for u in kai.ask({"cmd": "space-usage"})["spaces"]
                        if u["name"] == "Club")
            kept.ask(kai, {"cmd": "app-leave", "space": bytes.fromhex(mine)})
            kept.ask(kai, {"cmd": "app-leave", "space": bytes.fromhex(mine), "admins": ["Lia"]})
            prog.close()
            for p in (kai, lia):
                kept.look(p)
        step("programs ask to change a space and propose a message", programs_change_and_propose)

        def contacts_from_a_shared_space():
            # D324 (node round-1220c): Ned makes Attic and Loft with Ora
            # and Pat, who are not each other's contacts. Ora invites Pat
            # from Attic (`space-invite`), withdraws it and invites her
            # again; Ora's own is listed (`mine`). Pat's device finds it
            # (`told`, `shared`: Loft); she says no (`declined`), Ora writes
            # a newer one, which stays declined, and Pat accepts it from the
            # list (`space-invitation-accept`); asking again of a contact,
            # or of oneself, is refused.
            ned, ora, pat = (fresh(root, n) for n in ("Ned", "Ora", "Pat"))
            people.extend([ned, ora, pat])
            for p in (ora, pat):
                meet(kept, ned, p)
            groups = {}
            for name in ("Attic", "Loft"):
                groups[name] = kept.ask(ned, {"cmd": "group-create", "name": name,
                                              "people": [ident(ned, ora), ident(ned, pat)]})["group"]
                for p in (ora, pat):
                    until(lambda: any(o["group"] == groups[name] for o in p.ask({"cmd": "groups"})["offers"]),
                          f"{p.name} is offered {name}", 40)
                    kept.ask(p, {"cmd": "group-join", "group": bytes.fromhex(groups[name])})
            attic = bytes.fromhex(groups["Attic"])
            pat_id = []

            def pat_seen():
                pat_id[:] = [m["id"] for m in ora.ask({"cmd": "group-members", "group": attic})["members"] or []
                             if m["name"].strip("“”") == "Pat"]
                return pat_id
            until(pat_seen, "Ora sees Pat in Attic", 60)
            who = bytes.fromhex(pat_id[0])
            first = kept.ask(ora, {"cmd": "space-invite", "space": attic, "who": who})
            kept.ask(ora, {"cmd": "space-invitations"})
            kept.ask(ora, {"cmd": "space-invitation-withdraw", "id": bytes.fromhex(first["id"])})
            kept.ask(ora, {"cmd": "space-invitations"})
            kept.ask(ora, {"cmd": "space-invite", "space": attic, "who": who})
            kept.ask(ora, {"cmd": "space-invite", "space": attic, "who": "Ned"})
            kept.ask(ora, {"cmd": "space-invitations", "limit": 1})
            listed = []

            def found():
                listed[:] = [i for i in pat.ask({"cmd": "space-invitations"}).get("invitations") or []
                             if not i.get("mine")]
                return listed
            until(found, "Pat finds Ora's invitation", 90)
            kept.ask(pat, {"cmd": "space-invitations"})
            declined = listed[0]["id"]
            kept.ask(pat, {"cmd": "space-invitation-decline", "id": bytes.fromhex(declined)})
            kept.ask(pat, {"cmd": "space-invitations"})
            kept.ask(ora, {"cmd": "space-invite", "space": attic, "who": who})
            # The one declined is no longer Ora's to answer: used before the
            # newer is found, it waits and fails (node 980b32c).
            until(lambda: found() and listed[0]["id"] != declined, "Pat finds the newer one", 90)
            kept.ask(pat, {"cmd": "space-invitations"})
            # Pat invites Ora too: two listed, a page of one (`next`); and
            # Pat calls Ned "Ora" for a moment, so that taking Ora's up
            # warns of the same name (`same_name`).
            ora_id = next(bytes.fromhex(m["id"]) for m in
                          pat.ask({"cmd": "group-members", "group": attic})["members"]
                          if m["name"].strip("“”") == "Ora")
            kept.ask(pat, {"cmd": "space-invite", "space": attic, "who": ora_id})
            kept.ask(pat, {"cmd": "space-invitations", "limit": 1})
            ned_id = ident(pat, ned)
            kept.ask(pat, {"cmd": "contact", "who": ned_id, "name": "Ora"})
            kept.ask(pat, {"cmd": "space-invitation-accept", "id": bytes.fromhex(listed[0]["id"])})
            kept.ask(pat, {"cmd": "space-invitations"})
            kept.ask(pat, {"cmd": "space-invitation-accept", "id": bytes.fromhex(listed[0]["id"])})
            kept.ask(pat, {"cmd": "contact", "who": ned_id, "name": "Ned"})
            kept.ask(ora, {"cmd": "space-invite", "space": attic, "who": "Ora"})
            until(lambda: contact(ora, pat), "Ora lists Pat", 60)
            kept.ask(ora, {"cmd": "space-invitations"})
            for p in (ned, ora, pat):
                kept.look(p)
        step("contacts from a shared space", contacts_from_a_shared_space)

        def handing_on_and_stepping_out():
            # Round 1220c: Rex's program (scripts/program.py) starts Boats and
            # Oars and shares both with Sue and Val, his contacts and each
            # other's, who join both. It asks to hand Boats to Sue and step
            # out (`hand-on`, a question with `who`), Rex says yes, Sue is
            # asked (`app-taken` `take_on_from`, `owner_leaves`) and takes it
            # on (`app-take-on`); Val is offered it, handed on (`app-offers`
            # `handed_on`), and joins it. Oars is asked of Val, who says no,
            # and then leaves it (`app-taken` `left`).
            import program
            rex, sue, val = (fresh(root, n) for n in ("Rex", "Sue", "Val"))
            people.extend([rex, sue, val])
            meet(kept, rex, sue)
            meet(kept, rex, val)
            meet(kept, sue, val)
            prog = program.Program(rex)
            spaces = {}
            for name in ("Boats", "Oars"):
                spaces[name] = program.start(rex, prog, name)
                prog.send({0: program.SHARE, 1: spaces[name]})
                q = program.question(rex, "share")
                kept.ask(rex, {"cmd": "app-answer", "id": q["id"], "yes": True,
                               "people": [ident(rex, sue), ident(rex, val)], "role": "writer"})
                prog.recv()
            for p in (sue, val):
                offers = []

                def both_offered():
                    offers[:] = p.ask({"cmd": "app-offers"}).get("offers") or []
                    return len(offers) >= 2
                until(both_offered, f"{p.name} is offered both", 60)
                for o in offers:
                    kept.ask(p, {"cmd": "app-join", "space": bytes.fromhex(o["space"])})
            for name, to in (("Boats", sue), ("Oars", val)):
                prog.send({0: program.HAND_ON, 1: spaces[name], 2: prog.member(spaces[name], to.name)})
                q = program.question(rex, "hand-on")
                kept.ask(rex, {"cmd": "app-questions"})
                kept.ask(rex, {"cmd": "app-answer", "id": q["id"], "yes": True})
                prog.recv()
            asked = {}

            def asked_of(p, name):
                for t in p.ask({"cmd": "app-taken"}).get("taken") or []:
                    if t["name"] == name and t.get("take_on_from"):
                        asked[p.name] = t
                        return True
                return False
            until(lambda: asked_of(sue, "Boats"), "Sue is asked to take Boats on", 90)
            until(lambda: asked_of(val, "Oars"), "Val is asked to take Oars on", 90)
            kept.ask(sue, {"cmd": "app-taken"})
            kept.ask(val, {"cmd": "app-taken"})
            kept.ask(sue, {"cmd": "app-take-on", "space": bytes.fromhex(asked["Sue"]["space"]), "yes": True})
            kept.ask(val, {"cmd": "app-take-on", "space": bytes.fromhex(asked["Val"]["space"]), "yes": False})
            kept.ask(val, {"cmd": "app-take-on", "space": bytes.fromhex(asked["Val"]["space"]), "yes": False})
            handed = []

            def offered():
                handed[:] = [o for o in val.ask({"cmd": "app-offers"}).get("offers") or [] if o.get("handed_on")]
                return handed
            until(offered, "Val is offered Boats, handed on", 120)
            kept.ask(val, {"cmd": "app-offers"})
            kept.ask(val, {"cmd": "app-join", "space": bytes.fromhex(handed[0]["space"])})
            kept.ask(val, {"cmd": "app-leave", "space": bytes.fromhex(asked["Val"]["space"])})
            kept.ask(val, {"cmd": "app-taken"})
            prog.close()
            for p in (rex, sue, val):
                kept.look(p)
        step("handing on and stepping out", handing_on_and_stepping_out)

        def application_members_and_a_replaced_invitation():
            # Node round-1220d (7bfa902): Tom's program starts Deck and
            # shares it with Uma and Wes, his contacts, who are not each
            # other's; both join. Uma lists Deck's members (`app-members`,
            # 236, pages and all): Wes is no contact of hers. She invites
            # him by his id (`space-invite`), and again, which replaces the
            # first; Wes uses the first, refused at once as no longer taken,
            # then the newer one. Tom leaves Deck, asked whom to make its
            # admin (`choose_admins`, by id and name), and names Uma by her
            # id. A space taken by nobody here is no application's.
            import program
            tom, uma, wes = (fresh(root, n) for n in ("Tom", "Uma", "Wes"))
            people.extend([tom, uma, wes])
            meet(kept, tom, uma)
            meet(kept, tom, wes)
            prog = program.Program(tom)
            deck = program.start(tom, prog, "Deck")
            prog.send({0: program.SHARE, 1: deck})
            q = program.question(tom, "share")
            kept.ask(tom, {"cmd": "app-answer", "id": q["id"], "yes": True,
                           "people": [ident(tom, uma), ident(tom, wes)], "role": "writer"})
            prog.recv()
            spaces = {}
            for p in (uma, wes):
                offers = []

                def offered():
                    offers[:] = [o for o in p.ask({"cmd": "app-offers"}).get("offers") or []
                                 if o["name"] == "Deck"]
                    return offers
                until(offered, f"{p.name} is offered Deck", 60)
                spaces[p.name] = bytes.fromhex(offers[0]["space"])
                kept.ask(p, {"cmd": "app-join", "space": spaces[p.name]})
            space = spaces["Uma"]
            # Wes is no contact of Uma's, and gives no name in Deck: she
            # sees him as "Someone", known by his id alone.
            who = ident(tom, wes)[:8]
            until(lambda: any(bytes.fromhex(m["id"]) == who for m in
                              uma.ask({"cmd": "app-members", "space": space}).get("members") or []),
                  "Uma sees Wes in Deck", 90)
            kept.ask(uma, {"cmd": "app-members", "space": space})
            kept.ask(uma, {"cmd": "app-members", "space": space, "limit": 1})
            kept.ask(uma, {"cmd": "app-members", "space": bytes(32)})
            first = kept.ask(uma, {"cmd": "space-invite", "space": space, "who": who})
            listed = []

            def found(want):
                listed[:] = [i for i in wes.ask({"cmd": "space-invitations"}).get("invitations") or []
                             if not i.get("mine") and i["id"] == want]
                return listed
            until(lambda: found(first["id"]), "Wes finds Uma's invitation", 90)
            newer = kept.ask(uma, {"cmd": "space-invite", "space": space, "who": who})
            kept.ask(wes, {"cmd": "space-invitation-accept", "id": bytes.fromhex(first["id"])})
            until(lambda: found(newer["id"]), "Wes finds the newer one", 90)
            kept.ask(wes, {"cmd": "space-invitations"})
            kept.ask(wes, {"cmd": "space-invitation-accept", "id": bytes.fromhex(newer["id"])})
            until(lambda: contact(uma, wes), "Uma lists Wes", 60)
            kept.ask(uma, {"cmd": "app-members", "space": space})
            mine = next(u["space"] for u in tom.ask({"cmd": "space-usage"})["spaces"] if u["name"] == "Deck")
            uma_id = ident(tom, uma)[:8]
            kept.ask(tom, {"cmd": "app-leave", "space": bytes.fromhex(mine)})
            kept.ask(tom, {"cmd": "app-leave", "space": bytes.fromhex(mine), "admins": [uma_id]})
            prog.close()
            for p in (tom, uma, wes):
                kept.look(p)
        step("an application's members and a replaced invitation",
             application_members_and_a_replaced_invitation)

        def newly_here_and_kept_by_a_contact():
            # Fern meets Kit: his chat says since when it is here (`since`),
            # with nothing said in it, and so does the group she makes. Kit
            # keeps a copy of her things on his device, which is reached
            # from outside: her recovery sheet names it, and whose it is.
            fern, kit = (fresh(root, n) for n in ("Fern", "Kit"))
            people.extend([fern, kit])
            meet(kept, fern, kit)
            kept.ask(fern, {"cmd": "group-create", "name": "Walks", "people": [ident(fern, kit)]})
            for cmd in ("conversations", "groups"):
                kept.ask(fern, {"cmd": cmd})
            for p in (fern, kit):
                p.ask({"cmd": "conditions", "plugged_in": True, "metered": False})
            kit.cli("host", "--address", f"127.0.0.1:{kit.port}")
            until(lambda: kit.ask({"cmd": "storing"}).get("can"), "Kit's device can keep copies", 60)
            kit.ask({"cmd": "store-offer", "who": ident(kit, fern), "bytes": 50_000_000})
            until(lambda: fern.ask({"cmd": "storing"}).get("storing"), "Fern hears of the offer", 60)
            fern.ask({"cmd": "store-accept", "who": ident(fern, kit)})
            until(lambda: fern.ask({"cmd": "recovery-sheet"}).get("hosts"), "her sheet names his device", 60)
            for p in (fern, kit):
                kept.ask(p, {"cmd": "recovery-sheet"})
        step("a chat newly here, and a contact's device on the sheet",
             newly_here_and_kept_by_a_contact)

        def a_program_asked_about_once():
            # Nora's program with two applications is refused, and refused
            # again, then allowed as a window's Preferences do; on her
            # laptop it is given one of the two it has there, starts one of
            # its own, and is given more, turned off and on again.
            import program
            nora, laptop = fresh(root, "Nora"), person(root, "Nora's laptop")
            people.extend([nora, laptop])
            copies.pair(nora, laptop, admin=True)
            until(lambda: laptop.ask({"cmd": "status"}).get("mounted"), "the laptop mounts", 60)
            docs = [program.document(t, s) for t, s in (("Chores", "What is to be done."), ("Recipes", "To cook."))]
            here, there = (program.Program(p, "Lists", docs) for p in (nora, laptop))
            chores, recipes = here.apps

            def asked(p, prog, app, change=True):
                prog.send({0: program.APPROVE, 2: change, 3: app})
                q = program.question(p, "applications")
                kept.ask(p, {"cmd": "app-questions"})
                return q

            def looked():
                for p in (nora, laptop):
                    for cmd in ("approvals", "app-questions"):
                        kept.ask(p, {"cmd": cmd})
                    kept.ask(p, {"cmd": "approvals", "limit": 1})
            for _ in range(2):
                q = asked(nora, here, recipes)
                kept.ask(nora, {"cmd": "app-answer", "id": q["id"], "yes": False})
                here.recv()
            looked()
            for r in kept.ask(nora, {"cmd": "approvals"})["refused"]:
                kept.ask(nora, {"cmd": "approval-set", "id": bytes.fromhex(r["id"]), "all": True})
            for app, name in ((recipes, "Baking"), (recipes, "Soups"), (chores, "Garden")):
                program.start(nora, here, name, app=app)
            until(lambda: sum(len(a.get("spaces") or []) for a in
                              laptop.ask({"cmd": "approvals"}).get("approvals") or []) == 3,
                  "the laptop hears of all three", 60)
            q = asked(laptop, there, recipes, change=False)
            ours = next(a["spaces"] for a in q["applications"] if a["title"] == "Recipes")
            one = [bytes.fromhex(s["space"]) for s in ours if s["name"] == "Baking"]
            kept.ask(laptop, {"cmd": "app-answer", "id": q["id"], "yes": True, "spaces": one})
            there.recv()
            # It asks to change what it sees: those it has are `given`.
            q = asked(laptop, there, recipes)
            kept.ask(laptop, {"cmd": "app-answer", "id": q["id"], "yes": True})
            there.recv()
            there.ask({0: program.NEW_SPACE, 1: recipes, 2: "Stews"})
            looked()
            row = next(a for a in laptop.ask({"cmd": "approvals"})["approvals"]
                       if a.get("this_device") and a.get("title") == "Recipes" and a.get("spaces") is not None)
            kid = {"id": bytes.fromhex(row["id"])}
            kept.ask(laptop, {"cmd": "approval-set", **kid, "spaces": []})
            kept.ask(laptop, {"cmd": "approval-set", **kid, "all": True})
            kept.ask(laptop, {"cmd": "approval-revoke", **kid})
            looked()
            kept.ask(laptop, {"cmd": "approval-set", **kid})
            kept.ask(laptop, {"cmd": "approval-set", **kid, "all": True, "spaces": one})  # refused
            looked()
            here.close()
            there.close()
        step("a program asked about once", a_program_asked_about_once)
    finally:
        for p in people:
            p.stop()
        shutil.rmtree(root, ignore_errors=True)
    print(f"{kept.new} replies kept anew in {out}")


if __name__ == "__main__":
    main()
