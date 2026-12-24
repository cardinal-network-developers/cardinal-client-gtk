#!/usr/bin/env python3
"""Recently deleted (D369), by real clicks, judged by what the services hold
on the disk and what the programs are given:

- nothing there says so; a list deleted from Preferences is there, with the
  days left on this device, and so is one deleted on Ana's phone;
- Bring back puts it back, with what was in it; and so does bringing it back
  on her phone;
- Erase now asks for the recovery words: hidden as they are typed, wrong
  ones said to be and nothing erased, the right ones erase it here and on
  her phone; who stores for her, and that others keep theirs, is said;
- one she left: hers, with others in it, adds her to it again; one of Ben's
  names him, and has no Bring back;
- one that ended for her: what deleting it does, and Bring back to read it;
- days that run out, by a clock of the test's own: this device erases it,
  and her phone, whose clock is slow, brings it back to both;
- one left before there were deletions, cleared away, and one that waits
  for a review (both said by `between.py`, as no service here has them);
- in large text and in a narrow window.

No picture is taken while the recovery words are in the window, and they
are written nowhere. Same isolation as scene.py.

    scripts/deleted.py [shots-directory]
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
from between import Between  # noqa: E402
from leaving import gone, has, shared  # noqa: E402
from one_question import close, leave_page, programs_page  # noqa: E402
from programs import MAIN, check, end_of, key, says, shows, shot, tap, turn_to  # noqa: E402
from scene import Person, until  # noqa: E402
from words import Win  # noqa: E402

LEFT = "Recipes. 30 days left on this device."
BIN = "Recently deleted"
# What the service in between adds to what is deleted, and what it was asked.
TOLD = {}


def alter(name, req, reply):
    if name == "deleted-spaces" and TOLD.get("more"):
        reply[2] = (reply.get(2) or []) + TOLD["more"]
        return reply
    if name == "app-leave" and TOLD.get("more"):
        TOLD["more"] = [m for m in TOLD["more"] if m[1] != req.get(1)]
        TOLD["cleared"] = True
        return {0: 0, 2: []}
    return None


def begin(root, name):
    """A new person, and their recovery words, as `init` says them."""
    p = Person(root, name)
    words = guardians.words_of(p.cli("init", "--yes", "--name", name))
    until(lambda: p.ask({"cmd": "status"}).get("mounted"), f"{name} mounts", 60)
    return p, words


def again(p, **env):
    """The service of `p` stopped and started, with `env` besides."""
    p.stop()
    p.env.update(env)
    until(lambda: scene.bindable(p.port), "its port is free", 20)
    p.proc = subprocess.Popen(
        [scene.BIN, "daemon", "--no-discovery", "--listen", f"127.0.0.1:{p.port}", "--mount", str(p.mount)],
        env=p.env, stdout=open(p.home / "log", "ab"), stderr=subprocess.STDOUT)

    def up():
        try:
            return p.ask({"cmd": "status"}).get("mounted")
        except OSError:
            return False
    until(up, f"{p.name} is back", 60)


def deleted(p):
    return p.ask({"cmd": "deleted-spaces"})["spaces"] or []


def id_of(p, name):
    """The deleted space `p` calls `name`."""
    return next((s["space"] for s in deleted(p) if s["name"] == name), None)


def kept(p, name):
    """The space `p` calls `name`, among what their programs have."""
    return next(s["space"] for a in p.ask({"cmd": "approvals"})["approvals"]
                for s in a.get("spaces") or [] if s["name"] == name)


def folder(p, space):
    return p.home / "spaces" / space


def lists(ana, prog, name, *dishes):
    space = program.start(ana, prog, name)
    for dish in dishes:
        program.cook(prog, space, dish)
    return space


def delete_from_its_page(name):
    turn_to("Recipes", name)
    tap(f"Delete {name}", None)


def dishes_of(prog, name):
    return program.cooked(prog, prog.space(name)) if has(prog, name, secs=1) else None


def hers(ana, phone, prog, on_phone):
    """One nobody else is in, from here and from the phone."""
    turn_to(BIN)
    check("Recently deleted is there, and says there is nothing", says(BIN, None)
          and says("Nothing here now.", None))
    into_view("Nothing here now.")
    shot("gtk-deleted-1-none.png")
    lists(ana, prog, "Bread", "Rye", "Spelt")
    until(lambda: dishes_of(on_phone, "Bread") == ["Rye", "Spelt"], "the phone has Bread", 60)
    delete_from_its_page("Bread")
    ask = "Delete Bread?"
    check("it can be brought back for 30 days, before the yes", says("You can bring it back for 30 days.", ask))
    tap("Delete", ask)
    turn_to(BIN)
    check("deleted, it is under Recently deleted, with its days",
          shows("Bring back Bread", None) and says(LEFT, None))
    check("and gone from the program", has(prog, "Bread", False))
    into_view("Bring back Bread")
    shot("gtk-deleted-2-bread.png")
    tap("Bring back Bread", None)
    check("Bring back puts it back, with what was in it",
          guardians.until_true(lambda: dishes_of(prog, "Bread") == ["Rye", "Spelt"], 30))
    check("and says so", guardians.until_true(lambda: "Bread is back." in d.said(ana.said), 10))
    check("and no longer there", guardians.until_true(lambda: not guardians.found(d.W, "Bring back Bread"), 10))
    turn_to("Recipes", "Bread")
    check("and it is where it was", shows("Delete Bread", None))
    check("on her phone too", guardians.until_true(lambda: dishes_of(on_phone, "Bread") == ["Rye", "Spelt"], 60))

    until(lambda: not deleted(phone), "the phone knows", 30)
    phone.ask({"cmd": "app-leave", "space": bytes.fromhex(kept(phone, "Bread"))})
    check("deleted on her phone, its page closes", guardians.until_true(
        lambda: not guardians.found(d.W, "Delete Bread"), 60))
    guardians.first_page(d.W)
    check("and the first page counts it", end_of(BIN, "1"))
    turn_to(BIN)
    check("deleted on her phone, it is there too", shows("Bring back Bread", None, 60)
          or print("  ", deleted(ana), d.lines(None)))
    phone.ask({"cmd": "space-bring-back", "space": bytes.fromhex(id_of(phone, "Bread"))})
    check("brought back on her phone, it is listed no longer", guardians.until_true(
        lambda: not guardians.found(d.W, "Bring back Bread"), 60))
    check("and back here", dishes_of(prog, "Bread") == ["Rye", "Spelt"] and guardians.there(d.W, "Recipes", "Bread"))


def types(words):
    time.sleep(0.6)
    d.xdo("type", "--delay", "4", words)
    time.sleep(0.4)


def erases(ana, phone, words, prog):
    """Erase now…, with wrong words and with the right ones."""
    delete_from_its_page("Bread")
    tap("Delete", "Delete Bread?")
    turn_to(BIN)
    shows("Erase now Bread", None)
    until(lambda: deleted(phone), "the phone hears", 60)
    space = id_of(ana, "Bread")
    ask = "Erase Bread now?"
    tap("Erase now Bread", None)
    what = "It can't be brought back. Your other devices erase it when they next connect."
    check("Erase now says what it does", says(ask, ask) and guardians.until_true(
        lambda: any(l.startswith(what) for l in d.lines(ask)), 10) or print("  ", d.lines(ask)))
    check("and that Ben, who stores for her, lets it go in time", any(
        "Ben's device lets it go within" in l or "Ben's device is told to let it go." in l for l in d.lines(ask))
        or print("  ", d.lines(ask)))
    check("it asks for the words, and waits for them", says("Enter your recovery words.", ask)
          and guardians.found(d.W, "Erase now", ask, sensitive=False))
    shot("gtk-deleted-3-erase.png")
    types("not these words")
    check("nothing typed is in what the window shows", not any("not these" in l for l in d.lines(ask)))
    tap("Erase now", ask)
    check("too few words are said to be, in the window", says("That is 3 words; there are 24.", ask))
    for wrong, why in (("abandon " * 24, "The words do not fit together: one is wrong or out of place."),
                       ("abandon " * 23 + "art", None)):
        key("ctrl+a")
        types(wrong)
        before = set(d.lines(ask))
        tap("Erase now", ask)
        said = lambda: [l for l in d.lines(ask) if l not in before and l != 'Erasing…']  # noqa: E731
        check(f"{'mistyped' if why else 'somebody else' + chr(39) + 's'} words are said to be",
              says(why, ask) if why else guardians.until_true(said, 15) and shows("Erase now", ask))
        print("   says:", why or said(), flush=True)
    shot("gtk-deleted-4-wrong.png")
    check("and nothing is erased", folder(ana, space).exists() and len(deleted(ana)) == 1)
    key("ctrl+a")
    types(words)
    tap("Erase now", ask)
    check("the right ones erase it", gone(ask) and guardians.until_true(
        lambda: not folder(ana, space).exists() and not deleted(ana), 20))
    check("and it is listed no more", guardians.until_true(
        lambda: not guardians.found(d.W, "Erase now Bread"), 10))
    check("and the note says so", "Bread is erased from this device." in d.said(ana.said))
    check("on her phone too", guardians.until_true(lambda: not folder(phone, space).exists(), 60))
    check("the words are nowhere the window or the services wrote",
          not written(ana.home.parent, words))
    check("no program has it", has(prog, "Bread", False))
    shot("gtk-deleted-5-erased.png")


def written(root, words):
    """Whether the first four of the words, together, are in any small file."""
    some = " ".join(words.split()[:4]).encode()
    for f in Path(root).rglob("*"):
        try:
            if f.is_file() and not f.is_symlink() and f.stat().st_size < 5_000_000 and some in f.read_bytes():
                print("   in", f)
                return True
        except OSError:
            pass
    return False


def left(ana, ben, prog, bens):
    """One she owns that Ben is in, and one of his."""
    shared(ana, prog, "Garden", (ben, bens))
    turn_to("Recipes", "Garden")
    tap("Leave Garden", None)
    ask = "Leave Garden?"
    check("one she owns, with Ben in it: she can come back", says(
        "The others keep it. You can come back for 30 days.", ask))
    tap("Leave", ask)
    turn_to(BIN)
    check("left, Bring back would add her to it again", shows("Bring back Garden", None, 30)
          and says("Bring back adds you to it again.", None))
    into_view("Bring back Garden")
    shot("gtk-deleted-6-left.png")
    tap("Bring back Garden", None)
    check("and it does", guardians.there(d.W, "Recipes", "Garden", 30) and has(prog, "Garden") and guardians.until_true(
        lambda: any(m[1] == "Ana" and not m[3] for m in bens.members(bens.space("Garden"))), 60))

    shared(ben, bens, "Party", (ana, prog))
    turn_to("Recipes", "Party")
    tap("Leave Party", None)
    ask = "Leave Party?"
    check("one of Ben's: he would have to add her", says(
        "The others keep it. To come back, Ben would have to add you again.", ask))
    shot("gtk-deleted-7-leave-bens.png")
    tap("Leave", ask)
    turn_to(BIN)
    check("left, he can add her again, and there is no Bring back", says("Ben can add you again.", None, 30)
          and shows("Erase now Party", None) and not guardians.found(d.W, "Bring back Party"))
    tap("Erase now Party", None)
    ask = "Erase Party now?"
    check("erasing it says that he keeps his", guardians.until_true(
        lambda: any(l.endswith("Others who had it still do.") for l in d.lines(ask)), 15))
    tap("Cancel", ask)
    gone(ask)


def ended(ana, ben, prog, bens):
    """Ben takes her out of one: what she kept to read, deleted and back."""
    club = shared(ben, bens, "Club", (ana, prog))
    program.cook(bens, club, "Goulash")
    until(lambda: dishes_of(prog, "Club") == ["Goulash"], "she has it", 60)
    bens.send({0: program.UNSHARE, 1: club, 2: bens.member(club, "Ana")})
    q = program.question(ben)
    ben.ask({"cmd": "app-answer", "id": q["id"], "yes": True})
    bens.recv()
    turn_to("Recipes")
    check("among her things it says that it ended", says("It ended", None, 90))
    shot("gtk-deleted-8-among.png")
    tap("Club", None)
    check("one that ended for her can be deleted", shows("Delete Club", None, 90) or print("  ", d.lines(None)))
    check("and says that it ended", says("It ended. You can still read it.", None))
    into_view("Delete Club")
    shot("gtk-deleted-8-ended.png")
    tap("Delete Club", None)
    ask = "Delete Club?"
    check("which says that it ended, and what it deletes", says(
        "It ended for you, and this deletes what you kept to read. You can bring it back for 30 days.", ask)
        or print("  ", d.lines(ask)))
    shot("gtk-deleted-9-delete-ended.png")
    tap("Delete", ask)
    turn_to(BIN)
    check("deleted, it can be brought back to read", shows("Bring back Club", None, 30)
          and says("It ended. Bring back lets you read what you had.", None))
    into_view("Bring back Club")
    shot("gtk-deleted-10-ended.png")
    tap("Bring back Club", None)
    check("and it is", guardians.there(d.W, "Recipes", "Club", 30))


def told():
    """What no service here has: one left before there were deletions, and
    one whose days wait for her review."""
    TOLD["more"] = [
        {1: b"\x07" * 32, 2: "Old plans", 3: "Recipes", 5: True, 6: "whole"},
        {1: b"\x08" * 32, 2: "Attic", 3: "Recipes", 6: "ask"},
    ]
    leave_page()
    programs_page()
    turn_to(BIN)
    check("one that waits says for what", says(
        "Recipes. Kept while someone else may have your recovery words.", None))
    check("one left earlier: still kept here, and Clear away alone", says(
        "Recipes. Left earlier, still kept here.", None) and shows("Clear away Attic", None)
        and not guardians.found(d.W, "Bring back Attic") and not guardians.found(d.W, "Erase now Attic"))
    into_view("Clear away Attic")
    shot("gtk-deleted-11-earlier.png")
    tap("Clear away Attic", None)
    check("Clear away takes it off the list", guardians.until_true(
        lambda: TOLD.get("cleared") and not guardians.found(d.W, "Clear away Attic"), 15))
    TOLD.clear()


def runs_out(ana, phone, prog, on_phone):
    """This device's days are a second long, and the phone's as they are."""
    again(ana, CARDINAL2_TEST_RETENTION_DAY_MS="1000", CARDINAL2_TEST_DELETED_MS="300")
    prog = program.Program(ana, docs=[program.recipes()])
    lists(ana, prog, "Soups", "Borscht")
    until(lambda: dishes_of(on_phone, "Soups") == ["Borscht"], "the phone has Soups", 90)
    leave_page()
    programs_page()
    delete_from_its_page("Soups")
    tap("Delete", "Delete Soups?")
    turn_to(BIN)
    shows("Bring back Soups", None)
    space = id_of(ana, "Soups")

    def fewer():
        return [l for l in d.lines(None) if l.startswith("Recipes. ") and l.endswith("left on this device.")
                and l != LEFT]
    check("the days left go down", guardians.until_true(fewer, 25))
    print("   says:", fewer(), flush=True)
    check("when they are up it is erased here", guardians.until_true(lambda: not folder(ana, space).exists(), 60))
    check("and listed here no more", guardians.until_true(
        lambda: not guardians.found(d.W, "Bring back Soups"), 20))
    check("her phone, whose days are longer, has it still", folder(phone, space).exists()
          and [r["days"] for r in deleted(phone) if r["name"] == "Soups"] == [30] or print("  ", deleted(phone)))
    phone.ask({"cmd": "space-bring-back", "space": bytes.fromhex(space)})
    check("brought back there, it is here again, with what was in it", guardians.until_true(
        lambda: dishes_of(prog, "Soups") == ["Borscht"], 90) and guardians.there(d.W, "Recipes", "Soups", 30)
        or print("  ", prog.spaces(), dishes_of(prog, "Soups"), folder(ana, space).exists(), deleted(ana), deleted(phone)))
    prog.close()
    again(ana, CARDINAL2_TEST_RETENTION_DAY_MS="86400000")


def into_view(words):
    """Scrolls Preferences to what shows `words`, whole."""
    height = int(os.environ.get("CARDINAL_UI_SIZE", "1100x700").split("x")[1])
    for _ in range(25):
        hits = guardians.found(d.W, words, None, sensitive=None)
        if hits and hits[0].get("in_view", True) and hits[0]["y"] < height - 110:
            break
        d.xdo("mousemove", 180, 300)
        d.xdo("click", 5)
        time.sleep(0.7)
    # as it is once it has come to rest, with no note over it
    guardians.until_true(lambda: not any(p.get("toast") for p in guardians.shown(d.W)), 8)


LONG = "Everything we still have to cook for the house by the lake"


def other_sizes(root, ana, ben, bens):
    prog = program.Program(ana, docs=[program.recipes()])
    for name, size, text in (("large", "1100x700", 150), ("narrow", "360x640", 100),
                             ("narrow-large", "360x640", 150)):
        os.environ["CARDINAL_UI_TEXT"] = str(text)
        os.environ["CARDINAL_UI_SIZE"] = size
        client = d.window(root, ana.between.sock, ana.said, "")
        try:
            what = f"{LONG} {name}"
            shared(ana, prog, what, (ben, bens))
            space = bytes.fromhex(kept(ana, what))
            members = ana.ask({"cmd": "app-members", "space": space})["members"]
            ana.ask({"cmd": "app-leave", "space": space, "admins": [bytes.fromhex(m["id"]) for m in members if not m["you"]]})
            # The keys were the window's that closed: pressed below the list, they are this one's.
            d.xdo("mousemove", "180", "400", "click", "1")
            time.sleep(0.5)
            programs_page()
            turn_to(BIN)
            check(f"{name}: it is listed", shows(f"Erase now {what}", None, 30, sensitive=None))
            into_view(f"Erase now {what}")
            shot(f"gtk-deleted-{name}.png")
            tap(f"Erase now {what}", None)
            ask = f"Erase {what} now?"
            check(f"{name}: the window has its answers in it", says(ask, ask) and shows("Cancel", ask)
                  and guardians.found(d.W, "Erase now", ask, sensitive=None))
            shot(f"gtk-deleted-{name}-erase.png")
            tap("Cancel", ask)
            gone(ask)
            into_view(f"Bring back {what}")
            tap(f"Bring back {what}", None)
            check(f"{name}: and it can be brought back", has(prog, what))
        finally:
            close(client)
    os.environ.pop("CARDINAL_UI_SIZE")
    os.environ.pop("CARDINAL_UI_TEXT")
    prog.close()


def main():
    d.DISPLAY = scene.xdisplay(":88")
    d.OUT.mkdir(parents=True, exist_ok=True)
    root = Path(tempfile.mkdtemp(prefix="dl", dir=scene.TMP))
    people, progs, xvfb, client = [], [], None, None
    try:
        ana, words = begin(root, "Ana")
        people.append(ana)
        ben, _ = begin(root, "Ben")
        people.append(ben)
        phone = Person(root, "Phone")
        people.append(phone)
        ana.said = root / "said"
        copies.pair(ana, phone, admin=True)
        until(lambda: phone.ask({"cmd": "status"}).get("mounted"), "the phone mounts", 60)
        guardians.meet(ben, ana)
        ben.ask({"cmd": "store-offer", "who": "Ana", "bytes": 50_000_000})
        until(lambda: any(not s["mine"] for s in ana.ask({"cmd": "storing"})["storing"] or []), "Ben's offer", 30)
        ana.ask({"cmd": "store-accept", "who": "Ben"})
        ana.between = Between(root / "between", ana.sock, alter)
        xvfb = subprocess.Popen(["Xvfb", d.DISPLAY, "-screen", "0", "1120x720x24", "-nolisten", "tcp"],
                                stderr=subprocess.DEVNULL)
        time.sleep(0.6)
        d.W = Win(d.DISPLAY, root / "places.json", d.xdo, d.OUT)
        client = d.window(root, ana.between.sock, ana.said)
        prog, bens, on_phone = (program.Program(p, docs=[program.recipes()]) for p in (ana, ben, phone))
        progs = [prog, bens, on_phone]
        for p, g in ((phone, on_phone), (ben, bens), (ana, prog)):
            program.start(p, g, f"{p.name}'s own")
        programs_page()
        hers(ana, phone, prog, on_phone)
        erases(ana, phone, words, prog)
        left(ana, ben, prog, bens)
        ended(ana, ben, prog, bens)
        told()
        runs_out(ana, phone, prog, on_phone)
        check("the window stays up", client.poll() is None)
        close(client)
        client = None
        other_sizes(root, ana, ben, bens)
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
