#!/usr/bin/env python3
"""An offer to host, as a card in the conversation, by real clicks.

Daniel's device can host (plugged in, reachable from outside); Grandma has
two devices, her first and Tablet. With all three windows open on the
conversation, Daniel writes, offers to host her, and writes again: on
Grandma's first device the offer is a card between the two messages,
"Daniel offers to keep your messages while you're offline.", with Accept,
Decline and More info, and a notification says so. It is nowhere else: not
above the chats, where Daniel's row says "Offers to keep your messages".
More info says in plain words what it gives and what his devices see,
with the service's own words under Technical details. Daniel's
window reads "You offered to keep Grandma's messages · Waiting". She
accepts on the card: it becomes one line, "✓ Daniel keeps your messages ·
<time>", which opens More info, on her first device and on Tablet, which saw
the offer only through her relationship space; his reads "Grandma accepted
· <time>". He ends it: "Daniel no longer keeps your messages" on hers. He
offers again, and only the new card is live; she declines it: "You
declined Daniel's offer" on hers, "Grandma declined" on his (design
language §2). Judged by what the services hold and what the windows say,
with screenshots. Same isolation as scene.py.

    scripts/host_card.py [shots-directory]

CARD_DISPLAYS names the three displays (default :171,:172,:173).
"""
import json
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

# This drive says each device's conditions itself (`conditions`, on a
# connection held open: scene.py); a window says nothing of them, since a
# window's word replaces the drive's (D291).
os.environ.setdefault("CARDINAL_UI_METERED", "none")

OUT = Path(out_arg or scene.HERE / "shots")
call.OUT = OUT
DISPLAYS = os.environ.get("CARD_DISPLAYS", ":171,:172,:173").split(",")


def on_screen(screen):
    """Every line and button the main window shows, top first."""
    try:
        listed = json.loads(screen.places.read_text())
    except (OSError, ValueError):
        return []
    return [p for p in listed if p["window"] == "Cardinal Contact"]


def shows(screen, start):
    """Whether a line or button starts with `start`: a system line ends
    with its time."""
    return any(p["words"].startswith(start) for p in on_screen(screen))


def label_y(screen, words):
    hits = [p for p in on_screen(screen) if p["words"].startswith(words)]
    return hits[0]["y"] if hits else None


