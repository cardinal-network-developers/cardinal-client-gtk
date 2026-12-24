#!/usr/bin/env python3
"""What programs ask of the person and send through them (D318, D320,
D321), by real clicks, judged by what the services hold and what the
program is answered, with screenshots to read. The program is the drive's
own (scripts/program.py), at Ana's application interface:

- it starts Club and shares it with Ben; it asks to make Ben a reader
  (`set-role`), which Ana's window says plainly, with that Club is made
  again, and she says yes: a successor, Ben a reader there; it asks to take
  him out (`unshare`): No changes nothing, Take Ben out makes a new Club
  without him;
- each question says it is asked by Guests, the name the program gave
  itself, never by its path (G34);
- it proposes a message with a link under it and a file (`propose`): the
  window's picker lists Ben's conversation and Book club, a group, marked
  so, first, and Don't send writes nothing; then Ben, Next, what will be
  sent (the text, the file by name, the link's card, and what opens it
  here), and Send: one message, the link node under it, the file;
- in the conversation the link is a card with its title, what opens it on
  this computer (a desktop entry of the drive's own, handling
  `cardinal-guests:` as the suite's programs register, apps
  docs/SUITE.md) and Open, which hands that program the URI; a link nothing
  here opens shows as its text; a letter's heading as its subject; a long
  link keeps the Send window its width, wrapped (apps6: 1517 pixels);
- Ben's program shares Picnic with Ana, who joins it in the window: it is
  given to her program with no second question, and Preferences › Programs
  lists it beside the approvals (`app-taken`), with Revoke and Leave…;
  Revoke withdraws it, and Leave takes her out of it (`app-leave`), saying
  what happens for Ben; one her own program started, where nobody else is
  in it, is deleted from what her programs keep;
- first of all, with no contacts yet, a share says why nobody can be
  picked, with Invite someone.

Same isolation as scene.py.

    scripts/programs.py [shots-directory]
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
import program
import scene
from scene import CLIENT, Person, until
from words import Win

TOOLS = scene.HERE.parent / ".tools/root"
OUT = Path(out_arg or scene.HERE / "shots")
DISPLAY = scene.xdisplay(":84")
MAIN = "Cardinal Contact"
SEND = "Send a message"
W = None
results = []


def check(what, ok):
    results.append((what, bool(ok)))
    print(("PASS  " if ok else "FAIL  ") + what, flush=True)


def xdo(*args):
    env = {**os.environ, "DISPLAY": DISPLAY, "LD_LIBRARY_PATH": str(TOOLS / "usr/lib/x86_64-linux-gnu")}
    r = subprocess.run([str(TOOLS / "usr/bin/xdotool"), *map(str, args)], env=env,
                       capture_output=True, text=True, timeout=10)
    return r.stdout.strip()


def key(name):
    xdo("key", name)
    time.sleep(0.3)


def tap(words, window=MAIN, nth=0, secs=20):
    guardians.tap(W, words, window, nth=nth, secs=secs)


def turn_to(*rows):
    guardians.turn_to(W, *rows)


def end_of(row, word, secs=15):
    return guardians.until_true(lambda: guardians.end_of(W, row) == word, secs)


def is_on(row, on=True, secs=15):
    return guardians.until_true(lambda: guardians.is_on(W, row) is on, secs)


def reach(words, window):
    """Scrolls a small window until what shows `words` is in its view."""
    for _ in range(12):
        hits = guardians.found(W, words, window, sensitive=None)
        if hits and hits[0].get("in_view", True):
            return
        xdo("mousemove", 180, 200)
        xdo("click", 5)
        time.sleep(0.9)


def lines(window=MAIN):
    return guardians.lines(W, window)


def shows(words, window=MAIN, secs=15, sensitive=True):
    return guardians.until_true(lambda: guardians.found(W, words, window, sensitive=sensitive), secs)


def says(line, window=MAIN, secs=15):
    return guardians.until_true(lambda: line in lines(window), secs)


def shot(name):
    time.sleep(0.6)
    subprocess.run(["import", "-display", DISPLAY, "-window", "root", str(OUT / name)], timeout=20)


def fresh(root, name):
    p = Person(root, name)
    p.cli("init", "--yes", "--name", name)
    until(lambda: p.ask({"cmd": "status"}).get("mounted"), f"{name} mounts", 60)
    return p


def ident(p, name):
    return bytes.fromhex(next(c["identity"] for c in p.ask({"cmd": "contacts"})["contacts"]
                              if c["name"] == name))


def texts(p, who):
    return [m["text"] for m in p.ask({"cmd": "messages", "who": who})["messages"] or []]


def handler(root):
    """A program of this computer's that handles `cardinal-guests:` links,
    as the suite's programs register (a desktop entry, the scheme's
    default): it notes what it is given."""
    opened = root / "opened.txt"
    script = root / "guests-open.sh"
    script.write_text(f"#!/bin/sh\nprintf '%s\\n' \"$1\" >> '{opened}'\n")
    script.chmod(0o755)
    apps = root / "data" / "applications"
    apps.mkdir(parents=True, exist_ok=True)
    (apps / "guests-test.desktop").write_text(
        "[Desktop Entry]\nType=Application\nName=Guests Test\n"
        f"Exec={script} %u\nMimeType=x-scheme-handler/cardinal-guests;\nNoDisplay=true\n")
    config = root / "config"
    config.mkdir(parents=True, exist_ok=True)
    (config / "mimeapps.list").write_text(
        "[Default Applications]\nx-scheme-handler/cardinal-guests=guests-test.desktop\n")
    return opened


def window(root, sock, said, opening="person:Ben"):
    env = {**os.environ, "DISPLAY": DISPLAY, "GDK_BACKEND": "x11", "GSK_RENDERER": "cairo",
           "CARDINAL2_SOCKET": str(sock), "NO_AT_BRIDGE": "1",
           "CARDINAL_UI_ALWAYS_ACTIVE": "1", "XDG_DATA_HOME": str(root / "data"),
           "XDG_CACHE_HOME": str(root / "cache"), "XDG_CONFIG_HOME": str(root / "config"),
           "CARDINAL_UI_PLACES": str(root / "places.json"), "CARDINAL_UI_SAID": str(said),
           "CARDINAL_UI_OPEN": opening}
    env.pop("WAYLAND_DISPLAY", None)
    p = subprocess.Popen([CLIENT], env=env, stdout=subprocess.DEVNULL,
                         stderr=open(root / "window.log", "ab"))
    until(lambda: guardians.found(W, "New chat", MAIN) or p.poll() is not None, "the window opens", 30)
    return p


def said(log):
    return log.read_text().splitlines() if log.exists() else []


def changes(ana, ben, prog):
    """D321: Ana's program asks to make Ben a reader, and to take him out."""
    club = program.start(ana, prog, "Club")
    program.share(ana, prog, club, ident(ana, "Ben"), "writer")
    offers = []

    def offered():
        offers[:] = [o for o in ben.ask({"cmd": "app-offers"})["offers"] or [] if o["name"] == "Club"]
        return offers
    until(offered, "Ben is offered Club", 60)
    ben.ask({"cmd": "app-join", "space": bytes.fromhex(offers[0]["space"])})
    hb = prog.member(club, "Ben")

    prog.send({0: program.SET_ROLE, 1: club, 2: hb, 3: "reader"})
    q = program.question(ana, "set-role")
    check("a set-role question names Ben, Club and the role (D321)",
          (q.get("who"), q.get("space_name"), q.get("role")) == ("Ben", "Club", "reader"))
    check("the window says what the program asks, in the service's words", says(q["what"]))
    check("asked by Guests, the name the program gave itself, not its path (G34)",
          says("Asked by Guests") and not any(l.startswith("Asked by /") for l in lines()))
    check("and that Club is made again, Ben only seeing it in the new one",
          guardians.until_true(lambda: any("Club is made again" in l and "Ben can see it and change nothing" in l
                                           for l in lines()), 10))
    check("its yes says what it does: Only let Ben see it", shows("Only let Ben see it"))
    shot("gtk2-19-set-role.png")
    tap("Only let Ben see it")
    r = prog.recv()
    check("the program is told it was done", r.get(0) == 0 and r.get(2) == 1)
    club2 = r.get(3)
    check("with the handle of the Club that stands now, a successor", club2 and club2 != club)
    roles = {m[1]: m[2] for m in prog.members(club2)}
    check("where Ben is a reader", roles.get("Ben") == "reader")

    unshare = {0: program.UNSHARE, 1: club2, 2: hb}
    prog.send(unshare)
    q = program.question(ana, "unshare")
    check("an unshare question names Ben and Club", (q.get("who"), q.get("space_name")) == ("Ben", "Club"))
    check("the window says what the program asks", says(q["what"]))
    check("and that taking Ben out makes a new Club for everyone else",
          guardians.until_true(lambda: any(l.startswith("Taking Ben out makes a new Club for everyone else")
                                           for l in lines()), 10))
    check("its yes says what it does: Take Ben out", shows("Take Ben out"))
    shot("gtk2-19-unshare.png")
    tap("Don't allow")
    r = prog.recv()
    check("Don't allow: the program is told it was not done, Club as it was",
          r.get(0) == 0 and r.get(2) is None and r.get(3) == club2)
    check("and Ben is still in it", "Ben" in {m[1] for m in prog.members(club2)})
    prog.send(unshare)
    program.question(ana, "unshare")
    tap("Take Ben out")
    r = prog.recv()
    club3 = r.get(3)
    check("Take Ben out: done, in a new Club", r.get(2) == 1 and club3 and club3 != club2)
    check("without Ben", "Ben" not in {m[1] for m in prog.members(club3)})
    check("and the question is gone",
          guardians.until_true(lambda: not ana.ask({"cmd": "app-questions"})["questions"], 10))


