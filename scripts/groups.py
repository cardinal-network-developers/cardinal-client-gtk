#!/usr/bin/env python3
"""Groups and introductions, by real clicks: a new group made in the
window, offered to two people who join, its conversation saying who wrote
each message, the people in it, and an introduction waiting above the list,
said yes to, that connects two people who say how they met. Then what a
group is told of this person's always-on device: a group with someone in it
they have not connected with asks first and is joined with either answer,
someone new there is told of and sharing is kept or stopped, and the same
choice is made later in About the group. An always-on device that is new is
offered to her groups once, ticked where it is shared already. A host is
named unasked only in a relationship (D166, which replaced D75): Family,
where everyone else is her contact, is not shown it, and comes unticked;
ticked, Share shares it there.
Someone who leaves a group is no longer counted in it. Refusing someone who
is in a group that sees the address asks about that then, and Stop sharing
it there empties what the group sees; once Bo, refused, is added to a
group of hers, her window says someone she refused is in it, naming
nobody, until her OK (D179). Then D89, the Test Group story: Ana
owns a group with Kids and Claude, who are her contacts and not each
other's. Details says how she reaches each. Leaving, she is asked who looks
after it, Leave greyed until someone is ticked, and told with "may" that her
devices have been passing their messages on, with Introduce them first and
Leave anyway. Once she has left, Kids's window says nothing connects him
with Claude, above the field and in Details; and Ana comes back from Groups
you left. Judged by what the services hold. Same isolation as scene.py.

    scripts/groups.py [shots-directory]

GROUPS_PROBE stops it at a screenshot, for finding where things are: `new`
at the New group dialog, `members` at About the group, `asks` at a group
that asks first, `told` at someone new, `about` at the choice in About,
`left` at a group someone has left, `device` at an always-on device that is
new, `refuse` at About someone to refuse, `refused` at what is asked once
they are, and `leaving` at Who looks after Test Group?.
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
from drive import click, key, shot, type_text, xdo
import guardians
from words import Win
import scene
from scene import CLIENT, Person, until

OUT = Path(out_arg or scene.HERE / "shots")
PROBE = os.environ.get("GROUPS_PROBE")
# Clicked by their words (scripts/words.py).
def tap(words, window="Cardinal Contact", nth=0):
    guardians.tap(drive.W, words, window, nth=nth)


def tap_text(words):
    """Clicks the line that shows `words`: a tick's own words."""
    end = time.time() + 20
    while time.time() < end:
        hits = guardians.found(drive.W, words, "Cardinal Contact", label=True)
        if hits:
            time.sleep(0.5)
            again = guardians.found(drive.W, words, "Cardinal Contact", label=True)
            if again and (again[0]["x"], again[0]["y"]) == (hits[0]["x"], hits[0]["y"]):
                click((int(hits[0]["x"]), int(hits[0]["y"])))
                return
        time.sleep(0.2)
    raise SystemExit(f"no line shows {words!r}")


results = []


def check(what, ok):
    results.append((what, bool(ok)))
    print(("PASS  " if ok else "FAIL  ") + what, flush=True)


def said(p, group):
    r = p.ask({"cmd": "messages", "group": group})
    return [(m.get("from"), m["text"]) for m in r.get("messages", [])]


def meet(inviter, them, inviter_called, called):
    code = inviter.ask({"cmd": "invite", "address": f"127.0.0.1:{inviter.port}", "name": inviter_called})["code"]
    them.cli("accept", code, "--name", inviter_called)
    until(lambda: any(c["name"] == them.name for c in inviter.ask({"cmd": "contacts"})["contacts"]),
          f"{inviter.name} lists {them.name}")
    who = next(c for c in inviter.ask({"cmd": "contacts"})["contacts"] if c["name"] == them.name)
    inviter.ask({"cmd": "contact", "who": who["identity"], "name": called})


