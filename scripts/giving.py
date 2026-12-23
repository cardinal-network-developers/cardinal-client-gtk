#!/usr/bin/env python3
"""Sharing, or sending a copy (D368), and keeping one that came, by real
clicks, judged by what the services hold. The programs are the drive's own,
Lists, which keeps Recipes:

- a share: Share it and Send a copy, each with what it means; shared with
  Ben, as before; a copy instead goes to Ben's conversation, the program
  told nothing of it, and nobody is in it but her;
- `send-copy` of one recipe: only the copy, to Ben or to the group Family;
- Ben's card: what it is of and what it holds; Keep it; then In Recipes,
  which opens his program for it where one is here, and one line on what he
  needs where none is; what each changes later stays their own;
- one recipe, where he has one list for it: Add to it, by name; where he has
  several: Keep it in…, those, and A new one;
- with photos, sent by someone gone offline since: Fetching…, then that not
  all of it is here, and to try again when she is online; then it is kept;
- Ana's own card has no button;
- in large text and in a narrow window.

Same isolation as scene.py.

    scripts/giving.py [shots-directory]
"""
import os
import shutil
import subprocess
import sys
import tempfile
import time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
import programs as d  # noqa: E402  (takes the shots' directory)
import guardians  # noqa: E402
import program  # noqa: E402
import scene  # noqa: E402
from between import Between  # noqa: E402
from one_question import close  # noqa: E402
from programs import MAIN, check, key, reach, says, shows, shot, tap  # noqa: E402
from scene import until  # noqa: E402
from words import Win  # noqa: E402

SHARE_IT = "Everyone in it sees every change from now on."
COPY = "Theirs to keep. What anyone changes later stays their own."
OPENS = "It opens in the app Ana uses for it, once you have that app here."


def lists(p):
    return program.Program(p, "Lists", [program.recipes()])


def gone(title):
    return guardians.until_true(lambda: not guardians.shown(d.W, title), 15)


def names(prog):
    return sorted(s.get(2) for s in prog.spaces())


def carried(p, **who):
    """The copies in a conversation, oldest first."""
    return [m for m in p.ask({"cmd": "messages", **who})["messages"] or [] if m.get("copy")]


def came(p, n, **who):
    until(lambda: len(carried(p, **who)) >= n, f"copy {n} comes to {p.name}", 60)
    return carried(p, **who)[n - 1]


def sending(ana, ben, prog, suppers):
    """Ana's half: sharing, and sending a copy instead."""
    ask = "Share Suppers"
    prog.send({0: program.SHARE, 1: suppers, 2: "3 recipes"})
    check("a share comes in a window of its own", says(ask, ask, 20))
    check("with what it holds", says("3 recipes", ask))
    check("two choices, each with what it means", shows("Share it", ask) and shows("Send a copy", ask)
          and SHARE_IT in d.lines(ask) and COPY in d.lines(ask))
    check("Share it first, and then with whom", says("Share with:", ask) and shows("Ben", ask)
          and shows("They can see it", ask))
    check("Share waits for someone to be ticked", bool(guardians.found(d.W, "Share", ask, sensitive=False)))
    shot("gtk-give-1-share.png")
    tap("Send a copy", ask)
    check("Send a copy: to whom, a group too, and no role", says("Send to:", ask)
          and shows("Family (group)", ask) and not guardians.found(d.W, "They can see it", ask))
    check("Send waits for that", bool(guardians.found(d.W, "Send", ask, sensitive=False)))
    tap("Ben", ask)
    check("then it can be pressed", shows("Send", ask))
    time.sleep(0.4)
    shot("gtk-give-2-copy.png")
    d.xdo("mousemove", 200, 200)
    key("Escape")
    check("closed unanswered it waits as a card", shows("Answer…", MAIN)
          and says("Lists wants to share Suppers.", MAIN))
    tap("Answer…", MAIN)
    tap("Send a copy", ask)
    tap("Ben", ask)
    tap("Send", ask)
    r = prog.recv()
    check("a copy sent: the program is told nothing of it", r.get(0) == 0 and len(r.get(2) or []) == 1)
    check("and the window goes", gone(ask))
    m = came(ben, 1, who="Ana")
    check("Ben has it, named, with what it holds",
          (m["copy"]["called"], m["copy"].get("holds")) == ("Suppers", "3 recipes"))
    check("Ana sees her own as a card", says("A copy of Suppers", MAIN) and says("3 recipes", MAIN))
    check("with nothing to press", not any(guardians.found(d.W, w, MAIN) for w in ("Keep it", "In Suppers")))
    check("and its words are not there twice", "A copy of Suppers, 3 recipes" not in d.lines(MAIN))
    shot("gtk-give-3-own.png")

    # Shared, as before.
    prog.send({0: program.SHARE, 1: suppers, 2: "3 recipes"})
    tap("Ben", ask)
    check("what he will see of it is said", says("Ben will see Suppers's whole history, current and deleted.", ask))
    tap("They can see and change it", ask)
    tap("Share", ask)
    r = prog.recv()
    check("Share shares it", r.get(0) == 0 and any(x.get(2) == "Ben" for x in r.get(2) or []))
    gone(ask)

    # One recipe: a copy alone, to a group.
    soup = next(n[1] for n in prog.ask({0: 7, 1: suppers})[2]
                if any(f[1] == 1 and f[2] == "Tomato soup" for f in n[5]))
    ask = "Send a copy of Tomato soup"
    prog.send({0: program.SEND_COPY, 1: suppers, 2: soup, 3: "Tomato soup"})
    check("one thing is sent, not shared", says(ask, ask, 20) and COPY in d.lines(ask)
          and not guardians.found(d.W, "Share it", ask))
    tap("Family (group)", ask)
    time.sleep(0.4)
    shot("gtk-give-4-one.png")
    tap("Send", ask)
    r = prog.recv()
    check("to the group", r.get(2) is not None and gone(ask))


