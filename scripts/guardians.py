#!/usr/bin/env python3
"""Guardians in the window, for the person and for a guardian (D77-D80).

Ana asks Bo and Di in the window (Ask someone to be a guardian). Bo's window
shows the request and he accepts there; Cy and Di accept through the
service. Ana's first guardians, Bo and Cy, are named through the service
with a 4 s wait, so that a change can be confirmed in the test. Ana then
changes them in the window to Bo and Di, asking no words: the service says
the change waits, and her page says so, from the service, also in a window
opened again. Her phone, which did not make the change, says above her
chats that her laptop asked for it, with Object, which she presses there;
the laptop's window, which made it, says nothing of it there (D305). Her
page and the choosing dialog say whom she asked and who accepted; Bo's service says she named him in the change. Bo's window shows the change and its
wait, and after it Confirm the change, with the service's warning and "I
understand", which must be ticked first. Cy confirms through the service,
and Ana's guardians are Bo and Di; Cy's service and window say Ana no
longer needs him as a guardian. Last, Bo chooses Ana as his own guardian
in the window, with his words. Judged by what the services hold. Same
isolation as scene.py.

    scripts/guardians.py [shots-directory]

GUARD_PROBE stops at a screenshot, for finding where things are: `ask`,
`asked`, `change`, `wait`, `heed`, `choose`.
"""
import json
import os
import re
import sys
import tempfile
import time
import traceback
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
out_arg = sys.argv[1] if len(sys.argv) > 1 else None
sys.argv = sys.argv[:1]
import scene
from scene import Person, until
import call
from call import Screen, check, results

OUT = Path(out_arg or scene.HERE / "shots")
call.OUT = OUT
PROBE = os.environ.get("GUARD_PROBE")
# D305: a change of guardians another of the person's devices made.
CHANGE_ALERT = "Your laptop asked to change your guardians. If this isn't you, object."
OBJECTED = "You said it is not you, so your guardians wait twice as long."


class Probe(Exception):
    pass


def probe(name, *screens):
    if PROBE == name:
        time.sleep(1)
        for s in screens:
            s.shot(f"probe-{name}-{s.display[1:]}.png")
        raise Probe(name)


def window(display, person, root, opening):
    """A window on `person`'s service that says where its buttons are."""
    places = Path(root) / f"places{display[1:]}.json"
    os.environ["CARDINAL_UI_PLACES"] = str(places)
    s = Screen(display, person, 440, Path(root) / f"{display[1:]}.json", opening)
    os.environ.pop("CARDINAL_UI_PLACES")
    s.places = places
    return s


def found(screen, words, window=None, sensitive=True, label=False):
    """What the window says is shown with these words, top first: what can
    be clicked or typed in, or with `label` a line that can be selected."""
    try:
        listed = json.loads(screen.places.read_text())
    except (OSError, ValueError):
        return []
    return [p for p in listed if p["words"] == words and (window is None or p["window"] == window)
            and (sensitive is None or p["sensitive"] == sensitive)
            and bool(p.get("label")) == label]


def lines(screen, window=None):
    """The lines the window shows that can be selected, top first."""
    try:
        listed = json.loads(screen.places.read_text())
    except (OSError, ValueError):
        return []
    return [p["words"] for p in listed if p.get("label") and (window is None or p["window"] == window)]


def shown(screen, window=None):
    """Everything the window says it shows, lines and all, top first."""
    try:
        listed = json.loads(screen.places.read_text())
    except (OSError, ValueError):
        return []
    return [p for p in listed if window is None or p["window"] == window]