def reach(p, name):
    """What a group or an offer says of this person's always-on device."""
    all = p.ask({"cmd": "groups"})
    return next((g["reach"] for g in all["groups"] + all["offers"] if g["name"] == name), None)


def joined(p, name):
    return any(g["name"] == name for g in p.ask({"cmd": "groups"})["groups"])


# The new device question's button (src/model.rs, SHARE).
model_share = "Share"


def always_on(ana, bo, root, people):
    """Ana has an always-on device. Bo adds her to groups with Eve, whom she
    has not connected with: the window asks before the group is shown the
    device's address, and joins with either answer. Fay and Gil are added
    later: Ana is told of each, keeps sharing for one and stops for the
    other. In About the group she shares again, and stops."""
    eve, fay, gil = (Person(root, n) for n in ("Eve", "Fay", "Gil"))
    people += [eve, fay, gil]
    for p in (eve, fay, gil):
        p.cli("init", "--yes", "--name", p.name)
        until(lambda: p.ask({"cmd": "status"}).get("mounted"), f"{p.name} mounts")
        meet(bo, p, "Bo", p.name)
    at = f"127.0.0.1:{ana.port}"
    hosted = ana.ask({"cmd": "host", "addresses": [at]})
    check("Ana has an always-on device", hosted.get("ok"))
    # It is new: her groups are offered it once. A host is named unasked
    # only in a relationship (D166): though everyone else in Family is her
    # contact, it is not shown there until she says, and Family comes
    # unticked, as the service says it is not shared.
    until(lambda: guardians.found(drive.W, model_share, "Cardinal Contact"), "the new device is offered to her groups", 30)
    time.sleep(2.5)
    check("a new always-on device names itself in no group, though everyone else is a contact (D166)",
          reach(ana, "Family")["shared"] is False)
    shot(OUT / "groups-6b-new-device.png")
    if PROBE == "device":
        raise SystemExit(0)
    check("the question lists Family to tick", guardians.found(drive.W, "Family", "Cardinal Contact"))
    tap("Family")
    time.sleep(0.5)
    tap(model_share)
    until(lambda: reach(ana, "Family")["shared"] is True, "ana shares it with Family", 20)
    check("ticked, Share shows Family the always-on device", True)
    time.sleep(1.5)

    def offered(name):
        made = bo.ask({"cmd": "group-create", "name": name, "people": ["Ana", "Eve"]})
        until(lambda: (reach(ana, name) or {}).get("ask"), f"ana is offered {name}, and asked", 30)
        time.sleep(1.5)
        return made["group"]

    offered("Club")
    r = reach(ana, "Club")
    check("the service says to ask, of whom, and of what", r["who"] == ["Eve"] and r["what"] == [at])
    shot(OUT / "groups-7-asks.png")
    if PROBE == "asks":
        raise SystemExit(0)
    tap("Join without sharing it")
    until(lambda: joined(ana, "Club"), "ana joins Club", 20)
    time.sleep(1)
    r = reach(ana, "Club")
    check("Join without sharing it joins, and the group is not shown the address",
          r["shared"] is False and r["ask"] is False)

    # Joined with no answer, the service takes it as a no (D166): joined,
    # and the group is not shown the address.
    quiet = offered("Quiet")
    plain = ana.ask({"cmd": "group-join", "group": quiet})
    until(lambda: joined(ana, "Quiet"), "ana joins Quiet with no answer", 20)
    r = reach(ana, "Quiet")
    check("joined with no answer, the answer is a no (D166): not shown the address",
          plain.get("ok") is not False and r["shared"] is False and r["ask"] is False)

    offered("Choir")
    tap("Join and share it")
    until(lambda: joined(ana, "Choir") and reach(ana, "Choir")["shared"], "ana joins Choir, sharing", 20)
    check("Join and share it joins, and the group is shown the address",
          reach(ana, "Choir")["shared"] is True and reach(ana, "Club")["shared"] is False)
    time.sleep(1)
    shot(OUT / "groups-8-joined.png")

    choir = next(g["group"] for g in bo.ask({"cmd": "groups"})["groups"] if g["name"] == "Choir")
    for who, answer, at_button in (("Fay", True, "Keep sharing it"), ("Gil", False, "Stop sharing it")):
        bo.ask({"cmd": "group-add", "group": choir, "people": [who]})
        until(lambda: reach(ana, "Choir")["added"] == [who], f"ana is to be told of {who}", 30)
        time.sleep(1.5)
        shot(OUT / f"groups-9-told-of-{who.lower()}.png")
        if PROBE == "told":
            raise SystemExit(0)
        check(f"nothing is answered for her about {who}", reach(ana, "Choir")["shared"] is True)
        tap(at_button)
        until(lambda: reach(ana, "Choir")["added"] == [], f"ana has answered about {who}", 20)
        r = reach(ana, "Choir")
        if answer:
            check("Keep sharing it keeps the address shown, and she is not told again", r["shared"] is True)
        else:
            check("Stop sharing it empties what the group is shown", r["shared"] is False)
    time.sleep(1)

    # The same choice later, in About the group. Choir comes first once
    # something is said in it.
    bo.ask({"cmd": "say", "group": choir, "text": "hello choir"})
    until(lambda: ana.ask({"cmd": "groups"})["groups"][0]["name"] == "Choir", "choir is first", 20)
    time.sleep(1.5)
    tap("Choir")
    time.sleep(0.8)
    tap("Details")
    time.sleep(0.8)
    shot(OUT / "groups-10-about.png")
    if PROBE == "about":
        raise SystemExit(0)
    tap_text("Share my always-on device with this group")
    until(lambda: reach(ana, "Choir")["shared"] is True, "sharing from About the group", 15)
    check("About the group shares the always-on device with it", True)
    time.sleep(1)
    shot(OUT / "groups-11-about-shared.png")
    tap_text("Share my always-on device with this group")
    until(lambda: reach(ana, "Choir")["shared"] is False, "sharing stopped from About the group", 15)
    check("and stops sharing it", True)


