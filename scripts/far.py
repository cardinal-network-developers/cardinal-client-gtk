#!/usr/bin/env python3
"""An invitation to someone far away, and waiting for someone who is not on
(D348, hosts.md "A helper who is far away", clients.md "Contacts").

Ana's phone and Bo's are each behind a router that lets nobody in
(scripts/nat.py), so neither reaches the other. Daniel, a friend whose
always-on device hosts Ana, does not know Bo.

- Ana makes an invitation in her window. It says that it works while they
  are near each other, and what Daniel's device could do, with who sees its
  address; Make it work from anywhere makes it again, and it says it works
  from anywhere, through Daniel's. Made once more, it is asked again:
  nothing is remembered.
- Ana's device goes off. Bo's window, given the invitation, says nobody at
  the other end is on, and keeps trying: with Stop, which ends it, and so
  does leaving the page; and it waits as long as the page is open: Ana's
  device comes on, and they are connected with nothing pressed, and talk.
  Daniel knows nobody new.

Judged by what the services hold and by what the windows show. Same
isolation as scene.py.

    scripts/far.py [shots-directory]
"""
import subprocess
import sys
import tempfile
import time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
out_arg = sys.argv[1] if len(sys.argv) > 1 else None
sys.argv = sys.argv[:1]
import scene
from scene import BIN, Person, until
import call
from call import check
from guardians import finish, found, lines, meet, tap, until_true, window
from nat import Nat

OUT = Path(out_arg or scene.HERE / "shots")
call.OUT = OUT
MAIN = "Cardinal Contact"
# model::NEARBY_ONLY, invite_reach, NOBODY_ON.
NEARBY = "This works while you are near each other, or on the same network."
OFFER = ("Daniel's always-on device can bring them to you from anywhere. Whoever you send this to can see "
         "its address.")
THROUGH = "This works from anywhere, through Daniel's always-on device."
ANYWHERE = "Make it work from anywhere"
NOBODY_ON = "Nobody at the other end is on right now. Keep this open, and it goes on trying."
# Their interfaces: a local network and nothing else (debug builds only).
HOME = "lo loopback 127.0.0.1/8; eth0 192.168.7.20/24"
QUICK = {"CARDINAL2_TEST_PULL_SECS": "2"}


def start(p, **more):
    """`p`'s service again, on what it kept, with `more` in its environment."""
    p.env.update(more)
    p.sock.unlink(missing_ok=True)
    p.proc = subprocess.Popen(
        [BIN, "daemon", "--no-discovery", "--listen", f"127.0.0.1:{p.port}", "--mount", str(p.mount)],
        env=p.env, stdout=open(p.home / "log", "ab"), stderr=subprocess.STDOUT)
    until(lambda: p.sock.exists() and p.ask({"cmd": "status"}).get("mounted"), f"{p.name} starts", 60)


def knows(p, name):
    return any(c["name"] == name for c in p.ask({"cmd": "contacts"})["contacts"])


def texts(p, who):
    return [m["text"] for m in p.ask({"cmd": "messages", "who": who}).get("messages") or []]


def hosted(daniel, ana):
    """Daniel's device is always on, and hosts Ana."""
    daniel.cli("host", "--address", f"127.0.0.1:{daniel.port}")
    daniel.ask({"cmd": "conditions", "plugged_in": True, "metered": False})
    meet(daniel, ana)
    daniel.cli("hosting", "offer", ana.name)
    until(lambda: ana.ask({"cmd": "hosting"})["hosting"], f"{ana.name} hears of the offer", 30)
    ana.cli("hosting", "accept", "Daniel")


