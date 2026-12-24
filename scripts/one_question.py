#!/usr/bin/env python3
"""A program is asked about once (D366), by real clicks, judged by what the
program is then given. The program is the drive's own (scripts/program.py),
Lists, with Chores, Recipes and Shopping:

- asked first where Ana has nothing of these: a small window of its own with
  the service's sentence as it is, each application with its own sentence,
  Don't allow and Allow, and no Choose which…; Don't allow gives nothing;
- asked again once her phone has started some: how many she has of each;
  closed unanswered, the question waits as a card, whose Answer… opens the
  window again; Choose which… has a tick for each of hers, all ticked, says
  that it may start new ones, and Back goes back; with none ticked, Allow
  gives none (and not all);
- Preferences › Programs: Lists once here and once on her phone; its page
  has a word for each kind, which opens the choice: all, only those chosen,
  none, and all again; one thing taken from it on the thing's own page; the
  phone's changed from here, and everything taken back from it at once;
- an application refused twice is not asked for again, listed as none, and
  allowed there;
- joining what Ben shares says which program has it here, or, where none
  has, what to do next; left from Preferences, the note is over them, and
  nothing is listed of what she left;
- the windows in large text and in a narrow window;
- a service from before (CARDINAL_ASKS_EACH_BIN) asks in its cards and lists
  one approval for each space; updated, those are on its program's page,
  each with Take back. Without it: CROSS-VERSION SKIPPED.

Same isolation as scene.py.

    scripts/one_question.py [shots-directory]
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
import copies  # noqa: E402
import guardians  # noqa: E402
import program  # noqa: E402
import scene  # noqa: E402
from programs import MAIN, check, end_of, is_on, key, says, shows, shot, tap, turn_to  # noqa: E402
from scene import Person, until  # noqa: E402
from words import Win  # noqa: E402

d.DISPLAY = scene.xdisplay(":85")
ASK = "Allow Lists?"
WHICH = "What may Lists have?"
OLD = os.environ.get("CARDINAL_ASKS_EACH_BIN")
SENTENCES = {"Chores": "What is to be done, by whom, and when.",
             "Recipes": "Your recipes, and what you change in them.",
             "Shopping": "What to buy, and who has it."}


def lists(p, more=()):
    """Lists, at `p`'s service: its three applications, and any more."""
    docs = [program.document(t, s) for t, s in SENTENCES.items()]
    prog = program.Program(p, "Lists", docs + [program.document(t, s) for t, s in more])
    prog.of = dict(zip([*SENTENCES, *(t for t, _ in more)], prog.apps))
    return prog


def ask_for(prog, title):
    prog.send({0: program.APPROVE, 2: True, 3: prog.of[title]})


def waiting(p):
    return [q for q in p.ask({"cmd": "app-questions"})["questions"] or [] if q["asks"] == "applications"]


def names(prog):
    return sorted(s.get(2) for s in prog.spaces())


def has(prog, *want, secs=20):
    ok = guardians.until_true(lambda: names(prog) == sorted(want), secs)
    if not ok:
        print("  it has", names(prog), flush=True)
    return ok


def gone(title=ASK):
    return guardians.until_true(lambda: not guardians.lines(d.W, title), 10)


def programs_page():
    # over the window, however narrow: keys go where the pointer is
    d.xdo("mousemove", 180, 500)
    for _ in range(3):
        key("ctrl+comma")
        if guardians.until_true(lambda: guardians.found(d.W, "Programs"), 4):
            break
    tap("Programs", window=None)


def leave_page():
    guardians.first_page(d.W)
    # A passing note over it takes an Escape of its own.
    guardians.until_true(lambda: not any(p.get("toast") for p in guardians.shown(d.W)), 12)
    key("Escape")
    check("Escape closes Preferences", guardians.until_true(
        lambda: not guardians.found(d.W, "Programs"), 5))


ALL, SOME, NONE = "All, now and later", "Only those you choose", "None"
HERE, THERE = ("Lists", 0), ("Lists", 1)