def tap(screen, words, window=None, nth=0, sensitive=True, secs=20):
    """Clicks what shows `words`, scrolling the page to it if need be.

    The window says where things are only twice a second, and its page
    moves as what the service says comes in (a line more above, a section
    redrawn): a place is clicked only once two of its reports, apart, agree
    on it, so that the click does not land where the button was."""
    end = time.time() + secs
    last = None
    while time.time() < end:
        hits = found(screen, words, window, sensitive)
        if hits and len(hits) > nth:
            p = hits[nth]
            # Scrolled out of its list's view, or under the screen's bottom
            # edge, it is scrolled to first, where it is.
            if p["window"] == "Cardinal Contact" and (not p.get("in_view", True) or p["y"] >= 700):
                screen.xdo("mousemove", int(p["x"]), 400)
                screen.xdo("click", 5 if p["y"] >= 360 else 4)
                time.sleep(0.6)
                last = None
                continue
            at = (int(p["x"]), int(p["y"]))
            # A note at the bottom covers it: wait for the note to go.
            try:
                notes = [q for q in json.loads(screen.places.read_text()) if q.get("toast")]
            except (OSError, ValueError):
                notes = []
            if not p.get("toast") and any(abs(q["y"] - at[1]) < 32 and q["window"] == p["window"]
                                          for q in notes):
                last = None
                time.sleep(0.5)
                continue
            if at != last:
                last = at
                time.sleep(0.5)
                continue
            if os.environ.get("TAP_TRACE"):
                print(f"tap {words!r} at {at} {time.time():.2f}", flush=True)
            screen.click(at)
            return
        last = None
        time.sleep(0.2)
    screen.shot(f"stopped-{screen.display[1:]}.png")
    raise SystemExit(f"nothing shows {words!r} on {screen.display}")


# ---- Preferences › Programs, a page for each thing ----

def first_page(screen, secs=30):
    """Back, a page at a time, to where the tabs of Preferences are."""
    end = time.time() + secs
    while time.time() < end:
        if until_true(lambda: found(screen, "Programs"), 1.5):
            return
        screen.xdo("key", "Escape")
    raise SystemExit(f"no way back to the first page on {screen.display}")


def turn_to(screen, *rows):
    """From the first page, each of `rows` in turn: the last of that name
    on its page, or the one its number says, counted from the first."""
    first_page(screen)
    for r in rows:
        r, nth = r if isinstance(r, tuple) else (r, None)
        if not until_true(lambda: found(screen, r, sensitive=None), 20):
            screen.shot(f"stopped-{screen.display[1:]}.png")
            raise SystemExit(f"no row {r!r} on {screen.display}")
        tap(screen, r, nth=-1 if nth is None else nth)
        # The page slides in over the one before.
        until_true(lambda: not found(screen, r, sensitive=None) or r == rows[-1], 3)
        time.sleep(0.5)


def there(screen, kind, name, secs=20):
    """Whether what the person has of `kind` holds one called `name`."""
    first_page(screen)
    if not until_true(lambda: found(screen, kind), secs):
        return False
    turn_to(screen, kind)
    return until_true(lambda: found(screen, name), secs)


def end_of(screen, row):
    """The word at the end of a row: All, Some or None, or how many."""
    at = [p["y"] for p in found(screen, row, sensitive=None)]
    return next((p["words"] for p in shown(screen) for y in at
                 if p.get("label") and abs(p["y"] - y) < 6 and p["words"] != row
                 and (p["words"] in ("All", "Some", "None") or p["words"].isdigit())), None)


def is_on(screen, row):
    """Whether the switch, or the tick, of this row is on."""
    return next((p.get("on") for p in found(screen, row, sensitive=None) if "on" in p), None)


def tap_open(screen, words, title, inside, secs=20):
    """Clicks what shows `words` until the window titled `title` opens
    (shows `inside`): a click the page moved away from is made again."""
    for _ in range(3):
        tap(screen, words, secs=secs)
        if until_true(lambda: found(screen, inside, title), 5):
            return
        print(f"  {title!r} did not open; {words!r} again", flush=True)
    screen.shot(f"stopped-{screen.display[1:]}.png")
    raise SystemExit(f"{words!r} does not open {title!r} on {screen.display}")


def to_bottom(screen):
    """Scrolls the page under the pointer to its end, where what is new is."""
    screen.xdo("mousemove", 700, 400)
    for _ in range(15):
        screen.xdo("click", 5)
    time.sleep(0.5)


def words_of(said):
    numbered = {int(n): w for n, w in re.findall(r"\b(\d+)\.\s+([a-z]+)", said)}
    return " ".join(numbered[i] for i in range(1, 25))


def name_for(p, other):
    """What `p` calls `other`."""
    for c in p.ask({"cmd": "contacts"})["contacts"]:
        if c["name"].lower() == other.name.lower():
            return c["name"]
    raise SystemExit(f"{p.name} has no contact {other.name}")


