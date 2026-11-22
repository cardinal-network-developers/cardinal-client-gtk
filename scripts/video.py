#!/usr/bin/env python3
"""A video call between two windows of different shapes. Each camera is
GStreamer's test picture (CARDINAL_UI_CAMERA=test): no camera is opened.
Sound is each window's test tone, as in call.py: no microphone either.

Ana's window is wide; Sam's is made tall during the call. Each window tells
the other the shape its picture is shown in (`basics/video.md#viewports`),
fills that shape with the centre of the picture, and cuts its own
self-view to what the other keeps. Clicked, Sam's picture of Ana shows
whole, with bars of the window's colour, never black."""
import json
import os
import subprocess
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
from call import Screen, CALL_BUTTON, ANSWER, check, results

OUT = Path(out_arg or scene.HERE / "shots")
call.OUT = OUT
# Live, with video, the row is Mute, Camera and End call, below the picture.
CAMERA = (int(os.environ.get("CAMERA_X", "709")), int(os.environ.get("CAMERA_Y", "566")))
END = (int(os.environ.get("END_X", "841")), int(os.environ.get("END_Y", "566")))
# Sam's window, made tall.
TALL = (760, 1000)
# Its narrowest is a little wider: shots of it take this much.
TALL_SHOT = (800, 1000)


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


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    os.environ["CARDINAL_UI_CAMERA"] = "test"
    root = tempfile.mkdtemp(prefix="cv", dir=scene.TMP)
    people, screens = [], []
    try:
        ana, sam = Person(root, "Ana"), Person(root, "Sam")
        people = [ana, sam]
        for p in people:
            p.cli("init", "--yes", "--name", p.name)
            until(lambda: p.ask({"cmd": "status"}).get("mounted"), f"{p.name} mounts")
        code = ana.ask({"cmd": "invite", "address": f"127.0.0.1:{ana.port}", "name": "Ana"})["code"]
        sam.cli("accept", code, "--name", "Ana")
        until(lambda: ana.ask({"cmd": "contacts"})["contacts"] and
              ana.ask({"cmd": "contacts"})["contacts"][0]["connected"], "connected")
        name = ana.ask({"cmd": "contacts"})["contacts"][0]["name"]
        heard_a, heard_s = Path(root) / "ana.json", Path(root) / "sam.json"
        a = Screen(":97", ana, 440, heard_a, f"person:{name}")
        s = Screen(":98", sam, 660, heard_s, "person:Ana", size=f"1120x{TALL[1]}")
        screens = [a, s]

        a.click(CALL_BUTTON)
        until(lambda: sam.ask({"cmd": "call"})["call"], "the call rings", 10)
        offered = sam.ask({"cmd": "call"})["call"].get("offered") or []
        check("the ring offers voice and video", len(offered) == 2)
        time.sleep(0.8)
        s.click(ANSWER)
        until(lambda: (ana.ask({"cmd": "call"})["call"] or {}).get("state") == "live", "answered", 10)
        taken = ana.ask({"cmd": "call"})["call"].get("taken") or []
        check("the answer takes both", taken == offered)
        time.sleep(1.5)
        a.shot("video-1-live.png")
        a.click(CAMERA)
        s.click(CAMERA)
        time.sleep(2)
        s.resize(*TALL)
        time.sleep(7)
        # The pointer aside, so that no tooltip covers the picture.
        a.xdo("mousemove", 150, 400)
        s.xdo("mousemove", 150, 400)
        time.sleep(1)
        a.shot("video-2-wide-ana.png")
        s.shot("video-3-tall-sam.png", TALL_SHOT)
        # Sam's view of Ana, shown whole, then filling again.
        s.click((305 + (TALL[0] - 305) // 2, 300))
        s.xdo("mousemove", 150, 400)
        time.sleep(2)
        s.shot("video-4-tall-sam-whole.png", TALL_SHOT)
        s.click((305 + (TALL[0] - 305) // 2, 300))
        s.xdo("mousemove", 150, 400)
        time.sleep(6)
        a.shot("video-5-wide-ana-after.png")
        a.click(END)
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
        # Ana's self-view is what Sam keeps of her picture, the shape of his.
        src = da["theirs"][0] / da["theirs"][1] if da.get("theirs") else 16 / 9
        keep = min(1, (vs[0] / vs[1]) / src)
        check("Ana's self-view is cut to what Sam keeps", da.get("union") and
              abs(da["union"][0] - keep) < 0.01 and da["union"][1] == 1)
        sv = da.get("self_view") or [1, 1]
        check("Ana's self-view has the shape of Sam's view",
              abs(sv[0] / sv[1] - vs[0] / vs[1]) < 0.05 * (vs[0] / vs[1]))
        check("between two, no reticle", da.get("reticle") is False and ds.get("reticle") is False)
        check("each window fills its view at the end", da.get("fill") is True and ds.get("fill") is True)

        # The pictures fill their views: no bars, of any colour.
        for shot, drawn, who in (("video-2-wide-ana.png", da, "Ana's wide"),
                                 ("video-3-tall-sam.png", ds, "Sam's tall"),
                                 ("video-5-wide-ana-after.png", da, "Ana's, after")):
            window, black, bg = edges(OUT / shot, drawn)
            print(f"{shot}: edges {window:.0%} window colour {bg}, {black:.0%} black")
            check(f"{who} window: the picture reaches every edge of its view",
                  window < 0.05 and black < 0.05)
        window, black, bg = edges(OUT / "video-4-tall-sam-whole.png", ds)
        print(f"video-4-tall-sam-whole.png: edges {window:.0%} window colour {bg}, {black:.0%} black")
        check("shown whole, the bars are the window's colour, not black", window > 0.4 and black < 0.05)
    finally:
        for screen in screens:
            screen.close()
        for p in people:
            p.stop()
    failed = [w for w, ok in results if not ok]
    print(f"\n{len(results) - len(failed)} passed, {len(failed)} failed")
    sys.exit(1 if failed else 0)


if __name__ == "__main__":
    main()