def offline_sending(ana, prog, suppers):
    """It cannot be sent: why, in the window, which asks still."""
    ask = "Send a copy of Suppers"
    FAIL["answer"] = "not all of it is here, and nobody who has the rest is in touch right now"
    prog.send({0: program.SEND_COPY, 1: suppers, 4: "3 recipes"})
    tap("Ben", ask)
    tap("Send", ask)
    check("while it goes, it says so", says("Sending…", ask, 5))
    shot("gtk-give-5-sending.png")
    check("why it was not sent, where it was asked", says(
        "Not all of it is here, and nobody who has the rest is in touch right now.", ask))
    shot("gtk-give-6-not-sent.png")
    tap("Cancel", ask)
    check("and Cancel is a no", not prog.recv().get(2) and gone(ask))


FAIL = {}


class Slow(Between):
    """Answers a yes with what `FAIL` holds, after a while."""

    def _up(self, c, s, asked):
        import api
        from between import _shut
        try:
            while m := c.recv(api.MAX_MESSAGE + 1):
                asked[0] = m
                req = api.decode(m)
                if req[0] == api.BY_NAME["app-answer"]["n"] and req.get(2) and "answer" in FAIL:
                    time.sleep(2.5)
                    c.send(api.encode({0: 1, 1: FAIL.pop("answer")}))
                    continue
                s.send(m)
        except OSError:
            pass
        finally:
            _shut(s)


RUNS = """
import sys
sys.path.insert(0, {scripts!r})
import api, program
class P:
    name, sock = "Lists", {sock!r}
    def ask(self, req):
        return api.ask(self.sock, req)
prog = program.Program(P(), "Lists", [program.recipes()])
prog.send({{0: program.APPROVE, 2: True, 3: prog.app}})
program.allowed(P(), prog)
"""


def a_program_of(root, p):
    """A program of `p`'s that is started from the desktop: a copy of this
    interpreter, since a program is known by its file."""
    at = root / "bin" / "lists"
    at.parent.mkdir()
    shutil.copy2(os.path.realpath(sys.executable), at)
    opened = root / "opened"
    r = subprocess.run([at, "-c", RUNS.format(scripts=str(scene.HERE / "scripts"), sock=str(p.sock))],
                       env={**os.environ, "PYTHONHOME": sys.base_prefix}, capture_output=True, text=True, timeout=60)
    if r.returncode:
        raise SystemExit(f"lists: {r.stdout}{r.stderr}")
    apps = root / "data" / "applications"
    apps.mkdir(parents=True, exist_ok=True)
    (apps / "lists-test.desktop").write_text(
        "[Desktop Entry]\nType=Application\nName=Lists\n"
        f"Exec={at} -c \"open('{opened}', 'w')\"\n")
    return opened


