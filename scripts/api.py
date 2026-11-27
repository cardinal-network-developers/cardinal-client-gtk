"""The service's local interface for the tests: one record in the base
encoding per message, over a Unix socket of type SOCK_SEQPACKET
(apps.md, "The local interface").

A test names a request and its fields as the tables do, in a dict with the
request in "cmd", and reads the reply the same way, with "ok", and on an
error "error" (why) and "status". Bytes (a key, an id, a hash) are hex text
here. The tables are read from the interface crate's export, its text
rendering (`crates/interface/interface.txt` of the node checked out beside
this one), the declarations the window itself is built from, so that the
tests and the window name every field alike.
"""
import re
import socket
from pathlib import Path

TABLE = Path(__file__).resolve().parent.parent.parent / "node/crates/interface/interface.txt"
MAX_MESSAGE = 256 * 1024

# ---- The base encoding (encoding.md) ----

UINT, NEG, BYTES, TEXT, LIST, RECORD = range(6)


def _varint(n, out):
    while True:
        b = n & 0x7F
        n >>= 7
        if n == 0:
            out.append(b)
            return
        out.append(b | 0x80)


def _header(t, n, out):
    _varint((n << 3) | t, out)


def encode(v, out=None):
    """A value's canonical encoding: an int (or bool), bytes, str, list, or
    a dict of int keys, a record."""
    out = bytearray() if out is None else out
    if isinstance(v, bool):
        _header(UINT, int(v), out)
    elif isinstance(v, int):
        if v >= 0:
            _header(UINT, v, out)
        else:
            _header(NEG, -1 - v, out)
    elif isinstance(v, (bytes, bytearray)):
        _header(BYTES, len(v), out)
        out += v
    elif isinstance(v, str):
        b = v.encode()
        _header(TEXT, len(b), out)
        out += b
    elif isinstance(v, list):
        _header(LIST, len(v), out)
        for x in v:
            encode(x, out)
    elif isinstance(v, dict):
        _header(RECORD, len(v), out)
        for k in sorted(v):
            _varint(k, out)
            encode(v[k], out)
    else:
        raise TypeError(f"cannot encode {v!r}")
    return bytes(out)


def _read_varint(b, i):
    n, shift = 0, 0
    while True:
        byte = b[i]
        i += 1
        n |= (byte & 0x7F) << shift
        shift += 7
        if not byte & 0x80:
            return n, i


def _decode(b, i):
    h, i = _read_varint(b, i)
    t, n = h & 7, h >> 3
    if t == UINT:
        return n, i
    if t == NEG:
        return -1 - n, i
    if t == BYTES:
        return bytes(b[i:i + n]), i + n
    if t == TEXT:
        return b[i:i + n].decode(), i + n
    if t == LIST:
        items = []
        for _ in range(n):
            x, i = _decode(b, i)
            items.append(x)
        return items, i
    if t == RECORD:
        rec = {}
        for _ in range(n):
            k, i = _read_varint(b, i)
            rec[k], i = _decode(b, i)
        return rec, i
    raise ValueError(f"type {t} is reserved")


def decode(b):
    v, i = _decode(b, 0)
    if i != len(b):
        raise ValueError("bytes after the value")
    return v


# ---- The tables, read from the crate's export ----

SCALARS = {"text": "T", "bytes": "B", "uint": "U", "int": "I", "bool": "BOOL", "ref": "REF",
           "kind": "KIND", "int or text": "SCALAR"}


def _tokens(text):
    return re.findall(r'"(?:[^"\\]|\\.)*"|-?\d+|[A-Za-z_][A-Za-z0-9_]*|[{}\[\]:,]', text)


def _rendered(toks):
    """The text rendering read back: records as dicts by their names,
    lists, text and numbers."""
    i = 0

    def value():
        nonlocal i
        tok = toks[i]
        i += 1
        if tok == "{":
            out = {}
            while toks[i] != "}":
                key = toks[i]
                i += 2  # the key and its ':'
                out[key] = value()
                if toks[i] == ",":
                    i += 1
            i += 1
            return out
        if tok == "[":
            out = []
            while toks[i] != "]":
                out.append(value())
                if toks[i] == ",":
                    i += 1
            i += 1
            return out
        if tok.startswith('"'):
            return bytes(tok[1:-1], "utf-8").decode("unicode_escape")
        return int(tok)

    return value()


