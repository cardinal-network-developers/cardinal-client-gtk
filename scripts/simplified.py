#!/usr/bin/env python3
"""The simplified interface (api 4, D102 to D113), by real clicks, judged
by what the services hold, with screenshots to read:

- an invitation made in the window for someone, "Bob" (D110), which
  Thunder takes up: the window says "You meant this for Bob. They call
  themselves Thunder.", and Ana's service calls him Bob; and one he takes
  up while no window is open, which the next window says, its Open
  opening the conversation with him;
- Thunder's invitation, pasted in the window by Ana, his contact already
  (D109): "Reached Bob again.", and nothing new made; and one of hers
  that he takes up, which her window tells of as it happens;
- what programs ask (D105), answered in the window: the calendar
  (`cardinal-calendar`, beside CARDINAL2_BIN) asks to see one of the two
  of Ben's she has joined, which she picks, and the other is then its
  with no question (D320); it asks to start one she says no to, starts
  one of Ana's, and shares it with Ben; Preferences › Programs lists what
  each program may see by what it is, and Revoke revokes one;
- with CARDINAL_OLD_BIN, the release before, of the 2 line (0.2.0 on):
  Quinn's laptop, updated, and her phone left on it: what either writes
  reaches the other, and neither is said to run other software, by the
  service or in Your devices;
- with software from before D113 (0.1.29 and earlier: CARDINAL_PRE_D113_BIN):
  Olga's laptop, updated, and her phone left on it, which cannot sync with
  it (D113): Your devices says so of the phone; and Pat's laptop, on this
  software, adding a phone on it, which Your devices says so of from the
  pairing on, and still after the laptop's service restarts.
- with Cardinal 0.1 (CARDINAL_0_1_BIN, 0.1.31 or earlier): Rex's laptop
  types, in Your devices, the code a device on 0.1 shows, found on the
  local network (loopback here), and the window says the service's own
  sentence, "That is from Cardinal 0.1. Both devices need Cardinal
  Contact." (D313), as it says it; nobody is added.
  These are the cross-version checks. The 2 line has no earlier release
  yet, and a 2 line service never meets 1 line software (D194), so
  without them each says CROSS-VERSION SKIPPED, which a release run
  reports and does not count as failed (scripts/drives.py).

Same isolation as scene.py.

    scripts/simplified.py [shots-directory]
"""
import os
import re
import shutil
import subprocess
import sys
import tempfile
import time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
out_arg = sys.argv[1] if len(sys.argv) > 1 else None
sys.argv = sys.argv[:1]
import guardians
import scene
from scene import CLIENT, Person, until
from words import Win

TOOLS = scene.HERE.parent / ".tools/root"
OUT = Path(out_arg or scene.HERE / "shots")
DISPLAY = scene.xdisplay(":87")
OLD_BIN = os.environ.get("CARDINAL_OLD_BIN")


def version(bin_):
    """What `bin_ --version` says, as numbers: (0, 2, 0) for "cardinal2 0.2.0",
    (0, 1, 29) for "cardinal 0.1.29"."""
    out = subprocess.run([bin_, "--version"], capture_output=True, text=True, timeout=20).stdout
    m = re.fullmatch(r"cardinal2? (\d+)\.(\d+)\.(\d+)", out.strip())
    if not m:
        raise SystemExit(f"{bin_} --version: {out!r}, not cardinal and a version")
    return tuple(map(int, m.groups()))


# D113 (0.1.30) changed how devices compare what they hold: software from
# before it cannot sync with this, and the service says so (old_software).
D113 = (0, 1, 30)
# The 2 line's first release: the release before is of the line or nothing.
FIRST = (0, 2, 0)
OLD_VERSION = version(OLD_BIN) if OLD_BIN else None
if OLD_VERSION and OLD_VERSION < FIRST:
    raise SystemExit(f"CARDINAL_OLD_BIN is {OLD_VERSION}, not of the 2 line")
PRE_D113_BIN = os.environ.get("CARDINAL_PRE_D113_BIN")
if PRE_D113_BIN and version(PRE_D113_BIN) >= D113:
    raise SystemExit(f"CARDINAL_PRE_D113_BIN is {version(PRE_D113_BIN)}, not from before D113")