def keeping(root, log, ana, ben, prog, suppers, bens):
    """Ben's half: the card, and where it goes."""
    client = d.window(root, ben.between.sock, log)
    d.W.click((180, 500))
    tap("Ana")
    check("a copy that came is a card", says("A copy of Suppers", MAIN) and says("3 recipes", MAIN)
          and shows("Keep it", MAIN))
    shot("gtk-give-7-came.png")
    tap("Keep it", MAIN)
    check("Keep it keeps it: In Suppers", says("In Suppers", MAIN, 40))
    check("with no program here, what he needs, in one line", says(OPENS, MAIN))
    shot("gtk-give-8-kept.png")
    # What each changes later stays their own.
    program.cook(prog, suppers, "Pancakes")
    opened = a_program_of(root, ben)
    b = bens()
    mine = [s for s in b.spaces() if s[2] == "Suppers"]
    check("his has what was there when it was sent", any(
        program.cooked(b, s[1]) == ["Bread", "Porridge", "Tomato soup"] for s in mine)
        or print("  ", [program.cooked(b, s[1]) for s in mine]))
    his = next(s[1] for s in mine if len(program.cooked(b, s[1])) == 3)
    program.cook(b, his, "Omelette")
    time.sleep(2)
    check("and what he adds stays his", "Omelette" not in program.cooked(prog, suppers))
    # Seen again, since what is installed is looked for as it is opened.
    tap("Family")
    check("in the group, one recipe", says("A copy of Tomato soup", MAIN, 30))
    has = names(b)
    check("he has one list for it (or, shared with him, two)", len(has) >= 1)
    if len(has) == 1:
        check("Add to it, by its name", shows("Add to Suppers", MAIN))
        shot("gtk-give-9-add-to.png")
        tap("Add to Suppers", MAIN)
        check("it goes there", says("In Suppers", MAIN, 30) or shows("In Suppers", MAIN, 5))
        check("beside what he has", guardians.until_true(
            lambda: program.cooked(b, his).count("Tomato soup") == 2, 20))
    tap("Ana")
    check("with a program for it here, In Suppers opens it", shows("In Suppers", MAIN)
          and OPENS not in d.lines(MAIN))
    shot("gtk-give-10-opens.png")
    tap("In Suppers", MAIN)
    check("it is started", guardians.until_true(opened.exists, 15))
    return client, b, his


def several(ana, ben, prog, suppers, b):
    """One recipe, and several lists it could go in."""
    program.start(ben, b, "Baking")
    n = len(carried(ben, who="Ana"))
    bread = next(x[1] for x in prog.ask({0: 7, 1: suppers})[2]
                 if any(f[1] == 1 and f[2] == "Bread" for f in x[5]))

    def send():
        nonlocal n
        prog.send({0: program.SEND_COPY, 1: suppers, 2: bread, 3: "Bread"})
        q = program.question(ana, "send-copy")
        to = next(s["space"] for s in q["spaces"] if s["name"] == "Ben")
        ana.ask({"cmd": "app-answer", "id": q["id"], "yes": True, "space": bytes.fromhex(to)})
        assert prog.recv().get(0) == 0
        n += 1
        came(ben, n, who="Ana")
    send()
    check("several lists: Keep it in…", shows("Keep it in…", MAIN, 30))
    tap("Keep it in…", MAIN)
    check("those, and A new one", all(shows(w, MAIN) for w in ("Baking", "Suppers", "A new one")))
    shot("gtk-give-11-which.png")
    tap("Baking", MAIN)
    check("it goes in the one chosen", shows("In Baking", MAIN, 30) and guardians.until_true(
        lambda: program.cooked(b, b.space("Baking")) == ["Bread"], 20))
    shot("gtk-give-12-in-baking.png")
    send()
    tap("Keep it in…", MAIN)
    tap("A new one", MAIN)
    check("or in a new one, called as such things are", shows("In Recipes", MAIN, 30)
          and guardians.until_true(lambda: "Recipes" in names(b), 20))


def far_away(root, ana, ben, prog, b):
    """One with photos, whose sender is gone before he keeps it."""
    photo = root / "photo.bin"
    photo.write_bytes(os.urandom(12_000_000))
    album = program.start(ana, prog, "Album")
    program.cook(prog, album, "Cake", photo)
    n = len(carried(ben, who="Ana"))
    prog.send({0: program.SEND_COPY, 1: album, 4: "1 recipe"})
    q = program.question(ana, "send-copy")
    to = next(s["space"] for s in q["spaces"] if s["name"] == "Ben")
    ana.ask({"cmd": "app-answer", "id": q["id"], "yes": True, "space": bytes.fromhex(to)})
    assert prog.recv().get(0) == 0
    came(ben, n + 1, who="Ana")
    prog.close()
    ana.stop()
    check("a large one says how large", says("1 recipe · 12.0 MB", MAIN, 20))
    shot("gtk-give-13-large.png")
    tap("Keep it", MAIN)
    if says("Fetching…", MAIN, 3):
        shot("gtk-give-14-fetching.png")
    late = "Not all of it is here yet. Try again when Ana is online."
    check("with her gone, that not all of it is here", says(late, MAIN, 60) and "Album" not in names(b))
    check("and it can be tried again", shows("Keep it", MAIN))
    shot("gtk-give-15-not-here.png")
    env = {**ana.env, "CARDINAL2_TEST_BLOB_DELAY_MS": "400"}
    ana.proc = subprocess.Popen([scene.BIN, "daemon", "--no-discovery", "--listen", f"127.0.0.1:{ana.port}",
                                 "--mount", str(ana.mount)], env=env,
                                stdout=open(ana.home / "log", "ab"), stderr=subprocess.STDOUT)
    until(lambda: any(c["name"] == "Ana" and c["connected"] for c in ben.ask({"cmd": "contacts"})["contacts"]),
          "Ana is back", 90)
    tap("Keep it", MAIN)
    check("Fetching… while it comes", says("Fetching…", MAIN, 5) and not guardians.found(d.W, "Keep it", MAIN))
    shot("gtk-give-16-fetching.png")
    check("then it is kept", shows("In Album", MAIN, 90) and "Album" in names(b))


