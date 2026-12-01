"""A made-up conversation as long as a real one: what two people write each
other over months, many of the messages long, with paragraphs, lists and
links, some of them replies, changed or reacted to, some with a picture or a
file. The same for the same number, so that two measurements compare.
"""
import random
import struct
import sys
import time
import zlib
from pathlib import Path

WORDS = ("the a we it lunch train garden window service message picture folder children bread "
         "Saturday morning plumber letter build release branch test because before after maybe "
         "without nothing something slowly quickly bright small later again together").split()


def png(path, w, h, rng):
    """A picture of its own: colours that do not compress to nothing."""
    base = [rng.randrange(256) for _ in range(3)]
    raw = b"".join(b"\0" + bytes((base[c] + x * (c + 1) // 3 + y) % 256 for x in range(w) for c in range(3))
                   for y in range(h))
    def part(kind, data):
        body = kind + data
        return struct.pack(">I", len(data)) + body + struct.pack(">I", zlib.crc32(body))
    path.write_bytes(b"\x89PNG\r\n\x1a\n" + part(b"IHDR", struct.pack(">IIBBBBB", w, h, 8, 2, 0, 0, 0))
                     + part(b"IDAT", zlib.compress(raw, 1)) + part(b"IEND", b""))


def sentence(rng, n=None):
    n = n or rng.randrange(4, 18)
    s = " ".join(rng.choice(WORDS) for _ in range(n))
    return s[0].upper() + s[1:] + rng.choice("...?!")


def words(rng):
    """One message's text."""
    kind = rng.random()
    if kind < 0.45:
        return sentence(rng)
    if kind < 0.65:
        return " ".join(sentence(rng) for _ in range(rng.randrange(2, 5)))
    if kind < 0.75:
        return f"{sentence(rng)} https://example.org/{rng.choice(WORDS)}/{rng.randrange(10**6)}?q={rng.choice(WORDS)}"
    paragraphs = [" ".join(sentence(rng) for _ in range(rng.randrange(3, 8))) for _ in range(rng.randrange(2, 7))]
    if kind > 0.85:
        items = [f"- {sentence(rng)}" for _ in range(rng.randrange(3, 9))]
        paragraphs.insert(1, "\n".join(items))
    return "\n\n".join(paragraphs)


def write(me, them, n, seed=1, say=None, most=600):
    """`n` messages between `me` and `them`, both ways. `me` and `them` are
    scene.Person, each the other's contact by name."""
    rng = random.Random(seed)
    files = Path(me.home).parent / f"made-{seed}"
    files.mkdir(exist_ok=True)
    had = []
    end = time.time() + most
    for i in range(n):
        if time.time() > end:
            raise SystemExit(f"{i} of {n} messages in {most} s")
        runs = rng.random() < 0.5
        who, other = (me, them) if (i // 2 % 2 == 0 if runs else i % 2 == 0) else (them, me)
        req = {"cmd": "say", "who": other.name, "text": words(rng)}
        if had and rng.random() < 0.08:
            req["reply_to"] = rng.choice(had[-30:])
        if rng.random() < 0.03:
            f = files / f"picture-{i}.png"
            png(f, 640, 480, rng)
            req["attach"] = [str(f)]
        elif rng.random() < 0.02:
            f = files / f"notes-{i}.txt"
            f.write_text(sentence(rng, 200))
            req["attach"] = [str(f)]
        for again in range(100):
            r = who.ask(req)
            if r.get("ok"):
                break
            # A reply to what has not arrived yet, or is not open.
            req.pop("reply_to", None)
            time.sleep(0.05)
        else:
            raise SystemExit(f"message {i}: {r}")
        if i % 10 == 9:
            newest = who.ask({"cmd": "messages", "who": other.name, "limit": 10})["messages"]
            had = [m["id"] for m in newest]
            mine = [m["id"] for m in newest if m["mine"]]
            if mine and rng.random() < 0.3:
                who.ask({"cmd": "edit-message", "who": other.name, "id": mine[-1], "text": words(rng)})
            if rng.random() < 0.5:
                who.ask({"cmd": "react", "who": other.name, "id": rng.choice(had), "text": rng.choice("👍❤😀🎉")})
        if say and i % 500 == 499:
            say(f"{i + 1} of {n}")


def arrived(p, who, n, most=300):
    """Waits until `p` holds `n` messages of the conversation with `who`:
    counted a page at a time back from the newest."""
    end = time.time() + most
    while time.time() < end:
        c, before = 0, None
        while True:
            req = {"cmd": "messages", "who": who, "limit": 200}
            if before:
                req["before"] = before
            r = p.ask(req)
            c += len(r["messages"])
            if not r.get("more"):
                break
            before = r["next"]
        if c >= n:
            return c
        time.sleep(1)
    sys.exit(f"only {c} of {n} messages arrived in {most} s")
