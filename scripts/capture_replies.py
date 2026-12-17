#!/usr/bin/env python3
"""Captures what a real service answers to the requests the window asks
typed, as the bytes it sent, for the test that reads each the old way, by
name, and the typed way, and compares what the window would show
(`src/same_reading.rs`). Not a drive: no window is started.

    scripts/capture_replies.py [out-directory]   (default tests/replies)

Each reply is kept as <name>.bin. The people and what they do are chosen
so that the replies hold optional fields both given and left out: a
conversation with a last message and one without, a message that replies,
is edited, has a reaction and a file and one that has none of them, a
group's message with who wrote it, a call ringing, live, in a group with
who rings, and how one ended, folders of people, of groups and plain ones.
CARDINAL2_BIN picks the service, as in every drive.
"""
import os
import sys
import tempfile
import time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import api  # noqa: E402
import scene  # noqa: E402
from scene import Person, until  # noqa: E402

HERE = Path(__file__).resolve().parent.parent
OUT = Path(sys.argv[1]) if len(sys.argv) > 1 else HERE / "tests/replies"


def raw(p, req):
    """The reply's bytes, one message: the whole answer of these requests
    fits in one."""
    _, msg = api.encode_request(req)
    with api.connect(p.sock) as s:
        s.send(msg)
        return s.recv(api.MAX_MESSAGE + 1)


def keep(name, p, req):
    b = raw(p, req)
    (OUT / f"{name}.bin").write_bytes(b)
    print(f"{name}: {len(b)} bytes, {api.decode_reply(api.BY_NAME[req['cmd']], b)}"[:300])
    return b


