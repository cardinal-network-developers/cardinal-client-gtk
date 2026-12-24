#!/usr/bin/env python3
"""Groups, hosts and adding (piece 6 of the port), by real clicks, judged by
what the services hold:

- New group asks about Ana's always-on device as the group is made (D166,
  D182): ticked, Garden is shown its address; left unticked, Shed is not.
  The dialog says, of whoever is ticked, that they will see the group's
  whole history (D241, D254), as a note in the step, asking nothing;
- Add people says the same of Cy as he is ticked, and adds him;
- in Details of Garden, which Ana owns, Introduce people who ask to meet
  (D167): off, Bo's request to meet Cy there waits above her chats, saying
  whom he means beside whom it names; Introduce them, the request's own yes
  (D284), asks Cy, who says yes, and Bo and Cy are contacts; Dee's is
  introduced to Bo, who says no, and the card says so, untold to Dee
  (D286), and is declined with No thanks;
- Bo asks Ana to put him back in touch with Cy (`group-connect` `via`, D244,
  D256): Introduce them, and Cy's window says Ana says Bo wants to reach
  him again, his contact “Bo” (D257, D282); Meet again makes nothing new;
- Ana leaves Garden and comes back from Groups you left: the window says her
  always-on device is still shared with it, as the service answers (D278,
  D280), and Change opens Garden's Details;
- with the calendar (`cardinal-calendar`, beside CARDINAL2_BIN): Ana's share
  question says, of Bo as he is ticked, that he will see Kitchen's whole
  history (the space by her name for it, D282); Bo's calendar shared with Ana waits above her chats, asking
  about her always-on device, saying what sharing is for (D280), and Join
  and share it takes it up (`app-join` `reach`); another, No thanks
  (`app-decline`, D282).

Same isolation as scene.py.

    scripts/adding.py [shots-directory]

ADDING_PROBE stops it at a screenshot: `new` at the New group dialog.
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
import drive
from drive import click, shot, type_text, xdo
import guardians
from words import Win
import scene
from scene import CLIENT, Person, until

OUT = Path(out_arg or scene.HERE / "shots")
PROBE = os.environ.get("ADDING_PROBE")
CALENDAR = Path(scene.BIN).with_name("cardinal-calendar")
SHARE_HERE = "Share my always-on device with this group"
UNASKED = "Introduce people who ask to meet"
results = []


def check(what, ok):
    results.append((what, bool(ok)))
    print(("PASS  " if ok else "FAIL  ") + what, flush=True)


def tap(words, window="Cardinal Contact", nth=0):
    guardians.tap(drive.W, words, window, nth=nth)


def tap_text(words, window="Cardinal Contact"):
    """Clicks the line that shows `words`: a tick's own words."""
    end = time.time() + 20
    while time.time() < end:
        hits = guardians.found(drive.W, words, window, label=True)
        if hits:
            time.sleep(0.5)
            again = guardians.found(drive.W, words, window, label=True)
            if again and (again[0]["x"], again[0]["y"]) == (hits[0]["x"], hits[0]["y"]):
                click((int(hits[0]["x"]), int(hits[0]["y"])))
                return
        time.sleep(0.2)
    raise SystemExit(f"no line shows {words!r}")


def lines(window=None):
    return guardians.lines(drive.W, window)


def shows(text, window=None, secs=20):
    return guardians.until_true(lambda: text in lines(window), secs)


def meet(inviter, them, called):
    code = inviter.ask({"cmd": "invite", "address": f"127.0.0.1:{inviter.port}"})["code"]
    them.cli("accept", code, "--name", inviter.name)
    until(lambda: any(c["name"] == them.name for c in inviter.ask({"cmd": "contacts"})["contacts"]),
          f"{inviter.name} lists {them.name}")
    who = next(c for c in inviter.ask({"cmd": "contacts"})["contacts"] if c["name"] == them.name)
    inviter.ask({"cmd": "contact", "who": who["identity"], "name": called})


def ident(p, name):
    return bytes.fromhex(next(c["identity"] for c in p.ask({"cmd": "contacts"})["contacts"]
                              if c["name"].lower() == name.lower()))


def group(p, name):
    return next((g for g in p.ask({"cmd": "groups"})["groups"] if g["name"] == name), None)


def offer(p, name):
    return next((o for o in p.ask({"cmd": "groups"})["offers"] if o["name"] == name), None)


