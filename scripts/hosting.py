#!/usr/bin/env python3
"""Hosting a trusted contact in the window (D87), by real clicks.

Daniel's one device can be reached from outside (`cardinal host`); Grandma's
cannot. On Grandma's page for Daniel, Host Daniel… is greyed, with why in
the service's words. On Daniel's page for Grandma, Host Grandma… opens the
offer: his device that can host, ticked, the quota, and that her trusted
contacts will learn where it is; he gives 100 envelopes and offers. Her
window shows the offer with what his devices see, and she accepts there. In
Settings his Hosting list says whom he hosts, on what and the quota; he
changes the quota there (Change…, 300). Grandma ends it from her page; he
offers again and she accepts through the service, and he ends it from his
list; he offers once more, and she declines in her window. Each step is
judged by what the services hold, with screenshots. The page's reach line
(D86) is checked to say something plain. Same isolation as scene.py.

    scripts/hosting.py [shots-directory]

HOST_DISPLAYS names the two displays (default :171,:172).
"""
import os
import sys
import tempfile
import time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
out_arg = sys.argv[1] if len(sys.argv) > 1 else None
sys.argv = sys.argv[:1]
import scene
import call
from call import check
from guardians import finish, found, lines, meet, people, tap, until_true, window

OUT = Path(out_arg or scene.HERE / "shots")
call.OUT = OUT
DISPLAYS = os.environ.get("HOST_DISPLAYS", ":171,:172").split(",")
MENU = (970, 27)
MENU_SETTINGS = (900, 78)
REACH = ("Reachable now", "Looking for them now", "Last seen", "Not reachable now", "Not reached yet")


def hostings(p, mine=None):
    """`p`'s hostings that stand, those it gives with `mine`."""
    hs = p.ask({"cmd": "hosting"})["hosting"] or []
    return [h for h in hs if not h["ended"] and (mine is None or h["mine"] == mine)]