def someone_leaves(ana, cy, family):
    """Cy leaves Family. The service goes on listing him, as having left,
    and counts two in it; the window shows him beneath its members."""
    cy.ask({"cmd": "group-leave", "group": family})
    in_family = lambda: next(g for g in ana.ask({"cmd": "groups"})["groups"] if g["group"] == family)
    until(lambda: in_family()["members"] == 2, "ana sees that cy left", 30)
    members = ana.ask({"cmd": "group-members", "group": family})["members"]
    check("someone who left is not counted in the group, and is listed as having left",
          [m["name"] for m in members if m.get("left")] == ["Cy"] and len(members) == 3)
    time.sleep(1.5)
    tap("Details")
    time.sleep(0.6)
    tap("Family")
    time.sleep(0.8)
    tap("Details")
    time.sleep(1)
    shot(OUT / "groups-12-left.png")


def refusing(ana, bo, client):
    """Ana refuses Bo, who is in Family, where her always-on device is
    shared. The service answers with the group, the window asks about it
    then, and Stop sharing it there empties what Family is shown."""
    check("Family is shown the always-on device", reach(ana, "Family")["shared"] is True)
    bo.ask({"cmd": "say", "who": "Ana", "text": "see you"})
    first = lambda: (ana.ask({"cmd": "conversations"})["conversations"] or [{}])[0]
    until(lambda: first().get("name") == "Bo" and (first().get("last") or {}).get("text") == "see you",
          "bo writes to ana", 20)
    time.sleep(1.5)
    tap("Details")
    time.sleep(0.5)
    tap("Bo")
    time.sleep(0.8)
    tap("Details")
    time.sleep(0.8)
    shot(OUT / "groups-13-about-bo.png")
    if PROBE == "refuse":
        raise SystemExit(0)
    tap("Refuse Bo…")
    time.sleep(0.5)
    tap("Refuse")
    refused = lambda: any(c["name"] == "Bo" and c.get("refused")
                          for c in ana.ask({"cmd": "contacts", "all": True})["contacts"])
    until(refused, "ana refuses bo", 10)
    time.sleep(1.5)
    shot(OUT / "groups-14-refused.png")
    if PROBE == "refused":
        raise SystemExit(0)
    check("refusing someone leaves what the group is shown for her to say",
          reach(ana, "Family")["shared"] is True)
    tap("Stop sharing it there")
    until(lambda: reach(ana, "Family")["shared"] is False, "ana stops sharing with Family", 15)
    check("Stop sharing it there empties what the group is shown", client.poll() is None)
    time.sleep(1)
    shot(OUT / "groups-15-stopped.png")


