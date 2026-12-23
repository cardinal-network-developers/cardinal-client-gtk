"""A program of the drives' own at the application interface (apps.md, "The
application interface"): records by number, in the base encoding, over the
service's application socket, beside its control socket (`s-apps` for
`s`). It implements one small document, Guests, as the node's own tests do
(`crates/cardinal/tests/applications.rs`, `guests`), so that it can start
spaces, share them, and ask the person through their window: `share`,
`unshare` (12) and `set-role` (13) (D321), `propose` (14) (D318), and
`hand-on` (16, round 1220c).

A request that asks the person is sent with `send` and its reply read with
`recv` once the person has answered, in the window or by the interface.
"""
import select
import time
from pathlib import Path

import api

# The kinds the window draws as cards: a link (`basics/links.md`) and a
# letter's heading (`basics/mail.md`), named by the hash of each draft's
# name until they are published (src/programs.rs `link_kind`, whose test
# holds these values).
LINK_KIND = bytes.fromhex("643e1cafbbec81ebadc4c443ca91aa38dab92e5f456d33d5060ef269a8bfc075")
LETTER_KIND = bytes.fromhex("e57274eeb2d43d6d0713a99a035ab72c9b6b369ccb264602eced4840af727fe6")

HELLO, APPROVE, NEW_SPACE, SPACES, MEMBERS, SHARE = 1, 3, 4, 5, 6, 11
UNSHARE, SET_ROLE, PROPOSE, HAND_ON = 12, 13, 14, 16
WRITE, FILE_PUT, LEAVE, SEND_COPY = 8, 9, 17, 18


def guests():
    """The Guests document: one kind, a guest, with a member field."""
    field = {1: 1, 2: "who", 3: 7}
    guest = {1: 1, 2: "guest", 3: [0], 5: [field]}
    return api.encode({0: 14, 1: "Guests", 2: "Who comes to an event.", 4: {1: True, 2: 0},
                       5: [guest], 6: "Guests.\n"})


def document(title, sentence):
    """A document of one kind, a thing with its words, called `title`."""
    field = {1: 1, 2: "what", 3: 1}
    thing = {1: 1, 2: "thing", 3: [0], 5: [field]}
    return api.encode({0: 14, 1: title, 2: sentence, 4: {1: True, 2: 0},
                       5: [thing], 6: "A thing is one thing.\n"})


def recipes():
    """Recipes: a recipe has its name, and may have a photo."""
    kind = {1: 1, 2: "recipe", 3: [0], 5: [{1: 1, 2: "name", 3: 1}, {1: 2, 2: "photo", 3: 8}]}
    return api.encode({0: 14, 1: "Recipes", 2: "The dishes you cook.", 4: {1: True, 2: 1},
                       5: [kind], 6: "A recipe is one dish.\n"})


def cook(prog, space, name, photo=None):
    """A recipe written in `space`, with the file at `photo` where given:
    its node."""
    fields = {1: name}
    if photo:
        put = prog.ask({0: FILE_PUT, 1: space, 2: str(photo)})
        assert put.get(0) == 0, put
        fields[2] = put[2]
    r = prog.ask({0: WRITE, 1: space, 2: [{0: 32, 1: 1, 2: bytes(16), 3: "", 4: fields}]})
    assert r.get(0) == 0, r
    return r[2][0]


def cooked(prog, space):
    """The names of the recipes in `space`."""
    r = prog.ask({0: 7, 1: space})
    return sorted(f[2] for n in r.get(2) or [] for f in n.get(5) or [] if f[1] == 1)


def socket_of(person):
    return Path(person.sock).with_name(Path(person.sock).name + "-apps")


class Program:
    def __init__(self, person, name="Guests", docs=None):
        self.person = person
        self.s = api.connect(socket_of(person), 120)
        r = self.ask({0: HELLO, 1: name, 2: docs or [guests()]})
        assert r.get(0) == 0, r
        # The documents' names, as the service hashed them.
        self.apps = r[4]
        self.app = r[4][0]

    def send(self, rec):
        self.s.send(api.encode(rec))

    def recv(self):
        got = self.s.recv(api.MAX_MESSAGE + 1)
        if not got:
            raise ConnectionError("the service closed the program's connection")
        return api.decode(got)

    def ask(self, rec):
        self.send(rec)
        return self.recv()

    def close(self):
        self.s.close()

    def spaces(self):
        return self.ask({0: SPACES}).get(2) or []

    def space(self, name):
        """The handle of the space the person calls `name`."""
        return next(s[1] for s in self.spaces() if s.get(2) == name)

    def members(self, space):
        """Each member: (handle, name, role, left)."""
        r = self.ask({0: MEMBERS, 1: space})
        return [(m[1], m.get(2), m.get(3), bool(m.get(5))) for m in r.get(2) or []]

    def member(self, space, name):
        return next(m[0] for m in self.members(space) if m[1] == name)


def question(p, asks=None, secs=40):
    """The question waiting for `p`, of `asks` where given."""
    from scene import until
    found = []

    def waiting():
        qs = p.ask({"cmd": "app-questions"}).get("questions") or []
        found[:] = [q for q in qs if asks in (None, q["asks"])]
        return found
    until(waiting, f"a question for {p.name}", secs)
    return found[0]


def allowed(p, prog, answer=None, secs=40):
    """The program's reply to what it asked, once the person has said yes to
    the question it brought, if any: by `answer(question)`, or by the
    interface. A service that asks for a program once (D366) asks the first
    time alone; one from before, each time."""
    end = time.time() + secs
    while time.time() < end:
        if select.select([prog.s], [], [], 0.1)[0]:
            return prog.recv()
        qs = [q for q in p.ask({"cmd": "app-questions"}).get("questions") or []
              if q["asks"] in ("new-space", "applications")]
        if qs and answer:
            answer(qs[0])
            answer = lambda q: None  # noqa: E731
        elif qs:
            p.ask({"cmd": "app-answer", "id": qs[0]["id"], "yes": True})
    raise SystemExit(f"{p.name}'s program had no reply")


def start(p, prog, name, answer=None, app=None):
    """A new space of the program's, which the person allows."""
    prog.send({0: NEW_SPACE, 1: app or prog.app, 2: name})
    r = allowed(p, prog, answer)
    assert r.get(0) == 0, r
    return r[2]


def share(p, prog, space, who, role="writer"):
    """The program shares `space`; the person picks `who` (their identity,
    as bytes), as `role`."""
    prog.send({0: SHARE, 1: space})
    q = question(p, "share")
    p.ask({"cmd": "app-answer", "id": q["id"], "yes": True, "people": [who],
           "role": role})
    r = prog.recv()
    assert r.get(0) == 0, r
    return r