def join(p, name):
    until(lambda: offer(p, name), f"{p.name} is offered {name}", 40)
    p.ask({"cmd": "group-join", "group": offer(p, name)["group"]})
    until(lambda: group(p, name), f"{p.name} joins {name}", 30)


def requests(p):
    return p.ask({"cmd": "introductions"}).get("requests") or []


def member_id(p, g, name):
    ms = p.ask({"cmd": "group-members", "group": g})["members"]
    return bytes.fromhex(next(m["id"] for m in ms if m["name"].lower() == name.lower()))


def said(root):
    at = root / "said.txt"
    return at.read_text().splitlines() if at.exists() else []


def new_group(ana, at):
    """New group, twice: asked about the always-on device each time, and
    told of the whole history of whoever is ticked."""
    tap("New chat")
    time.sleep(0.6)
    tap("New group")
    time.sleep(0.8)
    check("New group asks about the always-on device where there is one (D182)",
          guardians.until_true(lambda: guardians.found(drive.W, SHARE_HERE, "New group", label=True), 10))
    check("and says what the group would see",
          any(l.endswith(f"can see its address, {at}.") for l in lines("New group")))
    asked = [l for l in lines("New group") if l.endswith(f"can see its address, {at}.")]
    check("and what sharing is for, never that a no is safer (D280)",
          any(l.startswith("Sharing your always-on device helps the people in this group reach you "
                           "when your other devices are off.") for l in asked)
          and not any("safe" in l for l in asked))
    before = ("Whoever you add, and anyone added later, will see the group's whole history: its "
              "messages and files, current and deleted.")
    check("the note on every add, before anyone is ticked (D254)", shows(before, "New group", 5))
    shot(OUT / "adding-1-new-group.png")
    if PROBE == "new":
        raise SystemExit(0)
    tap("Name", "New group")
    type_text("Garden")
    tap("Bo", "New group", nth=-1)
    note = ("Bo, and anyone added later, will see the group's whole history: its messages and "
            "files, current and deleted.")
    check("the note names whoever is ticked, in the step, asking nothing", shows(note, "New group", 10))
    tap_text(SHARE_HERE, "New group")
    time.sleep(0.5)
    shot(OUT / "adding-2-new-group-ticked.png")
    tap("Make group", "New group")
    until(lambda: group(ana, "Garden"), "Garden is made", 20)
    r = group(ana, "Garden")["reach"]
    check("ticked, Garden is shown the always-on device as it is made", r["shared"] is True)

    tap("New chat")
    time.sleep(0.6)
    tap("New group")
    time.sleep(0.8)
    tap("Name", "New group")
    type_text("Shed")
    tap("Cy", "New group", nth=-1)
    tap("Make group", "New group")
    until(lambda: group(ana, "Shed"), "Shed is made", 20)
    r = group(ana, "Shed")["reach"]
    check("left unticked, Shed is not shown it: the person's no (D166)",
          r["shared"] is False and r["ask"] is False)
    print("  Shed's reach:", r, flush=True)


def add_people(ana, cy):
    tap("Garden")
    time.sleep(0.8)
    tap("Details")
    time.sleep(0.8)
    tap("Add people")
    time.sleep(0.8)
    title = "Add people to Garden"
    tap("Cy", title, nth=-1)
    note = "Cy will see Garden's whole history: its messages and files, current and deleted."
    check("Add people says Cy will see the whole history, in the step (D241, D254)",
          shows(note, title, 10))
    shot(OUT / "adding-3-add-people.png")
    tap("Add people", title)
    join(cy, "Garden")
    check("and adds him", True)