def proposals(root, ana, ben, prog, opened):
    """D318: a message proposed, sent only where Ana picks; its card."""
    ana.ask({"cmd": "group-create", "name": "Book club", "people": [ident(ana, "Ben")]})
    invite = root / "invite.txt"
    invite.write_text("Saturday at six\n")
    uri = "cardinal-guests:open?party=1"
    text = f"Party on Saturday {uri}"
    party = {0: program.PROPOSE, 1: text, 2: program.LINK_KIND,
             3: {1: "Party", 2: prog.app, 3: uri}, 4: [str(invite)]}
    ben_id = ident(ana, "Ben")

    prog.send(party)
    q = program.question(ana, "propose")
    picks = {s["name"]: s.get("group") for s in q.get("spaces") or []}
    check("the question carries the text, the file, the kind and the fields",
          q.get("text") == text and q.get("files") == ["invite.txt"]
          and q.get("kind") == program.LINK_KIND.hex() and len(q.get("fields") or []) == 3)
    check("and offers Ben's conversation and Book club, a group", picks == {"Ben": None, "Book club": True})
    check("the card says what the program asks", says(q["what"]))
    guardians.tap_open(W, "Choose where…", SEND, "Don't send")
    check("the picker comes first: where it goes", "Where should it go?" in lines(SEND))
    check("Ben's conversation is listed", shows("Ben", SEND))
    check("and Book club, said to be a group", shows("Book club (group)", SEND))
    check("Next waits for one to be picked", shows("Next", SEND, sensitive=False))
    shot("gtk2-19-propose-picker.png")
    tap("Don't send", SEND)
    r = prog.recv()
    check("Don't send: the program is told it was not sent", r.get(0) == 0 and r.get(2) is None)
    check("and nothing was written", text not in texts(ana, ben_id) and not ana.ask(
        {"cmd": "basic-nodes", "space": ben_id, "kind": program.LINK_KIND})["nodes"])

    prog.send(party)
    program.question(ana, "propose")
    guardians.tap_open(W, "Choose where…", SEND, "Don't send")
    tap("Ben", SEND)
    tap("Next", SEND)
    check("then what will be sent, and where",
          says("This goes to Ben:", SEND, 10))
    shown = lines(SEND)
    check("its text", text in shown)
    check("the file it attaches, by name", "invite.txt" in shown)
    check("and the link's card: its title and what opens it here",
          "Party" in shown and "Opens in Guests Test" in shown)
    shot("gtk2-19-propose-preview.png")
    tap("Back", SEND)
    check("Back goes back to where", says("Where should it go?", SEND, 10))
    tap("Next", SEND)
    tap("Send", SEND)
    r = prog.recv()
    check("Send: the program is told it was sent, and nothing of where", r.get(0) == 0 and r.get(2) == 1
          and set(r) == {0, 2})
    check("one message in Ben's conversation", guardians.until_true(
        lambda: texts(ana, ben_id).count(text) == 1, 15))
    m = next(m for m in ana.ask({"cmd": "messages", "who": ben_id})["messages"] if m["text"] == text)
    nodes = ana.ask({"cmd": "basic-nodes", "space": ben_id, "kind": program.LINK_KIND})["nodes"]
    check("the link's node under it, and the file", len(nodes) == 1 and nodes[0]["parent"] == m["id"]
          and [a["name"] for a in m["attachments"]] == ["invite.txt"])
    check("nothing went to Book club", not ana.ask({"cmd": "messages", "group": "Book club"})["messages"])

    # In the conversation: the card, and Open.
    check("in the conversation the link is a card with Open", shows("Open Party", secs=20))
    check("saying what opens it here", "Opens in Guests Test" in lines())
    check("in place of the text that says the same", text not in lines())
    shot("gtk2-19-link-card.png")
    tap("Open Party")
    check("Open hands the link to what opens it on this computer",
          guardians.until_true(lambda: opened.exists() and uri in opened.read_text().split(), 15))

    # A link nothing here opens, and a letter: the text; the subject.
    other = "cardinal-nothing:open?quiz=1"
    quiz = f"Quiz tonight {other}"
    for asked in ({0: program.PROPOSE, 1: quiz, 2: program.LINK_KIND, 3: {1: "Quiz", 3: other}},
                  {0: program.PROPOSE, 1: "Bring a chair.", 2: program.LETTER_KIND, 3: {1: "About Saturday"}}):
        prog.send(asked)
        q = program.question(ana, "propose")
        ana.ask({"cmd": "app-answer", "id": q["id"], "yes": True,
                 "space": bytes.fromhex(next(s["space"] for s in q["spaces"] if s["name"] == "Ben"))})
        prog.recv()
    check("a link nothing here opens shows as its text", says(quiz, secs=20))
    check("with no Open", not guardians.found(W, "Open Quiz", MAIN))
    check("a letter shows its subject over its text", says("About Saturday", secs=20) and "Bring a chair." in lines())
    shot("gtk2-19-letter-and-link.png")
    long_link(ana, prog)
    check("Ben has the message and the links under it", guardians.until_true(
        lambda: len(ben.ask({"cmd": "basic-nodes", "space": ident(ben, "Ana"),
                             "kind": program.LINK_KIND})["nodes"] or []) == 2, 60))


