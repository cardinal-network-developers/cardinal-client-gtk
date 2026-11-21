#!/usr/bin/env python3
""""Is this your network?" and settings, by real clicks, judged by the service.

Ana's service is told her router is one hardware address and Cy's another
(CARDINAL_TEST_ROUTER_MAC), so each asks; a router asked is on loopback,
where nothing answers, so no real router is ever asked. Ana says No to the
quiet notice; Cy says Yes. In Settings, opened from the menu, Ana's network
is marked hers and not again, asking routers is turned off and on for all
her devices and for this one, and read markers are turned off: Ben then
does not see that she read what he wrote, and does once they are on again.
Same isolation as scene.py.

    scripts/settings.py [shots-directory]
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
from scene import Person, until
import call
from call import Screen, check, results

OUT = Path(out_arg or scene.HERE / "shots")
call.OUT = OUT

# Where things are in a 1120x720 window with the default theme.
NOTICE_NO = (1003, 79)
NOTICE_YES = (1069, 79)
MENU = (970, 27)
MENU_SETTINGS = (900, 78)
MY_NETWORK = (1066, 229)
ASK_ROUTERS = (1066, 333)
THIS_DEVICE = (1066, 389)
READ_MARKERS = (1066, 477)
FIRST_ROW = (150, 140)
FILES = (69, 572)


def person(root, name, router):
    if router:
        os.environ["CARDINAL_TEST_ROUTER_MAC"] = router
    else:
        os.environ.pop("CARDINAL_TEST_ROUTER_MAC", None)
    p = Person(root, name)
    os.environ.pop("CARDINAL_TEST_ROUTER_MAC", None)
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

        a = Screen(":89", ana, 440, Path(root) / "a.json", "about:Ben")
        screens = [a]
        seen.append(a)
        time.sleep(2)
        a.shot("settings-1-notice.png")
        a.click(NOTICE_NO)
        until(lambda: network(ana)["answered"], "the answer is kept", 10)
        n = network(ana)
        check("No from the notice is kept: not hers, and not asked again",
              n["mine"] is False and n["ask"] is False)
        time.sleep(1)
        a.shot("settings-2-said-no.png")

        a.click(MENU)
        time.sleep(0.8)
        a.shot("settings-3-menu.png")
        a.click(MENU_SETTINGS)
        time.sleep(1.2)
        a.shot("settings-4-page.png")
        a.click(MY_NETWORK)
        until(lambda: network(ana)["mine"] is True, "marked hers", 10)
        check("Settings marks the network hers", True)
        a.click(MY_NETWORK)
        until(lambda: network(ana)["mine"] is False, "marked not hers", 10)
        check("and not hers again", network(ana)["answered"] is True)

        a.click(ASK_ROUTERS)
        until(lambda: router(ana)["everywhere"] is False, "routers off everywhere", 10)
        check("asking routers is turned off for all her devices", router(ana)["on"] is False)
        a.click(ASK_ROUTERS)
        until(lambda: router(ana)["everywhere"] is True, "routers on everywhere", 10)
        check("and on again", True)
        a.click(THIS_DEVICE)
        until(lambda: router(ana)["this_device"] is False, "routers off here", 10)
        r = router(ana)
        check("this device alone stops asking", r["everywhere"] is True and r["on"] is False)
        a.click(THIS_DEVICE)
        until(lambda: router(ana)["this_device"] is True, "routers on here", 10)
        check("and asks again", router(ana)["on"] is True)

        markers = ana.ask({"cmd": "read-markers"})
        if markers.get("ok") is False:
            check("no read-marker switch where the service has none", True)
        else:
            check("read markers are on unless turned off", markers["on"] is True)
            a.click(READ_MARKERS)
            until(lambda: ana.ask({"cmd": "read-markers"})["on"] is False, "read markers off", 10)
            check("the switch turns read markers off", True)
            time.sleep(0.8)
            a.shot("settings-5-read-markers-off.png")
            ben.cli("say", "Ana", "did you read this?")
            until(lambda: any(c["unread"] for c in ana.ask({"cmd": "conversations"})["conversations"]),
                  "Ben's message arrives", 20)
            a.click(FIRST_ROW)
            time.sleep(3)
            check("with them off, Ben does not see that Ana read it",
                  last_state(ben, "did you read this?") != "read")
            a.shot("settings-6-read-unseen.png")
            a.click(MENU)
            time.sleep(0.8)
            a.click(MENU_SETTINGS)
            time.sleep(1.2)
            a.click(READ_MARKERS)
            until(lambda: ana.ask({"cmd": "read-markers"})["on"] is True, "read markers on", 10)
            ben.cli("say", "Ana", "and this?")
            until(lambda: any(c["unread"] for c in ana.ask({"cmd": "conversations"})["conversations"]),
                  "the second arrives", 20)
            a.click(FIRST_ROW)
            until(lambda: last_state(ben, "and this?") == "read", "Ben sees it read", 20)
            check("on again, Ben sees what she read", True)
        a.close()
        screens = []

        c = Screen(":89", cy, 440, Path(root) / "c.json", "")
        screens = [c]
        seen.append(c)
        time.sleep(2)
        c.click(NOTICE_YES)
        until(lambda: network(cy)["answered"], "Cy's answer is kept", 10)
        check("Yes from the notice marks Cy's network his", network(cy)["mine"] is True)
        time.sleep(1)
        c.shot("settings-7-said-yes.png")
        check("Ana's answer was hers alone", network(ana)["mine"] is False)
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
