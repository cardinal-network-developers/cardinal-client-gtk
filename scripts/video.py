#!/usr/bin/env python3
"""A video call between two windows of different shapes. Each camera is
GStreamer's test picture (CARDINAL_UI_CAMERA=test): no camera is opened.
Sound is each window's test tone, as in call.py: no microphone either.

Nobody is asked until a camera is on (`basics/video.md#cameras`). Ana
starts a video call: her camera comes on, and her service takes Sam's video
itself. Sam's window rings as video; Answer takes voice alone, so no video
bytes reach his service, counted by the service itself (contact-status,
bytes received), and Ana's window encodes none, her side being told he
takes none (they_take). Ana's camera being on, Sam's window asks "Ana is
sharing video. Show?"; Ana's own camera being on, hers asks nothing. Sam
clicks Show: a new answer taking video, and her video comes, many times the
bytes. He turns his camera on: it goes to Ana at once, and her window shows
it without asking. Ana's camera off takes her picture from Sam's window,
asking nothing. With Sam's camera off, Hide video answers again with voice:
the bytes drop back, and the line asks again.

Ana's window is wide; Sam's is made tall during the call. Each window tells
the other the shape its picture is shown in (`basics/video.md#viewports`),
fills that shape with the centre of the picture, and cuts its own self-view
to what the other keeps; but sends its whole picture, so that the other,
clicking, sees all of it. The buttons are one compact row over the bottom
of the picture, with who and how long, Shared files and Add people in
it, and nothing stacked below the picture; slimmer in Sam's tall window,
it fades with nothing moving and comes back when the pointer moves. Its
words are light on a dark backdrop, 4.5:1 or more, measured in screenshots
over the test picture, and in two more calls over a plain black and a
plain white picture, in the light and the dark theme
(ADW_DEBUG_COLOR_SCHEME).

A call started with Call asks nothing at the start, cameras off; Ana's
camera on asks Sam; his own on, he is asked nothing and sees her, and she
him; her camera off, her picture goes from his window, asking nothing.

Then the shape of a picture: Ana's window sends 208 by 360, as a phone held
upright does (CARDINAL_UI_SEND_SIZE), of a test picture with a ball in it.
Sam's window, wide and tall, filling and whole, must keep the ball round:
cut, never stretched. With OLD_CLIENTS=label=path,... the same is measured
in older windows of Sam's, for the ratio before.

    scripts/video.py [shots-directory]
"""
import json
import os
import subprocess
import sys
import tempfile
import time
from collections import deque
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
# Sam's window, made tall: a phone held upright; and wide, as it starts.
TALL = (760, 1000)
WIDE = (1120, 720)
# Its narrowest is a little wider: shots of it take this much.
TALL_SHOT = (800, 1000)
VOICE, VIDEO = "voice 1", "video vp8 1"
# videotestsrc's moving ball.
BALL = "18"


def pixels(png, box):
    """The RGB pixels of `box` (x, y, w, h) of a screenshot, row by row."""
    x, y, w, h = box
    raw = subprocess.run(["convert", str(png), "-crop", f"{w}x{h}+{x}+{y}", "+repage",
                          "-depth", "8", "rgb:-"], capture_output=True, timeout=20).stdout
    return [[tuple(raw[(r * w + c) * 3:(r * w + c) * 3 + 3]) for c in range(w)] for r in range(h)]