def invited(n):
    """The code the window shows, once Show code has been pressed."""
    return next((x for x in lines(n) if x.startswith("cardinal:")), None)


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    root = tempfile.mkdtemp(prefix="cf", dir=scene.TMP)
    everyone, screens, nats = [], [], []
    try:
        for name in ("Daniel", "Ana", "Bo"):
            p = Person(root, name, env=QUICK)
            everyone.append(p)
            p.cli("init", "--yes", "--name", name)
            until(lambda: p.ask({"cmd": "status"}).get("mounted"), f"{name} mounts", 60)
        daniel, ana, bo = everyone
        hosted(daniel, ana)
        nats = [Nat(), Nat()]
        for p, nat in zip((ana, bo), nats):
            p.stop()
            start(p, **nat.env())

        a = window(":101", ana, root, "add")
        screens.append(a)
        # Her device is in touch with Daniel's a moment after it starts.
        until(lambda: ana.ask({"cmd": "invite", "address": f"127.0.0.1:{ana.port}"}).get("could_pass_on"),
              "Daniel's device can be asked", 60)
        before = len(ana.ask({"cmd": "invitations"})["invitations"])
        # The address is typed, as this service listens on loopback alone.
        tap(a, "Invite someone", MAIN)
        check("under the invitation: what Daniel's device could do, and who sees its address",
              until_true(lambda: OFFER in lines(a) and found(a, ANYWHERE), 20) or print("  ", lines(a)))
        time.sleep(0.5)
        a.shot("far-1-offered.png")
        tap(a, ANYWHERE)
        check("on her yes it works from anywhere, through Daniel's",
              until_true(lambda: THROUGH in lines(a) and not found(a, ANYWHERE), 20) or print("  ", lines(a)))
        check("made again: another invitation",
              len(ana.ask({"cmd": "invitations"})["invitations"]) == before + 2)
        time.sleep(0.5)
        a.shot("far-2-from-anywhere.png")
        tap(a, "Show code")
        until(lambda: invited(a), "the code is shown", 10)
        code = invited(a)
        tap(a, "Invite someone", MAIN)
        check("the next is asked afresh: nothing is remembered",
              until_true(lambda: OFFER in lines(a) and found(a, ANYWHERE), 20))

        # Nobody on.
        ana.stop()
        b = window(":102", bo, root, "add")
        screens.append(b)
        tap(b, "cardinal:")
        b.xdo("type", "--delay", "2", code)
        tap(b, "Connect")
        check("Bo is told nobody at the other end is on, and that it goes on trying",
              until_true(lambda: NOBODY_ON in lines(b) and found(b, "Stop"), 60) or print("  ", lines(b)))
        time.sleep(0.5)
        b.shot("far-3-waiting.png")
        tap(b, "Stop")
        check("Stop ends it, and the invitation stays to try again",
              until_true(lambda: NOBODY_ON not in lines(b) and not found(b, "Stop"), 5))
        tap(b, "Connect")
        until(lambda: NOBODY_ON in lines(b), "it waits again", 60)
        tap(b, "Files")
        time.sleep(1)
        tap(b, "New chat")
        time.sleep(0.5)
        tap(b, "Use an invitation")
        check("leaving the page ends it too",
              until_true(lambda: found(b, "Connect"), 10)
              and NOBODY_ON not in lines(b) and not found(b, "Stop"))
        tap(b, "Connect")
        until(lambda: NOBODY_ON in lines(b), "it waits once more", 60)
        check("nobody is connected yet", not knows(bo, "Ana"))
        start(ana)
        check("Ana's device comes on, and they are connected with nothing pressed",
              until_true(lambda: knows(ana, "Bo") and knows(bo, "Ana"), 90))
        check("and Bo's window says so",
              until_true(lambda: any(x.startswith("Connected.") for x in lines(b))
                         and not found(b, "Stop"), 15) or print("  ", lines(b)))
        time.sleep(0.5)
        b.shot("far-4-connected.png")
        ana.cli("say", "Bo", "hello from here")
        bo.cli("say", "Ana", "hello from there")
        check("they talk, each behind their router",
              until_true(lambda: "hello from here" in texts(bo, "Ana")
                         and "hello from there" in texts(ana, "Bo"), 90))
        check("Daniel, who passed Bo on, knows nobody new", not knows(daniel, "Bo"))

        # With nobody to pass anyone on: only the two near each other.
        eve = Person(root, "Eve", listen="0.0.0.0", env={"CARDINAL2_TEST_INTERFACES": HOME})
        everyone.append(eve)
        eve.cli("init", "--yes", "--name", "Eve")
        e = window(":103", eve, root, "add")
        screens.append(e)
        tap(e, "Invite someone", MAIN, nth=1)
        check("with no friend's device, an invitation says it works near each other, and offers nothing",
              until_true(lambda: NEARBY in lines(e), 20) and not found(e, ANYWHERE) or print("  ", lines(e)))
        time.sleep(0.5)
        e.shot("far-5-near.png")
    except SystemExit as stopped:
        check(f"stopped: {stopped.code}", False)
    finally:
        for nat in nats:
            nat.close()
        finish(screens, everyone)


if __name__ == "__main__":
    main()