def first(ana, prog):
    """Nothing of hers yet: two answers, and no choice."""
    ask_for(prog, "Recipes")
    check("the question comes up in a small window of its own", says(ASK, ASK, 20))
    q = waiting(ana)[0]
    lines = d.lines(ASK)
    check("with the service's sentence, as it is", q["what"] in lines)
    print("  ", q["what"], flush=True)
    check("each application with its own sentence",
          all(t in lines and s in lines for t, s in SENTENCES.items()))
    check("nothing on how many there are", not any("already" in line for line in lines))
    check("Don't allow and Allow, and no Choose which…",
          shows("Allow", ASK) and shows("Don't allow", ASK)
          and not guardians.found(d.W, "Choose which…", ASK))
    shot("gtk-one-1-first.png")
    tap("Don't allow", ASK)
    r = prog.recv()
    check("Don't allow gives it nothing", r.get(0) == 0 and not r.get(3) and prog.spaces() == [])
    check("and the window closes", gone())


def with_some(ana, prog):
    """Three of hers from her phone: how many, and which."""
    until(lambda: ana.ask({"cmd": "approvals"}).get("approvals"), "the laptop hears of the phone's", 60)
    until(lambda: sum(len(a.get("spaces") or []) for a in ana.ask({"cmd": "approvals"})["approvals"]
                      if a.get("application")) == 3, "and of all three", 60)
    ask_for(prog, "Recipes")
    check("asked again, it says how many she has of each",
          says("You have 2 already.", ASK, 20) and "You have 1 already." in d.lines(ASK))
    check("the service's sentence again", waiting(ana)[0]["what"] in d.lines(ASK))
    shot("gtk-one-2-some.png")

    d.xdo("mousemove", 560, 360)
    key("Escape")
    check("closed unanswered, it waits as a card", shows("Answer…", MAIN) and len(waiting(ana)) == 1)
    check("with the same sentence", waiting(ana)[0]["what"] in d.lines(MAIN))
    shot("gtk-one-3-card.png")
    tap("Answer…", MAIN)
    tap("Choose which…", ASK)
    title = WHICH
    ok = shows("Baking", title)
    lines = d.lines(title)
    check("Choose which… lists hers by application",
          ok and "Recipes" in lines and "Chores" in lines and "Shopping" not in lines
          and all(guardians.found(d.W, n, title) for n in ("Baking", "Soups", "Garden")))
    check("and says that it may start new ones", any("start new ones" in line for line in lines))
    shot("gtk-one-4-which.png")
    tap("Back", title)
    check("Back goes back", shows("Choose which…", ASK) and len(waiting(ana)) == 1)
    tap("Choose which…", ASK)
    for n in ("Baking", "Soups", "Garden"):
        tap(n, title)
    shot("gtk-one-5-none.png")
    tap("Allow", title)
    r = prog.recv()
    check("with none ticked it is allowed, and given none, not all",
          r.get(0) == 0 and r.get(3) and names(prog) == [])
    check("the window and the card are gone", gone(title) and guardians.until_true(
        lambda: not guardians.found(d.W, "Answer…", MAIN), 10))
    r = prog.ask({0: program.NEW_SPACE, 1: prog.of["Shopping"], 2: "Weekly"})
    check("it starts one of its own with no question", r.get(0) == 0 and not waiting(ana)
          and has(prog, "Weekly"))