def _ty(t):
    """A field's type in the export, as the codec here holds one."""
    if t["is"] == "record":
        return ("rec", t["record"])
    if t["is"] == "list":
        item = t["item"]
        if item["is"] == "record":
            return ("recs", item["record"])
        return ("list", _ty(item))
    return SCALARS[t["is"]]


def _fields(fs):
    return [(f["n"], f["name"], ("gone", _ty(f["type"])) if f["gone"] else _ty(f["type"])) for f in fs]


def _load():
    ex = _rendered(_tokens(TABLE.read_text()))
    recs = {r["name"]: {"name": r["name"], "fields": _fields(r["fields"])} for r in ex["records"]}

    def row(r, args="args", reply="reply"):
        page = {"whole": None, "after": "after"}.get(r.get("page", "whole"))
        if r.get("page") == "before":
            page = ("before", r["lists"][0]["name"])
        return {"n": r["n"], "name": r["name"], "args": _fields(r.get(args, [])),
                "reply": _fields(r.get(reply, [])), "page": page, "gone": bool(r.get("gone"))}

    requests = [row(r) for r in ex["requests"]]
    events = [row(r, "fields") for r in ex["events"]]
    frames = [row(r, "fields") for r in ex["frames"]]
    program = [row(r) for r in ex["program"]]
    return recs, requests, events, frames, program


RECS, REQUESTS, EVENTS, FRAMES, PROGRAM = _load()
BY_NAME = {r["name"]: r for r in REQUESTS if not r["gone"]}
BY_NUMBER = {r["n"]: r for r in REQUESTS}


def _to_wire(ty, v, at):
    if isinstance(ty, str):
        if ty in ("T", "SCALAR") and isinstance(v, str):
            return v
        if ty == "REF" and isinstance(v, str):
            return v
        if ty in ("B", "KIND") and isinstance(v, str):
            return bytes.fromhex(v)
        if ty == "BOOL" and isinstance(v, bool):
            return v
        if ty in ("U", "I", "KIND", "SCALAR") and isinstance(v, int) and not isinstance(v, bool):
            return v
        if ty in ("B", "REF") and isinstance(v, (bytes, bytearray)):
            return bytes(v)
        raise TypeError(f"{at} should be {ty}, not {v!r}")
    kind, inner = ty
    if kind == "list":
        return [_to_wire(inner, x, f"{at}[{i}]") for i, x in enumerate(v)]
    if kind == "rec":
        return _rec_to_wire(RECS[inner]["fields"], v, at)
    if kind == "recs":
        return [_rec_to_wire(RECS[inner]["fields"], x, f"{at}[{i}]") for i, x in enumerate(v)]
    raise TypeError(f"{at} is no longer used")


def _gone(ty):
    return isinstance(ty, tuple) and ty[0] == "gone"


def _rec_to_wire(fields, d, at):
    # A name given again, when its type had to change, names the field in use.
    by = {name: (n, ty) for n, name, ty in fields if not _gone(ty)}
    out = {}
    for k, v in d.items():
        if v is None:
            continue
        if k not in by:
            raise KeyError(f"{at} has no field {k}")
        n, ty = by[k]
        out[n] = _to_wire(ty, v, f"{at}.{k}")
    return out


def _from_wire(ty, v):
    if isinstance(ty, str):
        if isinstance(v, (bytes, bytearray)):
            return bytes(v).hex()
        if ty == "BOOL":
            return bool(v)
        return v
    kind, inner = ty
    if kind == "list":
        return [_from_wire(inner, x) for x in v]
    if kind == "rec":
        return _rec_from_wire(RECS[inner]["fields"], v, 1)
    if kind == "recs":
        return [_rec_from_wire(RECS[inner]["fields"], x, 1) for x in v]
    return None


class Rec(dict):
    """A record by name. A field left out, as one that would say nothing
    is, reads as None."""

    def __missing__(self, key):
        return None


def _rec_from_wire(fields, rec, first):
    by = {n: (name, ty) for n, name, ty in fields}
    out = Rec()
    for k, v in rec.items():
        if k < first or k not in by:
            continue
        name, ty = by[k]
        if isinstance(ty, tuple) and ty[0] == "gone":
            continue
        out[name] = _from_wire(ty, v)
    return out