LONG = "Everything we cook when the whole family comes to stay"


def other_sizes(root, log, ana, ben, b):
    prog = lists(ana)
    for name, size, text in (("large", "1100x700", 150), ("narrow", "360x640", 100),
                             ("narrow-large", "360x640", 150)):
        os.environ["CARDINAL_UI_TEXT"] = str(text)
        os.environ["CARDINAL_UI_SIZE"] = size
        client = d.window(root, ana.between.sock, log, "")
        try:
            what = f"{LONG} {name}"
            space = program.start(ana, prog, what)
            program.cook(prog, space, "Lasagne")
            ask = f"Share {what}"
            prog.send({0: program.SHARE, 1: space, 2: "1 recipe"})
            check(f"{name}: the question comes up, with its answers",
                  says(ask, ask, 20) and shows("Cancel", ask)
                  and guardians.found(d.W, "Share", ask, sensitive=None))
            shot(f"gtk-give-{name}-1-share.png")
            tap("Send a copy", ask)
            shot(f"gtk-give-{name}-2-copy.png")
            reach("Ben", ask)
            tap("Ben", ask)
            shot(f"gtk-give-{name}-2b-whom.png")
            tap("Send", ask)
            check(f"{name}: and sends it", prog.recv().get(0) == 0 and gone(ask))
        finally:
            close(client)
        client = d.window(root, ben.between.sock, log, "")
        try:
            tap("Ana")
            check(f"{name}: the card", says(f"A copy of {what}", MAIN, 30) and shows("Keep it", MAIN))
            shot(f"gtk-give-{name}-3-card.png")
            tap("Keep it", MAIN)
            check(f"{name}: kept", shows(f"In {what}", MAIN, 40))
            shot(f"gtk-give-{name}-4-kept.png")
        finally:
            close(client)
    os.environ.pop("CARDINAL_UI_SIZE")
    os.environ.pop("CARDINAL_UI_TEXT")
    prog.close()


def main():
    d.DISPLAY = scene.xdisplay(":87")
    d.OUT.mkdir(parents=True, exist_ok=True)
    root = Path(tempfile.mkdtemp(prefix="gv", dir=scene.TMP))
    people, progs, xvfb, client = [], [], None, None
    try:
        ana, ben = d.fresh(root, "Ana"), d.fresh(root, "Ben")
        people = [ana, ben]
        guardians.meet(ana, ben)
        g = ana.ask({"cmd": "group-create", "name": "Family", "people": ["Ben"]})["group"]
        until(lambda: any(x["group"] == g for x in (ben.ask({"cmd": "groups"}).get("offers") or [])),
              "Ben is offered Family", 60)
        ben.ask({"cmd": "group-join", "group": bytes.fromhex(g)})
        ana.between = Slow(root / "a", ana.sock)
        ben.between = Between(root / "b", ben.sock)
        xvfb = subprocess.Popen(["Xvfb", d.DISPLAY, "-screen", "0", "1120x720x24", "-nolisten", "tcp"],
                                stderr=subprocess.DEVNULL)
        time.sleep(0.6)
        d.W = Win(d.DISPLAY, root / "places.json", d.xdo, d.OUT)
        log = root / "said"
        prog = lists(ana)
        progs.append(prog)
        suppers = program.start(ana, prog, "Suppers")
        for r in ("Tomato soup", "Bread", "Porridge"):
            program.cook(prog, suppers, r)
        client = d.window(root, ana.between.sock, log)
        sending(ana, ben, prog, suppers)
        offline_sending(ana, prog, suppers)
        check("the window stays up", client.poll() is None)
        close(client)

        def bens():
            progs.append(lists(ben))
            progs[-1].send({0: program.APPROVE, 2: True, 3: progs[-1].app})
            program.allowed(ben, progs[-1])
            return progs[-1]
        client, b, _ = keeping(root, log, ana, ben, prog, suppers, bens)
        several(ana, ben, prog, suppers, b)
        far_away(root, ana, ben, prog, b)
        check("the window stays up", client.poll() is None)
        close(client)
        client = None
        other_sizes(root, log, ana, ben, b)
    finally:
        for p in progs:
            p.close()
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