def settings(ana, prog, on_phone, phone_says):
    programs_page()
    check("Preferences › Programs has it, and the phone's, told apart", guardians.until_true(
        lambda: {"On this device. Chores, Recipes, Shopping", f"{phone_says[0].upper()}{phone_says[1:]}. Chores, Recipes, Shopping"}
        <= set(d.lines(None)), 15) or print("  ", d.lines(None)))
    shot("gtk-one-6-programs.png")
    turn_to(HERE)
    check("its page has a word for each kind", end_of("Recipes", "Some") and end_of("Shopping", "Some"))
    check("and what it may do there", "Can see and change" in d.lines(None))
    shot("gtk-one-7-program.png")
    tap("Recipes", None)
    check("a kind's page asks one question", says("What may Lists see and change?", None)
          and is_on(SOME) and is_on(ALL, False) and is_on(NONE, False))
    check("with hers to choose from, and what it has besides", says("It also has what it starts itself.", None)
          and is_on("Baking", False) and is_on("Soups", False))
    tap(ALL, None)
    check("All gives it hers of that application alone", has(prog, "Baking", "Soups", "Weekly"))
    check("and there is nothing to choose then", guardians.until_true(lambda: not guardians.found(d.W, "Baking"), 10))
    tap(SOME, None)
    check("those she chooses are those it had", is_on("Baking") and is_on("Soups") and has(prog, "Baking", "Soups", "Weekly"))
    tap("Soups", None)
    check("one taken off, it has the rest", has(prog, "Baking", "Weekly") and is_on("Soups", False))
    shot("gtk-one-8-chosen.png")
    tap("Soups", None)
    tap("Baking", None)
    check("two changed at once are both changed", has(prog, "Soups", "Weekly") and is_on("Baking", False))
    tap(NONE, None)
    check("None leaves it none of them", has(prog, "Weekly"))
    key("Escape")
    check("Escape goes back to its page, which says so", end_of("Recipes", "None"))
    shot("gtk-one-9-off.png")
    ask_for(prog, "Recipes")
    r = prog.recv()
    check("it is told no, and nobody is asked", r.get(0) == 0 and not r.get(3) and not waiting(ana))
    tap("Recipes", None)
    tap(ALL, None)
    check("and it is on again", has(prog, "Baking", "Soups", "Weekly"))
    # The same from the thing: one taken from what had all.
    turn_to("Recipes", "Soups")
    check("a thing's page has the programs that may see it, on each device",
          len(guardians.found(d.W, "Lists")) == 2 and is_on("Lists") and says("Only you", None))
    shot("gtk-one-9-thing.png")
    tap("Lists", None)
    check("turned off there, it has the others", has(prog, "Baking", "Weekly") and is_on("Lists", False))
    check("and is said to have no new ones", guardians.until_true(lambda: any(
        w["words"] == "Lists still has your other Recipes. New ones only if you choose them."
        for w in guardians.shown(d.W)), 8))
    tap("Lists", None)
    check("and on again", has(prog, "Baking", "Soups", "Weekly"))
    turn_to(THERE, "Recipes")
    tap(NONE, None)
    turn_to(THERE)
    check("the phone's is changed from here", end_of("Recipes", "None"))
    turn_to(THERE)
    tap("Take everything back from Lists", None)
    check("everything is taken back at once", has(on_phone, secs=60) and end_of("Chores", "None"))
    check("and there is nothing more to take back", guardians.until_true(
        lambda: not guardians.found(d.W, "Take everything back from Lists"), 10))
    shot("gtk-one-9-taken-back.png")
    leave_page()


def refused(ana, prog):
    """An application asked for later, and refused twice."""
    prog.close()
    prog = lists(ana, more=[("Trips", "Where you are going, and what to take.")])
    for n in range(2):
        ask_for(prog, "Trips")
        check("a new application is asked for alone", says("Trips", ASK) and "Recipes" not in d.lines(ASK))
        tap("Don't allow", ASK)
        check("no", not prog.recv().get(3))
        gone()
    ask_for(prog, "Trips")
    check("after a second no it is asked for no more", not prog.recv().get(3) and not waiting(ana))
    programs_page()
    turn_to(HERE)
    check("Preferences lists it as none", end_of("Trips", "None"))
    tap("Trips", None)
    check("and says why", says("You said no, and it does not ask any more.", None) and is_on(NONE))
    shot("gtk-one-10-refused.png")
    tap(ALL, None)
    tap(SOME, None)
    tap(ALL, None)
    turn_to(HERE)
    check("and allows it", end_of("Trips", "All"))
    ask_for(prog, "Trips")
    check("as the program is told", prog.recv().get(3))
    leave_page()
    return prog


def offered(p, name):
    until(lambda: any(o["name"] == name for o in p.ask({"cmd": "app-offers"})["offers"] or []),
          f"{p.name} is offered {name}", 60)


