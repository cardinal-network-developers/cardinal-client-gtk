#!/usr/bin/env python3
"""An offer to host, as a card in the conversation, by real clicks.

Daniel's device can host (plugged in, reachable from outside); Grandma has
two devices, her first and Tablet. With all three windows open on the
conversation, Daniel writes, offers to host her, and writes again: on
Grandma's first device the offer is a card between the two messages, "Daniel
offers to keep your mail on their always-on devices.", with Accept, Decline
and More info, and a notification says "Daniel offers to keep your mail".
More info shows the devices, what they give and what they see. Daniel's
window reads "You offered to keep Grandma's mail". She accepts on the card:
it reads "Daniel keeps your mail", with no buttons, on her first device and
on Tablet, which saw the offer only through her relationship space; his
reads "Grandma accepted". He ends it: "Hosting ended" on all three. He offers
again, and she declines on the card: "You declined Daniel's offer" on hers,
"Grandma declined" on his. Judged by what the services hold and what the
windows say, with screenshots. Same isolation as scene.py.

    scripts/host_card.py [shots-directory]

CARD_DISPLAYS names the three displays (default :171,:172,:173).
"""
import os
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
from hosting import hostings, pair
import notify

OUT = Path(out_arg or scene.HERE / "shots")
call.OUT = OUT
DISPLAYS = os.environ.get("CARD_DISPLAYS", ":171,:172,:173").split(",")


def label_y(screen, words):
    hits = found(screen, words, "Cardinal", label=True)
    return hits[0]["y"] if hits else None


def tap_under(screen, line, words, secs=20):
    """Clicks the button showing `words` just under the line `line`: the
    card's own, not another with the same words elsewhere. Clicked once two
    reports, apart, agree on where it is."""
    end = time.time() + secs
    last = None
    while time.time() < end:
        ly = label_y(screen, line)
        hits = [p for p in found(screen, words, "Cardinal")
                if ly is not None and 0 < p["y"] - ly < 90]
        if hits:
            at = (int(hits[0]["x"]), int(hits[0]["y"]))
            if at == last:
                screen.click(at)
                return
            last = at
            time.sleep(0.5)
            continue
        last = None
        time.sleep(0.2)
    screen.shot(f"stopped-{screen.display[1:]}.png")
    raise SystemExit(f"nothing shows {words!r} under {line!r} on {screen.display}")


def under(screen, line, words):
    """What shows `words` just under the line `line`, sensitive or not."""
    ly = label_y(screen, line)
    return [p for p in found(screen, words, "Cardinal", sensitive=None)
            if ly is not None and 0 < p["y"] - ly < 90]