def edges(png, drawn):
    """How much of the picture's edges, inside where it is shown, is the
    window's own colour and how much black: the top edge, and the sides
    over the top half (the test picture's bars, which have neither)."""
    (x, y), (w, h) = [round(v) for v in drawn["at"]], drawn["view"]
    inset = 3
    box = (x + inset, y + inset, w - 2 * inset, h // 2)
    rows = pixels(png, box)
    edge = rows[0] + [r[0] for r in rows] + [r[-1] for r in rows]
    # The window's colour, just outside the picture.
    bg = pixels(png, (x - 6, y + h // 2, 1, 1))[0][0]
    near = lambda p, q, d: all(abs(a - b) <= d for a, b in zip(p, q))
    window = sum(near(p, bg, 1) for p in edge) / len(edge)
    black = sum(max(p) < 24 for p in edge) / len(edge)
    return window, black, bg


def drawn(report):
    """How a window draws the call now, as it writes it each second."""
    try:
        return json.loads(Path(str(report) + ".drawn").read_text())
    except (OSError, ValueError):
        return {}


def gray(png, box, test):
    """For each pixel of `box` (x, y, w, h) of a screenshot, `test` of its
    darkest and brightest channels, row by row."""
    from PIL import Image
    x, y, w, h = box
    img = Image.open(png).convert("RGB").crop((x, y, x + w, y + h))
    raw = img.tobytes()
    out = []
    for r in range(h):
        row = raw[r * w * 3:(r + 1) * w * 3]
        out.append([test(min(row[i:i + 3]), max(row[i:i + 3])) for i in range(0, w * 3, 3)])
    return out


def video_box(png, size):
    """Where a window without a report shows the ball's picture: the
    columns and rows mostly black, as the test picture is around the ball."""
    w, h = size
    dark = gray(png, (0, 0, w, h), lambda lo, hi: hi < 40)
    cols = [sum(dark[y][x] for y in range(h)) for x in range(w)]
    most = max(cols) or 1
    xs = [x for x in range(w) if cols[x] >= 0.5 * most]
    if not xs:
        return None
    x0, x1 = xs[0], xs[-1]
    rcount = [sum(dark[y][x0:x1 + 1]) for y in range(h)]
    most = max(rcount) or 1
    ys = [y for y in range(h) if rcount[y] >= 0.5 * most]
    return (x0 + 2, ys[0] + 2, x1 - x0 - 3, ys[-1] - ys[0] - 3)


def ball(png, box, exclude=()):
    """The ball in `box` of a screenshot: its width over its height, and its
    size, where all of it is inside and none of it under what `exclude`
    lists (the self-view, the row of buttons, in the same coordinates);
    None where it is not."""
    x0, y0, w, h = box
    bright = gray(png, box, lambda lo, hi: lo > 128)
    for ex, ey, ew, eh in exclude:
        for y in range(max(0, ey - y0 - 2), min(h, ey - y0 + eh + 2)):
            for x in range(max(0, ex - x0 - 2), min(w, ex - x0 + ew + 2)):
                bright[y][x] = None
    seen = [[False] * w for _ in range(h)]
    best = None
    for sy in range(h):
        for sx in range(w):
            if bright[sy][sx] is not True or seen[sy][sx]:
                continue
            q, n = deque([(sx, sy)]), 0
            seen[sy][sx] = True
            lo_x = hi_x = sx
            lo_y = hi_y = sy
            touches = False
            while q:
                x, y = q.popleft()
                n += 1
                lo_x, hi_x, lo_y, hi_y = min(lo_x, x), max(hi_x, x), min(lo_y, y), max(hi_y, y)
                for nx, ny in ((x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)):
                    if not (0 <= nx < w and 0 <= ny < h):
                        touches = True
                        continue
                    if bright[ny][nx] is None:
                        touches = True
                    elif bright[ny][nx] and not seen[ny][nx]:
                        seen[ny][nx] = True
                        q.append((nx, ny))
            # Only a ball wholly in view is measured.
            if n >= 150 and not touches and (best is None or n > best[0]):
                best = (n, hi_x - lo_x + 1, hi_y - lo_y + 1)
    if not best:
        return None
    _, bw, bh = best
    return bw / bh, (bw, bh)


def side_bars(png, d):
    """How much of the left and right edges of where the picture is shown
    is the window's own colour, and how much black."""
    (x, y), (w, h) = [round(v) for v in d["at"]], d["view"]
    bg = pixels(png, (x - 6, y + h // 2, 1, 1))[0][0]
    edge = [p for c in (x + 3, x + w - 4) for r in pixels(png, (c, y + 3, 1, h - 6)) for p in r]
    near = lambda p, q, k: all(abs(a - b) <= k for a, b in zip(p, q))
    return (sum(near(p, bg, 1) for p in edge) / len(edge),
            sum(max(p) < 24 for p in edge) / len(edge), bg)


def measure(screen, name, box_of, secs=45, want=3, shot=None):
    """The ball's ratio in screenshots of `screen`, taken until `want` show
    all of it, or `secs` pass: the median, and each. `box_of(png)` gives
    where to look, and what to leave out."""
    found, end, i = [], time.time() + secs, 0
    # The row of buttons faded first, as it does with nothing moving: the
    # ball is looked for in the picture alone.
    report = getattr(box_of, "report", None)
    if report and "controls" in drawn(report):
        try:
            until(lambda: drawn(report)["controls"]["faded"], f"{name}: the buttons fade", 12)
        except SystemExit:
            print(f"{name}: the buttons did not fade")
        time.sleep(1.2)
    while time.time() < end and len(found) < want:
        png = call.OUT / f"ball-{name}-{i % 2}.png"
        i += 1
        screen.shot(png.name, shot)
        where = box_of(png)
        if not where:
            continue
        r = ball(png, *where)
        if r:
            found.append(r)
            if len(found) == 1:
                png.replace(call.OUT / f"ball-{name}.png")
    for k in range(2):
        (call.OUT / f"ball-{name}-{k}.png").unlink(missing_ok=True)
    if not found:
        print(f"{name}: the ball was never wholly in view")
        return None
    ratios = sorted(r for r, _ in found)
    med = ratios[len(ratios) // 2]
    print(f"{name}: ball ratio {med:.3f} (w/h), seen {[(round(r, 3), s) for r, s in found]}")
    return med


def report_box(report):
    """Where a window's report says their picture is drawn: the room it
    fills, or shown whole, the part of it the picture takes; and what is
    over it, the self-view and the row of buttons while they show."""
    def box_of(_png):
        d = drawn(report)
        if not d.get("at") or not d.get("view"):
            return None
        (x, y), (w, h) = [round(v) for v in d["at"]], d["view"]
        exclude = []
        if d.get("self_view_at") and d.get("self_view") and d.get("camera"):
            sx, sy = d["self_view_at"]
            exclude.append((x + sx, y + sy, *d["self_view"]))
        band = (d.get("controls") or {}).get("band")
        if band:
            exclude.append((x + band[0], y + band[1], band[2], band[3]))
        px, py, pw, ph = x, y, w, h
        if d.get("fill") is False and d.get("theirs"):
            tw, th = d["theirs"]
            k = min(w / tw, h / th)
            pw, ph = round(tw * k), round(th * k)
            px, py = x + (w - pw) // 2, y + (h - ph) // 2
        inset = 2
        return (px + inset, py + inset, pw - 2 * inset, ph - 2 * inset), exclude
    box_of.report = report
    return box_of


def luminance(p):
    """The relative luminance of an sRGB pixel (WCAG 2)."""
    def lin(v):
        v /= 255
        return v / 12.92 if v <= 0.04045 else ((v + 0.055) / 1.055) ** 2.4
    r, g, b = (lin(v) for v in p)
    return 0.2126 * r + 0.7152 * g + 0.0722 * b


def row_contrast(png, d, buttons):
    """How the compact row's words and icons stand out from its backdrop in
    a screenshot: the luminance of its brightest few pixels (the words, if
    they are light) and of its middling ones (the backdrop), and their
    contrast ratio. Leave call, red, is left out, as are the row's rounded
    ends."""
    band = (d.get("controls") or {}).get("band")
    if not band or not d.get("at"):
        return None
    (x, y) = [round(v) for v in d["at"]]
    bx, by, bw, bh = [round(v) for v in band]
    end = buttons.get("end")
    right = round(end[0] - 2) if end else x + bx + bw
    box = (x + bx + bh // 2, y + by + 3, max(1, right - (x + bx + bh // 2)), max(1, bh - 6))
    ls = sorted(luminance(p) for row in pixels(png, box) for p in row)
    if not ls:
        return None
    words, backdrop = ls[int(len(ls) * 0.98)], ls[len(ls) // 2]
    return words, backdrop, (max(words, backdrop) + 0.05) / (min(words, backdrop) + 0.05)


def stir(screen, report):
    """The pointer moved over the picture, as a person's would: the compact
    row comes back."""
    d = drawn(report)
    (x, y), (w, h) = [round(v) for v in d["at"]], d["view"]
    screen.xdo("mousemove", x + w // 3, y + h // 3)
    time.sleep(0.2)
    screen.xdo("mousemove", x + w // 3 + 9, y + h // 3 + 5)
    time.sleep(0.8)


def meet(root):
    ana, sam = Person(root, "Ana"), Person(root, "Sam")
    for p in (ana, sam):
        p.cli("init", "--yes", "--name", p.name)
        until(lambda: p.ask({"cmd": "status"}).get("mounted"), f"{p.name} mounts")
    code = ana.ask({"cmd": "invite", "address": f"127.0.0.1:{ana.port}", "name": "Ana"})["code"]
    sam.cli("accept", code, "--name", "Ana")
    until(lambda: ana.ask({"cmd": "contacts"})["contacts"] and
          ana.ask({"cmd": "contacts"})["contacts"][0]["connected"], "connected")
    return ana, sam, ana.ask({"cmd": "contacts"})["contacts"][0]["name"]


def state(p):
    return (p.ask({"cmd": "call"})["call"] or {}).get("state")


def takes(p, key):
    """How many formats `key` (taken or they_take) of p's call names."""
    return len((p.ask({"cmd": "call"})["call"] or {}).get(key) or [])


def received(p, who):
    """Bytes p's service has had from `who`'s devices, all its sessions
    together: the service's own count (contact-status)."""
    devices = p.ask({"cmd": "contact-status", "who": who}).get("devices") or []
    return sum(d.get("bytes_received") or 0 for d in devices)


def rate(p, who, secs=5):
    """Bytes a second p's service receives from `who`, over `secs`."""
    t0, b0 = time.time(), received(p, who)
    time.sleep(secs)
    return (received(p, who) - b0) / (time.time() - t0)


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    os.environ["CARDINAL_UI_CAMERA"] = "test"
    root = tempfile.mkdtemp(prefix="cv", dir=scene.TMP)
    people, screens = [], []
    ratios = {}
    try:
        ana, sam, name = meet(root)
        people = [ana, sam]
        heard_a, heard_s = Path(root) / "ana.json", Path(root) / "sam.json"
        a = Screen(":171", ana, 440, heard_a, f"person:{name}")
        s = Screen(":172", sam, 660, heard_s, "person:Ana", size=f"1120x{TALL[1]}")
        screens = [a, s]

        # Ana's choice: a video call.
        a.press("video_call")
        until(lambda: state(sam) == "ringing", "the call rings", 10)
        offered = sam.ask({"cmd": "call"})["call"].get("offered") or []
        check("the ring offers voice and video", len(offered) == 2)
        until(lambda: "answer" in s.buttons(), "Sam's window offers Answer", 10)
        time.sleep(0.6)
        s.shot("video-0-ringing-sam.png", WIDE)
        check("Sam's window rings as video: Answer and Decline, no second answer",
              {"answer", "end"} <= set(s.buttons()) and "voice_answer" not in s.buttons())
        s.press("answer")
        until(lambda: state(ana) == "live", "answered", 10)
        check("Answer takes voice alone: Sam takes voice, and Ana is told so",
              takes(sam, "taken") == 1 and takes(ana, "they_take") == 1)
        until(lambda: takes(ana, "taken") == 2, "Ana's service takes Sam's video, her camera on", 10)
        check("Ana's camera on: her service takes Sam's video itself, unasked", takes(ana, "taken") == 2)

        # Before Sam says yes: nothing of Ana's reaches his service.
        until(lambda: drawn(heard_a).get("camera") is True, "Ana's camera is on", 20)
        until(lambda: drawn(heard_s).get("asks") == "Ana is sharing video. Show?", "Sam's window asks", 20)
        check("prompt: Ana's camera on, Sam's window asks 'Ana is sharing video. Show?'",
              (sam.ask({"cmd": "call"})["call"] or {}).get("camera") is True)
        time.sleep(2)
        before = rate(sam, "Ana")
        ds, da = drawn(heard_s), drawn(heard_a)
        s.xdo("mousemove", 150, 400)
        time.sleep(0.5)
        s.shot("video-1-asked-sam.png", WIDE)
        print("sam before yes:", json.dumps({k: ds.get(k) for k in (
            "show", "asks", "video_shown", "video_hidden", "viewports_sent", "camera", "video_sent")}))
        print(f"consent: Sam's service receives {before:.0f} bytes/s from Ana before Show video")
        check("Ana's camera came on with her video call, and shows only in her self-view",
              da.get("camera") is True and da.get("they_take") is False and da.get("video_sent") == 0)
        check("no prompt with her own camera on: Ana's window asks nothing",
              da.get("asks") is None and (ana.ask({"cmd": "call"})["call"] or {}).get("camera") is False)
        check("before Sam says yes, no video packet reaches his window",
              ds.get("show") is False and ds.get("video_shown") == 0 and ds.get("video_hidden") == 0)
        check("nor his service: voice alone, under 20 kB/s", before < 20000)
        check("and Sam's window says no viewport to her", ds.get("viewports_sent") == 0)
        check("Sam's camera is off: he answered, and turned nothing on",
              ds.get("camera") is False and ds.get("video_sent") == 0)
        check("the quiet line has Show", "show" in s.buttons())

        s.press("show")
        until(lambda: takes(ana, "they_take") == 2, "Ana is told Sam takes video", 10)
        check("Show is a new answer: Sam takes video",
              takes(sam, "taken") == 2 and state(sam) == "live")
        until(lambda: (drawn(heard_s).get("video_shown") or 0) > 20, "Sam sees Ana", 20)
        after = rate(sam, "Ana")
        print(f"consent: Sam's service receives {after:.0f} bytes/s from Ana after Show video")
        check("after Show video, Ana's video reaches Sam's service: many times the bytes",
              after > 3 * before + 20000)
        check("Show video: Ana's pictures are shown, the line gone",
              drawn(heard_s).get("asks") is None and "hide" in s.buttons())
        # Sam's camera on: Ana's own camera being on, she takes it, and her
        # window shows it without asking.
        s.press("camera")
        until(lambda: drawn(heard_s).get("camera") is True, "Sam's camera is on", 10)
        until(lambda: (drawn(heard_a).get("video_shown") or 0) > 20, "Ana sees Sam", 20)
        mine = rate(ana, name, secs=4)
        da, ds = drawn(heard_a), drawn(heard_s)
        print(f"cameras: Ana's service receives {mine:.0f} bytes/s from Sam, both cameras on")
        check("no prompt with her own camera on: Sam's video shows in Ana's window, unasked",
              da.get("asks") is None and da.get("show") is True and da.get("their_picture") is True
              and "show" not in a.buttons())
        check("and Sam's goes to her: he is told she takes it, and it reaches her service",
              ds.get("they_take") is True and mine > 20000)
        s.resize(*TALL)
        time.sleep(7)
        # The pointer aside, so that no tooltip covers the picture; the
        # compact rows fade.
        a.xdo("mousemove", 150, 400)
        s.xdo("mousemove", 150, 400)
        time.sleep(5)
        a.shot("video-2-wide-ana.png")
        s.shot("video-3-tall-sam.png", TALL_SHOT)
        da, ds = drawn(heard_a), drawn(heard_s)
        check("with nothing moving, the compact rows faded",
              da["controls"]["faded"] is True and ds["controls"]["faded"] is True)
        # The rows back, as the pointer moves over the picture.
        stir(a, heard_a)
        stir(s, heard_s)
        a.shot("video-6-controls-wide-ana.png")
        s.shot("video-7-controls-tall-sam.png", TALL_SHOT)
        da, ds = drawn(heard_a), drawn(heard_s)
        busy = [row_contrast(OUT / "video-6-controls-wide-ana.png", da, a.buttons()),
                row_contrast(OUT / "video-7-controls-tall-sam.png", ds, s.buttons())]
        print("the row over the test picture (words, backdrop, ratio):", busy)
        check(f"over a busy picture the row's words are light on a dark backdrop, 4.5:1 or more ({busy})",
              all(r and r[0] > 0.6 and r[0] > r[1] and r[2] >= 4.5 for r in busy))
        print("controls: ana", da.get("controls"), "sam", ds.get("controls"))
        check("moved over, each row is back: compact, over the bottom of the picture",
              da["controls"]["compact"] and not da["controls"]["faded"]
              and ds["controls"]["compact"] and not ds["controls"]["faded"])
        band_a, band_s = da["controls"]["band"], ds["controls"]["band"]
        check("one row, low on the picture, a small part of it",
              band_a and band_a[1] + band_a[3] <= da["view"][1] and band_a[1] > da["view"][1] * 0.75
              and band_a[3] <= 56)
        check("the row says who and how long, and nothing is stacked below the picture",
              da["controls"].get("titled") is True and da["controls"].get("stacked") is False
              and ds["controls"].get("titled") is True and ds["controls"].get("stacked") is False)
        sh = a.buttons().get("shared")
        check(f"Shared files is in the row ({sh})", sh is not None and band_a is not None
              and abs((sh[1] + sh[3] / 2) - (da["at"][1] + band_a[1] + band_a[3] / 2)) < 12)
        check(f"so the picture takes the page's height ({da['view']})", da["view"][1] > 620)
        ad, ads = a.buttons().get("add_people"), s.buttons().get("add_people")
        check(f"Add people is in the row too, in each window ({ad}, {ads})",
              ad is not None and band_a is not None and band_s is not None and ads is not None
              and abs((ad[1] + ad[3] / 2) - (da["at"][1] + band_a[1] + band_a[3] / 2)) < 12
              and abs((ads[1] + ads[3] / 2) - (ds["at"][1] + band_s[1] + band_s[3] / 2)) < 12)
        check(f"and every button fits on the picture, in Sam's tall window too ({band_a}, {band_s}, {ds['view']})",
              band_a is not None and band_s is not None
              and band_a[0] >= 0 and band_a[0] + band_a[2] <= da["view"][0]
              and band_s[0] >= 0 and band_s[0] + band_s[2] <= ds["view"][0])
        check("in Sam's tall window, the same buttons, slimmer",
              ds["controls"]["slim"] and not da["controls"]["slim"] and band_s[3] <= band_a[3])
        check("the self-view sits above the row where they would meet",
              not (da.get("self_view_at") and band_a and
                   da["self_view_at"][1] + da["self_view"][1] > band_a[1]
                   and da["self_view_at"][0] < band_a[0] + band_a[2]))
        time.sleep(5)
        a.xdo("mousemove", 150, 400)
        time.sleep(0.2)
        check("and faded again after a while", drawn(heard_a)["controls"]["faded"] is True)
        # Sam's view of Ana, shown whole, then filling again.
        middle = (305 + (TALL[0] - 305) // 2, 300)
        s.tap(middle)
        s.xdo("mousemove", 150, 400)
        time.sleep(2)
        s.shot("video-4-tall-sam-whole.png", TALL_SHOT)
        check("moved over and clicked, the faded picture shows whole", drawn(heard_s).get("fill") is False)
        time.sleep(1)
        th = drawn(heard_s).get("theirs")
        check(f"and whole is all of Ana's picture, though Sam's view is tall: 640 by 360 came ({th})",
              th == [640, 360])
        s.tap(middle)
        s.xdo("mousemove", 150, 400)
        time.sleep(6)
        a.shot("video-5-wide-ana-after.png")

        # Ana's camera off: her picture goes from Sam's window, nothing asked.
        a.press("camera")
        until(lambda: drawn(heard_a).get("camera") is False, "Ana's camera is off", 10)
        until(lambda: drawn(heard_s).get("their_picture") is False, "Ana's picture goes from Sam's window", 20)
        time.sleep(1)
        s.shot("video-1b-camera-off-sam.png", TALL_SHOT)
        ds = drawn(heard_s)
        check("camera off hides: Ana's picture gone from Sam's window, and nothing asked",
              ds.get("their_picture") is False and ds.get("asks") is None
              and (sam.ask({"cmd": "call"})["call"] or {}).get("camera") is False)
        a.press("camera")
        until(lambda: drawn(heard_s).get("their_picture") is True, "Ana's picture is back", 20)
        check("her camera on again: her picture is back, still unasked", drawn(heard_s).get("asks") is None)

        # Sam's camera off, then Hide video, and Show again.
        s.press("camera")
        until(lambda: drawn(heard_s).get("camera") is False, "Sam's camera is off", 10)
        time.sleep(1)
        check("Sam's camera off, Ana's video still shows: he said Show", drawn(heard_s).get("asks") is None)
        s.press("hide")
        until(lambda: takes(ana, "they_take") == 1, "Ana is told Sam takes voice alone", 10)
        time.sleep(1)
        n = drawn(heard_s).get("video_shown")
        hidden = rate(sam, "Ana")
        ds = drawn(heard_s)
        print(f"consent: Sam's service receives {hidden:.0f} bytes/s from Ana after Hide video")
        check("Hide video: nothing more of Ana's is shown, and the line asks again",
              ds.get("video_shown") == n and ds.get("show") is False
              and ds.get("asks") == "Ana is sharing video. Show?")
        check("a new answer with voice: her video stops reaching his service",
              hidden < 20000 and state(sam) == "live" and state(ana) == "live")
        s.press("show")
        until(lambda: (drawn(heard_s).get("video_shown") or 0) > n + 10, "shown again", 15)
        check("and Show brings it back", True)

        a.press("end")
        until(lambda: sam.ask({"cmd": "call"})["call"] is None, "hung up", 10)
        check("hanging up ends it", ana.ask({"cmd": "call"})["call"] is None)
        until(lambda: heard_a.exists() and heard_s.exists(), "reports", 10)
        ra, rs = json.loads(heard_a.read_text()), json.loads(heard_s.read_text())
        print("ana", json.dumps({k: ra.get(k) for k in ("video_sent", "video_shown", "viewports_sent",
              "viewports_heard", "viewport", "their_viewports", "drawn")}))
        print("sam", json.dumps({k: rs.get(k) for k in ("video_sent", "video_shown", "viewports_sent",
              "viewports_heard", "viewport", "their_viewports", "drawn")}))
        print("sound: ana heard", ra["frames"], "lost", ra["lost"], "sam heard", rs["frames"], "lost", rs["lost"])
        check("Ana's camera went out", (ra.get("video_sent") or 0) > 100)
        check("Sam's camera went out", (rs.get("video_sent") or 0) > 100)
        check("each window showed the other's pictures",
              (rs.get("video_shown") or 0) > 40 and (ra.get("video_shown") or 0) > 40)
        check("sound went on beside it", rs["frames"] > 200 and rs["lost"] < 10)

        # Viewports: sent, in lowest terms, and heard by the other.
        va, vs = ra.get("viewport"), rs.get("viewport")
        da, ds = ra.get("drawn") or {}, rs.get("drawn") or {}
        check("each window sent its viewport", (ra.get("viewports_sent") or 0) >= 1
              and (rs.get("viewports_sent") or 0) >= 1)
        check("Sam's window said its shape again when it was made tall",
              (rs.get("viewports_sent") or 0) >= 2)
        check("Ana's viewport is wide, Sam's tall", va and vs and va[0] > va[1] and vs[0] < vs[1])
        g = lambda v: __import__("math").gcd(*v)
        check("each viewport is the shape its picture fills, in lowest terms",
              va and vs and g(va) == 1 and g(vs) == 1
              and va[0] * da["view"][1] == va[1] * da["view"][0]
              and vs[0] * ds["view"][1] == vs[1] * ds["view"][0])
        check("each heard the other's viewport", ra.get("their_viewports") == [vs]
              and rs.get("their_viewports") == [va])
        # Ana's self-view is what Sam keeps of her camera's picture, the
        # shape of his; and that is what she sends.
        keep = min(1, (vs[0] / vs[1]) / (640 / 360))
        check("Ana's self-view is cut to what Sam keeps", da.get("union") and
              abs(da["union"][0] - keep) < 0.01 and da["union"][1] == 1)
        sv = da.get("self_view") or [1, 1]
        check("Ana's self-view has the shape of Sam's view",
              abs(sv[0] / sv[1] - vs[0] / vs[1]) < 0.05 * (vs[0] / vs[1]))
        th = ds.get("theirs") or [1, 1]
        print("Sam was sent", th, "for a view of", vs)
        check("Ana sends all of her picture, whatever Sam's view: his picture of her is 640 by 360",
              th == [640, 360])
        check("between two, no reticle", da.get("reticle") is False and ds.get("reticle") is False)
        check("each window fills its view at the end", da.get("fill") is True and ds.get("fill") is True)

        # The pictures fill their views: no bars, of any colour.
        for shot, d, who in (("video-2-wide-ana.png", da, "Ana's wide"),
                             ("video-3-tall-sam.png", ds, "Sam's tall"),
                             ("video-5-wide-ana-after.png", da, "Ana's, after")):
            window, black, bg = edges(OUT / shot, d)
            print(f"{shot}: edges {window:.0%} window colour {bg}, {black:.0%} black")
            check(f"{who} window: the picture reaches every edge of its view",
                  window < 0.05 and black < 0.05)
        for x in screens:
            x.close()
        screens = []

        # Started with Call and answered: nothing asked with the cameras
        # off; asked once the other's comes on; nothing asked with one's own
        # on; a camera off hides.
        for f in (heard_a, heard_s):
            f.unlink()
            Path(str(f) + ".drawn").unlink(missing_ok=True)
        a = Screen(":171", ana, 440, heard_a, f"person:{name}")
        s = Screen(":172", sam, 660, heard_s, "person:Ana")
        screens = [a, s]
        a.press("call")
        until(lambda: state(sam) == "ringing", "the second call rings", 10)
        s.press("answer")
        until(lambda: state(ana) == "live", "answered", 10)
        until(lambda: "camera" in drawn(heard_a) and "camera" in drawn(heard_s), "both draw the call", 10)
        check("Call: cameras off on both sides", drawn(heard_a).get("camera") is False
              and drawn(heard_s).get("camera") is False)
        time.sleep(4)
        da, ds = drawn(heard_a), drawn(heard_s)
        s.shot("video-8-start-unasked-sam.png")
        print("start, cameras off: ana", {k: da.get(k) for k in ("asks", "show", "their_camera")},
              "sam", {k: ds.get(k) for k in ("asks", "show", "their_camera")})
        check("no prompt at call start with the cameras off, on either side",
              da.get("asks") is None and ds.get("asks") is None
              and "show" not in a.buttons() and "show" not in s.buttons()
              and da.get("their_camera") == [["", False]] and ds.get("their_camera") == [["", False]])
        a.press("camera")
        until(lambda: drawn(heard_s).get("asks") == "Ana is sharing video. Show?", "Sam is asked", 15)
        s.shot("video-9-asked-sam.png")
        check("prompt when the other turns her camera on: 'Ana is sharing video. Show?'",
              "show" in s.buttons() and drawn(heard_s).get("show") is False)
        check("and Ana, her camera on, is asked nothing", drawn(heard_a).get("asks") is None)
        until(lambda: takes(ana, "taken") == 2, "Ana's service takes Sam's video itself", 10)
        s.press("camera")
        until(lambda: (drawn(heard_s).get("video_shown") or 0) > 20, "Sam sees Ana, unasked", 20)
        until(lambda: (drawn(heard_a).get("video_shown") or 0) > 20, "Ana sees Sam, unasked", 20)
        time.sleep(1)
        s.xdo("mousemove", 150, 400)
        s.shot("video-10-own-camera-sam.png")
        da, ds = drawn(heard_a), drawn(heard_s)
        to_sam, to_ana = rate(sam, "Ana"), rate(ana, name)
        print(f"cameras: both on, Sam receives {to_sam:.0f} bytes/s, Ana {to_ana:.0f}")
        check("no prompt when one's own camera is on: Sam's camera on, the line goes and Ana's video shows",
              ds.get("asks") is None and ds.get("show") is True and ds.get("their_picture") is True
              and "show" not in s.buttons())
        check("Sam's service took video itself as his camera came on", takes(sam, "taken") == 2)
        check("and each sees the other: video reaches both services",
              da.get("asks") is None and da.get("their_picture") is True
              and to_sam > 20000 and to_ana > 20000)
        a.press("camera")
        until(lambda: drawn(heard_s).get("their_picture") is False, "Ana's picture goes", 20)
        time.sleep(2)
        s.shot("video-11-camera-off-sam.png")
        ds = drawn(heard_s)
        gone = rate(sam, "Ana")
        print(f"cameras: Ana's off, Sam receives {gone:.0f} bytes/s from her")
        check("camera off hides: Ana's picture gone from Sam's window, nothing asked",
              ds.get("their_picture") is False and ds.get("asks") is None and gone < 20000)
        a.press("end")
        until(lambda: sam.ask({"cmd": "call"})["call"] is None, "hung up again", 10)
        until(lambda: heard_a.exists() and heard_s.exists(), "reports again", 10)
        ra, rs = json.loads(heard_a.read_text()), json.loads(heard_s.read_text())
        print("cameras said: ana", ra.get("cameras_said"), "sam", rs.get("cameras_said"))
        check("each window said its camera when the call opened and as it changed",
              (ra.get("cameras_said") or 0) >= 3 and (rs.get("cameras_said") or 0) >= 2)
        for x in screens:
            x.close()
        screens = []

        # The row over a black and over a white picture, in the light and
        # the dark theme.
        contrast(ana, sam, name, root)

        # The shape of a picture: Ana sends 208 by 360 of a ball.
        ratios = shapes(ana, sam, name, root)
        olds = [x.split("=", 1) for x in os.environ.get("OLD_CLIENTS", "").split(",") if "=" in x]
        for label, path in olds:
            ratios.update(old_shapes(ana, sam, name, root, label, path))
    finally:
        for screen in screens:
            screen.close()
        for p in people:
            p.stop()
    print("ball ratios:", json.dumps({k: (round(v, 3) if v else v) for k, v in ratios.items()}))
    failed = [w for w, ok in results if not ok]
    print(f"\n{len(results) - len(failed)} passed, {len(failed)} failed")
    sys.exit(1 if failed else 0)


# videotestsrc's plain black and plain white.
BLACK, WHITE = "2", "3"


def contrast(ana, sam, name, root):
    """The compact row is readable over any picture: two calls, in which
    each window sees the other's plain black or plain white picture, one
    window in the light theme and the other in the dark, then the other
    way about. The row's words must be light on a dark backdrop, at 4.5:1
    or more, over each."""
    for n, (ana_theme, ana_sends, sam_theme, sam_sends) in enumerate((
            ("prefer-light", WHITE, "prefer-dark", BLACK),
            ("prefer-dark", BLACK, "prefer-light", WHITE))):
        heard_a, heard_s = Path(root) / f"ana-c{n}.json", Path(root) / f"sam-c{n}.json"
        a = Screen(":171", ana, 440, heard_a, f"person:{name}",
                   env={"CARDINAL_UI_CAMERA_PATTERN": ana_sends, "ADW_DEBUG_COLOR_SCHEME": ana_theme})
        s = Screen(":172", sam, 660, heard_s, "person:Ana",
                   env={"CARDINAL_UI_CAMERA_PATTERN": sam_sends, "ADW_DEBUG_COLOR_SCHEME": sam_theme})
        try:
            a.press("video_call")
            until(lambda: state(sam) == "ringing", "the contrast call rings", 10)
            s.press("answer")
            until(lambda: state(ana) == "live", "the contrast call is live", 10)
            s.press("show")
            s.press("camera")
            until(lambda: drawn(heard_s).get("their_picture") and drawn(heard_a).get("their_picture"),
                  "each sees the other's picture", 20)
            time.sleep(2)
            for x, heard, me, theirs, theme in ((a, heard_a, "ana", sam_sends, ana_theme),
                                                (s, heard_s, "sam", ana_sends, sam_theme)):
                stir(x, heard)
                over = "dark" if theirs == BLACK else "light"
                shot = f"video-row-over-{over}-{theme.split('-')[1]}-theme-{me}.png"
                x.shot(shot, WIDE)
                d = drawn(heard)
                r = row_contrast(OUT / shot, d, x.buttons())
                print(f"{shot}: words, backdrop, ratio = {r}; controls {d.get('controls')}")
                check(f"over a {over} picture, {theme.split('-')[1]} theme, the row's words are light "
                      f"on a dark backdrop, 4.5:1 or more ({r and [round(v, 3) for v in r]})",
                      r is not None and not d["controls"]["faded"]
                      and r[0] > 0.6 and r[0] > r[1] and r[2] >= 4.5)
            a.press("end")
            until(lambda: sam.ask({"cmd": "call"})["call"] is None, "the contrast call ends", 10)
        finally:
            a.close()
            s.close()


def shapes(ana, sam, name, root):
    """A sender of 208 by 360, and the ball kept round in every shape of
    window, filling and whole; and in Ana's of Sam's, cut to her view."""
    heard_a, heard_s = Path(root) / "ana-ball.json", Path(root) / "sam-ball.json"
    a = Screen(":171", ana, 440, heard_a, f"person:{name}",
               env={"CARDINAL_UI_SEND_SIZE": "208x360", "CARDINAL_UI_CAMERA_PATTERN": BALL})
    s = Screen(":172", sam, 660, heard_s, "person:Ana", size=f"1120x{TALL[1]}",
               env={"CARDINAL_UI_CAMERA_PATTERN": BALL})
    out = {}
    try:
        a.press("video_call")
        until(lambda: state(sam) == "ringing", "the ball call rings", 10)
        s.press("answer")
        until(lambda: state(ana) == "live", "the ball call is live", 10)
        s.press("show")
        until(lambda: drawn(heard_s).get("theirs"), "Sam sees the ball", 20)
        time.sleep(2)
        aside = lambda x: x.xdo("mousemove", 150, 400)
        aside(s)
        th = drawn(heard_s).get("theirs")
        print("Sam's window is given", th)
        check("Ana's window sends 208 by 360, as a phone upright does, and Sam's shows that",
              th == [208, 360])
        out["after wide fill"] = measure(s, "wide-fill", report_box(heard_s), secs=60, shot=WIDE)
        # The measure itself sees a stretch: the same shot made half as wide
        # again, as a window would that drew 208 by 360 into a wider shape.
        if out["after wide fill"]:
            src, wide = OUT / "ball-wide-fill.png", OUT / "ball-wide-fill-stretched.png"
            subprocess.run(["convert", str(src), "-resize", "150%x100%!", str(wide)], check=True, timeout=20)
            (bx, by, bw, bh), ex = report_box(heard_s)(src)
            r = ball(wide, (round(bx * 1.5), by, round(bw * 1.5), bh),
                     [(round(x * 1.5), y, round(w * 1.5), h) for x, y, w, h in ex])
            print("the same, stretched half as wide again:", r)
            check("the measure sees a stretch: half as wide again reads about 1.5",
                  r is not None and abs(r[0] - 1.5 * out["after wide fill"]) < 0.08)
        s.tap((305 + (WIDE[0] - 305) // 2, 300))
        aside(s)
        time.sleep(1.5)
        out["after wide whole"] = measure(s, "wide-whole", report_box(heard_s), shot=WIDE)
        d = drawn(heard_s)
        s.shot("ball-wide-whole-bars.png", WIDE)
        window, black, bg = side_bars(OUT / "ball-wide-whole-bars.png", d)
        print(f"ball-wide-whole-bars.png: sides {window:.0%} window colour {bg}, {black:.0%} black")
        check("a narrow picture shown whole in a wide window: bars of the window's colour, not black",
              window > 0.4 and black < 0.05)
        s.tap((305 + (WIDE[0] - 305) // 2, 300))
        s.resize(*TALL)
        aside(s)
        time.sleep(3)
        out["after tall fill"] = measure(s, "tall-fill", report_box(heard_s), shot=TALL_SHOT)
        s.tap((305 + (TALL[0] - 305) // 2, 300))
        aside(s)
        time.sleep(1.5)
        out["after tall whole"] = measure(s, "tall-whole", report_box(heard_s), shot=TALL_SHOT)
        # Sam's ball, sent whole, cut by Ana's window to her wide view.
        s.press("camera")
        until(lambda: (drawn(heard_a).get("video_shown") or 0) > 20, "Ana sees Sam's ball", 20)
        aside(a)
        time.sleep(2)
        out["after Ana's of Sam (cut to her view)"] = measure(
            a, "ana-of-sam", report_box(heard_a), shot=WIDE)
        for k, v in out.items():
            check(f"the ball stays round: {k} ({v and round(v, 3)})", v is not None and abs(v - 1) <= 0.08)
        a.press("end")
        until(lambda: sam.ask({"cmd": "call"})["call"] is None, "the ball call ends", 10)
    finally:
        a.close()
        s.close()
    return out


def old_shapes(ana, sam, name, root, label, client):
    """The same 208 by 360 sender, shown by an older window of Sam's,
    answered through the service, which shows video at once."""
    heard_a, heard_s = Path(root) / f"ana-{label}.json", Path(root) / f"sam-{label}.json"
    a = Screen(":171", ana, 440, heard_a, f"person:{name}",
               env={"CARDINAL_UI_SEND_SIZE": "208x360", "CARDINAL_UI_CAMERA_PATTERN": BALL})
    s = Screen(":172", sam, 660, heard_s, "person:Ana", size=f"1120x{TALL[1]}", client=client)
    out = {}
    try:
        a.press("video_call")
        until(lambda: state(sam) == "ringing", f"{label}: rings", 10)
        time.sleep(1)
        sam.ask({"cmd": "call-answer", "format_names": [VOICE, VIDEO]})
        until(lambda: state(ana) == "live", f"{label}: live", 10)
        time.sleep(4)
        s.xdo("mousemove", 150, 400)
        d = drawn(heard_s)
        box = report_box(heard_s) if d.get("at") else (lambda png: (video_box(png, WIDE), ()))
        out[f"before ({label}) wide"] = measure(s, f"{label}-wide", box, shot=WIDE)
        s.resize(*TALL)
        s.xdo("mousemove", 150, 400)
        time.sleep(3)
        box = report_box(heard_s) if d.get("at") else (lambda png: (video_box(png, TALL_SHOT), ()))
        out[f"before ({label}) tall"] = measure(s, f"{label}-tall", box, shot=TALL_SHOT)
        ana.ask({"cmd": "call-end"})
        until(lambda: sam.ask({"cmd": "call"})["call"] is None, f"{label}: ends", 10)
    finally:
        a.close()
        s.close()
    return out


if __name__ == "__main__":
    main()