def meet(a, b, b_calls_a):
    code = a.ask({"cmd": "invite", "address": f"127.0.0.1:{a.port}", "name": a.name})["code"]
    b.cli("accept", code, "--name", b_calls_a)
    until(lambda: any(c["connected"] for c in a.ask({"cmd": "contacts"})["contacts"]),
          f"{a.name} meets {b.name}")
    until(lambda: any(c["connected"] for c in b.ask({"cmd": "contacts"})["contacts"]),
          f"{b.name} meets {a.name}")


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    root = tempfile.mkdtemp(prefix="cr", dir=scene.TMP)
    people = []
    try:
        ana, ben, cy = Person(root, "Ana"), Person(root, "Ben"), Person(root, "Cy")
        people = [ana, ben, cy]
        for p in people:
            p.cli("init", "--yes", "--name", p.name)
            until(lambda: p.ask({"cmd": "status"}).get("mounted"), f"{p.name} mounts")
        keep("hello", ana, {"cmd": "hello"})
        meet(ana, ben, "Ana")
        meet(ana, cy, "Ana")
        # Ben and Ana talk; Cy says nothing, so Ana's conversation with Cy
        # has no last message.
        ben.cli("say", "Ana", "lunch?")
        until(lambda: ana.ask({"cmd": "messages", "who": "Ben"})["messages"], "it arrives")
        lunch = ana.ask({"cmd": "messages", "who": "Ben"})["messages"][0]["id"]
        photo = Path(root) / "photo.jpg"
        photo.write_bytes(b"\xff\xd8\xff\xe0" + b"\0" * 64)
        keep("say", ana, {"cmd": "say", "who": "Ben", "text": "yes, at noon", "reply_to": lunch})
        ana.ask({"cmd": "react", "who": "Ben", "id": lunch, "text": "👍"})
        ana.ask({"cmd": "say", "who": "Ben", "text": "", "attach": [str(photo)]})
        typo = ana.ask({"cmd": "say", "who": "Ben", "text": "see you tmrw"})
        mine = [m for m in ana.ask({"cmd": "messages", "who": "Ben"})["messages"] if m["mine"]]
        ana.ask({"cmd": "edit-message", "who": "Ben", "id": mine[-1]["id"], "text": "see you tomorrow"})
        del typo
        until(lambda: len(ben.ask({"cmd": "messages", "who": "Ana"})["messages"]) >= 4, "all four arrive")
        ben.cli("say", "Ana", "great")
        until(lambda: len(ana.ask({"cmd": "messages", "who": "Ben"})["messages"]) >= 5, "and the last")
        # A group, with a message from someone in it.
        g = ana.ask({"cmd": "group-create", "name": "Family", "people": ["Ben", "Cy"]})["group"]
        until(lambda: any(o["name"] == "Family" for o in ben.ask({"cmd": "groups"}).get("offers", [])),
              "Ben is offered Family")
        until(lambda: any(o["name"] == "Family" for o in cy.ask({"cmd": "groups"}).get("offers", [])),
              "Cy is offered Family")
        # Cy is offered it and has not answered: an offer.
        keep("groups-offered", cy, {"cmd": "groups"})
        ben.ask({"cmd": "group-join", "group": g})
        until(lambda: any(gr["name"] == "Family" for gr in ben.ask({"cmd": "groups"})["groups"]), "Ben joins")
        ben.ask({"cmd": "say", "group": g, "text": "hello all"})
        until(lambda: ana.ask({"cmd": "messages", "group": g})["messages"], "the group's message arrives")
        keep("conversations", ana, {"cmd": "conversations"})
        keep("contacts", ana, {"cmd": "contacts"})
        keep("contacts-ben", ben, {"cmd": "contacts"})
        keep("groups", ana, {"cmd": "groups"})
        keep("messages", ana, {"cmd": "messages", "who": "Ben"})
        keep("messages-page", ana, {"cmd": "messages", "who": "Ben", "limit": 2})
        keep("messages-group", ana, {"cmd": "messages", "group": g})
        keep("messages-none", ana, {"cmd": "messages", "who": "Cy"})
        keep("mark-read", ana, {"cmd": "mark-read", "who": "Ben"})
        keep("say-refused", ana, {"cmd": "say", "who": "Nobody", "text": "hi"})
        # Files: the top, the folders of people and of groups, and one
        # shared with Ben with a file of his.
        plan = Path(root) / "plan.txt"
        plan.write_text("the plan\n")
        ben.ask({"cmd": "put", "from": str(plan), "to": "People/Ana"})
        ana.ask({"cmd": "put", "from": str(plan), "to": ""})
        ana.ask({"cmd": "mkdir", "path": "Trip"})
        until(lambda: any(f["name"] == "plan.txt" for f in
                          ana.ask({"cmd": "files", "path": "People/Ben"}).get("files", [])),
              "Ben's file arrives")
        keep("files-top", ana, {"cmd": "files", "path": ""})
        keep("files-people", ana, {"cmd": "files", "path": "People"})
        keep("files-groups", ana, {"cmd": "files", "path": "Groups"})
        keep("files-ben", ana, {"cmd": "files", "path": "People/Ben"})
        # Calls: none, ringing, calling, live, how one ended, and in a group.
        keep("call-none", ana, {"cmd": "call"})
        ana.ask({"cmd": "call-start", "who": "Ben", "format_names": ["voice 1", "video vp8 1"]})
        until(lambda: (ben.ask({"cmd": "call"})["call"] or {}).get("state") == "ringing", "it rings")
        keep("call-calling", ana, {"cmd": "call"})
        keep("call-ringing", ben, {"cmd": "call"})
        ben.ask({"cmd": "call-answer", "format_names": ["voice 1"]})
        until(lambda: (ana.ask({"cmd": "call"})["call"] or {}).get("state") == "live", "answered")
        time.sleep(1.2)
        keep("call-live", ana, {"cmd": "call"})
        keep("call-live-ben", ben, {"cmd": "call"})
        ana.ask({"cmd": "call-end"})
        until(lambda: ben.ask({"cmd": "call"})["call"] is None, "hung up")
        keep("call-ended", ana, {"cmd": "call"})
        keep("call-ended-ben", ben, {"cmd": "call"})
        ana.ask({"cmd": "call-start", "group": g})
        until(lambda: (ben.ask({"cmd": "call"})["call"] or {}).get("state") == "ringing", "the group rings")
        keep("call-group-calling", ana, {"cmd": "call"})
        keep("call-group-ringing", ben, {"cmd": "call"})
        ben.ask({"cmd": "call-answer", "format_names": ["voice 1"]})
        until(lambda: (ana.ask({"cmd": "call"})["call"] or {}).get("state") == "live", "the group answers")
        time.sleep(1.2)
        keep("call-group-live", ana, {"cmd": "call"})
        # Cy, offered the group and not in it, is rung too: answering joins.
        keep("call-group-cy", cy, {"cmd": "call"})
        # Leaving a group's call leaves it to the others: each leaves.
        ana.ask({"cmd": "call-end"})
        cy.ask({"cmd": "call-end"})
        ben.ask({"cmd": "call-end"})
        until(lambda: ben.ask({"cmd": "call"})["call"] is None, "the group call ends")
        keep("call-group-ended", ben, {"cmd": "call"})
        keep("groups-after-call", ana, {"cmd": "groups"})
        print("captured", len(list(OUT.glob("*.bin"))), "replies into", OUT)
    finally:
        for p in people:
            p.stop()


if __name__ == "__main__":
    main()