def requests_wait(ana, bo, cy, dee):
    """Off, Introduce people who ask to meet leaves requests to Ana."""
    garden = bytes.fromhex(group(ana, "Garden")["group"])
    check("Details of a group she owns has Introduce people who ask to meet, on (D167)",
          guardians.until_true(lambda: guardians.found(drive.W, UNASKED, "Cardinal Contact"), 10)
          and group(ana, "Garden").get("introduce_unasked") is True)
    tap(UNASKED)
    check("off, her devices no longer introduce there unasked",
          guardians.until_true(lambda: group(ana, "Garden").get("introduce_unasked") is False, 15))
    shot(OUT / "adding-4-introduce-unasked.png")
    tap("Details")
    bo.ask({"cmd": "group-connect", "group": garden, "who": member_id(bo, garden, "Cy"),
            "note": "we both grow beans"})
    until(lambda: requests(ana), "Ana is asked to introduce Bo to Cy", 60)
    first = "Bo asks to meet Cy, in Garden."
    check("Bo's request waits above her chats, whom he means beside whom it names",
          shows(first) and shows("That is your contact Cy."))
    time.sleep(0.5)
    shot(OUT / "adding-5-request.png")
    tap("Introduce them")
    check("Introduce them, the request's own yes, asks Cy whether to meet Bo (D284)",
          guardians.until_true(lambda: cy.ask({"cmd": "introductions"})["introductions"], 30))
    check("the service says the request was introduced, and the card that it waits for Cy",
          guardians.until_true(lambda: any(r.get("introduced") for r in requests(ana)), 20)
          and shows("You asked Cy whether to meet Bo. This waits for their answer."))
    check("and offers it no more", not guardians.found(drive.W, "Introduce them", "Cardinal Contact"))
    i = cy.ask({"cmd": "introductions"})["introductions"][0]
    cy.ask({"cmd": "introduction-accept", "id": i["id"]})
    check("Cy says yes, and Bo and Cy are contacts",
          guardians.until_true(lambda: any(c["name"].lower() == "cy"
                                           for c in bo.ask({"cmd": "contacts"})["contacts"]), 60))
    check("and the request is no longer shown",
          guardians.until_true(lambda: first not in lines(), 30))

    # Dee, in Garden too, asks to meet Bo: Ana introduces them, and Bo says
    # no (D286): the card says so, untold to Dee, and offers it no more;
    # then No thanks.
    dee.ask({"cmd": "group-connect", "group": garden, "who": member_id(dee, garden, "Bo")})
    until(lambda: requests(ana), "Ana is asked to introduce Dee to Bo", 60)
    check("Dee's request waits", shows("Dee asks to meet Bo, in Garden."))
    tap("Introduce them")
    until(lambda: bo.ask({"cmd": "introductions"})["introductions"], "Bo is asked to meet Dee", 30)
    for i in bo.ask({"cmd": "introductions"})["introductions"]:
        bo.ask({"cmd": "introduction-decline", "id": i["id"]})
    check("Bo says no: the service says the request was refused (D286)",
          guardians.until_true(lambda: any(r.get("refused") for r in requests(ana)), 60))
    check("and the card says Bo said no, offering Introduce them no more",
          shows("Bo said no.") and not guardians.found(drive.W, "Introduce them", "Cardinal Contact"))
    shot(OUT / "adding-5b-refused.png")
    tap("No thanks")
    check("No thanks declines it: the service lists it no longer",
          guardians.until_true(lambda: not requests(ana), 20)
          and not bo.ask({"cmd": "introductions"})["introductions"])


def again(ana, bo, cy, window, root):
    """Bo asks Ana to put him back in touch with Cy (D244, D256)."""
    bo.ask({"cmd": "group-connect", "via": ident(bo, "Ana"), "who": ident(bo, "Cy")})
    until(lambda: requests(ana), "Ana is asked to put Bo back in touch with Cy", 60)
    check("a contact asking to be put back in touch waits above her chats",
          shows("Bo asks you to put them back in touch with Cy.") and shows("That is your contact Cy."))
    shot(OUT / "adding-6-back-in-touch.png")
    tap("Introduce them")
    until(lambda: cy.ask({"cmd": "introductions"})["introductions"], "Cy hears of it", 30)
    contacts = len(cy.ask({"cmd": "contacts"})["contacts"])
    window(cy)
    # D257's sentence whole: what Cy calls Bo, as node a715ea0 says it
    # (D282): the name Bo gives himself, quoted, as Cy gave him none.
    line = "wants to reach you again. This is your contact “Bo”."
    check("Cy's window says Bo wants to reach him again, his contact “Bo” (D257)",
          guardians.until_true(lambda: any(l.startswith("Ana says") and l.endswith(line)
                                           for l in lines("Cardinal Contact")), 20))
    time.sleep(0.5)
    shot(OUT / "adding-7-reach-again.png")
    tap("Meet again")
    check("Meet again answers it",
          guardians.until_true(lambda: not cy.ask({"cmd": "introductions"})["introductions"], 30))
    check("and makes nothing new", len(cy.ask({"cmd": "contacts"})["contacts"]) == contacts)
    window(ana)