def joined(ana, ben, log, prog, root):
    """What joining says, and leaving from Preferences."""
    bens = lists(ben)
    space = program.start(ben, bens, "Recipes", app=bens.of["Recipes"])
    program.share(ben, bens, space, d.ident(ben, "Ana"))
    offered(ana, "Recipes")
    check("a space called as its application is named once", says("Ben shared Recipes with you."))
    shot("gtk-one-11-offered.png")
    tap("Join")
    check("joined, it says where it is", guardians.until_true(
        lambda: "You joined Recipes. It is in Lists now." in d.said(log), 15))
    shot("gtk-one-12-joined.png")
    check("and the program has it", has(prog, "Baking", "Soups", "Weekly", "Recipes"))
    guests = program.Program(ben)
    program.share(ben, guests, program.start(ben, guests, "Party"), d.ident(ben, "Ana"))
    offered(ana, "Party")
    tap("Join")
    next_ = ("You joined Party. To see it, open the program Ben uses for it on this device. "
             "Party is there already, so there is nothing to start.")
    check("where no program here has it, it says what to do next, until read", says(next_))
    shot("gtk-one-13-join-next.png")
    tap("OK")
    programs_page()
    turn_to("Recipes", "Recipes")
    tap("Leave Recipes", window=None)
    tap("Leave", "Leave Recipes?")
    check("left from Preferences, the note says so", guardians.until_true(
        lambda: "You left Recipes. It is under Recently deleted." in d.said(log), 15))
    time.sleep(0.4)
    shot("gtk-one-14-left.png")
    check("the program has it no more", has(prog, "Baking", "Soups", "Weekly"))
    time.sleep(2)
    check("the page of its kind is there still", shows("Baking", None))
    turn_to("Recently deleted")
    check("and it is under Recently deleted", shows("Erase now Recipes", None)
          and says("Ben can add you again.", None))
    leave_page()
    bens.close()
    guests.close()


def close(client):
    client.terminate()
    try:
        client.wait(5)
    except subprocess.TimeoutExpired:
        client.kill()


OTHER = """
import sys
sys.path.insert(0, {scripts!r})
import api, program
class P:
    name, sock = {name!r}, {sock!r}
    def ask(self, req):
        return api.ask(self.sock, req)
p = P()
prog = program.Program(p, {name!r}, [program.document(t, s) for t, s in {docs!r}])
for app, name in {things!r}:
    program.start(p, prog, name, app=prog.apps[app])
"""


def other_program(root, p, name, docs, things):
    """Another program of `p`'s (a copy of this interpreter, since a program
    is known by its file), which starts `things`, each by its application's
    place in `docs` and its name."""
    at = root / "bin" / name.lower().replace(" ", "-")
    if not at.exists():
        at.parent.mkdir(exist_ok=True)
        shutil.copy2(os.path.realpath(sys.executable), at)
    says = OTHER.format(name=name, scripts=str(scene.HERE / "scripts"), sock=str(p.sock), docs=docs, things=things)
    r = subprocess.run([at, "-c", says], env={**os.environ, "PYTHONHOME": sys.base_prefix},
                       capture_output=True, text=True, timeout=90)
    if r.returncode:
        raise SystemExit(f"{name}: {r.stdout}{r.stderr}")


def meals(root, p, things):
    other_program(root, p, "Meals", [(t, SENTENCES[t]) for t in ("Recipes", "Chores")], things)


LONG = "Soups and everything else that takes a whole afternoon"


def other_sizes(root, log):
    """The question, the choice and Preferences, in large text and in a
    narrow window, for someone with another program that has some."""
    for name, size, text in (("large", "1100x700", 150), ("narrow", "360x640", 100),
                              ("narrow-large", "360x640", 150)):
        os.environ["CARDINAL_UI_TEXT"] = str(text)
        os.environ["CARDINAL_UI_SIZE"] = size
        p, client = None, None
        try:
            p = d.fresh(root, f"Mia {name}")
            meals(root, p, [(0, "Baking"), (0, LONG), (0, "Stews"), (1, "Garden")])
            client = d.window(root, p.sock, log)
            prog = lists(p)
            ask_for(prog, "Recipes")
            check(f"{name}: the question comes up", says(ASK, ASK, 20) and says("You have 3 already.", ASK))
            check(f"{name}: with its three answers on the window",
                  all(shows(w, ASK) for w in ("Allow", "Don't allow", "Choose which…")))
            shot(f"gtk-one-{name}-1-asked.png")
            tap("Choose which…", ASK)
            check(f"{name}: the choice comes up", shows(LONG, WHICH) and shows("Back", WHICH))
            shot(f"gtk-one-{name}-2-which.png")
            tap("Stews", WHICH)
            tap("Allow", WHICH)
            check(f"{name}: and gives what is ticked", prog.recv().get(3)
                  and has(prog, "Baking", "Garden", LONG))
            programs_page()
            check(f"{name}: Preferences has both programs", shows("Meals", None) and shows("Lists", None))
            shot(f"gtk-one-{name}-3-programs.png")
            turn_to("Lists", "Recipes")
            check(f"{name}: and what it has of each", is_on(LONG) and is_on("Stews", False))
            shot(f"gtk-one-{name}-4-chosen.png")
            prog.close()
        finally:
            if client:
                close(client)
            if p:
                p.stop()
    os.environ.pop("CARDINAL_UI_SIZE")
    os.environ.pop("CARDINAL_UI_TEXT")