def width_of(title):
    """The width of the window titled `title`, as X has it."""
    for line in xdo("search", "--name", f"^{title}$", "getwindowgeometry").splitlines():
        if "Geometry:" in line:
            return int(line.split()[-1].split("x")[0])
    return None


def long_link(ana, prog):
    """A proposal holding a long link: the Send window wraps it and keeps
    its width (apps6: 1517 pixels wide)."""
    space = "2b8c20e1757fc3d45222413d08d4274a" * 2
    uri = f"cardinal-guests:open?app={'f1e435662c08c744e4f44790c2374bd8' * 2}&space={space}&node={'e6' * 16}"
    text = f"Grandma's 80th, in Guests: {uri}"
    prog.send({0: program.PROPOSE, 1: text, 2: program.LINK_KIND,
               3: {1: "Grandma's 80th", 2: prog.app, 3: uri}})
    program.question(ana, "propose")
    guardians.tap_open(W, "Choose where…", SEND, "Don't send")
    tap("Ben", SEND)
    tap("Next", SEND)
    check("a long link: what will be sent shows", says("This goes to Ben:", SEND, 10))
    time.sleep(0.8)
    wide = width_of(SEND)
    check(f"the Send window keeps its width with a long link ({wide} px, at most 600)",
          wide is not None and wide <= 600)
    check("the link's text is shown, wrapped in the window", text in lines(SEND))
    check("Send is on the window", shows("Send", SEND))
    shot("gtk2-20-send-long-link.png")
    tap("Don't send", SEND)
    r = prog.recv()
    check("Don't send: nothing sent", r.get(0) == 0 and r.get(2) is None)