def rejoin(ana, root):
    garden = group(ana, "Garden")
    g = bytes.fromhex(garden["group"])
    ms = ana.ask({"cmd": "group-members", "group": g})["members"]
    admins = [bytes.fromhex(m["id"]) for m in ms if not m.get("you") and not m.get("left")]
    ana.ask({"cmd": "group-leave", "group": g, "admins": admins[:1], "anyway": True})
    until(lambda: any(r["name"] == "Garden" for r in ana.ask({"cmd": "groups"}).get("rejoin") or []),
          "Ana may rejoin Garden", 30)
    n = len(said(root))
    tap("Rejoin")
    until(lambda: group(ana, "Garden"), "Ana is back in Garden", 30)
    back = lambda: [l for l in said(root)[n:] if l.startswith("You are back in Garden.")]  # noqa: E731
    guardians.until_true(back, 10)
    r = group(ana, "Garden")["reach"]
    words = {True: "Your always-on device is still shared with Garden.",
             False: "Your always-on device is not shared with Garden."}
    expect = "Your always-on device cannot be reached right now." if r.get("waiting") else words[r["shared"]]
    print("  rejoined:", back(), "reach", r, flush=True)
    check("back in Garden, the window says how it stands for her always-on device (D278, D280)",
          back() and expect in back()[0])
    check("a yes given before leaving stands (D280)", r["shared"] is True or r.get("waiting") is True)
    shot(OUT / "adding-7b-rejoined.png")
    tap("Change")
    check("Change opens Garden's Details, where the choice is",
          guardians.until_true(lambda: guardians.found(drive.W, SHARE_HERE, "Cardinal Contact", label=True), 15))
    shot(OUT / "adding-7c-change.png")
    tap("Details")