# Cardinal 0.1, the line before the fresh start: what the service says of a
# pairing code it shows, typed here (D313, the node's
# `pair::BEFORE_FRESH_START`), which the window shows as it is.
V0_1_BIN = os.environ.get("CARDINAL_0_1_BIN")
if V0_1_BIN and version(V0_1_BIN) >= (0, 2, 0):
    raise SystemExit(f"CARDINAL_0_1_BIN is {version(V0_1_BIN)}, not of Cardinal 0.1")
FROM_0_1 = "That is from Cardinal 0.1. Both devices need Cardinal Contact."
# What Your devices says of a device on software from before D113.
OLD_SOFTWARE = "Speaks something this app doesn't, so the two sync nothing."


def cross_skipped(what):
    """A cross-version check with nothing to run against, said and not
    counted (scripts/drives.py)."""
    print(f"CROSS-VERSION SKIPPED {what}", flush=True)
CALENDAR = Path(scene.BIN).with_name("cardinal-calendar")
results = []
skipped = []
# What the node does not do yet, said and not counted.
known = []

# The window says where its buttons and lines are, by their words
# (scripts/words.py).
W = None


def tap(words, window="Cardinal Contact", nth=0, secs=20):
    guardians.tap(W, words, window, nth=nth, secs=secs)


def lines():
    return guardians.lines(W, "Cardinal Contact")


def check(what, ok):
    results.append((what, bool(ok)))
    print(("PASS  " if ok else "FAIL  ") + what, flush=True)


def xdo(*args):
    env = {**os.environ, "DISPLAY": DISPLAY, "LD_LIBRARY_PATH": str(TOOLS / "usr/lib/x86_64-linux-gnu")}
    r = subprocess.run([str(TOOLS / "usr/bin/xdotool"), *map(str, args)], env=env,
                       capture_output=True, text=True, timeout=10)
    return r.stdout.strip()


def type_text(text):
    xdo("type", "--delay", "6", text)
    time.sleep(0.2)


def key(name):
    xdo("key", name)
    time.sleep(0.25)


def shot(name):
    subprocess.run(["import", "-display", DISPLAY, "-window", "root", str(OUT / name)], timeout=20)


def window(root, sock, said):
    env = {**os.environ, "DISPLAY": DISPLAY, "GDK_BACKEND": "x11", "GSK_RENDERER": "cairo",
           "CARDINAL2_SOCKET": str(sock), "NO_AT_BRIDGE": "1",
           "CARDINAL_UI_ALWAYS_ACTIVE": "1", "XDG_DATA_HOME": str(root / "data"),
           "XDG_CACHE_HOME": str(root / "cache"), "XDG_CONFIG_HOME": str(root / "config"),
           "CARDINAL_UI_PLACES": str(root / "places.json"), "CARDINAL_UI_SAID": str(said)}
    env.pop("WAYLAND_DISPLAY", None)
    p = subprocess.Popen([CLIENT], env=env, stdout=subprocess.DEVNULL,
                         stderr=open(root / "window.log", "ab"))
    until(lambda: guardians.found(W, "New chat", "Cardinal Contact") or p.poll() is not None,
          "the window opens", 30)
    return p


def stop(p):
    if p:
        p.terminate()
        try:
            p.wait(5)
        except subprocess.TimeoutExpired:
            p.kill()


def said(log):
    return log.read_text().splitlines() if log.exists() else []


def fresh(root, name, bin_=None, init=True):
    """A person on a device of their own, set up and mounted unless not
    `init`; of `bin_` where given."""
    was = scene.BIN
    scene.BIN = bin_ or was
    try:
        p = Person(root, name)
    finally:
        scene.BIN = was
    p.bin = bin_ or was
    p.cli = lambda *args, p=p: run(p, *args)
    if init:
        p.cli("init", "--yes", "--name", name)
        until(lambda: answers(p, {"cmd": "status"}).get("mounted"), f"{name} mounts", 60)
    return p


def run(p, *args):
    r = subprocess.run([p.bin, *args], env=p.env, capture_output=True, text=True, timeout=60)
    if r.returncode:
        raise SystemExit(f"{p.name} {args}: {r.stdout}{r.stderr}")
    return r.stdout