def refused_added(ana, bo, dee):
    """Dee makes Book club with Ana, who joins, and then adds Bo, whom Ana
    refused. Ana's window tells her someone she refused is in it, naming
    nobody (D179), until her OK says she saw it (`group-refused-seen`)."""
    def ident(p, name):
        return bytes.fromhex(next(c["identity"] for c in p.ask({"cmd": "contacts"})["contacts"]
                                  if c["name"].lower() == name.lower()))

    def book():
        return next((g for g in ana.ask({"cmd": "groups"})["groups"] if g["name"] == "Book club"), {})

    made = dee.ask({"cmd": "group-create", "name": "Book club", "people": [ident(dee, "Ana")]})
    until(lambda: any(o["group"] == made["group"] for o in ana.ask({"cmd": "groups"})["offers"]),
          "ana is offered book club", 30)
    ana.ask({"cmd": "group-join", "group": made["group"]})
    until(lambda: joined(ana, "Book club"), "ana joins book club", 30)
    check("before, nobody she refused is in it", not book().get("refused"))
    dee.ask({"cmd": "group-add", "group": made["group"], "people": [ident(dee, "Bo")]})
    check("Dee adds Bo, whom she refused: the service says so, counted (D179)",
          guardians.until_true(lambda: book().get("refused") == 1 and book().get("refused_added"), 60))
    told = "1 person you refused is in Book club."
    lines = lambda: guardians.lines(drive.W, "Cardinal Contact")
    check("her window says so above the chats, naming nobody",
          guardians.until_true(lambda: told in lines(), 20))
    time.sleep(0.5)
    shot(OUT / "groups-15b-refused-added.png")
    tap("OK")
    check("OK says she saw it: the service no longer says it was added",
          guardians.until_true(lambda: not book().get("refused_added"), 20))
    check("and the window no longer tells it, while the count stands",
          guardians.until_true(lambda: told not in lines(), 20) and book().get("refused") == 1)


def tap_dialog(words):
    """Clicks the rightmost of what shows `words`: in a dialog over the
    window, not the chat of the same name in the list beside it."""
    end = time.time() + 20
    while time.time() < end:
        hits = guardians.found(drive.W, words, "Cardinal Contact")
        if hits:
            p = max(hits, key=lambda h: h["x"])
            time.sleep(0.5)
            again = [h for h in guardians.found(drive.W, words, "Cardinal Contact") if h["x"] == p["x"]]
            if again and again[0]["y"] == p["y"]:
                click((int(p["x"]), int(p["y"])))
                return
        time.sleep(0.2)
    raise SystemExit(f"no dialog shows {words!r}")


def member(p, group, name):
    ms = p.ask({"cmd": "group-members", "group": group})["members"]
    return next((m for m in ms if m["name"] == name), {})