def tap_under(screen, line, words, secs=20):
    """Clicks the button showing `words` just under the line `line`: the
    card's own, not another with the same words elsewhere. Clicked once two
    reports, apart, agree on where it is."""
    end = time.time() + secs
    last = None
    while time.time() < end:
        ly = label_y(screen, line)
        hits = [p for p in found(screen, words, "Cardinal Contact")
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
    return [p for p in found(screen, words, "Cardinal Contact", sensitive=None)
            if ly is not None and 0 < p["y"] - ly < 90]


def close_more_info(screen, title):
    """Clicks More info's own Close, in its header bar beside its title:
    not the window's, at the top. The dialog slides in: it is clicked once
    it has settled."""
    time.sleep(1.2)
    end = time.time() + 10
    while time.time() < end:
        ty = label_y(screen, title)
        hits = sorted(found(screen, "Close", "Cardinal Contact"), key=lambda p: abs(p["y"] - (ty or 0)))
        # The window's own Close is at the top; the dialog's beside its title.
        hits = [p for p in hits if ty is not None and abs(p["y"] - ty) < 30]
        if hits:
            time.sleep(0.5)
            screen.click((int(hits[0]["x"]), int(hits[0]["y"])))
            return
        time.sleep(0.3)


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
              until_true(lambda: before in lines(g, "Cardinal Contact"), 30))
        mark = server.mark()
        offered = daniel.ask({"cmd": "host-offer", "who": her})
        check("Daniel offers to host her, on his device with a mailbox",
              any("mailbox" in o["services"] for o in offered.get("on") or []))
        offer_line = f"{him} offers to keep your messages while you're offline."
        check("Grandma's window shows the offer as a card",
              until_true(lambda: offer_line in lines(g, "Cardinal Contact"), 30))
        for b in ("Accept", "Decline", "More info"):
            check(f"with {b} on it", until_true(lambda: under(g, offer_line, b), 10))
        check("and a notification says so",
              until_true(lambda: any(n["summary"] == f"{him} offers to keep your messages"
                                     for n in server.notes(mark)), 20))
        check("the offer is not copied above the chats",
              not any("offers to keep your messages while" in p["words"] and p["x"] < 330
                      for p in on_screen(g)))
        check("Daniel's row in Chats says he offers, as its preview",
              until_true(lambda: shows(g, "Offers to keep your messages"), 10))
        mine_line = f"You offered to keep {her}'s messages · Waiting"
        check("Daniel's window reads that he offered, waiting",
              until_true(lambda: shows(d, mine_line), 30))
        check("with no Accept on his", not under(d, mine_line, "Accept"))
        check("Tablet shows the offer too, from her relationship space",
              until_true(lambda: f"{him_t} offers to keep your messages while you're offline."
                         in lines(t, "Cardinal Contact"), 60))
        time.sleep(1.5)
        daniel.cli("say", her, after)
        check("his next message comes", until_true(lambda: after in lines(g, "Cardinal Contact"), 30))
        time.sleep(1)
        yb, yc, ya = label_y(g, before), label_y(g, offer_line), label_y(g, after)
        check(f"the card is between the two messages, in time order ({yb} < {yc} < {ya})",
              None not in (yb, yc, ya) and yb < yc < ya)
        g.shot("card-1-grandma-offered.png")
        d.shot("card-2-daniel-offered.png")
        t.shot("card-3-tablet-offered.png")

        # More info: a dialog with a header bar, in plain words; the
        # service's own under Technical details.
        tap_under(g, offer_line, "More info")
        title = f"Keeping messages with {him}"
        opened = lambda: title in lines(g, "Cardinal Contact")
        check("More info opens the detail", until_true(opened, 10))
        shown = lines(g, "Cardinal Contact")
        gives = f"Messages sent to you while your devices are off wait on {him}'s devices until you're back."
        check("it says what it gives, in a plain sentence", gives in shown)
        check("and names no device by its id",
              not any(len(l.split(":")[0]) >= 8 and all(c in "0123456789abcdef" for c in l.split(":")[0])
                      for l in shown))
        sees = hostings(grandma, False)[0]["sees"]
        check("the service's words are folded away", sees not in shown)
        time.sleep(0.6)
        g.shot("card-4-grandma-more-info.png")
        tap(g, "Technical details", "Cardinal Contact")
        check("Technical details: what his devices see, in the service's words",
              until_true(lambda: sees in lines(g, "Cardinal Contact"), 10))
        check("and the device serving her, with what it gives",
              any(": reachable from outside; gives a mailbox" in l for l in lines(g, "Cardinal Contact")))
        close_more_info(g, title)
        check("its header bar's Close closes it", until_true(lambda: not opened(), 10))

        # Accept on the card.
        tap_under(g, offer_line, "Accept")
        check("Accept on the card: Daniel hosts her",
              until_true(lambda: [h["accepted"] for h in hostings(daniel, True)] == [True], 30))
        kept = f"✓ {him} keeps your messages · "
        check("her card becomes one line, with its time, that he keeps her messages",
              until_true(lambda: shows(g, kept), 20))
        check("with no Accept or Decline left",
              not under(g, kept, "Accept") and not under(g, kept, "Decline"))
        line = next(p["words"] for p in on_screen(g) if p["words"].startswith(kept))
        tap(g, line, "Cardinal Contact")
        check("the line opens More info", until_true(opened, 10))
        close_more_info(g, title)
        until_true(lambda: not opened(), 10)
        check("Tablet, her second device, shows it accepted",
              until_true(lambda: shows(t, f"✓ {him_t} keeps your messages · "), 60))
        check("with no buttons to answer",
              not under(t, f"✓ {him_t} keeps your messages", "Accept"))
        check("Daniel's card reads that she accepted",
              until_true(lambda: shows(d, f"{her} accepted · "), 30))
        time.sleep(1)
        g.shot("card-5-grandma-accepted.png")
        t.shot("card-6-tablet-accepted.png")
        d.shot("card-7-daniel-accepted.png")

        # He ends it.
        daniel.ask({"cmd": "host-end", "who": her})
        check("ended through his service",
              until_true(lambda: not hostings(daniel) and not hostings(grandma), 30))
        for s, who, says in ((g, "Grandma", f"{him} no longer keeps your messages · "),
                             (t, "Tablet", f"{him_t} no longer keeps your messages · "),
                             # He ended it: a 0.1.24 service says so (ended_by).
                             (d, "Daniel", (f"You stopped keeping {her}'s messages · ",
                                            f"You no longer keep {her}'s messages · "))):
            says = says if isinstance(says, tuple) else (says,)
            check(f"{who}'s card says it ended, with its time",
                  until_true(lambda: any(shows(s, x) for x in says), 60))
        time.sleep(1)
        g.shot("card-8-grandma-ended.png")

        # Again, and she declines on the card.
        daniel.ask({"cmd": "host-offer", "who": her})
        check("a new offer is a card of its own",
              until_true(lambda: offer_line in lines(g, "Cardinal Contact") and under(g, offer_line, "Decline"), 30))
        check("only the newest card is live: one Accept",
              len(found(g, "Accept", "Cardinal Contact")) == 1)
        g.shot("card-8b-grandma-offered-again.png")
        tap_under(g, offer_line, "Decline")
        check("Decline on the card ends the offer",
              until_true(lambda: not hostings(daniel) and not hostings(grandma), 30))
        check("her card reads that she declined",
              until_true(lambda: shows(g, f"You declined {him}'s offer · "), 20))
        check("his reads that she declined",
              until_true(lambda: shows(d, f"{her} declined · "), 30))
        check("the earlier card still says it ended",
              shows(g, f"{him} no longer keeps your messages · "))
        check("and no card is live", not found(g, "Accept", "Cardinal Contact"))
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