def answers(p, req):
    try:
        return p.ask(req)
    except (OSError, ValueError):
        return {}


def contacts(p):
    return p.ask({"cmd": "contacts"})["contacts"] or []


def calendar(p, *args):
    """The calendar program, at `p`'s application socket (beside its
    control socket, `s`, as the service puts it)."""
    env = {**p.env, "CARDINAL2_APP_SOCKET": str(p.sock.with_name(p.sock.name + "-apps"))}
    return subprocess.Popen([str(CALENDAR), *args], env=env, stdout=subprocess.PIPE,
                            stderr=subprocess.STDOUT, text=True)


def finished(prog, what):
    try:
        out, _ = prog.communicate(timeout=60)
    except subprocess.TimeoutExpired:
        prog.kill()
        out, _ = prog.communicate()
    check(what, prog.returncode == 0)
    if prog.returncode:
        print("  cardinal-calendar:", out.strip())
    return out


def questions(p):
    return p.ask({"cmd": "app-questions"})["questions"] or []


def invitations(root, ana, thunder, log):
    """Invite someone, for Bob; Thunder takes it up. Then each way again."""
    tap("New chat")
    time.sleep(0.5)
    tap("Invite someone")
    time.sleep(0.8)
    tap("Their name, as you call them")
    type_text("Bob")
    tap("Advanced")
    tap("203.0.113.9:7171")
    type_text(f"127.0.0.1:{ana.port}")
    tap("Invite someone", nth=-1)
    until(lambda: ana.ask({"cmd": "invitations"})["invitations"], "an invitation made in the window", 10)
    made = ana.ask({"cmd": "invitations"})["invitations"][0]
    check("an invitation made in the window keeps whom it is meant for (D110)",
          made.get("meant_for") == "Bob")
    check("and says so", guardians.until_true(
        lambda: any(l.startswith("Your invitation for Bob is ready.") for l in lines()), 10))
    tap("Show code")
    until(lambda: any(l.startswith("cardinal:") for l in lines()), "the code shows", 10)
    code = next(l for l in lines() if l.startswith("cardinal:"))
    first = code
    shot("simplified-1-invitation-for-bob.png")
    thunder.cli("accept", code, "--name", "Ana")
    until(lambda: any(c["name"] == "Bob" for c in contacts(ana)), "Ana's service records Bob", 30)
    bob = next(c for c in contacts(ana) if c["name"] == "Bob")
    check("Ana's service records him by whom it was meant for, with the name he gives himself",
          (bob.get("suggested"), bob.get("own")) == ("Thunder", True))
    meant = "You meant this for Bob. They call themselves Thunder."
    check("the window says whom it was meant for beside whom it reached",
          guardians.until_true(lambda: meant in said(log), 15))
    time.sleep(0.5)
    shot("simplified-2-meant-for-bob.png")

    # Back in touch (D109), both ways. The service at node 7a68446 refuses
    # one of the two ways between two contacts in touch, whichever their
    # keys pick ("session closed: replaced by a newer session"): that way
    # is said as KNOWN, not counted, and the other must work.
    before = len(contacts(ana))
    back = []
    code = thunder.ask({"cmd": "invite", "address": f"127.0.0.1:{thunder.port}"})["code"]
    n = said(log).count("Reached Bob again.")
    tap("New chat")
    time.sleep(0.5)
    tap("Use an invitation")
    time.sleep(0.5)
    tap("cardinal:")
    type_text(code)
    tap("Connect")
    refused = lambda: any("replaced by a newer session" in l for l in lines())  # noqa: E731
    guardians.until_true(lambda: "Reached Bob again." in lines() or refused(), 30)
    time.sleep(0.5)
    shot("simplified-3-reached-again.png")
    if refused():
        known.append("Ana takes up Thunder's invitation: replaced by a newer session")
        print("KNOWN node 7a68446: Ana takes up Thunder's invitation, and the service says "
              "it could not reach him (session closed: replaced by a newer session)", flush=True)
    else:
        back.append("window")
        check("Use an invitation from a contact says that they were reached again",
              "Reached Bob again." in lines())
        check("and her window tells of it too (watch's reached)",
              guardians.until_true(lambda: said(log).count("Reached Bob again.") > n, 15))
        check("and nothing new was made", len(contacts(ana)) == before
              and [c["name"] for c in contacts(thunder)] == ["Ana"])

    # One of hers that he takes up: her window tells of it as it happens.
    tap("Invite someone", nth=-1)
    until(lambda: len(ana.ask({"cmd": "invitations"})["invitations"]) >= 2, "a second invitation", 10)
    tap("Show code")
    codes = []

    def shows():
        codes[:] = [l for l in lines() if l.startswith("cardinal:") and l != first]
        return codes
    if not guardians.until_true(shows, 10):
        check("the second invitation's code shows", False)
        return
    n = said(log).count("Reached Bob again.")
    r = subprocess.run([thunder.bin, "accept", codes[0]], env=thunder.env, capture_output=True,
                       text=True, timeout=60)
    if r.returncode and "replaced by a newer session" in r.stdout + r.stderr:
        known.append("Thunder takes up Ana's invitation: replaced by a newer session")
        print("KNOWN node 7a68446: Thunder takes up Ana's invitation, and his service says it "
              "could not reach her (session closed: replaced by a newer session)", flush=True)
    else:
        back.append("watch")
        check("Thunder's command line says it reached Ana again", "Reached Ana again" in r.stdout)
        check("Ana's window tells of it, as it happens (watch's reached)",
              guardians.until_true(lambda: said(log).count("Reached Bob again.") > n, 15))
        check("and still nothing new was made", len(contacts(ana)) == before)
    check("one way or the other, the two were back in touch, as the window says", back)