def programs(ana, bo, root):
    if not CALENDAR.exists():
        print(f"SKIP programs: {CALENDAR} is not built")
        return

    def calendar(p, *args):
        env = {**p.env, "CARDINAL2_APP_SOCKET": str(p.sock.with_name(p.sock.name + "-apps"))}
        return subprocess.Popen([str(CALENDAR), *args], env=env, stdout=subprocess.PIPE,
                                stderr=subprocess.STDOUT, text=True)

    def questions(p):
        return p.ask({"cmd": "app-questions"})["questions"] or []

    def finished(prog, what):
        try:
            out, _ = prog.communicate(timeout=60)
        except subprocess.TimeoutExpired:
            prog.kill()
            out, _ = prog.communicate()
        check(what, prog.returncode == 0)
        if prog.returncode:
            print("  cardinal-calendar:", out.strip())

    # Ana's own, shared with Bo in the window: the note as he is ticked.
    started = calendar(ana, "new", "Kitchen")
    until(lambda: questions(ana), "Ana is asked to start one", 30)
    tap("Allow", "Allow Calendar?")
    finished(started, "Allow lets the calendar start Kitchen")
    sharing = calendar(ana, "share", "Kitchen")
    until(lambda: questions(ana), "Ana is asked whom with", 30)
    # In a small window of its own (D368).
    ask = "Share Kitchen"
    tap("Bo", ask)
    # The space by Ana's name for it, as node a715ea0 gives it (D282).
    check("the share question says Bo will see Kitchen's whole history (D241)",
          shows("Bo will see Kitchen's whole history, current and deleted.", ask))
    shot(OUT / "adding-8-share-note.png")
    tap("Share", ask)
    finished(sharing, "and Share shares it")

    # Bo's, shared with Ana: asked about the always-on device as she takes
    # it up.
    started = calendar(bo, "new", "Picking days")
    until(lambda: questions(bo), "Bo is asked", 30)
    bo.cli("approve", str(questions(bo)[0]["id"]))
    finished(started, "Bo's calendar starts Picking days")
    sharing = calendar(bo, "share", "Picking days")
    until(lambda: questions(bo), "Bo is asked whom with", 30)
    bo.cli("approve", str(questions(bo)[0]["id"]), "--with", "Ana")
    finished(sharing, "and shares it with Ana")
    until(lambda: ana.ask({"cmd": "app-offers"})["offers"], "Ana is offered Picking days", 60)
    check("the offer waits above her chats",
          guardians.until_true(lambda: any(l.startswith("Bo wants to share Picking days with you")
                                           for l in lines("Cardinal Contact")), 20))
    check("asking about her always-on device (D166: asked in the window that accepts it, D280)",
          any(l.startswith("Sharing your always-on device helps the people in Picking days reach you")
              for l in lines("Cardinal Contact"))
          and guardians.found(drive.W, "Join and share it", "Cardinal Contact"))
    shot(OUT / "adding-9-app-offer.png")
    tap("Join and share it")
    check("Join and share it takes it up",
          guardians.until_true(lambda: not ana.ask({"cmd": "app-offers"})["offers"], 30))

    # Another of Bo's, which Ana does not want: No thanks (D282).
    # He said yes to his calendar once, and is not asked again (D366).
    finished(calendar(bo, "new", "Mowing days"), "Bo's calendar starts Mowing days")
    sharing = calendar(bo, "share", "Mowing days")
    until(lambda: questions(bo), "Bo is asked whom with", 30)
    bo.cli("approve", str(questions(bo)[0]["id"]), "--with", "Ana")
    finished(sharing, "and shares it with Ana")
    until(lambda: ana.ask({"cmd": "app-offers"})["offers"], "Ana is offered Mowing days", 60)
    check("Mowing days waits above her chats, with No thanks",
          guardians.until_true(lambda: any(l.startswith("Bo wants to share Mowing days with you")
                                           for l in lines("Cardinal Contact")), 20)
          and guardians.found(drive.W, "No thanks", "Cardinal Contact"))
    tap("No thanks")
    check("No thanks says no to it: the service lists it no longer (`app-decline`)",
          guardians.until_true(lambda: not ana.ask({"cmd": "app-offers"})["offers"], 30)
          and guardians.until_true(lambda: not any(l.startswith("Bo wants to share Mowing days")
                                                   for l in lines("Cardinal Contact")), 15))


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    root = Path(tempfile.mkdtemp(prefix="cga", dir=scene.TMP))
    people, xvfb, client = [], None, None
    try:
        ana, bo, cy, dee = (Person(root, n) for n in ("Ana", "Bo", "Cy", "Dee"))
        people = [ana, bo, cy, dee]
        for p in people:
            p.cli("init", "--yes", "--name", p.name)
            until(lambda: p.ask({"cmd": "status"}).get("mounted"), f"{p.name} mounts")
        for p in (bo, cy, dee):
            meet(ana, p, p.name)
        at = f"127.0.0.1:{ana.port}"
        check("Ana has an always-on device", ana.ask({"cmd": "host", "addresses": [at]}).get("ok"))

        xvfb = subprocess.Popen(["Xvfb", drive.DISPLAY, "-screen", "0", "1120x720x24", "-nolisten", "tcp"],
                                stderr=subprocess.DEVNULL)
        time.sleep(0.6)
        env = {**os.environ, "DISPLAY": drive.DISPLAY, "GDK_BACKEND": "x11", "GSK_RENDERER": "cairo",
               "NO_AT_BRIDGE": "1", "XDG_DATA_HOME": str(root / "data"),
               "CARDINAL_UI_ALWAYS_ACTIVE": "1", "XDG_CACHE_HOME": str(root / "cache"),
               "CARDINAL_UI_PLACES": str(root / "places.json"), "CARDINAL_UI_SAID": str(root / "said.txt")}
        env.pop("WAYLAND_DISPLAY", None)
        drive.W = Win(drive.DISPLAY, root / "places.json", xdo, OUT)

        def window(p):
            """The window, on `p`'s service: the one open before closes."""
            nonlocal client
            if client:
                client.terminate()
                try:
                    client.wait(5)
                except subprocess.TimeoutExpired:
                    client.kill()
                (root / "places.json").unlink(missing_ok=True)
            client = subprocess.Popen([CLIENT], env={**env, "CARDINAL2_SOCKET": str(p.sock),
                                                     "XDG_DATA_HOME": str(root / "data" / p.name)},
                                      stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
            time.sleep(2)
            win = xdo("search", "--name", "^Cardinal Contact$").split()
            if win:
                xdo("windowfocus", win[0])

        window(ana)
        until(lambda: guardians.found(drive.W, "New chat", "Cardinal Contact"), "the window is up", 20)
        new_group(ana, at)
        join(bo, "Garden")
        join(cy, "Shed")
        add_people(ana, cy)
        ana.ask({"cmd": "group-add", "group": bytes.fromhex(group(ana, "Garden")["group"]),
                 "people": [ident(ana, "Dee")]})
        join(dee, "Garden")
        requests_wait(ana, bo, cy, dee)
        again(ana, bo, cy, window, root)
        rejoin(ana, root)
        programs(ana, bo, root)
    finally:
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