def name_of(p, other):
    for c in p.ask({"cmd": "contacts"})["contacts"]:
        if c["name"].lower() == other.lower():
            return c["name"]
    return None


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    root = tempfile.mkdtemp(prefix="hc", dir=scene.TMP)
    everyone, screens, server = [], [], None
    try:
        server = notify.Server(root)
        (daniel, grandma), _ = people(root, "Daniel", "Grandma")
        everyone = [daniel, grandma]
        daniel.ask({"cmd": "conditions", "plugged_in": True, "metered": False})
        daniel.cli("host", "--address", f"127.0.0.1:{daniel.port}")
        grandma.ask({"cmd": "conditions", "plugged_in": False, "metered": False})
        tablet = scene.Person(root, "Tablet")
        everyone.append(tablet)
        pair(grandma, tablet, "Tablet")
        until_true(lambda: tablet.ask({"cmd": "status"}).get("mounted"), 90)
        tablet.ask({"cmd": "conditions", "plugged_in": False, "metered": False})
        meet(daniel, grandma)
        her = next(c["name"] for c in daniel.ask({"cmd": "contacts"})["contacts"])
        him = next(c["name"] for c in grandma.ask({"cmd": "contacts"})["contacts"])
        check("Tablet knows Daniel too, through Grandma's account",
              until_true(lambda: name_of(tablet, him), 60))
        him_t = name_of(tablet, him) or him
        check("Daniel's service says his device can host",
              until_true(lambda: len(daniel.ask({"cmd": "hosting"})["devices"] or []) == 1, 60))

        d = window(DISPLAYS[0], daniel, root, f"person:{her}")
        # Hers is the one window that owns the app's name on the bus, as on
        # a desktop, so that its notifications are its own.
        os.environ["CARDINAL_UI_UNIQUE"] = "1"
        g = window(DISPLAYS[1], grandma, root, f"person:{him}")
        os.environ.pop("CARDINAL_UI_UNIQUE")
        t = window(DISPLAYS[2], tablet, root, f"person:{him_t}")
        screens = [d, g, t]

        before, after = "Mum, I can keep your mail for you.", "It is on the box in the hall."
        daniel.cli("say", her, before)
        check("Grandma's window shows his first message",
              until_true(lambda: before in lines(g, "Cardinal"), 30))
        mark = server.mark()
        offered = daniel.ask({"cmd": "host-offer", "who": her})
        check("Daniel offers to host her, on his device with a mailbox",
              any("mailbox" in o["services"] for o in offered.get("on") or []))
        offer_line = f"{him} offers to keep your mail on their always-on devices."
        check("Grandma's window shows the offer as a card",
              until_true(lambda: offer_line in lines(g, "Cardinal"), 30))
        for b in ("Accept", "Decline", "More info"):
            check(f"with {b} on it", until_true(lambda: under(g, offer_line, b), 10))
        check("and a notification says so",
              until_true(lambda: any(n["summary"] == f"{him} offers to keep your mail"
                                     for n in server.notes(mark)), 20))
        mine_line = f"You offered to keep {her}'s mail"
        check("Daniel's window reads that he offered",
              until_true(lambda: mine_line in lines(d, "Cardinal"), 30))
        check("with no Accept on his", not under(d, mine_line, "Accept"))
        check("Tablet shows the offer too, from her relationship space",
              until_true(lambda: f"{him_t} offers to keep your mail on their always-on devices."
                         in lines(t, "Cardinal"), 60))
        time.sleep(1.5)
        daniel.cli("say", her, after)
        check("his next message comes", until_true(lambda: after in lines(g, "Cardinal"), 30))
        time.sleep(1)
        yb, yc, ya = label_y(g, before), label_y(g, offer_line), label_y(g, after)
        check(f"the card is between the two messages, in time order ({yb} < {yc} < {ya})",
              None not in (yb, yc, ya) and yb < yc < ya)
        g.shot("card-1-grandma-offered.png")
        d.shot("card-2-daniel-offered.png")
        t.shot("card-3-tablet-offered.png")

        # More info: today's detail.
        tap_under(g, offer_line, "More info")
        title = f"Hosting with {him}"
        check("More info opens the detail", until_true(lambda: found(g, "Close", title), 10))
        shown = lines(g, title)
        sees = hostings(grandma, False)[0]["sees"]
        check("with what his devices see, in the service's words", sees in shown)
        check("and the device serving her, with what it gives",
              any(": reachable from outside; gives a mailbox" in l for l in shown))
        time.sleep(0.6)
        g.shot("card-4-grandma-more-info.png")
        tap(g, "Close", title)
        until_true(lambda: not found(g, "Close", title), 10)

        # Accept on the card.
        tap_under(g, offer_line, "Accept")
        check("Accept on the card: Daniel hosts her",
              until_true(lambda: [h["accepted"] for h in hostings(daniel, True)] == [True], 30))
        kept = f"{him} keeps your mail"
        check("her card reads that he keeps her mail",
              until_true(lambda: kept in lines(g, "Cardinal"), 20))
        check("with no Accept or Decline left",
              not under(g, kept, "Accept") and not under(g, kept, "Decline"))
        check("and More info still there", bool(under(g, kept, "More info")))
        check("Tablet, her second device, shows it accepted",
              until_true(lambda: f"{him_t} keeps your mail" in lines(t, "Cardinal"), 60))
        check("with no buttons to answer",
              not under(t, f"{him_t} keeps your mail", "Accept"))
        check("Daniel's card reads that she accepted",
              until_true(lambda: f"{her} accepted" in lines(d, "Cardinal"), 30))
        time.sleep(1)
        g.shot("card-5-grandma-accepted.png")
        t.shot("card-6-tablet-accepted.png")
        d.shot("card-7-daniel-accepted.png")

        # He ends it.
        daniel.ask({"cmd": "host-end", "who": her})
        check("ended through his service",
              until_true(lambda: not hostings(daniel) and not hostings(grandma), 30))
        for s, who in ((g, "Grandma"), (t, "Tablet"), (d, "Daniel")):
            check(f"{who}'s card reads Hosting ended",
                  until_true(lambda: "Hosting ended" in lines(s, "Cardinal"), 60))
        time.sleep(1)
        g.shot("card-8-grandma-ended.png")

        # Again, and she declines on the card.
        daniel.ask({"cmd": "host-offer", "who": her})
        check("a new offer is a card of its own",
              until_true(lambda: offer_line in lines(g, "Cardinal") and under(g, offer_line, "Decline"), 30))
        tap_under(g, offer_line, "Decline")
        check("Decline on the card ends the offer",
              until_true(lambda: not hostings(daniel) and not hostings(grandma), 30))
        check("her card reads that she declined",
              until_true(lambda: f"You declined {him}'s offer" in lines(g, "Cardinal"), 20))
        check("his reads that she declined",
              until_true(lambda: f"{her} declined" in lines(d, "Cardinal"), 30))
        check("the earlier card still reads Hosting ended", "Hosting ended" in lines(g, "Cardinal"))
        # After the note at the bottom has gone.
        time.sleep(5)
        g.shot("card-9-grandma-declined.png")
        d.shot("card-10-daniel-declined.png")
        t.shot("card-11-tablet-after.png")
    except SystemExit as stopped:
        check(f"stopped: {stopped.code}", False)
    except Exception:
        traceback.print_exc()
        check("stopped by an error", False)
    finally:
        if server:
            server.stop()
        finish(screens, everyone)


if __name__ == "__main__":
    main()