def meet(a, b):
    """`b` takes up `a`'s invitation; both are each other's contacts."""
    code = a.ask({"cmd": "invite", "address": f"127.0.0.1:{a.port}", "name": a.name})["code"]
    b.cli("accept", code, "--name", a.name)
    until(lambda: any(c["name"].lower() == b.name.lower() and c["connected"]
                      for c in a.ask({"cmd": "contacts"})["contacts"]),
          f"{a.name} meets {b.name}", 30)


def people(root, *names):
    out, said = [], {}
    for n in names:
        p = Person(root, n)
        out.append(p)
        said[n] = p.cli("init", "--yes", "--name", n)
        until(lambda: p.ask({"cmd": "status"}).get("mounted"), f"{n} mounts")
    return out, said


def name_guardians(who, guardians, words, delay=4):
    """Names `guardians` once each accepted and their persona reached `who`."""
    names = [name_for(who, g) for g in guardians]
    last = {}

    def named():
        last["r"] = who.ask({"cmd": "guardians-set", "who": names, "threshold": len(names),
                             "delay": delay, "words": words})
        return last["r"].get("ok") is not False

    until(named, f"{who.name} names {names}: {last.get('r')}", 60)
    for g in guardians:
        until(lambda: any(x["name"].lower() == who.name.lower() for x in g.ask({"cmd": "guarding"})["guarding"]),
              f"{g.name} sees they guard {who.name}", 60)
    return last["r"]


def guarded(g, who):
    return next(x for x in g.ask({"cmd": "guarding"})["guarding"] if x["name"].lower() == who.name.lower())