def taken(ana, ben, log, prog):
    """D320, D321: Ben's program shares Picnic; Ana joins it in the window."""
    bprog = program.Program(ben)
    picnic = program.start(ben, bprog, "Picnic")
    program.share(ben, bprog, picnic, ident(ben, "Ana"), "writer")
    until(lambda: any(o["name"] == "Picnic" for o in ana.ask({"cmd": "app-offers"})["offers"] or []),
          "Ana is offered Picnic", 60)
    tap("Join", secs=30)
    listed = []

    def taken_now():
        listed[:] = [t for t in ana.ask({"cmd": "app-taken"})["taken"] or [] if t["name"] == "Picnic"]
        return listed
    until(taken_now, "Picnic is taken", 30)
    check("joined in the window, Picnic is given to Ana's program with no second question (D320)",
          listed[0]["programs"] == ["Guests"] and not ana.ask({"cmd": "app-questions"})["questions"])
    key("ctrl+comma")
    time.sleep(1)
    tap("Programs", window=None)
    check("Preferences › Programs has it among her things, with who else is in it",
          guardians.there(W, "Guests", "Picnic") and says("With Ben", None))
    tap("Picnic", window=None)
    check("and which programs here have it", is_on("Guests"))
    shot("gtk2-19-taken.png")
    tap("Guests", window=None)
    until(lambda: taken_now() and listed[0]["programs"] == [], "Picnic taken from Guests", 15)
    check("turned off, the program is not given it", "Picnic" not in [s.get(2) for s in prog.spaces()])
    check("and the page says so", is_on("Guests", False))
    tap("Leave Picnic", window=None)
    ask = "Leave Picnic?"
    check("Leave… asks first, and says what happens for Ben", says(ask, ask, 10) and says(
        "The others keep it. To come back, Ben would have to add you again.", ask))
    tap("Leave", ask)
    check("and Leave takes Ana out of Picnic, as Ben's program sees",
          guardians.until_true(lambda: any(m[1] == "Ana" and m[3] for m in bprog.members(picnic)), 60))
    check("the window says so", guardians.until_true(lambda: "You left Picnic. It is under Recently deleted." in said(log), 10))
    check("what she left is no longer among her things", guardians.until_true(
        lambda: not guardians.found(W, "Leave Picnic"), 15))
    turn_to("Recently deleted")
    check("and it is under Recently deleted, by its name, with who can add her again",
          guardians.until_true(lambda: {"Picnic", "Guests. 30 days left on this device.",
                                        "Ben can add you again."} <= set(guardians.lines(W))
                               and not guardians.found(W, "Leave Picnic"), 15))
    shot("gtk2-19-left.png")
    if any(o["name"] == "Picnic" for o in ana.ask({"cmd": "app-offers"})["offers"] or []):
        print("KNOWN node 2717543: Picnic, left with app-leave, is offered again (app-offers)", flush=True)
    # One her own program started, which no one else is in: under what her
    # programs keep, by its name, with Delete…, as nobody else is in it.
    turn_to("Guests", "Diary")
    check("one her own program started has Delete…, as nobody else is in it", shows("Delete Diary", None)
          and says("Only you", None))
    tap("Delete Diary", window=None)
    ask = "Delete Diary?"
    check("and says what deleting does, nobody else being in it", says(ask, ask, 10)
          and any(l == "You can bring it back for 30 days." for l in lines(ask)))
    shot("gtk2-19-leave-own.png")
    tap("Delete", ask)
    check("and is deleted: no program is given it",
          guardians.until_true(lambda: "Diary" not in [s.get(2) for s in prog.spaces()], 15))
    check("its page closes with it", guardians.until_true(lambda: not guardians.found(W, "Delete Diary"), 15))
    turn_to("Recently deleted")
    check("and it can be brought back from Recently deleted", shows("Bring back Diary", None))
    guardians.first_page(W)
    key("Escape")
    bprog.close()