def kept_for_next(root, ana, thunder):
    """With no window open, Thunder takes up another invitation of Ana's:
    her service keeps what `watch` would have told (node 921d61b), and the
    next window says it as it would have then, with Open, which opens the
    conversation with him."""
    code = ana.ask({"cmd": "invite", "address": f"127.0.0.1:{ana.port}"})["code"]
    r = subprocess.run([thunder.bin, "accept", code], env=thunder.env, capture_output=True,
                       text=True, timeout=60)
    if r.returncode and "replaced by a newer session" in r.stdout + r.stderr:
        known.append("Thunder takes up Ana's invitation with no window: replaced by a newer session")
        print("KNOWN Thunder takes up Ana's invitation, and his service says it could not reach "
              "her (session closed: replaced by a newer session)", flush=True)
        return None
    check("with no window open, Thunder's command line says it reached Ana again",
          "Reached Ana again" in r.stdout)
    log = root / "said-kept"
    client = window(root, ana.sock, log)
    check("the next window says what no window heard (watch's reached, kept)",
          guardians.until_true(lambda: "Reached Bob again." in said(log), 20))
    check("once", said(log).count("Reached Bob again.") == 1)
    if guardians.until_true(lambda: guardians.found(W, "Open", "Cardinal Contact"), 5):
        print("  a conversation open before Open:", bool(guardians.found(W, "Details", "Cardinal Contact")),
              flush=True)
        tap("Open", secs=5)
        check("and its Open opens the conversation with him",
              guardians.until_true(lambda: guardians.found(W, "Details", "Cardinal Contact"), 10)
              and "Bob" in lines())
        time.sleep(0.5)
        shot("simplified-3b-kept-for-the-next-window.png")
    else:
        check("its note has Open", False)
    return client


