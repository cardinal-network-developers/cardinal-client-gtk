#!/usr/bin/env python3
""""Is this your network?" and settings, by real clicks, judged by the service.

Ana's service is told her router is one hardware address and Cy's another
(CARDINAL2_TEST_ROUTER_MAC), so each asks; a router asked is on loopback,
where nothing answers, so no real router is ever asked. Ana says No to the
quiet notice; Cy says Yes. In Settings, opened from the menu, Ana's network
is marked hers and not again, asking routers is turned off and on for all
her devices and for this one, and read markers are turned off: Ben then
does not see that she read what he wrote, and does once they are on again;
and each click on that switch is taken while messages come in.
Bluetooth's two switches set the service's mode, off, `open` (on while
Cardinal is open) and `always`. This computer is not to use a real radio,
so the part is run only where the service says its radio cannot be used
(`available: false`), and the page is to say why in the service's words,
read off the window from the selection (python3-gi with GTK 4, as in
refused.py). Di's service has a simulated radio too old for the long
advertisements Cardinal needs (CARDINAL2_TEST_BLE_ETHER with
CARDINAL2_TEST_BLE_TOO_OLD, which reach no real radio): her page says so,
and its switch stays off. Storage (D85): Eve writes a file twice, so the
first version is history; her page says, for each space, what this device
holds of it ("Files X, history Y, log Z", read off the window as it reports
its selectable lines), and Empty now on this device empties the history,
judged by her service's `space-usage`. Same isolation as scene.py.

    scripts/settings.py [shots-directory]
"""
import json
import os
import subprocess
import sys
import tempfile
import threading
import time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
out_arg = sys.argv[1] if len(sys.argv) > 1 else None
sys.argv = sys.argv[:1]
import scene
from scene import Person, until
import call
from call import Screen, check, results
from guardians import found, lines, tap, until_true, window

OUT = Path(out_arg or scene.HERE / "shots")
call.OUT = OUT

# Where things are in a 1120x720 window with the default theme.
# Clicked by their words (CARDINAL_UI_PLACES); the rows by their titles.
NOTICE_NO = "No"
NOTICE_YES = "Yes, it's mine"
MY_NETWORK = "This is my network"
ASK_ROUTERS = "Ask routers on my networks"
THIS_DEVICE = "This device asks too"
READ_MARKERS = "Let others see when I've read their messages"
BLUETOOTH = "Bluetooth: find people nearby with no network"
BLUETOOTH_CLOSED = "Also while Cardinal Contact is closed"
CLOSE = (1092, 29)  # the header bar's close button: the window hides, and keeps running


def prefs(screen, tab):
    """Preferences (Ctrl+,), on one of its tabs."""
    # With no window manager, the keyboard goes to the window under the pointer.
    screen.xdo("mousemove", 700, 400)
    screen.xdo("key", "Escape")
    time.sleep(0.3)
    screen.xdo("key", "ctrl+comma")
    time.sleep(1.2)
    tap(screen, tab, "Cardinal Contact")
    time.sleep(0.8)


def place_of(screen, words):
    """Where `words` stand, once two reports half a second apart agree."""
    last = None
    for _ in range(40):
        hits = found(screen, words, "Cardinal Contact", True)
        at = (int(hits[0]["x"]), int(hits[0]["y"])) if hits else None
        if at and at == last:
            return at
        last = at
        time.sleep(0.5)
    raise SystemExit(f"nothing shows {words!r} on {screen.display}")


def said_line(screen, start, secs=10):
    """Where a line starting with `start` is, Bluetooth's being last on its
    page: the page is scrolled to its end first."""
    screen.xdo("mousemove", 560, 400)
    for _ in range(10):
        screen.xdo("click", 5)
    time.sleep(0.8)
    end = time.time() + secs
    while time.time() < end:
        hits = [p for p in found_all(screen) if p.get("label") and p["words"].startswith(start)]
        if hits:
            return (int(hits[0]["x"]), int(hits[0]["y"]))
        time.sleep(0.3)
    return None


def found_all(screen):
    try:
        return json.loads(screen.places.read_text())
    except (OSError, ValueError):
        return []