def panel_end(screen):
    """Scrolls the panel about the person to its end, where Hosting is."""
    screen.xdo("mousemove", 950, 400)
    for _ in range(20):
        screen.xdo("click", 5)
    time.sleep(0.6)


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
        meet(daniel, grandma)
        her = next(c["name"] for c in daniel.ask({"cmd": "contacts"})["contacts"])
        him = next(c["name"] for c in grandma.ask({"cmd": "contacts"})["contacts"])
        until_true(lambda: daniel.ask({"cmd": "hosting"})["can"], 30)
        can = daniel.ask({"cmd": "hosting"})["can"]
        check(f"Daniel's service says his device can host ({can})", len(can) == 1)
        why_not = grandma.ask({"cmd": "hosting"})["why_not"]
        check("Grandma's says why hers cannot", bool(why_not) and not grandma.ask({"cmd": "hosting"})["can"])

        d = window(DISPLAYS[0], daniel, root, f"about:{her}")
        g = window(DISPLAYS[1], grandma, root, f"about:{him}")
        screens = [d, g]

        # Grandma cannot host: the button is greyed, and the page says why.
        check(f"Grandma's page for {him} shows Host {him}… greyed",
              until_true(lambda: found(g, f"Host {him}…", "Cardinal", sensitive=False), 20))
        check("and not one she can click", not found(g, f"Host {him}…", "Cardinal"))
        check("with the service's why_not under it", until_true(lambda: why_not in lines(g, "Cardinal"), 10))
        check("and the page says plainly whether he can be reached now",
              until_true(lambda: any(l.startswith(REACH) for l in lines(g, "Cardinal")), 15))
        time.sleep(1)
        g.shot("hosting-1-grandma-cannot.png")

        # Daniel offers, choosing among his devices that can host.
        until_true(lambda: found(d, f"Host {her}…", "Cardinal"), 20)
        panel_end(d)
        tap(d, f"Host {her}…", "Cardinal")
        title = f"Host {her}"
        check("Host Grandma… opens the offer, with his device that can host as a choice",
              until_true(lambda: found(d, can[0], title), 10))
        check("before offering, it says her trusted contacts will learn where they are",
              f"{her}'s trusted contacts will learn where these devices are." in lines(d, title))
        typed(d, "Envelopes waiting, at most", title, "100")
        time.sleep(0.6)
        d.shot("hosting-2-daniel-offer.png")
        tap(d, "Offer", title)
        check("Offer offers to host her, on the device chosen, with the quota given",
              until_true(lambda: [(h["devices"], h["envelopes"], h["accepted"]) for h in hostings(daniel, True)]
                         == [(can, 100, False)], 20))
        check("Grandma's service hears of the offer",
              until_true(lambda: [h["accepted"] for h in hostings(grandma, False)] == [False], 30))

        # Grandma sees what his devices see, and accepts in her window.
        sees = hostings(grandma, False)[0]["sees"]
        check("Grandma's window shows what the host's devices see",
              until_true(lambda: sees in lines(g, "Cardinal"), 20))
        check("and that Daniel offers", until_true(
            lambda: any(l.startswith(f"{him} offers to host you") for l in lines(g, "Cardinal")), 10))
        time.sleep(1)
        g.shot("hosting-3-grandma-offered.png")
        tap(g, "Accept", "Cardinal")
        check("Accept in her window: Daniel hosts her",
              until_true(lambda: [h["accepted"] for h in hostings(daniel, True)] == [True], 30))
        check("and her page says so", until_true(lambda: f"{him} hosts you." in lines(g, "Cardinal"), 20))

        # Daniel's Hosting list, in Settings, and a new quota there.
        d.click(MENU)
        time.sleep(0.8)
        d.click(MENU_SETTINGS)
        hosts_line = f"You host {her} on {can[0]}."
        check("Settings lists whom Daniel hosts, on which device",
              until_true(lambda: hosts_line in lines(d, "Cardinal"), 20))
        check("with the quota", "Up to 100 envelopes waiting, and 50 MB relayed a day." in lines(d, "Cardinal"))
        check("and what waits for her there",
              any(l.endswith(f"for {her} on this device.") for l in lines(d, "Cardinal")))
        tap(d, "Change…", "Cardinal")
        time.sleep(1)
        d.shot("hosting-4-daniel-change.png")
        check("Change… shows the device already hosting her, kept",
              until_true(lambda: found(d, can[0], title, sensitive=False), 10))
        typed(d, "Envelopes waiting, at most", title, "300")
        tap(d, "Save", title)
        check("Save gives her the new quota",
              until_true(lambda: [h["envelopes"] for h in hostings(daniel, True)] == [300], 20))
        check("and the list shows it",
              until_true(lambda: "Up to 300 envelopes waiting, and 50 MB relayed a day."
                         in lines(d, "Cardinal"), 20))
        time.sleep(1)
        d.shot("hosting-5-daniel-list.png")

        # Grandma ends it, from her page.
        panel_end(g)
        tap(g, "End", "Cardinal")
        ask = f"Stop being hosted by {him}?"
        until_true(lambda: found(g, "End", ask), 10)
        g.shot("hosting-6-grandma-end.png")
        tap(g, "End", ask)
        check("End on Grandma's side ends it for both",
              until_true(lambda: not hostings(daniel) and not hostings(grandma), 30))
        check("and his list says he hosts nobody",
              until_true(lambda: "You host nobody, and nobody hosts you." in lines(d, "Cardinal"), 20))

        # Again, and Daniel ends it from his list.
        daniel.ask({"cmd": "host-offer", "who": her})
        until_true(lambda: hostings(grandma, False), 30)
        grandma.ask({"cmd": "host-accept", "who": him})
        until_true(lambda: [h["accepted"] for h in hostings(daniel, True)] == [True], 30)
        check("offered and accepted again, through the services",
              until_true(lambda: hosts_line in lines(d, "Cardinal"), 20))
        tap(d, "End", "Cardinal")
        ask = f"Stop hosting {her}?"
        until_true(lambda: found(d, "End", ask), 10)
        tap(d, "End", ask)
        check("End on Daniel's side ends it for both",
              until_true(lambda: not hostings(daniel) and not hostings(grandma), 30))

        # Once more, and Grandma declines.
        daniel.ask({"cmd": "host-offer", "who": her})
        until_true(lambda: hostings(grandma, False), 30)
        until_true(lambda: sees in lines(g, "Cardinal"), 20)
        time.sleep(1)
        tap(g, "Decline", "Cardinal")
        check("Decline in her window ends the offer",
              until_true(lambda: not hostings(daniel) and not hostings(grandma), 30))
        time.sleep(1.5)
        g.shot("hosting-7-grandma-declined.png")
        d.shot("hosting-8-daniel-none.png")
    except SystemExit as stopped:
        check(f"stopped: {stopped.code}", False)
    finally:
        finish(screens, everyone)


if __name__ == "__main__":
    main()