def owner_leaves(ana, kids, claude, window):
    """D89, the Test Group story, in Ana's window and then Kids's."""
    lines = lambda: guardians.lines(drive.W, "Cardinal Contact")
    g = ana.ask({"cmd": "group-create", "name": "Test Group", "people": ["Kids", "Claude"]})["group"]
    for p in (kids, claude):
        until(lambda: any(o["name"] == "Test Group" for o in p.ask({"cmd": "groups"})["offers"]),
              f"{p.name} is offered Test Group", 30)
        p.ask({"cmd": "group-join", "group": g})
    kids.ask({"cmd": "say", "group": g, "text": "hi claude"})
    until(lambda: ("Kids", "hi claude") in said(claude, g), "kids's message reaches claude through ana", 40)
    claude.ask({"cmd": "say", "group": g, "text": "hi kids"})
    until(lambda: ("Claude", "hi kids") in said(kids, g), "and back", 40)
    check("Kids reaches Claude through Ana", member(kids, g, "Claude").get("through") == "Ana")

    time.sleep(1.5)
    tap("Test Group")
    time.sleep(0.8)
    tap("Details")
    check("Details says how Ana reaches each member",
          guardians.until_true(lambda: lines().count("Contact") == 2, 10))
    shot(OUT / "groups-16-test-group.png")

    # Leaving: who looks after it, and whom her devices passed messages between.
    tap("Leave group…")
    asked = guardians.until_true(lambda: "Who looks after Test Group?" in lines(), 10)
    check("an owner leaving is asked who looks after the group", asked)
    warning = ("Your devices have been passing messages between Claude and Kids, and neither has "
               "named a host in Test Group. They may not reach each other once you leave.")
    flipped = warning.replace("Claude and Kids", "Kids and Claude")
    check("and is told, with may, whom her devices have been passing messages between",
          guardians.until_true(lambda: warning in lines() or flipped in lines(), 5))
    check("Leave anyway is greyed until someone is ticked",
          guardians.found(drive.W, "Leave anyway", "Cardinal Contact", sensitive=False)
          and not guardians.found(drive.W, "Leave anyway", "Cardinal Contact"))
    shot(OUT / "groups-17-who-looks-after.png")
    if PROBE == "leaving":
        raise SystemExit(0)
    # Both are her contacts the group introduces: Introduce them first is
    # offered, and introduces them, and nothing is left.
    if all(member(ana, g, n).get("introduce") for n in ("Kids", "Claude")):
        tap("Introduce them first")
        introduced = lambda p: any(i.get("from") == "Ana" for i in p.ask({"cmd": "introductions"})["introductions"])
        check("Introduce them first introduces them, and leaves nothing",
              guardians.until_true(lambda: introduced(kids) or introduced(claude), 20)
              and not member(kids, g, "Ana").get("left"))
        time.sleep(1)
        tap("Leave group…")
        guardians.until_true(lambda: "Who looks after Test Group?" in lines(), 10)
    else:
        check("Introduce them first is left out where the group does not introduce them",
              not guardians.found(drive.W, "Introduce them first", "Cardinal Contact"))
    tap_dialog("Kids")
    check("a tick un-greys Leave anyway",
          guardians.until_true(lambda: guardians.found(drive.W, "Leave anyway", "Cardinal Contact"), 5))
    tap("Leave anyway")
    until(lambda: member(kids, g, "Ana").get("left") is True, "kids sees that ana left", 30)
    until(lambda: member(kids, g, "You").get("role") == "admin", "kids looks after it", 30)
    check("Leave anyway leaves, with the one ticked made its admin", True)
    time.sleep(2)
    shot(OUT / "groups-18-left.png")
    check("Groups you left lists Test Group, with Rejoin",
          guardians.until_true(lambda: "Groups you left" in lines()
                               and guardians.found(drive.W, "Rejoin", "Cardinal Contact"), 15))

    # In Kids's window: nothing connects him with Claude now, and it says so.
    until(lambda: member(kids, g, "Claude").get("reach") == "none", "kids has no way to claude", 30)
    window(kids)
    time.sleep(2)
    tap("Test Group")
    line = "You can't reach Claude right now: nobody in Test Group connects you."
    check("Kids's conversation says, above the field, that nothing connects him with Claude",
          guardians.until_true(lambda: line in lines(), 15))
    tap("Details")
    check("and Details says Can't reach of Claude",
          guardians.until_true(lambda: "Can't reach" in lines(), 10))
    time.sleep(0.8)
    shot(OUT / "groups-19-no-route.png")

    # Ana comes back, from Groups you left.
    window(ana)
    time.sleep(2)
    tap("Rejoin")
    mine = lambda: any(x["group"] == g for x in ana.ask({"cmd": "groups"})["groups"])
    if not guardians.until_true(mine, 20):
        said_file = Path(os.environ["CARDINAL_UI_SAID"])
        print("said:", said_file.read_text() if said_file.exists() else "nothing", flush=True)
        print("rejoin:", ana.ask({"cmd": "groups"}).get("rejoin"), flush=True)
    check("Rejoin takes Ana back into Test Group", mine())
    until(lambda: member(kids, g, "Ana").get("left") is False, "kids sees ana back", 60)
    check("Rejoin takes Ana back into Test Group, still its owner",
          member(kids, g, "Ana").get("role") == "owner")
    check("and Groups you left is empty again",
          guardians.until_true(lambda: "Groups you left" not in lines(), 15))
    time.sleep(1)
    shot(OUT / "groups-20-back.png")


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    root = Path(tempfile.mkdtemp(prefix="cgg", dir=scene.TMP))
    people, xvfb, client = [], None, None
    try:
        ana, bo, cy, dee = (Person(root, n) for n in ("Ana", "Bo", "Cy", "Dee"))
        people = [ana, bo, cy, dee]
        for p in people:
            p.cli("init", "--yes", "--name", p.name)
            until(lambda: p.ask({"cmd": "status"}).get("mounted"), f"{p.name} mounts")
        meet(ana, bo, "Ana", "Bo")
        meet(ana, cy, "Ana", "Cy")
        meet(bo, dee, "Bo", "Dee")

        xvfb = subprocess.Popen(["Xvfb", drive.DISPLAY, "-screen", "0", "1120x720x24", "-nolisten", "tcp"],
                                stderr=subprocess.DEVNULL)
        time.sleep(0.6)
        env = {**os.environ, "DISPLAY": drive.DISPLAY, "GDK_BACKEND": "x11", "GSK_RENDERER": "cairo",
               "CARDINAL2_SOCKET": str(ana.sock), "NO_AT_BRIDGE": "1", "XDG_DATA_HOME": str(Path(root) / "data"),
               "CARDINAL_UI_ALWAYS_ACTIVE": "1", "XDG_CACHE_HOME": str(root / "cache"),
               "CARDINAL_UI_PLACES": str(root / "places.json")}
        drive.W = Win(drive.DISPLAY, root / "places.json", xdo, OUT)
        guardians.call.OUT = OUT
        env.pop("WAYLAND_DISPLAY", None)
        os.environ["CARDINAL_UI_SAID"] = env["CARDINAL_UI_SAID"] = str(root / "said.txt")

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
            client = subprocess.Popen([CLIENT], env={**env, "CARDINAL2_SOCKET": str(p.sock)},
                                      stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
            time.sleep(2)
            win = xdo("search", "--name", "^Cardinal Contact$").split()
            if win:
                xdo("windowfocus", win[0])

        window(ana)
        shot(OUT / "groups-0-list.png")

        # A conversation with Bo is open, with messages in it, when the
        # group is made. The first of his two is never the list's preview.
        for text in ("only between us", "and this"):
            bo.ask({"cmd": "say", "who": "Ana", "text": text})
        last = lambda: next((c.get("last") or {}).get("text") for c in ana.ask({"cmd": "conversations"})
                            ["conversations"] if c["name"] == "Bo")
        until(lambda: last() == "and this", "bo writes to ana", 20)
        time.sleep(1.5)
        tap("Bo")
        lines = lambda: guardians.lines(drive.W, "Cardinal Contact")
        check("the conversation with Bo shows his messages",
              guardians.until_true(lambda: "only between us" in lines(), 10))

        tap("New chat")
        time.sleep(0.6)
        tap("New group")
        time.sleep(0.8)
        shot(OUT / "groups-1-new.png")
        if PROBE == "new":
            return 0
        tap("Name", "New group")
        type_text("Family")
        tap("Bo", "New group", nth=-1)
        tap("Cy", "New group", nth=-1)
        shot(OUT / "groups-2-picked.png")
        tap("Make group", "New group")
        made = lambda: ana.ask({"cmd": "groups"})["groups"]
        until(lambda: made(), "the group is made", 10)
        g = made()[0]
        check("New group makes a group of three", g["name"] == "Family" and g["members"] == 3)
        # It opens on its own conversation, which has nothing in it yet:
        # nothing of Bo's is left on show.
        check("a new group opens on its own empty conversation, nothing of the one open before",
              guardians.until_true(lambda: {"No messages yet", "Message Family"} <= set(lines()), 10)
              and guardians.until_true(lambda: "only between us" not in lines(), 3))
        shot(OUT / "groups-2b-new-empty.png")
        for p in (bo, cy):
            until(lambda: p.ask({"cmd": "groups"})["offers"], f"{p.name} is offered it", 20)
            o = p.ask({"cmd": "groups"})["offers"][0]
            check(f"{p.name} is offered it by Ana", o["from"] == "Ana" and o["name"] == "Family")
            p.ask({"cmd": "group-join", "group": o["group"]})
        group = g["group"]
        bo.ask({"cmd": "say", "group": group, "text": "hi from bo"})
        until(lambda: ("Bo", "hi from bo") in said(ana, group), "bo's message", 20)
        time.sleep(1.2)
        shot(OUT / "groups-3-opened.png")
        type_text("hello all")
        key("Return")
        until(lambda: ("Ana", "hello all") in said(cy, group), "ana's message reaches cy", 20)
        check("a message typed in a group reaches everyone, saying who", True)
        check("Cy sees Bo's message by the name Ana gave him", ("Bo", "hi from bo") in said(cy, group))
        tap("Details")
        time.sleep(0.8)
        shot(OUT / "groups-4-members.png")
        if PROBE == "members":
            return 0
        # Taking someone out, and changing a role, are scripts/succession.py.
        tap("Details")

        # Bo introduces Dee to Ana: it waits above the list until Ana says yes.
        bo.ask({"cmd": "introduce", "who": "Dee", "to": "Ana"})
        until(lambda: ana.ask({"cmd": "introductions"})["introductions"], "the introduction", 20)
        time.sleep(3)
        shot(OUT / "groups-5-introduction.png")
        tap("Meet")
        until(lambda: dee.ask({"cmd": "introductions"})["introductions"], "dee hears ana said yes", 20)
        i = dee.ask({"cmd": "introductions"})["introductions"][0]
        dee.ask({"cmd": "introduction-accept", "id": i["id"]})
        known = lambda: [c for c in ana.ask({"cmd": "contacts"})["contacts"] if c["name"].lower() == "dee"]
        until(known, "ana and dee are contacts", 20)
        met = known()[0]["met"]
        check("Meet connects two people introduced", met["how"] == "introduced" and met["by"] == "Bo")
        time.sleep(1.2)
        shot(OUT / "groups-6-after.png")
        always_on(ana, bo, root, people)
        someone_leaves(ana, cy, group)
        refusing(ana, bo, client)
        refused_added(ana, bo, dee)
        kids, claude = Person(root, "Kids"), Person(root, "Claude")
        people += [kids, claude]
        for p in (kids, claude):
            p.cli("init", "--yes", "--name", p.name)
            until(lambda: p.ask({"cmd": "status"}).get("mounted"), f"{p.name} mounts")
        meet(ana, kids, "Ana", "Kids")
        meet(ana, claude, "Ana", "Claude")
        owner_leaves(ana, kids, claude, window)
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