def person(root, name, router):
    if router:
        os.environ["CARDINAL2_TEST_ROUTER_MAC"] = router
    else:
        os.environ.pop("CARDINAL2_TEST_ROUTER_MAC", None)
    p = Person(root, name)
    os.environ.pop("CARDINAL2_TEST_ROUTER_MAC", None)
    return p


def meet(a, b):
    code = a.ask({"cmd": "invite", "address": f"127.0.0.1:{a.port}", "name": a.name})["code"]
    b.cli("accept", code, "--name", a.name)
    until(lambda: any(c["connected"] for c in a.ask({"cmd": "contacts"})["contacts"]
                      if c["name"] == b.name), f"{a.name} meets {b.name}", 30)


def network(p):
    return p.ask({"cmd": "network"})


def router(p):
    return p.ask({"cmd": "router"})


def last_state(ben, text):
    said = ben.ask({"cmd": "messages", "who": "Ana"})["messages"]
    return next((m.get("state") for m in said if m["text"] == text), None)


READ_SELECTION = """
import gi
gi.require_version("Gdk", "4.0")
gi.require_version("Gtk", "4.0")
from gi.repository import Gdk, GLib, Gtk
Gtk.init()
loop = GLib.MainLoop()
def got(clipboard, result):
    try:
        print(clipboard.read_text_finish(result) or "")
    finally:
        loop.quit()
Gdk.Display.get_default().get_primary_clipboard().read_text_async(None, got)
GLib.timeout_add_seconds(5, loop.quit)
loop.run()
"""


def said_at(screen, at):
    """What the page says there, marked and read from the selection, on one
    line; None where the selection cannot be read here."""
    screen.click(at)
    screen.xdo("key", "ctrl+a")
    time.sleep(0.4)
    env = {**os.environ, "DISPLAY": screen.display, "GDK_BACKEND": "x11"}
    env.pop("WAYLAND_DISPLAY", None)
    r = subprocess.run(["/usr/bin/python3", "-c", READ_SELECTION], env=env,
                       capture_output=True, text=True, timeout=30)
    return None if r.returncode else " ".join(r.stdout.split())


def plainly(why):
    """The service's reason as the window says it: a sentence of its own."""
    why = " ".join(why.split())
    why = why[:1].upper() + why[1:]
    return why if why.endswith(".") else why + "."


def taken(a, ana, ben, times=20):
    """Every click on a switch is taken, however often the page is drawn
    meanwhile: Ben writes all the while, and each message draws it again."""
    prefs(a, "General")
    row = place_of(a, READ_MARKERS)
    done = threading.Event()

    def write():
        n = 0
        while not done.is_set() and n < 20 * times:
            n += 1
            ben.cli("say", "Ana", f"line {n}")

    writer = threading.Thread(target=write)
    writer.start()
    lost, on = 0, True
    try:
        for _ in range(times):
            a.click(row)
            if until_true(lambda: ana.ask({"cmd": "read-markers"})["on"] is not on, 3):
                on = not on
            else:
                lost += 1
            time.sleep(0.3)
    finally:
        done.set()
        writer.join(60)
    check(f"each of {times} clicks on a switch is taken while messages come in ({lost} lost)", lost == 0)
    if not on:
        ana.ask({"cmd": "read-markers", "on": True})