def before(root, log):
    """A service that asks each time, and then the same one updated."""
    if not OLD:
        print("CROSS-VERSION SKIPPED a service that asks for each space (CARDINAL_ASKS_EACH_BIN)", flush=True)
        return
    new, scene.BIN = scene.BIN, OLD
    dora = None
    try:
        dora = d.fresh(root, "Dora")
        client = d.window(root, dora.sock, log)
        prog = program.Program(dora)
        prog.send({0: program.NEW_SPACE, 1: prog.app, 2: "Diary"})
        q = program.question(dora, "new-space")
        check("an older service asks in a card, as before", says(q["what"], MAIN) and shows("Allow", MAIN))
        shot("gtk-one-old-1-card.png")
        tap("Allow", MAIN)
        check("Allow starts it", prog.recv().get(0) == 0)
        programs_page()
        check("Preferences lists it, by what it was given", says("Programs you allowed", None)
              and says("Diary", None) and not guardians.found(d.W, "Recently deleted"))
        shot("gtk-one-old-2-programs.png")
        prog.close()
        close(client)
        dora.stop()
    finally:
        scene.BIN = new
    # The same person, on the newer one.
    dora.proc = subprocess.Popen(
        [new, "daemon", "--no-discovery", "--listen", f"127.0.0.1:{dora.port}", "--mount", str(dora.mount)],
        env=dora.env, stdout=open(dora.home / "log", "ab"), stderr=subprocess.STDOUT)
    try:
        until(lambda: copies_answers(dora), "Dora is back, updated", 60)
        client = d.window(root, dora.sock, log)
        d.W.click((180, 500))  # with no window manager, the keyboard comes with a click
        programs_page()
        turn_to(("Guests", 0))
        check("updated, what was allowed before is on its program's page", shows("Take back Diary from Guests", None))
        shot("gtk-one-old-3-updated.png")
        prog = program.Program(dora)
        check("and the program has it still", has(prog, "Diary"))
        tap("Take back Diary from Guests", None)
        check("until it is taken back", has(prog))
        prog.close()
        close(client)
    finally:
        dora.stop()


def copies_answers(p):
    try:
        return p.ask({"cmd": "status"}).get("mounted")
    except (OSError, ValueError):
        return False


def main():
    d.OUT.mkdir(parents=True, exist_ok=True)
    root = Path(tempfile.mkdtemp(prefix="oq", dir=scene.TMP))
    people, progs, xvfb, client = [], [], None, None
    try:
        ana, ben = d.fresh(root, "Ana"), d.fresh(root, "Ben")
        phone = Person(root, "Phone")
        people = [ana, ben, phone]
        copies.pair(ana, phone, admin=True)
        until(lambda: phone.ask({"cmd": "status"}).get("mounted"), "the phone mounts", 60)
        guardians.meet(ben, ana)
        d.handler(root)
        xvfb = subprocess.Popen(["Xvfb", d.DISPLAY, "-screen", "0", "1120x720x24", "-nolisten", "tcp"],
                                stderr=subprocess.DEVNULL)
        time.sleep(0.6)
        d.W = Win(d.DISPLAY, root / "places.json", d.xdo, d.OUT)
        log = root / "said"
        client = d.window(root, ana.sock, log)
        prog = lists(ana)
        first(ana, prog)
        on_phone = lists(phone)
        progs += [on_phone]
        for app, name in (("Recipes", "Baking"), ("Recipes", "Soups"), ("Chores", "Garden")):
            program.start(phone, on_phone, name, app=on_phone.of[app])
        with_some(ana, prog)
        phone_says = next(f"on {x['device']}" for x in ana.ask({"cmd": "approvals"})["approvals"]
                          if not x.get("this_device") and x.get("application"))
        settings(ana, prog, on_phone, phone_says)
        prog = refused(ana, prog)
        joined(ana, ben, log, prog, root)
        check("the window stays up", client.poll() is None)
        prog.close()
        close(client)
        client = None
        other_sizes(root, log)
        before(root, log)
    finally:
        for p in progs:
            p.close()
        if client:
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