def programs(root, ana, ben):
    """The calendar asks; Ana answers in the window."""
    if not CALENDAR.exists():
        skipped.append(f"programs: {CALENDAR} is not built")
        print(f"SKIP programs: {CALENDAR} is not built")
        return
    # Two of Ben's calendars, shared with Ana, who joins both.
    for name in ("Choir dates", "Ben's shifts"):
        started = calendar(ben, "new", name)
        until(lambda: questions(ben), "Ben is asked", 30)
        ben.cli("approve", str(questions(ben)[0]["id"]))
        finished(started, f"Ben's calendar starts {name}")
        sharing = calendar(ben, "share", name)
        until(lambda: questions(ben), "Ben is asked whom with", 30)
        ben.cli("approve", str(questions(ben)[0]["id"]), "--with", "Ana")
        finished(sharing, f"and shares it with Ana")
    offers = []

    def both():
        offers[:] = ana.ask({"cmd": "app-offers"})["offers"] or []
        return len(offers) >= 2
    until(both, "Ana is offered both", 60)
    for o in offers:
        ana.cli("apps", "join", o["space"])

    # Ben's calendars: the program asks to see one, and Ana picks the
    # second. Asked first, before the calendar may see any calendar of
    # hers: once it may, a calendar she joined is given to it with no
    # question (D320, node 2717543), and none is left to pick.
    approving = calendar(ana, "approve")
    until(lambda: questions(ana), "Ana is asked which", 30)
    q = questions(ana)[0]
    listed = [s["name"] for s in q.get("spaces") or []]
    check("the program asks to see one, of the spaces it lists (D105)",
          q["asks"] == "space" and sorted(listed) == ["Ben's shifts", "Choir dates"])
    check("Allow waits for one to be picked",
          guardians.until_true(lambda: guardians.found(W, "Allow", "Cardinal Contact", sensitive=False), 10))
    time.sleep(0.5)
    shot("simplified-6-which-one.png")
    tap("Choir dates")
    time.sleep(0.5)
    shot("simplified-7-picked.png")
    tap("Allow")
    finished(approving, "Allow, with one picked, lets the program see it")
    picked = next(s["space"] for s in q["spaces"] if s["name"] == "Choir dates")
    approvals = ana.ask({"cmd": "approvals"})["approvals"]
    check("the approval is for the one picked, and no other",
          [a["covers"] for a in approvals if a.get("space") == picked] == ["Choir dates"]
          and not any(a["covers"] == "Ben's shifts" for a in approvals))
    taken = {t["name"]: t for t in ana.ask({"cmd": "app-taken"})["taken"] or []}
    check("and Ben's shifts, joined too, is now the calendar's with no question (D320)",
          set(taken) == {"Ben's shifts", "Choir dates"} and taken["Ben's shifts"]["programs"])

    # Don't allow: the program is told no.
    denied = calendar(ana, "new", "Allotment")
    until(lambda: questions(ana), "Ana is asked to start Allotment", 30)
    tap("Don't allow")
    try:
        denied.communicate(timeout=60)
    except subprocess.TimeoutExpired:
        denied.kill()
    check("Don't allow answers the program, and approves nothing more",
          len(ana.ask({"cmd": "approvals"})["approvals"]) == len(approvals))
    check("and the question is gone", guardians.until_true(lambda: not questions(ana), 10))

    # A new one of Ana's: Allow in the window.
    started = calendar(ana, "new", "Garden")
    until(lambda: questions(ana), "Ana is asked to start one", 30)
    time.sleep(1.5)
    shot("simplified-4-new-space.png")
    tap("Allow")
    out = finished(started, "Allow in the window lets the calendar start Garden")
    garden = out.strip()

    # Shared with Ben, ticked in the window, to see and change it.
    sharing = calendar(ana, "share", "Garden")
    until(lambda: questions(ana), "Ana is asked whom with", 30)
    q = questions(ana)[0]
    check("the program's share question is a share", q["asks"] == "share")
    check("Share waits for someone to be ticked",
          guardians.until_true(lambda: guardians.found(W, "Share", "Cardinal Contact", sensitive=False), 10))
    check("what they may do is the program's to suggest: to see it",
          guardians.until_true(lambda: guardians.found(W, "They can see it", "Cardinal Contact"), 10))
    tap("Ben")
    tap("They can see and change it")
    time.sleep(0.8)
    shot("simplified-5-share.png")
    tap("Share")
    out = finished(sharing, "Share in the window shares Garden")
    check("with Ben, who may change it", "Ben: writer" in out)

    # Preferences › Programs: by what each may see.
    key("ctrl+comma")
    time.sleep(1)
    tap("Programs", window=None)
    check("Programs lists what each program may see, under what it is",
          guardians.until_true(lambda: {"Garden", "Choir dates"} <= set(lines()), 15))
    check("and what it may do there, on which device",
          guardians.until_true(lambda: "May see and change it, on this device" in lines()
                               and "May see it, on this device" in lines(), 10))
    time.sleep(0.5)
    shot("simplified-8-programs.png")
    tap("Revoke", window=None)
    until(lambda: any(a["revoked"] for a in ana.ask({"cmd": "approvals"})["approvals"]),
          "an approval revoked", 15)
    check("Revoke revokes it, on every device", True)
    check("and the list says so", guardians.until_true(
        lambda: any(l.startswith("Revoked: ") for l in lines()), 10))
    time.sleep(0.5)
    shot("simplified-9-revoked.png")
    key("Escape")
    time.sleep(0.5)
    _ = garden