def bluetooth(a, ana):
    """Bluetooth's two switches, judged by Ana's service (D74). Only where
    the service says its radio cannot be used: the switches then set the
    mode, and nothing reaches a radio."""
    bt = lambda: ana.ask({"cmd": "bluetooth"})
    b = bt()
    print("Ana's Bluetooth:", {k: b.get(k) for k in ("mode", "on", "radio", "available", "why_not")}, flush=True)
    check("Bluetooth is off until it is turned on", b.get("mode") == "off" and b.get("on") is False)
    if b.get("available") is not False:
        check("this computer's radio could be used, so Bluetooth is not turned on here", False)
        print("  the service said:", b)
        return
    check("with no radio to use, the service says why", bool(b.get("why_not")))
    prefs(a, "Network")
    a.shot("settings-8-bluetooth-off.png")
    want = "Bluetooth can't be used now. " + plainly(b["why_not"])
    at = said_line(a, "Bluetooth can't")
    said = said_at(a, at) if at else ""
    if said is None:
        print("the selection cannot be read here (python3-gi with GTK 4): the words are not checked")
    else:
        check("the page says why it cannot be used, in the service's words, while off", said == want)
        if said != want:
            print(f"  said: {said!r}\n  want: {want!r}")
    tap(a, BLUETOOTH, "Cardinal Contact")
    until(lambda: bt()["mode"] == "open", "on while open", 10)
    check("the first switch: on while Cardinal Contact is open", bt()["mode"] == "open")
    check("the window is shown, and says so on its watch", bt().get("windows", 0) >= 1)
    check("and nothing is on, with no radio to use", bt()["on"] is False)
    time.sleep(1)
    a.shot("settings-9-bluetooth-open.png")
    tap(a, BLUETOOTH_CLOSED, "Cardinal Contact")
    until(lambda: bt()["mode"] == "always", "on while closed too", 10)
    check("the second switch: also while Cardinal Contact is closed", bt()["mode"] == "always")
    time.sleep(1)
    a.shot("settings-10-bluetooth-always.png")
    at = said_line(a, "Bluetooth can't")
    said = said_at(a, at) if at else ""
    if said is not None:
        check("still saying why it cannot be used", said == want)
    tap(a, BLUETOOTH_CLOSED, "Cardinal Contact")
    until(lambda: bt()["mode"] == "open", "the second off", 10)
    check("the second off again: on while open", bt()["mode"] == "open")
    tap(a, BLUETOOTH, "Cardinal Contact")
    until(lambda: bt()["mode"] == "off", "off", 10)
    check("the first off: Bluetooth off", bt()["mode"] == "off")
    # Closed (hidden), the window no longer watches as shown.
    a.xdo("key", "Escape")
    time.sleep(0.6)
    a.click(CLOSE)
    until(lambda: bt().get("windows") == 0, "the window closed", 10)
    check("closed, the window no longer counts as open", bt().get("windows") == 0)


TOO_OLD = ("This computer's Bluetooth is too old for Cardinal Contact to find people nearby. "
           "Wi-Fi and the internet still work.")


def too_old(root):
    """Di's radio is too old: the page says so plainly, and the switch
    stays off when clicked."""
    ether = Path(root) / "ether"
    ether.mkdir()
    os.environ.update({"CARDINAL2_TEST_BLE_ETHER": str(ether), "CARDINAL2_TEST_BLE_TOO_OLD": "1"})
    try:
        di = person(root, "Di", "02:00:5e:00:00:03")
    finally:
        os.environ.pop("CARDINAL2_TEST_BLE_ETHER", None)
        os.environ.pop("CARDINAL2_TEST_BLE_TOO_OLD", None)
    d = None
    try:
        di.cli("init", "--yes", "--name", "Di")
        until(lambda: di.ask({"cmd": "status"}).get("mounted"), "Di mounts")
        # Answered already, so the page is laid out as Ana's was.
        di.ask({"cmd": "network", "mine": False})
        bt = lambda: di.ask({"cmd": "bluetooth"})
        b = bt()
        print("Di's Bluetooth:", {k: b.get(k) for k in ("mode", "on", "available", "too_old", "why_not")},
              flush=True)
        check("a radio too old says so", b.get("too_old") is True and b.get("available") is False)
        d = window(":89", di, root, "")
        time.sleep(2)
        prefs(d, "Network")
        d.shot("settings-11-bluetooth-too-old.png")
        at = said_line(d, "This computer's Bluetooth")
        said = said_at(d, at) if at else ""
        if said is None:
            print("the selection cannot be read here (python3-gi with GTK 4): the words are not checked")
        else:
            check("the page says the radio is too old, plainly", said == TOO_OLD)
            if said != TOO_OLD:
                print(f"  said: {said!r}\n  want: {TOO_OLD!r}")
        tap(d, BLUETOOTH, "Cardinal Contact", sensitive=None)
        time.sleep(1.5)
        check("the switch stays off", bt().get("mode") == "off" and bt().get("on") is False)
        d.shot("settings-12-bluetooth-stays-off.png")
    finally:
        if d:
            d.close()
            for line in d.errors:
                if "panicked" in line or "CRITICAL" in line:
                    results.append((line, False))
        di.stop()