def encode_request(req):
    """A request named in "cmd", as a message."""
    spec = BY_NAME[req["cmd"]]
    args = {k: v for k, v in req.items() if k != "cmd"}
    rec = _rec_to_wire(spec["args"], args, spec["name"])
    rec[0] = spec["n"]
    return spec, encode(rec)


# What an error says besides why (`apps.md`, What an error says): of error 4
# to a page, which item was too large for a message on its own.
ERROR_FIELDS = [(2, "at", "U"), (3, "id", "B")]


def decode_reply(spec, msg):
    rec = decode(msg)
    status = rec.get(0)
    if status != 0:
        why = rec.get(1) or f"error {status}"
        out = _rec_from_wire(ERROR_FIELDS, rec, 2)
        out.update(ok=False, error=why, status=status)
        return out
    out = _rec_from_wire(spec["reply"], rec, 2)
    out["ok"] = True
    return out


def decode_program(option, msg):
    """What the service's program wrote when asked `option` ("--store",
    "--clear"): one record, numbered as a reply is."""
    spec = next(r for r in PROGRAM if r["name"] == option)
    return decode_reply(spec, msg)


def program_reply(option, fields):
    """A stand-in program's record for `option`, its fields by name."""
    spec = next(r for r in PROGRAM if r["name"] == option)
    rec = _rec_to_wire(spec["reply"], fields, option)
    rec[0] = 0
    return encode(rec)


def decode_request(msg):
    """A request off the wire, for a stand-in service: "cmd" and its
    arguments by name; None for one it does not know."""
    rec = decode(msg)
    spec = BY_NUMBER.get(rec.get(0))
    if spec is None:
        return None
    out = _rec_from_wire(spec["args"], rec, 1)
    out["cmd"] = spec["name"]
    return out


def encode_reply(name, fields):
    """A stand-in's reply to the request of this name, its fields by name."""
    spec = BY_NUMBER[BY_NAME[name]["n"]]
    rec = _rec_to_wire(spec["reply"], fields, name)
    rec[0] = 0
    return encode(rec)


def error_reply(status, why):
    return encode({0: status, 1: why})


def event(seq):
    """A watch's event: something changed."""
    return encode({0: EVENTS[0]["n"], 1: seq})


def connect(path, timeout=30):
    s = socket.socket(socket.AF_UNIX, socket.SOCK_SEQPACKET)
    s.settimeout(timeout)
    s.setsockopt(socket.SOL_SOCKET, socket.SO_SNDBUF, 2 * MAX_MESSAGE)
    s.connect(str(path))
    return s


def exchange(s, req):
    spec, msg = encode_request(req)
    s.send(msg)
    reply = s.recv(MAX_MESSAGE + 1)
    if not reply:
        raise ConnectionError("the service closed the connection")
    return decode_reply(spec, reply)


def ask(path, req, timeout=30):
    """Asks the service at `path`, and gives its whole answer: a request
    whose answer comes in pages is asked again for each, unless it names
    its own "limit"."""
    with connect(path, timeout) as s:
        spec = BY_NAME[req["cmd"]]
        if spec["page"] is None or "limit" in req:
            return exchange(s, req)
        if spec["page"] == "after":
            lists = sorted((n, name) for n, name, ty in spec["reply"]
                           if isinstance(ty, tuple) and ty[0] in ("list", "recs"))
            cursor = "after"
        else:
            lists = [(0, spec["page"][1])]
            cursor = "before"
        whole = None
        asked = dict(req)
        for _ in range(10000):
            page = exchange(s, asked)
            if not page["ok"]:
                return page
            if whole is None:
                whole = page
            else:
                for _, name in lists:
                    if cursor == "before":
                        whole[name] = page.get(name, []) + whole.get(name, [])
                    else:
                        whole[name] = whole.get(name, []) + page.get(name, [])
            if not page.get("more") or page.get("next") is None:
                break
            asked[cursor] = page["next"]
        whole.pop("more", None)
        whole.pop("next", None)
        return whole


if __name__ == "__main__":
    # The tables as read: a check that they parse.
    print(len(RECS), "records,", len(REQUESTS), "requests,", len(EVENTS), "events,",
          len(FRAMES), "frames,", len(PROGRAM), "program options")
    print(BY_NAME["guarding"]["reply"][-1], BY_NAME["messages"]["page"])
