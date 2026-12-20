#!/usr/bin/env python3
"""Hosting a trusted contact in the window (D87), by real clicks.

Daniel has two devices that can host, each for what it can give: his first
can be reached from outside (`cardinal host`), and gives a mailbox,
introductions and relay; Den, plugged in but given no address (as behind a
router with no port forwarded), can be reached only through its own
sessions, and gives introductions and relay. Grandma's one device, on
battery, can host nobody. In Grandma's Details for Daniel, "Offer to keep
Daniel's messages…" is greyed, with why in the service's words, and
Connection says whether he can be reached now. In Daniel's Details for
Grandma, "Offer to keep Grandma's messages…" opens the offer: both his
devices, ticked, each with how it is reached, what it gives and what it
sees, the waiting messages, and that her network will learn where they
are: her trusted contacts, and the people in any group or space where she
says yes to it (D328); he gives 100 and offers, and is told what she is told the devices
see. Her window shows the offer with what his devices see, and she accepts
there. In Preferences › Helping others his list says whose messages he
keeps, on what, the quota, and each device serving her with what it gives;
he changes the quota there (Change…, 300). Grandma ends it from her
Connection page (End hosting, confirmed); he offers again and she accepts
through the service, and he ends it from his list; he offers once more on
Den alone, and her window says Den keeps no mail for her, and she declines
there. He offers on his first once more and she accepts; with an
always-on device of her own, the group Porch he makes asks her whether to
share it, and says a yes names his device too (D328). Each step is judged
by what the services hold, with screenshots.
Same isolation as scene.py.

    scripts/hosting.py [shots-directory]

HOST_DISPLAYS names the two displays (default :171,:172).
"""
import os
import re
import subprocess
import sys
import tempfile
import time
import traceback
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
out_arg = sys.argv[1] if len(sys.argv) > 1 else None
sys.argv = sys.argv[:1]
import scene
import call
from call import check
from guardians import finish, found, lines, meet, people, tap, until_true, window

# This drive says each device's conditions itself (`conditions`, on a
# connection held open: scene.py); a window says nothing of them, since a
# window's word replaces the drive's (D291).
os.environ.setdefault("CARDINAL_UI_METERED", "none")

OUT = Path(out_arg or scene.HERE / "shots")
call.OUT = OUT
DISPLAYS = os.environ.get("HOST_DISPLAYS", ":171,:172").split(",")
OUTSIDE = "Reachable from outside. Gives a mailbox, introductions and relay."
SESSIONS = "Only through its own sessions. Gives introductions and relay."
REACH = ("Reachable now", "Looking for them now", "Last seen", "Not reachable now", "Not reached yet")


def hostings(p, mine=None):
    """`p`'s hostings that stand, those it gives with `mine`."""
    hs = p.ask({"cmd": "hosting"})["hosting"] or []
    return [h for h in hs if not h["ended"] and (mine is None or h["mine"] == mine)]


def pair(a, b, device):
    """`b`, new, shows a code, and `a` types it, calling it `device`."""
    shower = subprocess.Popen([scene.BIN, "pair"], env=b.env, stdout=subprocess.PIPE,
                              stderr=subprocess.STDOUT, text=True)
    code = at = None
    while code is None or at is None:
        line = shower.stdout.readline()
        if not line:
            raise SystemExit("pair ended early")
        line = line.strip()
        if line.startswith("cardinal2 pair "):
            code = line.removeprefix("cardinal2 pair ").split()[0]
        m = re.search(r"--at \S*:(\d+)", line)
        if m:
            at = f"127.0.0.1:{m.group(1)}"
    a.cli("pair", code, "--at", at, "--device-name", device)
    shower.wait(60)


def panel_end(screen):
    """Scrolls the panel about the person to its end, where Hosting is."""
    screen.xdo("mousemove", 950, 400)
    for _ in range(20):
        screen.xdo("click", 5)
    time.sleep(0.6)


def tap_line(screen, words, secs=20):
    """Clicks the line that shows `words`: a tab of Preferences, say."""
    end = time.time() + secs
    while time.time() < end:
        hits = found(screen, words, "Cardinal Contact", label=True)
        if hits:
            time.sleep(0.5)
            again = found(screen, words, "Cardinal Contact", label=True)
            if again and (again[0]["x"], again[0]["y"]) == (hits[0]["x"], hits[0]["y"]):
                screen.click((int(hits[0]["x"]), int(hits[0]["y"])))
                return
        time.sleep(0.2)
    screen.shot(f"stopped-{screen.display[1:]}.png")
    raise SystemExit(f"no line shows {words!r} on {screen.display}")