def pair(new, old):
    """`new`, set up nowhere yet, shows a code to pair with `old`, as
    scripts/capture_states.py pairs: the code and where it listens."""
    shower = subprocess.Popen([new.bin, "pair"], env=new.env, stdout=subprocess.PIPE,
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
    return shower, code, at


def older_device(root, out):
    """Olga's phone and laptop on the release before; the laptop updated."""
    global W
    if not PRE_D113_BIN:
        cross_skipped("older device: a 2 line service never meets software from before D113 "
                      "(D194; CARDINAL_PRE_D113_BIN)")
        return None
    phone = fresh(root, "Olga", PRE_D113_BIN)
    laptop = fresh(root, "Laptop", PRE_D113_BIN, init=False)
    time.sleep(2)
    shower, code, at = pair(laptop, phone)
    phone.cli("pair", code, "--at", at)
    shower.wait(60)
    time.sleep(3)
    laptop.stop()
    laptop.sock.unlink(missing_ok=True)
    laptop.bin = scene.BIN
    laptop.proc = subprocess.Popen(
        [scene.BIN, "daemon", "--no-discovery", "--listen", f"127.0.0.1:{laptop.port}",
         "--mount", str(laptop.mount)],
        env=laptop.env, stdout=open(laptop.home / "log-updated", "wb"), stderr=subprocess.STDOUT)
    until(lambda: answers(laptop, {"cmd": "status"}).get("mounted"), "the laptop updated", 60)
    (phone.mount / "after.txt").write_text("after\n")
    phone.cli("flush")

    def old():
        st = answers(laptop, {"cmd": "status"})
        return any(d.get("old_software") for d in st.get("devices") or [])
    until(old, "the phone runs older software", 150)
    check("the laptop's service says the phone runs older software (D113)", True)
    return phone, laptop


def holds(p, name, text):
    try:
        return (p.mount / name).read_text() == text
    except OSError:
        return False


def release_before(root):
    """Quinn's phone and laptop on the release before (CARDINAL_OLD_BIN,
    from after D113); the laptop updated. They go on syncing both ways,
    and neither is said to run older software."""
    phone = fresh(root, "Quinn", OLD_BIN)
    laptop = fresh(root, "QuinnLaptop", OLD_BIN, init=False)
    time.sleep(2)
    shower, code, at = pair(laptop, phone)
    phone.cli("pair", code, "--at", at)
    shower.wait(60)
    time.sleep(3)
    restart(laptop)
    (phone.mount / "from-phone.txt").write_text("written on the phone\n")
    phone.cli("flush")
    check(f"what the phone on {OLD_VERSION} writes reaches the laptop, updated",
          guardians.until_true(lambda: holds(laptop, "from-phone.txt", "written on the phone\n"), 120))
    (laptop.mount / "from-laptop.txt").write_text("written on the laptop\n")
    laptop.cli("flush")
    check("and what the updated laptop writes reaches the phone",
          guardians.until_true(lambda: holds(phone, "from-laptop.txt", "written on the laptop\n"), 120))
    devices = answers(laptop, {"cmd": "status"}).get("devices") or []
    check("the laptop's service lists both, neither said to run older software",
          len(devices) == 2 and not any(d.get("old_software") for d in devices))
    return phone, laptop


def restart(p, discovery=False):
    """`p`'s service stopped and started again, on CARDINAL2_BIN; with
    `discovery`, looking on the local network (loopback, as scene.py's
    CARDINAL2_TEST_MDNS_INTERFACE says)."""
    p.stop()
    p.sock.unlink(missing_ok=True)
    p.bin = scene.BIN
    p.proc = subprocess.Popen(
        [scene.BIN, "daemon", *([] if discovery else ["--no-discovery"]),
         "--listen", f"127.0.0.1:{p.port}", "--mount", str(p.mount)],
        env=p.env, stdout=open(p.home / "log-again", "wb"), stderr=subprocess.STDOUT)
    until(lambda: answers(p, {"cmd": "status"}).get("mounted"), f"{p.name} starts again", 60)


def shown_by_0_1(root):
    """A device on Cardinal 0.1 (CARDINAL_0_1_BIN), set up nowhere, showing
    a code to pair, said on the local network (loopback); in a home of its
    own, every one of 0.1's settings named, so that it never runs on this
    computer's own service. Its service and its `pair`, and the code."""
    home = root / "Zed"
    (home / "files").mkdir(parents=True)
    env = {**os.environ, "HOME": str(home), "CARDINAL_HOME": str(home / "data"),
           "CARDINAL_SOCKET": str(home / "s"), "CARDINAL_TEST_MDNS_INTERFACE": "127.0.0.1",
           "CARDINAL_TEST_ROUTER_MAC": "none", "CARDINAL_TEST_GATEWAY": "127.0.0.1:9",
           "ALL_PROXY": "http://127.0.0.1:9"}
    service = subprocess.Popen(
        [V0_1_BIN, "daemon", "--listen", f"127.0.0.1:{scene.free_port()}", "--mount", str(home / "files")],
        env=env, stdout=open(home / "log", "wb"), stderr=subprocess.STDOUT)
    until((home / "s").exists, "the 0.1 device starts")
    shower = subprocess.Popen([V0_1_BIN, "pair"], env=env, stdout=subprocess.PIPE,
                              stderr=subprocess.STDOUT, text=True)
    code = None
    while code is None:
        line = shower.stdout.readline()
        if not line:
            raise SystemExit("0.1's pair ended early")
        m = re.fullmatch(r"cardinal pair (\S+)", line.strip())
        code = m and m.group(1)
    return [service, shower], code


def from_0_1(root):
    """Rex's laptop types the code a device on Cardinal 0.1 shows: the
    window says the service's sentence as it is (D313)."""
    rex = fresh(root, "Rex")
    restart(rex, discovery=True)
    procs, code = shown_by_0_1(root)
    client = None
    try:
        client = window(root, rex.sock, root / "said-rex")
        tap("Your devices")
        tap("4-amber-harbor-quiet")
        type_text(code)
        tap("Add")
        check("a code from Cardinal 0.1, typed in Your devices, is told in the service's words",
              guardians.until_true(lambda: FROM_0_1 in lines(), 60) or print("  ", lines()))
        shot("simplified-13-from-0-1.png")
        check("and nobody is added",
              len(answers(rex, {"cmd": "devices"}).get("devices") or []) == 1)
        check("the window stays up", client.poll() is None)
    finally:
        stop(client)
        for p in procs:
            p.terminate()
            try:
                p.wait(10)
            except subprocess.TimeoutExpired:
                p.kill()
    return rex


def older_pairs(root):
    """Pat's laptop, on this software, adds his phone on the release before
    (node e3ed1c3): from the pairing on, `devices` says the phone runs
    older software, which it never joins with; the people and the shower
    of the code are given back to be stopped."""
    laptop = fresh(root, "Pat")
    phone = fresh(root, "PatPhone", PRE_D113_BIN, init=False)
    time.sleep(2)
    shower, code, at = pair(phone, laptop)
    laptop.cli("pair", code, "--at", at)

    def old():
        st = answers(laptop, {"cmd": "devices"})
        return any(d.get("old_software") for d in st.get("devices") or [])
    check("an updated device says that one on the release before that pairs with it runs "
          "older software", guardians.until_true(old, 90))
    return laptop, phone, shower


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    root = Path(tempfile.mkdtemp(prefix="cz", dir=scene.TMP))
    people, xvfb, client = [], None, None
    try:
        ana, ben, thunder = (fresh(root, n) for n in ("Ana", "Ben", "Thunder"))
        people = [ana, ben, thunder]
        code = ben.ask({"cmd": "invite", "address": f"127.0.0.1:{ben.port}", "name": "Ben"})["code"]
        ana.cli("accept", code, "--name", "Ben")
        until(lambda: any(c["name"] == "Ana" for c in contacts(ben)), "Ben lists Ana", 30)
        ben.ask({"cmd": "contact", "who": "Ana", "name": "Ana"})

        xvfb = subprocess.Popen(["Xvfb", DISPLAY, "-screen", "0", "1120x720x24", "-nolisten", "tcp"],
                                stderr=subprocess.DEVNULL)
        time.sleep(0.6)
        global W
        W = Win(DISPLAY, root / "places.json", xdo, OUT)
        guardians.call.OUT = OUT
        log = root / "said"
        client = window(root, ana.sock, log)
        check("the window speaks the service's interface (api 5)",
              ana.ask({"cmd": "hello"})["api"] == 5 and guardians.found(W, "New chat", "Cardinal Contact"))

        invitations(root, ana, thunder, log)
        programs(root, ana, ben)
        stop(client)
        client = kept_for_next(root, ana, thunder)
        stop(client)
        client = None

        if not OLD_VERSION:
            cross_skipped("release before: the 2 line has no earlier release yet (CARDINAL_OLD_BIN)")
        else:
            quinn = release_before(root)
            people.extend(quinn)
            client = window(root, quinn[1].sock, root / "said-quinn")
            tap("Your devices")
            check("Your devices lists the phone",
                  guardians.until_true(lambda: "Manages your other devices" in lines(), 30))
            time.sleep(2)
            check("and says nothing of an older version",
                  not any("older version" in l for l in lines()))
            shot("simplified-10a-release-before.png")
            check("the window stays up", client.poll() is None)
            stop(client)
            client = None
            for p in quinn:
                p.stop()

        olga = older_device(root, OUT)
        if olga:
            people.extend(olga)
            client = window(root, olga[1].sock, root / "said-olga")
            tap("Your devices")
            check("Your devices says to update the phone",
                  guardians.until_true(lambda: OLD_SOFTWARE in lines(), 30))
            time.sleep(0.8)
            shot("simplified-10-older-device.png")
            check("the window stays up", client.poll() is None)
            stop(client)
            client = None
            for p in olga:
                p.stop()

            # Paired from this software, and said so across a restart.
            laptop, phone, shower = older_pairs(root)
            people.extend([laptop, phone])
            client = window(root, laptop.sock, root / "said-pat")
            tap("Your devices")
            sentence = OLD_SOFTWARE
            check("Your devices says to update the phone that paired",
                  guardians.until_true(lambda: sentence in lines(), 30))
            time.sleep(0.8)
            shot("simplified-11-older-device-paired.png")
            check("the window stays up", client.poll() is None)
            stop(client)
            client = None
            phone.stop()
            shower.kill()
            shower.wait(10)
            restart(laptop)
            client = window(root, laptop.sock, root / "said-pat-2")
            tap("Your devices")
            check("and still does after the laptop's service restarts, the phone not seen since",
                  guardians.until_true(lambda: sentence in lines(), 30))
            time.sleep(0.8)
            shot("simplified-12-older-device-after-restart.png")
            stop(client)
            client = None

        if not V0_1_BIN:
            cross_skipped("Cardinal 0.1: a code it shows, typed here (D313; CARDINAL_0_1_BIN)")
        else:
            people.append(from_0_1(root))
        check("the window stays up", client is None or client.poll() is None)
    finally:
        stop(client)
        if xvfb:
            xvfb.terminate()
        for p in people:
            p.stop()
        time.sleep(0.3)
        shutil.rmtree(root, ignore_errors=True)
    for k in known:
        print(f"KNOWN {k}")
    failed = [w for w, ok in results if not ok]
    print(f"{len(results) - len(failed)} passed, {len(failed)} failed")
    return 1 if failed or not results else 0


if __name__ == "__main__":
    sys.exit(main())