def finish(screens, everyone):
    # Called last, whatever happened: what stopped the part is said and
    # fails it, where the exit below would otherwise hide it.
    why = sys.exc_info()[1]
    if why is not None and not (isinstance(why, SystemExit) and why.code in (None, 0)):
        if not isinstance(why, SystemExit):
            traceback.print_exc()
        check(f"stopped: {type(why).__name__}: {why}", False)
    for screen in screens:
        screen.close()
    for p in everyone:
        p.stop()
    failed = [w for w, ok in results if not ok]
    print(f"\n{len(results) - len(failed)} passed, {len(failed)} failed")
    sys.exit(1 if failed or not results else 0)


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    root = tempfile.mkdtemp(prefix="cg", dir=scene.TMP)
    everyone, screens = [], []
    try:
        (ana, bo, cy, di), said = people(root, "Ana", "Bo", "Cy", "Di")
        everyone = [ana, bo, cy, di]
        # Ana's phone, an admin device (only an admin may object), beside
        # her laptop, the device the windows are on.
        from copies import pair  # copies imports this module
        phone = Person(root, "Phone")
        everyone.append(phone)
        pair(ana, phone, admin=True)
        until(lambda: phone.ask({"cmd": "status"}).get("mounted"), "the phone mounts", 60)
        this = next(d["key"] for d in ana.ask({"cmd": "status"})["devices"] if d.get("this"))
        ana.ask({"cmd": "device-rename", "device": bytes.fromhex(this), "name": "laptop"})
        for g in (bo, cy, di):
            meet(ana, g)
        a = window(":91", ana, root, "recovery")
        b = window(":92", bo, root, "recovery")
        screens = [a, b]
        time.sleep(1.5)
        a.shot("guardians-1-ana-none.png")

        # Ana asks Bo and Di, in the window.
        tap(a, "Ask someone to be a guardian…")
        until(lambda: len(found(a, "Ask", "Ask someone to be a guardian")) == 3, "three to ask", 10)
        probe("ask", a)
        a.shot("guardians-2-ana-ask.png")
        listed = [c["name"] for c in ana.ask({"cmd": "contacts"})["contacts"] if c["trusted"]]
        tap(a, "Ask", "Ask someone to be a guardian", listed.index(name_for(ana, bo)))
        until(lambda: len(found(a, "Ask", "Ask someone to be a guardian")) == 2, "Bo asked", 10)
        # One fewer Ask now, above Di's if Bo's was.
        listed.remove(name_for(ana, bo))
        tap(a, "Ask", "Ask someone to be a guardian", listed.index(name_for(ana, di)))
        time.sleep(1)
        a.shot("guardians-3-ana-asked.png")
        tap(a, "Done", "Ask someone to be a guardian")
        check("Ana asks Bo in the window, and Bo's device shows it",
              until_true(lambda: "Ana" in bo.ask({"cmd": "guarding"})["asked"], 30))
        check("Ana asks Di in the window, and Di's device shows it",
              until_true(lambda: "Ana" in di.ask({"cmd": "guarding"})["asked"], 30))
        check("Cy, not asked, is not told", "Ana" not in cy.ask({"cmd": "guarding"})["asked"])
        check("Ana's service says whom she asked",
              sorted(ana.ask({"cmd": "guardians"})["asked"]) == sorted([name_for(ana, bo), name_for(ana, di)]))
        time.sleep(6)
        a.shot("guardians-3b-ana-asked-shown.png")

        # Bo sees the request in his window and accepts it there.
        tap(b, "Accept")
        probe("asked", b)
        check("Bo accepts in the window, naming Ana by the id `guarding` gives (D283)",
              until_true(lambda: "Ana" in bo.ask({"cmd": "guarding"})["accepted"], 20))
        time.sleep(1.5)
        b.shot("guardians-4-bo-accepted.png")
        for g in (cy, di):
            r = g.ask({"cmd": "guarding-accept", "who": "Ana"})
            check(f"{g.name} accepts through the service", r.get("persona"))
        check("Ana's service says who is ready to be chosen",
              until_true(lambda: len(ana.ask({"cmd": "guardians"})["ready"]) == 3, 30))
        time.sleep(6)
        a.shot("guardians-4b-ana-ready.png")
        tap(a, "Choose guardians…")
        time.sleep(1)
        # Each who accepted is found by id (`ready_ids`, D283), not by name.
        check("Choose guardians says each of the three accepted, matched by id",
              until_true(lambda: lines(a, "Choose guardians").count("accepted") == 3, 10)
              and len(ana.ask({"cmd": "guardians"}).get("ready_ids") or []) == 3)
        a.shot("guardians-4c-ana-choose-ready.png")
        tap(a, "Cancel", "Choose guardians")

        # Her first guardians, through the service, with a short wait.
        r = name_guardians(ana, [bo, cy], words_of(said["Ana"]))
        check("Ana's first guardians are named", r.get("pending") is False)
        until(lambda: found(a, "Change guardians…"), "her page says she has guardians", 15)
        time.sleep(1)
        a.shot("guardians-5-ana-has-two.png")

        # She changes them in the window: Bo and Di. No words are asked. Bo,
        # named before, accepts again: each policy names a fresh persona.
        r = bo.ask({"cmd": "guarding-accept", "who": "Ana"})
        check("Bo accepts again, with a fresh persona", r.get("persona") and not r.get("already"))
        time.sleep(4)
        tap(a, "Change guardians…")
        tap(a, name_for(ana, cy), "Choose guardians")
        tap(a, name_for(ana, di), "Choose guardians")
        check("a change asks no words",
              not found(a, "Your 24 recovery words", "Choose guardians", None))
        probe("change", a)
        a.shot("guardians-6-ana-change.png")
        tap(a, "Ask them to confirm", "Choose guardians")
        check("the change waits for her guardians in office",
              until_true(lambda: guarded(bo, ana)["changes"], 30))
        to_bottom(b)
        b.shot("guardians-7-bo-change-wait.png")
        check("Bo's service says Ana named him in a change",
              "Ana" in bo.ask({"cmd": "guarding"}).get("named_in_change", []))
        check("Ana's service shows the change waiting",
              until_true(lambda: ana.ask({"cmd": "guardians"})["changes"], 20))
        # Shown from the service, so a window opened again shows it too.
        a.close()
        screens.remove(a)
        a = window(":91", ana, root, "recovery")
        screens.append(a)
        check("her window, opened again, shows the change and It is not me",
              until_true(lambda: found(a, "It is not me"), 15))
        a.shot("guardians-8-ana-change-waits.png")
        check("her guardians are still Bo and Cy meanwhile",
              sorted(ana.ask({"cmd": "guardians"})["names"]) == sorted([name_for(ana, bo), name_for(ana, cy)]))

        # D305: her phone is told which device of hers asked, and says so
        # above her chats, with Object; the laptop, which asked, does not.
        check("her phone's service says her laptop asked for the change",
              until_true(lambda: [c.get("device") for c in phone.ask({"cmd": "guardians"})["changes"]]
                         == ["laptop"], 60))
        check("and her laptop's does not name itself",
              [c.get("device") for c in ana.ask({"cmd": "guardians"})["changes"]] == [None])
        p = window(":94", phone, root, "")
        screens.append(p)
        check("her phone's window says so above her chats, with Object",
              until_true(lambda: found(p, CHANGE_ALERT, label=True) and found(p, "Object"), 60))
        check("her laptop's window, which made the change, does not, beside her chats",
              any(name_for(ana, bo) in x for x in lines(a)) and not found(a, CHANGE_ALERT, label=True)
              and not found(a, "Object"))
        p.shot("guardians-8b-phone-alerted.png")
        tap(p, "Object")
        check("Object, on the phone, objects to the change",
              until_true(lambda: ana.ask({"cmd": "guardians"})["changes"][0]["objected"], 30))
        check("and the alert stays, saying so, without Object",
              until_true(lambda: OBJECTED in lines(p) and found(p, CHANGE_ALERT, label=True)
                         and not found(p, "Object"), 30))
        p.shot("guardians-8c-phone-objected.png")
        p.close()
        screens.remove(p)

        # Bo's window shows the change and its wait, then lets him confirm.
        tap(b, "Confirm the change…")
        probe("heed", b)
        tap(b, "Confirm the change", "Confirm Ana's change of guardians", sensitive=False)
        time.sleep(1)
        check("Confirm does nothing until I understand is ticked",
              not guarded(bo, ana)["changes"][0]["confirmed_by_me"])
        b.shot("guardians-9-bo-heed.png")
        tap(b, "I understand", "Confirm Ana's change of guardians")
        tap(b, "Confirm the change", "Confirm Ana's change of guardians")
        check("Bo confirms the change in the window, having understood",
              until_true(lambda: guarded(bo, ana)["changes"][0]["confirmed_by_me"], 20))
        time.sleep(1)
        to_bottom(b)
        b.shot("guardians-10-bo-confirmed.png")
        until(lambda: cy.ask({"cmd": "guarding-confirm-change", "who": "Ana", "understood": True}).get("ok")
              is not False, "Cy confirms", 30)
        want = sorted([name_for(ana, bo), name_for(ana, di)])
        check("Ana's guardians are now Bo and Di",
              until_true(lambda: sorted(ana.ask({"cmd": "guardians"})["names"]) == want, 60))
        time.sleep(6)
        a.shot("guardians-11-ana-changed.png")

        # Cy, no longer named, is told so: his service lists Ana, and his
        # window says it under People you guard (a screenshot to read).
        check("Cy's service says Ana no longer needs him as a guardian",
              until_true(lambda: [n["name"] for n in cy.ask({"cmd": "guarding"})["no_longer_needed"]]
                         == ["Ana"], 60))
        c = window(":93", cy, root, "recovery")
        screens.append(c)
        time.sleep(4)
        to_bottom(c)
        c.shot("guardians-11b-cy-no-longer-needed.png")

        # Bo chooses Ana as his first guardian, in the window, with his words.
        ana.ask({"cmd": "guarding-accept", "who": "Bo"})
        time.sleep(3)
        tap(b, "Choose guardians…")
        tap(b, "Ana", "Choose guardians")
        tap(b, "Your 24 recovery words", "Choose guardians")
        b.xdo("type", "--delay", "15", words_of(said["Bo"]))
        probe("choose", b)
        b.shot("guardians-12-bo-choose.png")
        tap(b, "Choose them", "Choose guardians")
        check("choosing in the window, with his words, names Ana Bo's guardian",
              until_true(lambda: bo.ask({"cmd": "guardians"})["names"] == ["Ana"], 40))
        time.sleep(1.5)
        b.shot("guardians-13-bo-chose-ana.png")
    except Probe:
        pass
    except SystemExit as stopped:
        # A step that never came (a button not shown, a wait timed out)
        # fails the drive: finish's own exit would otherwise hide it.
        check(f"stopped: {stopped.code}", False)
    finally:
        finish(screens, everyone)


def until_true(f, secs):
    end = time.time() + secs
    while time.time() < end:
        try:
            if f():
                return True
        except (KeyError, IndexError, StopIteration):
            pass
        time.sleep(0.1)
    return False


if __name__ == "__main__":
    main()