def typed(screen, field, window, text):
    """Types `text` in the field shown with `field`, in place of what is there."""
    tap(screen, field, window)
    screen.xdo("key", "ctrl+a")
    screen.xdo("type", "--delay", "6", text)
    time.sleep(0.3)


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    root = tempfile.mkdtemp(prefix="ch", dir=scene.TMP)
    everyone, screens = [], []
    try:
        (daniel, grandma), _ = people(root, "Daniel", "Grandma")
        everyone = [daniel, grandma]
        daniel.ask({"cmd": "conditions", "plugged_in": True, "metered": False})
        daniel.cli("host", "--address", f"127.0.0.1:{daniel.port}")
        # Grandma's, on battery, helps nobody: it can host nobody.
        grandma.ask({"cmd": "conditions", "plugged_in": False, "metered": False})
        # Den: his second device, plugged in, and a host to nobody.
        den = scene.Person(root, "Den")
        everyone.append(den)
        pair(daniel, den, "Den")
        until_true(lambda: den.ask({"cmd": "status"}).get("mounted"), 90)
        den.ask({"cmd": "conditions", "plugged_in": True, "metered": False})
        meet(daniel, grandma)
        her = next(c["name"] for c in daniel.ask({"cmd": "contacts"})["contacts"])
        him = next(c["name"] for c in grandma.ask({"cmd": "contacts"})["contacts"])
        until_true(lambda: len(daniel.ask({"cmd": "hosting"})["devices"] or []) == 2, 60)
        devices = daniel.ask({"cmd": "hosting"})["devices"] or []
        by_name = {dv["name"]: dv for dv in devices}
        can = [dv["name"] for dv in devices]
        first = next((n for n in can if n != "Den"), None)
        check(f"Daniel's service says both his devices can host ({can})", len(can) == 2 and "Den" in can)
        check("his first from outside, with a mailbox, introductions and relay",
              first is not None and by_name[first]["outside"]
              and by_name[first]["services"] == ["mailbox", "rendezvous", "relay"])
        check("Den only through its own sessions, with introductions and relay",
              "Den" in by_name and not by_name["Den"]["outside"]
              and by_name["Den"]["services"] == ["rendezvous", "relay"])
        why_not = grandma.ask({"cmd": "hosting"})["why_not"]
        check("Grandma's says why hers cannot",
              bool(why_not) and not grandma.ask({"cmd": "hosting"})["devices"])

        said = Path(root) / "daniel-said.txt"
        os.environ["CARDINAL_UI_SAID"] = str(said)
        d = window(DISPLAYS[0], daniel, root, f"about:{her}")
        os.environ.pop("CARDINAL_UI_SAID")
        g = window(DISPLAYS[1], grandma, root, f"about:{him}")
        screens = [d, g]

        # Grandma cannot host: the button is greyed, and the page says why.
        offer_his = f"Offer to keep {him}'s messages…"
        check(f"Grandma's Details for {him} show {offer_his} greyed",
              until_true(lambda: found(g, offer_his, "Cardinal Contact", sensitive=False), 20))
        check("and not one she can click", not found(g, offer_his, "Cardinal Contact"))
        check("with the service's why_not under it", until_true(lambda: why_not in lines(g, "Cardinal Contact"), 10))
        time.sleep(1)
        g.shot("hosting-1-grandma-cannot.png")
        # Whether he can be reached is one level down, in Connection.
        tap(g, "Connection", "Cardinal Contact")
        check("Details › Connection says plainly whether he can be reached now",
              until_true(lambda: any(l.startswith(REACH) for l in lines(g, "Cardinal Contact")), 15))

        # Daniel offers, choosing among his devices that can host.
        offer_hers = f"Offer to keep {her}'s messages…"
        until_true(lambda: found(d, offer_hers, "Cardinal Contact"), 20)
        tap(d, offer_hers, "Cardinal Contact")
        title = f"Offer to keep {her}'s messages"
        check("Offer to keep Grandma's messages… opens the offer, with both his devices that can host",
              until_true(lambda: all(found(d, n, title) for n in can), 10))
        shown = lines(d, title)
        check("his first says it is reached from outside and gives a mailbox, introductions and relay",
              OUTSIDE in shown)
        check("Den says it is reached only through its own sessions, and gives introductions and relay",
              SESSIONS in shown)
        check("each says what it sees, in the service's words",
              by_name["Den"]["sees"] in shown and by_name[first]["sees"] in shown)
        check("before offering, it says her network will learn where they are: her trusted "
              "contacts, and the people in spaces where she says yes (D328)",
              f"{her}'s network will learn where these devices are: {her}'s trusted contacts, and "
              f"the people in any group or space where {her} says yes to it." in shown
              or print("  ", shown))
        typed(d, "Waiting messages, at most", title, "100")
        time.sleep(0.6)
        d.shot("hosting-2-daniel-offer.png")
        tap(d, "Offer", title)
        check("Offer offers to host her, on both devices, with the quota given",
              until_true(lambda: [(sorted(h["devices"]), h["envelopes"], h["accepted"])
                                  for h in hostings(daniel, True)] == [(sorted(can), 100, False)], 20))
        told = hostings(daniel, True)[0]["sees"]
        check("and Daniel is told what she is told his devices see",
              until_true(lambda: said.exists() and f"{her} is told: {told}" in said.read_text(), 10))
        check("Grandma's service hears of the offer",
              until_true(lambda: [h["accepted"] for h in hostings(grandma, False)] == [False], 30))

        # Grandma sees what his devices see, and accepts in her window.
        sees = hostings(grandma, False)[0]["sees"]
        check("Grandma's window shows what the host's devices see",
              until_true(lambda: sees in lines(g, "Cardinal Contact"), 20))
        check("and that Daniel offers", until_true(
            lambda: any(l.startswith(f"{him} offers to keep your messages") for l in lines(g, "Cardinal Contact")), 10))
        time.sleep(1)
        g.shot("hosting-3-grandma-offered.png")
        tap(g, "Accept", "Cardinal Contact")
        check("Accept in her window: Daniel hosts her",
              until_true(lambda: [h["accepted"] for h in hostings(daniel, True)] == [True], 30))
        check("and her Details say so",
              until_true(lambda: f"{him} keeps your messages while you're offline." in lines(g, "Cardinal Contact"), 20))

        # Daniel's list, in Preferences › Helping others, and a new quota there.
        tap(d, "Menu", "Cardinal Contact")
        check("the main menu offers Preferences",
              until_true(lambda: found(d, "Preferences", "Cardinal Contact"), 5))
        d.xdo("key", "Escape")
        time.sleep(0.4)
        d.xdo("key", "ctrl+comma")
        time.sleep(1.2)
        tap(d, "Helping others", "Cardinal Contact")
        def hosts_line_shown():
            return next((l for l in lines(d, "Cardinal Contact") if l.startswith(f"You keep {her}'s messages on ")
                         and all(n in l for n in can)), None)
        check("Preferences lists whose messages Daniel keeps, on both devices", until_true(hosts_line_shown, 20))
        check("with each device serving her, and what it gives",
              f"{first}: reachable from outside; gives a mailbox, introductions and relay." in lines(d, "Cardinal Contact")
              and "Den: only through its own sessions; gives introductions and relay." in lines(d, "Cardinal Contact"))
        check("with the quota", "Up to 100 waiting messages, and 50 MB passed on a day." in lines(d, "Cardinal Contact"))
        check("and what waits for her there",
              any(l.endswith(f"for {her} on this device.") for l in lines(d, "Cardinal Contact")))
        tap(d, "Change…", "Cardinal Contact")
        time.sleep(1)
        d.shot("hosting-4-daniel-change.png")
        check("Change… shows the devices already hosting her, kept",
              until_true(lambda: all(found(d, n, title, sensitive=False) for n in can), 10))
        typed(d, "Waiting messages, at most", title, "300")
        tap(d, "Save", title)
        check("Save gives her the new quota",
              until_true(lambda: [h["envelopes"] for h in hostings(daniel, True)] == [300], 20))
        check("and the list shows it",
              until_true(lambda: "Up to 300 waiting messages, and 50 MB passed on a day."
                         in lines(d, "Cardinal Contact"), 20))
        time.sleep(1)
        d.shot("hosting-5-daniel-list.png")

        # Grandma ends it, from her page.
        panel_end(g)
        tap(g, "End hosting", "Cardinal Contact")
        ask = f"Stop {him} keeping your messages?"
        until_true(lambda: ask in lines(g, "Cardinal Contact"), 10)
        g.shot("hosting-6-grandma-end.png")
        tap(g, "End hosting", "Cardinal Contact", nth=-1)
        check("End on Grandma's side ends it for both",
              until_true(lambda: not hostings(daniel) and not hostings(grandma), 30))
        check("and his list says he hosts nobody",
              until_true(lambda: "You keep nobody's messages, and nobody keeps yours." in lines(d, "Cardinal Contact"), 20))

        # Again, and Daniel ends it from his list.
        daniel.ask({"cmd": "host-offer", "who": her})
        until_true(lambda: hostings(grandma, False), 30)
        grandma.ask({"cmd": "host-accept", "who": him})
        until_true(lambda: [h["accepted"] for h in hostings(daniel, True)] == [True], 30)
        check("offered and accepted again, through the services",
              until_true(lambda: (hosts_line_shown() or "").startswith(f"You keep {her}'s messages on "), 20))
        tap(d, "End hosting", "Cardinal Contact")
        ask = f"Stop keeping {her}'s messages?"
        until_true(lambda: ask in lines(d, "Cardinal Contact"), 10)
        tap(d, "End hosting", "Cardinal Contact", nth=-1)
        check("End on Daniel's side ends it for both",
              until_true(lambda: not hostings(daniel) and not hostings(grandma), 30))

        # Once more, on Den alone, and Grandma declines.
        offered = daniel.ask({"cmd": "host-offer", "who": her, "devices": ["Den"]})
        check("on Den alone the offer gives no mailbox",
              [o["services"] for o in offered["on"] or []] == [["rendezvous", "relay"]])
        until_true(lambda: hostings(grandma, False), 30)
        no_mail = hostings(grandma, False)[0]["sees"]
        check("and Grandma's service says his devices keep no mail for her",
              "keep no mail for you" in no_mail and no_mail == offered["sees"])
        check("her window says so", until_true(lambda: no_mail in lines(g, "Cardinal Contact"), 20))
        time.sleep(1)
        g.shot("hosting-7-grandma-den-only.png")
        tap(g, "Decline", "Cardinal Contact")
        check("Decline in her window ends the offer",
              until_true(lambda: not hostings(daniel) and not hostings(grandma), 30))
        time.sleep(1.5)
        g.shot("hosting-8-grandma-declined.png")
        d.shot("hosting-9-daniel-none.png")

        # D328: Daniel keeps her messages again, on his first device. Once
        # she has an always-on device of her own, a group he makes asks her
        # whether to share it, and says whose device a yes names too.
        daniel.ask({"cmd": "host-offer", "who": her, "devices": [first]})
        until_true(lambda: hostings(grandma, False), 30)
        grandma.ask({"cmd": "host-accept", "who": him})
        check("offered on his first alone, and accepted, through the services",
              until_true(lambda: [h["accepted"] for h in hostings(daniel, True)] == [True], 30))
        grandma.ask({"cmd": "conditions", "plugged_in": True, "metered": False})
        grandma.cli("host", "--address", f"127.0.0.1:{grandma.port}")
        daniel.ask({"cmd": "group-create", "name": "Porch", "people": [her]})
        names = (f"Sharing also names {him}'s device that keeps your messages: the people in Porch "
                 "will see where it is.")
        check("Grandma, asked whether to share her always-on device with Porch, is told that a yes "
              f"names {him}'s device too",
              until_true(lambda: any(names in l for l in lines(g, "Cardinal Contact")), 90)
              or print("  ", lines(g, "Cardinal Contact")))
        time.sleep(1)
        g.shot("hosting-10-grandma-names-his.png")
    except SystemExit as stopped:
        check(f"stopped: {stopped.code}", False)
    except Exception:
        traceback.print_exc()
        check("stopped by an error", False)
    finally:
        finish(screens, everyone)


if __name__ == "__main__":
    main()