def size(n):
    """A size as the window says it (model::size)."""
    if n < 1000:
        return f"{n} bytes"
    v, unit = n / 1000, 0
    units = ["kB", "MB", "GB", "TB"]
    while v >= 1000 and unit < len(units) - 1:
        v /= 1000
        unit += 1
    return f"{v:.1f} {units[unit]}"


def usage_line(u):
    return f"Files {size(u['live_bytes'])}, history {size(u['history_bytes'])}, log {size(u['log_bytes'])}"


def storage(root):
    """What each space costs on Eve's device, and Empty now (D85)."""
    os.environ["CARDINAL2_TEST_FREE_MIN_AGE_MS"] = "0"
    try:
        eve = person(root, "Eve", None)
    finally:
        os.environ.pop("CARDINAL2_TEST_FREE_MIN_AGE_MS", None)
    e = None
    try:
        eve.cli("init", "--yes", "--name", "Eve")
        until(lambda: eve.ask({"cmd": "status"}).get("mounted"), "Eve mounts")
        eve.ask({"cmd": "network", "mine": False})
        for i, n in enumerate((600 << 10, 300 << 10)):
            f = Path(root) / f"h{i}.bin"
            f.write_bytes(os.urandom(n))
            eve.ask({"cmd": "write", "from": str(f), "path": "h.bin"})
        used = lambda: eve.ask({"cmd": "space-usage"})["spaces"]
        held = lambda: max(used(), key=lambda u: u["history_bytes"])
        check("the first version is history on Eve's device",
              until_true(lambda: held()["history_bytes"] >= 600 << 10, 30))
        e = window(":89", eve, root, "settings")
        time.sleep(2)
        tap(e, "Storage", "Cardinal Contact")
        time.sleep(0.8)
        tap(e, "Technical details", "Cardinal Contact")
        time.sleep(0.8)
        tap(e, "Empty now on this device")  # scrolled to: the section is last
        # the click above empties at once; the lines before it were drawn
        # from what the service said as the page opened
        e.shot("settings-13-storage-emptied.png")
        said = lines(e)
        print("Eve's page says:", [x for x in said if x.startswith(("Files", "Emptied", "No history"))],
              flush=True)
        check("Empty now on this device empties her history",
              until_true(lambda: all(u["history_bytes"] == 0 for u in used()), 15))
        check("and the page says what it freed, on this device",
              until_true(lambda: any(x.startswith("Emptied ") and x.endswith(" of history on this device.")
                                     for x in lines(e)), 10))
        # each space's line is the service's, and so is the total
        def matches():
            now = used()
            want = {usage_line(u) for u in now}
            total = {k: sum(u[k] for u in now) for k in ("live_bytes", "history_bytes", "log_bytes")}
            shown = [x for x in lines(e) if x.startswith("Files ")]
            return bool(shown) and usage_line(total) in shown and want <= set(shown)
        check("each space is said as Files X, history Y, log Z, as the service counts it",
              until_true(matches, 15))
        shown = [x for x in lines(e) if x.startswith("Files ")]
        check("with no history left", shown and all(", history 0 bytes, " in x for x in shown))
        if not matches():
            print("  shown:", shown, "\n  service:", [usage_line(u) for u in used()])
        time.sleep(1)
        e.shot("settings-14-storage.png")

        # Piece 8: the journal named in Storage, and started afresh
        # (`journal-replace`, D249); starting before anyone signs in, in
        # General, with how the secrets are then kept (`starts-at-boot`).
        journal = lambda: next((x["id"] for x in eve.ask({"cmd": "status"})["spaces"]
                                if x["kind"] == "journal"), None)
        was = journal()
        check("Storage names her journal, and what it notes",
              until_true(lambda: "Your journal" in lines(e)
                         and any(x.startswith("What your devices note for you alone") for x in lines(e)), 10))
        tap(e, "Start afresh")
        check("Start afresh starts it again: another journal, and the page says so",
              until_true(lambda: journal() not in (None, was), 20)
              and until_true(lambda: "Your journal started afresh. It keeps what it noted, in less room."
                             in lines(e), 10))
        e.shot("settings-15-journal-afresh.png")
        tap(e, "General", "Cardinal Contact")
        time.sleep(0.8)
        check("General says whether this device starts before anyone signs in, off",
              until_true(lambda: "Starts before anyone signs in" in lines(e), 10)
              and eve.ask({"cmd": "starts-at-boot"})["on"] is False)
        tap(e, "Starts before anyone signs in", "Cardinal Contact")
        check("on, the service is told so",
              until_true(lambda: eve.ask({"cmd": "starts-at-boot"})["on"] is True, 15))
        # As the reply says it: here there is no keyring, so the files
        # were kept for that reason before, and still are (`why` missing).
        kept = eve.ask({"cmd": "starts-at-boot"})["secrets"]
        files = "Cardinal Contact keeps this device's secrets in files only your account can read"
        files += (f": {kept['why_words']}." if kept.get("why_words")
                  else ", since it starts before anyone signs in." if kept.get("why") == "starts at boot"
                  else "")
        check("and the page says how its secrets are kept, as the service says",
              until_true(lambda: any(x.startswith(files) for x in lines(e)), 15))
        print("  said of the secrets:", [x for x in lines(e) if "secrets" in x], kept, flush=True)
        e.shot("settings-16-starts-at-boot.png")
        tap(e, "Starts before anyone signs in", "Cardinal Contact")
        check("off again, so is the service",
              until_true(lambda: eve.ask({"cmd": "starts-at-boot"})["on"] is False, 15))

        # D291: whether the network is metered, as the window knows it
        # (GNetworkMonitor; CARDINAL_UI_METERED stands in), said while the
        # window is open, power left to the service; it lapses as the window
        # closes.
        def closed(screen):
            screen.close()
            for line in screen.errors:
                if "panicked" in line or "CRITICAL" in line:
                    results.append((line, False))
        closed(e)
        e = None
        metered = lambda: eve.ask({"cmd": "status"})["conditions"]["metered"]  # noqa: E731
        check("with no window open, the service's own reading: not metered",
              until_true(lambda: metered() is False, 15))
        os.environ["CARDINAL_UI_METERED"] = "1"
        try:
            e = window(":89", eve, root, "settings")
        finally:
            os.environ.pop("CARDINAL_UI_METERED", None)
        check("a window on a metered network says so, and the service takes it (`metered` alone)",
              until_true(lambda: metered() is True, 20))
        closed(e)
        e = None
        check("closed, the window's word lapses with its connection",
              until_true(lambda: metered() is False, 20))
    finally:
        if e:
            e.close()
            for line in e.errors:
                if "panicked" in line or "CRITICAL" in line:
                    results.append((line, False))
        eve.stop()


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    root = tempfile.mkdtemp(prefix="ct", dir=scene.TMP)
    people, screens, seen = [], [], []
    try:
        ana = person(root, "Ana", "02:00:5e:00:00:01")
        cy = person(root, "Cy", "02:00:5e:00:00:02")
        ben = person(root, "Ben", None)
        people = [ana, cy, ben]
        for p in people:
            p.cli("init", "--yes", "--name", p.name)
            until(lambda: p.ask({"cmd": "status"}).get("mounted"), f"{p.name} mounts")
        meet(ana, ben)
        check("Ana's service asks whether this is her network", network(ana)["ask"] is True)
        check("Ben's service sees no network, and asks nothing", network(ben)["ask"] is False)

        a = window(":89", ana, root, "about:Ben")
        screens = [a]
        seen.append(a)
        time.sleep(2)
        a.shot("settings-1-notice.png")
        tap(a, NOTICE_NO, "Cardinal Contact")
        until(lambda: network(ana)["answered"], "the answer is kept", 10)
        n = network(ana)
        check("No from the notice is kept: not hers, and not asked again",
              n["mine"] is False and n["ask"] is False)
        time.sleep(1)
        a.shot("settings-2-said-no.png")

        tap(a, "Menu", "Cardinal Contact")
        time.sleep(0.8)
        a.shot("settings-3-menu.png")
        prefs(a, "Network")
        a.shot("settings-4-page.png")
        tap(a, MY_NETWORK, "Cardinal Contact")
        until(lambda: network(ana)["mine"] is True, "marked hers", 10)
        check("Preferences marks the network hers", True)
        tap(a, MY_NETWORK, "Cardinal Contact")
        until(lambda: network(ana)["mine"] is False, "marked not hers", 10)
        check("and not hers again", network(ana)["answered"] is True)

        tap(a, ASK_ROUTERS, "Cardinal Contact")
        until(lambda: router(ana)["everywhere"] is False, "routers off everywhere", 10)
        check("asking routers is turned off for all her devices", router(ana)["on"] is False)
        tap(a, ASK_ROUTERS, "Cardinal Contact")
        until(lambda: router(ana)["everywhere"] is True, "routers on everywhere", 10)
        check("and on again", True)
        tap(a, THIS_DEVICE, "Cardinal Contact")
        until(lambda: router(ana)["this_device"] is False, "routers off here", 10)
        r = router(ana)
        check("this device alone stops asking", r["everywhere"] is True and r["on"] is False)
        tap(a, THIS_DEVICE, "Cardinal Contact")
        until(lambda: router(ana)["this_device"] is True, "routers on here", 10)
        check("and asks again", router(ana)["on"] is True)

        markers = ana.ask({"cmd": "read-markers"})
        if markers.get("ok") is False:
            check("no read-marker switch where the service has none", True)
        else:
            check("read markers are on unless turned off", markers["on"] is True)
            prefs(a, "General")
            tap(a, READ_MARKERS, "Cardinal Contact")
            until(lambda: ana.ask({"cmd": "read-markers"})["on"] is False, "read markers off", 10)
            check("the switch turns read markers off", True)
            time.sleep(0.8)
            a.shot("settings-5-read-markers-off.png")
            ben.cli("say", "Ana", "did you read this?")
            until(lambda: any(c["unread"] for c in ana.ask({"cmd": "conversations"})["conversations"]),
                  "Ben's message arrives", 20)
            a.xdo("key", "Escape")
            time.sleep(0.6)
            tap(a, "Ben", "Cardinal Contact")
            time.sleep(3)
            check("with them off, Ben does not see that Ana read it",
                  last_state(ben, "did you read this?") != "read")
            a.shot("settings-6-read-unseen.png")
            prefs(a, "General")
            tap(a, READ_MARKERS, "Cardinal Contact")
            until(lambda: ana.ask({"cmd": "read-markers"})["on"] is True, "read markers on", 10)
            ben.cli("say", "Ana", "and this?")
            until(lambda: any(c["unread"] for c in ana.ask({"cmd": "conversations"})["conversations"]),
                  "the second arrives", 20)
            a.xdo("key", "Escape")
            time.sleep(0.6)
            tap(a, "Ben", "Cardinal Contact")
            until(lambda: last_state(ben, "and this?") == "read", "Ben sees it read", 20)
            check("on again, Ben sees what she read", True)
            taken(a, ana, ben)
        bluetooth(a, ana)
        a.close()
        screens = []

        c = window(":89", cy, root, "")
        screens = [c]
        seen.append(c)
        time.sleep(2)
        tap(c, NOTICE_YES, "Cardinal Contact")
        until(lambda: network(cy)["answered"], "Cy's answer is kept", 10)
        check("Yes from the notice marks Cy's network his", network(cy)["mine"] is True)
        time.sleep(1)
        c.shot("settings-7-said-yes.png")
        check("Ana's answer was hers alone", network(ana)["mine"] is False)
        c.close()
        screens = []
        too_old(root)
        storage(root)
    finally:
        for screen in screens:
            screen.close()
        for p in people:
            p.stop()
    for s in seen:
        for line in s.errors:
            if "panicked" in line or "CRITICAL" in line:
                results.append((line, False))
    failed = [w for w, ok in results if not ok]
    print(f"\n{len(results) - len(failed)} passed, {len(failed)} failed")
    sys.exit(1 if failed or not results else 0)


if __name__ == "__main__":
    main()