def nobody_yet(ana, prog):
    """A share with no contacts: why nobody can be picked, and Invite
    someone, in place of a Share that cannot be pressed."""
    ask = "Allow Guests?"
    diary = program.start(ana, prog, "Diary", answer=lambda q: (
        check("a program is asked about before it starts anything (D366), in the service's sentence",
              says(q["what"], ask) and "wants to keep your things" in q["what"]),
        tap("Allow", ask)))
    prog.send({0: program.SHARE, 1: diary})
    program.question(ana, "share")
    share = "Share Diary"
    check("with no contacts, a share says why there is nobody to pick",
          says("You have no contacts yet, so there is nobody to share it with. Invite someone, and share it once "
               "they are here.", share))
    check("and offers no Share", not guardians.found(W, "Share", share, sensitive=None) and shows("Not now", share))
    shot("gtk2-19-nobody.png")
    tap("Invite someone", share)
    check("Invite someone answers it, and opens the invitation",
          prog.recv().get(0) == 0
          and says("There are no usernames here. You meet by passing an invitation."))
    shot("gtk2-19-nobody-invite.png")
    key("Escape")


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    root = Path(tempfile.mkdtemp(prefix="cg", dir=scene.TMP))
    people, xvfb, client, progs = [], None, None, []
    try:
        ana, ben = fresh(root, "Ana"), fresh(root, "Ben")
        people = [ana, ben]
        opened = handler(root)

        xvfb = subprocess.Popen(["Xvfb", DISPLAY, "-screen", "0", "1120x720x24", "-nolisten", "tcp"],
                                stderr=subprocess.DEVNULL)
        time.sleep(0.6)
        global W
        W = Win(DISPLAY, root / "places.json", xdo, OUT)
        log = root / "said"
        client = window(root, ana.sock, log)
        prog = program.Program(ana)
        progs.append(prog)
        nobody_yet(ana, prog)
        code = ben.ask({"cmd": "invite", "address": f"127.0.0.1:{ben.port}", "name": "Ben"})["code"]
        ana.cli("accept", code, "--name", "Ben")
        until(lambda: any(c["name"] == "Ana" for c in ben.ask({"cmd": "contacts"})["contacts"]),
              "Ben lists Ana", 30)
        ben.ask({"cmd": "contact", "who": "Ana", "name": "Ana"})
        tap("Ben")
        changes(ana, ben, prog)
        proposals(root, ana, ben, prog, opened)
        taken(ana, ben, log, prog)
        check("the window stays up", client.poll() is None)
    finally:
        for p in progs:
            p.close()
        if client:
            client.terminate()
            try:
                client.wait(5)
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
