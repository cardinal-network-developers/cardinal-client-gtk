#!/usr/bin/env python3
"""A group video call of four (`basics/video.md#groups`). Each camera is
GStreamer's test picture, a pattern of its own (CARDINAL_UI_CAMERA=test):
no camera is opened. Sound is each window's test tone, as in call.py: no
microphone either.

Ana has a picture for Cy. Ana, Bo and Cy go live: before any video, each
face in Ana's window is named as the service names that voice, Cy's with
Ana's picture of her waiting in its place. Nobody is asked anything with
the cameras off (`basics/video.md#cameras`). Ana turns her camera on: Bo
and Cy are asked "Ana is sharing video. Show?", Ana nothing. Bo clicks
Show; Cy turns her camera on and is asked nothing, seeing the others; Bo's
camera on, Ana, hers on, sees both unasked. Cy's window is made tall.
Everyone speaking alike, each window shows the others in a grid. Bo and Cy
mute: in Bo's window Ana, speaking, is large and asked for large, Cy small
and asked for small, and the pictures come at those sizes, whole, each
window cutting them to its faces. Ana pins Cy:
Cy is large in her window though nobody speaks. Dee joins, with a window
that shows no faces: it asks nobody for anything and is given no picture,
while the others see her. Ana's self-view, cut to the union of what Bo and
Cy keep, marks with the yellow reticle what both of them see. Bo's camera
off takes his picture from Ana's face of him, asking nothing.

    scripts/group_video.py [shots-directory]
"""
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
from call import Screen, check, results
from video import pixels, measure
import guardians

# This drive says each device's conditions itself (`conditions`, on a
# connection held open: scene.py); a window says nothing of them, since a
# window's word replaces the drive's (D291).
os.environ.setdefault("CARDINAL_UI_METERED", "none")

OUT = Path(out_arg or scene.HERE / "shots")
call.OUT = OUT
# The windows: a desktop's, and Cy's made tall.
WIDE = (1400, 900)
TALL = (760, 1000)
SCREEN = "1600x1000"


def meet(a, b):
    """`a` invites `b`; each calls the other by their own name."""
    code = a.ask({"cmd": "invite", "address": f"127.0.0.1:{a.port}", "name": a.name})["code"]
    b.cli("accept", code, "--name", a.name)

    def known():
        for c in a.ask({"cmd": "contacts"})["contacts"]:
            if b.name in (c.get("name"), c.get("suggested")) and c.get("connected"):
                return c
    until(known, f"{a.name} meets {b.name}")
    c = known()
    if c["name"] != b.name:
        a.ask({"cmd": "contact", "who": c["id"], "name": b.name})


def drawn(report):
    """How a window draws the call now, as it writes it each second."""
    try:
        return json.loads(Path(str(report) + ".drawn").read_text())
    except (OSError, ValueError):
        return {}


def camera_on(screen, report, name):
    """Clicks Camera until the window shows what it sends."""
    for _ in range(3):
        screen.press("camera")
        screen.xdo("mousemove", 5, 5)
        end = time.time() + 6
        while time.time() < end:
            if drawn(report).get("self_view"):
                return
            time.sleep(0.2)
    screen.shot(f"gv-camera-{name.lower()}-failed.png")
    raise SystemExit(f"{name}'s camera did not come on")


def faces(report):
    return {f["voice"]: f for f in drawn(report).get("faces") or []}


def click_face(screen, report, voice):
    d = drawn(report)
    x, y = d["at"]
    r = faces(report)[voice]["rect"]
    screen.click((round(x + r[0] + r[2] / 2), round(y + r[1] + r[3] / 2)))
    screen.xdo("mousemove", 5, 5)


def yellow(png, box):
    """How many pixels of `box` are the reticle's yellow."""
    rows = pixels(png, box)
    return sum(1 for row in rows for (r, g, b) in row if r > 190 and 150 < g < 235 and b < 110)


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    os.environ["CARDINAL_UI_CAMERA"] = "test"
    root = tempfile.mkdtemp(prefix="gv", dir=scene.TMP)
    people, screens = [], []
    try:
        ana, bo, cy, dee = (Person(root, n) for n in ("Ana", "Bo", "Cy", "Dee"))
        people = [ana, bo, cy, dee]
        for p in people:
            p.cli("init", "--yes", "--name", p.name)
            until(lambda: p.ask({"cmd": "status"}).get("mounted"), f"{p.name} mounts")
            p.ask({"cmd": "conditions", "plugged_in": False, "metered": False})
        for i in range(4):
            for j in range(i + 1, 4):
                meet(people[i], people[j])
        g = ana.ask({"cmd": "group-create", "name": "Family", "people": ["Bo", "Cy", "Dee"]})["group"]
        for p in people[1:]:
            until(lambda: p.ask({"cmd": "groups"})["offers"], f"{p.name} is offered the group")
            p.ask({"cmd": "group-join", "group": g})
        until(lambda: all(len(p.ask({"cmd": "group-members", "group": g})["members"]) == 4
                          for p in people), "everyone sees everyone")

        # Ana's picture for Cy, a plain magenta square: what waits for Cy's video.
        cy_id = next(c["identity"] for c in ana.ask({"cmd": "contacts"})["contacts"] if c.get("name") == "Cy")
        face_png = Path(root) / "cy-face.png"
        subprocess.run(["convert", "-size", "256x256", "xc:#d020d0", str(face_png)], check=True, timeout=20)
        set_pic = ana.ask({"cmd": "contact", "who": cy_id, "picture": str(face_png)})
        if set_pic.get("ok") is False:
            raise SystemExit(f"Ana's picture for Cy: {set_pic}")

        reports = {p.name: Path(root) / f"{p.name.lower()}.json" for p in people}
        screen_of = {}
        for p, display, hz, pattern in ((ana, ":171", 440, 0), (bo, ":172", 550, 18),
                                        (cy, ":173", 660, 21), (dee, ":174", 770, 24)):
            os.environ["CARDINAL_UI_CAMERA_PATTERN"] = str(pattern)
            if p is dee:
                # Dee's window shows no faces: it asks nobody for anything.
                os.environ["CARDINAL_UI_FACES"] = "0"
            # Ana's window also says where its words are, for her list of
            # who is in the call.
            places = Path(root) / f"places-{p.name.lower()}.json"
            screen_of[p.name] = Screen(display, p, hz, reports[p.name], "files", size=SCREEN,
                                       env={"CARDINAL_UI_PLACES": str(places)} if p is ana else None)
            screen_of[p.name].places = places
            os.environ.pop("CARDINAL_UI_FACES", None)
        os.environ.pop("CARDINAL_UI_CAMERA_PATTERN", None)
        a, b, c, d = (screen_of[n] for n in ("Ana", "Bo", "Cy", "Dee"))
        screens = [a, b, c, d]

        ana.ask({"cmd": "call-start", "group": g})
        for p in (bo, cy):
            until(lambda: (p.ask({"cmd": "call"})["call"] or {}).get("state") == "ringing",
                  f"{p.name} is rung", 20)
            p.ask({"cmd": "call-answer"})
        until(lambda: all((p.ask({"cmd": "call"})["call"] or {}).get("state") == "live"
                          for p in (ana, bo, cy)), "three are live", 20)
        for s in (a, b, d):
            s.resize(*WIDE)
        c.resize(*TALL)
        until(lambda: all(drawn(reports[n]).get("view") for n in ("Ana", "Bo", "Cy")),
              "the call's video shows", 20)
        # Before any video: each face named as the service names that voice.
        def named():
            f = {x.get("name"): x for x in faces(reports["Ana"]).values()}
            return set(f) == {"Bo", "Cy"} and f["Cy"].get("placeholder") and f
        try:
            until(named, "Ana's window names Bo and Cy", 30)
        except SystemExit:
            print("ana draws:", json.dumps(drawn(reports["Ana"]).get("faces")))
            print("ana's call says:", json.dumps(ana.ask({"cmd": "call"})["call"].get("voices")))
            a.shot("gv-0-names-ana-failed.png", WIDE)
            raise
        time.sleep(1.5)
        a.shot("gv-0-names-ana.png", WIDE)
        f = named()
        print("ana, before video:", json.dumps(f))
        check("before any video, Ana's window names each face: Bo and Cy", bool(f))
        check("Cy's face waits with Ana's picture of her, Bo's with none",
              f["Cy"]["picture"] is None and f["Cy"]["placeholder"]
              and Path(f["Cy"]["placeholder"]).is_file() and f["Bo"]["placeholder"] is None)
        # The faces swap places as each speaks in turn, so the whole room is
        # looked at: only Cy's face has a picture to show.
        dv = drawn(reports["Ana"])
        (x0, y0), (vw, vh) = [round(v) for v in dv["at"]], dv["view"]
        magenta = sum(1 for row in pixels(OUT / "gv-0-names-ana.png", (x0, y0, vw, vh))
                      for (pr, pg, pb) in row if pr > 170 and pg < 80 and pb > 170)
        print("magenta pixels in the faces:", magenta)
        check("and it shows: Ana's picture of Cy where her video will be", magenta > 1000)
        # The cameras off: nobody is asked anything, nothing is asked of
        # anyone, and nothing is sent.
        time.sleep(4)
        a.shot("gv-0b-unasked-ana.png", WIDE)
        before = {n: drawn(reports[n]) for n in ("Ana", "Bo", "Cy")}
        for n, dn in before.items():
            print(n, "cameras off:", json.dumps({k: dn.get(k) for k in (
                "show", "asks", "video_shown", "video_sent", "levels_said", "their_camera")}),
                [f.get("picture") for f in dn.get("faces") or []])
        check("no prompt at call start with the cameras off: no window asks",
              all(d.get("asks") is None for d in before.values())
              and not any("show" in x.buttons() for x in (a, b, c)))
        check("and the service says each voice's camera is off",
              all(d.get("their_camera") and len(d["their_camera"]) == 2
                  and not any(on for _, on in d["their_camera"]) for d in before.values()))
        check("no window shows a picture",
              all(d.get("show") is False and d.get("video_shown") == 0
                  and not any(f.get("picture") for f in d.get("faces") or []) for d in before.values()))
        check("each asked every sender for nothing (level 0), and nothing more",
              all(d.get("levels_said") and all(l == 0 for _, l in d["levels_said"])
                  and len({v for v, _ in d["levels_said"]}) == 2 for d in before.values()))
        check("so no camera's pictures went anywhere", all(d.get("video_sent") == 0 for d in before.values()))
        # Ana's camera on: Bo and Cy are asked, Ana is not.
        camera_on(a, reports["Ana"], "Ana")
        until(lambda: all(drawn(reports[n]).get("asks") == "Ana is sharing video. Show?" for n in ("Bo", "Cy")),
              "Bo and Cy are asked", 20)
        b.shot("gv-0c-asked-bo.png", WIDE)
        check("prompt when another turns her camera on: Bo and Cy asked 'Ana is sharing video. Show?'",
              all("show" in x.buttons() for x in (b, c)))
        check("and Ana, her own camera on, is asked nothing",
              drawn(reports["Ana"]).get("asks") is None and "show" not in a.buttons())
        # Bo says yes; Cy turns her camera on and is asked nothing; then Bo's.
        b.press("show")
        b.xdo("mousemove", 5, 5)
        camera_on(c, reports["Cy"], "Cy")
        camera_on(b, reports["Bo"], "Bo")
        # Each learns the others' voices from their sound, and their pictures come.
        until(lambda: all(len(faces(reports[n])) == 2 and
                          all(f["picture"] for f in faces(reports[n]).values())
                          for n in ("Ana", "Bo", "Cy")), "each shows two faces with pictures", 40)
        time.sleep(3)
        a.shot("gv-1-three-grid-ana.png", WIDE)
        fa, fb, fc = (set(faces(reports[n])) for n in ("Ana", "Bo", "Cy"))
        voice = {"Ana": (fb & fc).pop(), "Bo": (fa & fc).pop(), "Cy": (fa & fb).pop()}
        print("voices", voice)
        check("each window shows both others", all(len(faces(reports[n])) == 2 for n in ("Ana", "Bo", "Cy")))
        now = {n: drawn(reports[n]) for n in ("Ana", "Bo", "Cy")}
        check("no prompt when one's own camera is on: Ana and Cy see the others unasked, none asks",
              all(d.get("asks") is None and d.get("show") is True for d in now.values())
              and not any("show" in x.buttons() for x in (a, b, c)))

        # Bo's camera is the moving ball, cut by his window to what Ana and
        # Cy keep: round in Ana's face of him.
        def bo_tile(_png):
            dn = drawn(reports["Ana"])
            f = {x["voice"]: x for x in dn.get("faces") or []}.get(voice["Bo"])
            if not f:
                return None
            (x0, y0), (fx, fy, fw, fh) = [round(v) for v in dn["at"]], f["rect"]
            exclude = []
            if dn.get("self_view_at") and dn.get("self_view"):
                sx, sy = dn["self_view_at"]
                exclude.append((x0 + sx, y0 + sy, *dn["self_view"]))
            band = (dn.get("controls") or {}).get("band")
            if band:
                exclude.append((x0 + band[0], y0 + band[1], band[2], band[3]))
            return (x0 + fx + 2, y0 + fy + 2, fw - 4, fh - 4), exclude
        bo_tile.report = reports["Ana"]
        a.xdo("mousemove", 5, 5)
        bo_ratio = measure(a, "group-bo-in-ana", bo_tile, shot=WIDE)
        print("Bo's picture in Ana's window:", {x["voice"]: x.get("picture") for x in faces(reports["Ana"]).values()})
        check(f"Bo's ball is round in Ana's face of him ({bo_ratio and round(bo_ratio, 3)})",
              bo_ratio is not None and abs(bo_ratio - 1) <= 0.08)

        # The compact row over the faces, and their names clear of it.
        da = drawn(reports["Ana"])
        (x0, y0), (vw, vh) = [round(v) for v in da["at"]], da["view"]
        a.xdo("mousemove", x0 + vw // 3, y0 + vh // 3)
        time.sleep(0.2)
        a.xdo("mousemove", x0 + vw // 3 + 7, y0 + vh // 3 + 4)
        time.sleep(1.2)
        a.shot("gv-8-controls-ana.png", WIDE)
        da = drawn(reports["Ana"])
        band = da["controls"]["band"]
        names = [f.get("name_at") for f in da.get("faces") or [] if f.get("name")]
        print("controls", da["controls"], "names at", names)
        meets = lambda r, q: r[0] < q[0] + q[2] and q[0] < r[0] + r[2] and r[1] < q[1] + q[3] and q[1] < r[1] + r[3]
        check("the compact row shows over the bottom of the faces",
              da["controls"]["compact"] and not da["controls"]["faded"] and band and band[1] > vh * 0.75)
        check("and no face's name is under it", names and band and not any(meets(n, band) for n in names))
        wi = a.buttons().get("who_is_in_it")
        check(f"Who is in it is in the row, no separate Add, and nothing is stacked below the faces ({wi})",
              wi is not None and band is not None and "add_people" not in a.buttons()
              and abs((wi[1] + wi[3] / 2) - (y0 + band[1] + band[3] / 2)) < 12
              and band[0] >= 0 and band[0] + band[2] <= vw
              and da["controls"].get("stacked") is False)
        # Its list opens over the faces: who is in the group, on the call
        # or with Ring, and Add people, Ana being the owner.
        a.press("who_is_in_it")
        until(lambda: (drawn(reports["Ana"]).get("controls") or {}).get("people_open"),
              "the list of who is in it opens", 10)
        time.sleep(0.8)
        listed = guardians.lines(a, "Cardinal Contact")
        check(f"over video, the list says Bo and Cy are on the call, rings Dee, and has Add people ({listed})",
              listed.count("On the call") == 2 and guardians.found(a, "Ring Dee", "Cardinal Contact")
              and guardians.found(a, "Add people", "Cardinal Contact")
              and drawn(reports["Ana"])["controls"].get("stacked") is False)
        a.shot("gv-8b-who-is-in-it-ana.png", WIDE)
        a.xdo("key", "Escape")
        until(lambda: not (drawn(reports["Ana"]).get("controls") or {}).get("people_open"),
              "the list closes", 10)
        a.xdo("mousemove", 5, 5)
        da = drawn(reports["Ana"])
        print("ana, three speaking:", json.dumps(da.get("faces")), da.get("mode"))
        check("three speaking alike: Ana's window shows Bo and Cy in a grid",
              da.get("mode") == "Grid" and set(faces(reports["Ana"])) == {voice["Bo"], voice["Cy"]})
        check("each face of two side by side is wide enough to be asked for large",
              all(f["level"] == 2 and f["rect"][2] >= 480 for f in da["faces"]))
        check("with video, the names stay: Bo and Cy",
              {x.get("name") for x in da["faces"]} == {"Bo", "Cy"})
        check("the faces of a grid are alike", len({tuple(f["rect"][2:]) for f in da["faces"]}) == 1)

        # Bo and Cy mute: Ana has the floor in their windows.
        b.press("mute")
        c.press("mute")
        b.xdo("mousemove", 5, 5)
        c.xdo("mousemove", 5, 5)

        def ana_large_for_bo():
            f = faces(reports["Bo"])
            big, small = f.get(voice["Ana"]), f.get(voice["Cy"])
            return (drawn(reports["Bo"]).get("mode") == "Speaker" and big and small
                    and big["level"] == 2 and small["level"] == 1
                    and big["picture"] and small["picture"]
                    and big["picture"][0] > 2 * small["picture"][0])
        until(ana_large_for_bo, "Ana is large in Bo's window, at the large size", 30)
        time.sleep(1.5)
        b.shot("gv-2-three-speaker-bo.png", WIDE)
        f = faces(reports["Bo"])
        big, small = f[voice["Ana"]], f[voice["Cy"]]
        print("bo, Ana speaking:", json.dumps(f))
        check("in Bo's window Ana, speaking, is large and asked for large",
              big["level"] == 2 and big["rect"][2] >= 3 * small["rect"][2])
        check("Cy is small below her, asked for small",
              small["level"] == 1 and small["rect"][1] >= big["rect"][1] + big["rect"][3])
        area = lambda p: p[0] * p[1]
        check("Ana's picture comes large (about 960 by 540's pixels), Cy's small (320 by 180's)",
              area(big["picture"]) > 0.8 * 960 * 540 and area(small["picture"]) <= 1.05 * 320 * 180)
        shape = lambda p: p[0] / p[1]
        check(f"each sends the whole picture, whatever the faces' shapes: both 16 by 9 "
              f"({big['picture']} for a face of {big['rect'][2:]}, {small['picture']})",
              abs(shape(big["picture"]) - 16 / 9) < 0.03 and abs(shape(small["picture"]) - 16 / 9) < 0.03)

        # Ana pins Cy: large in her window, though nobody speaks.
        until(lambda: drawn(reports["Ana"]).get("mode") == "Grid", "nobody has the floor for Ana", 20)
        click_face(a, reports["Ana"], voice["Cy"])

        def cy_pinned():
            f = faces(reports["Ana"])
            cyf, bof = f.get(voice["Cy"]), f.get(voice["Bo"])
            return (cyf and bof and cyf["pinned"] and cyf["level"] == 2 and bof["level"] == 1
                    and cyf["rect"][2] >= 3 * bof["rect"][2])
        until(cy_pinned, "Cy pinned large in Ana's window", 10)
        check("pinned, Cy is large in Ana's window and asked for large; Bo small", True)

        # Dee joins, her window asking nothing of anyone.
        until(lambda: (dee.ask({"cmd": "call"})["call"] or {}).get("state") == "ringing", "Dee is rung", 10)
        dee.ask({"cmd": "call-answer"})
        until(lambda: (dee.ask({"cmd": "call"})["call"] or {}).get("state") == "live", "Dee is live", 15)
        time.sleep(2)
        until(lambda: drawn(reports["Dee"]).get("view"), "Dee's call shows", 20)
        time.sleep(1)
        camera_on(d, reports["Dee"], "Dee")
        until(lambda: (faces(reports["Ana"]).get(voice["Cy"]) or {}).get("pinned")
              and len(faces(reports["Ana"])) == 3
              and all(x["picture"] for x in faces(reports["Ana"]).values()),
              "Ana sees three, Cy still pinned", 40)
        time.sleep(3)
        a.shot("gv-3-four-pinned-ana.png", WIDE)
        da = drawn(reports["Ana"])
        print("ana, four, Cy pinned:", json.dumps(da.get("faces")), "self-view", da.get("self_view"),
              "at", da.get("self_view_at"), "on", da.get("on"), "reticle", da.get("reticle_at"))
        dee_v = (set(faces(reports["Ana"])) - {voice["Bo"], voice["Cy"]}).pop()
        voice["Dee"] = dee_v
        fa = faces(reports["Ana"])
        check("with four, Ana's window shows the other three, Cy pinned large, Bo and Dee small",
              fa[voice["Cy"]]["level"] == 2 and fa[voice["Bo"]]["level"] == 1 and fa[dee_v]["level"] == 1)
        check("Dee, newly heard, is named in Ana's window", fa[dee_v].get("name") == "Dee")
        check("Dee's picture reaches Ana, though Dee's window asks for none",
              fa[dee_v]["picture"] is not None)
        # The self-view: on the pinned face's corner, cut to the union, with the reticle.
        on, at, sv = da.get("on"), da.get("self_view_at"), da.get("self_view")
        cyr = fa[voice["Cy"]]["rect"]
        band = (da.get("controls") or {}).get("band")
        check("Ana's self-view sits on the large face's lower right corner, or just above the row "
              "of buttons where they would meet",
              on == cyr and at and sv and abs(at[0] + sv[0] + 14 - (cyr[0] + cyr[2])) <= 1
              and (abs(at[1] + sv[1] + 14 - (cyr[1] + cyr[3])) <= 1
                   or (band and abs(at[1] + sv[1] + 6 - band[1]) <= 1)))
        check("Bo and Cy keep different shapes of Ana: the reticle is drawn", da.get("reticle") is True)
        x0, y0 = [round(v) for v in da["at"]]
        box = (x0 + at[0], y0 + at[1], sv[0], sv[1])
        n = yellow(OUT / "gv-3-four-pinned-ana.png", box)
        print("yellow pixels in Ana's self-view:", n)
        check("and it shows: yellow corners in the self-view", n > 20)

        # Unpinned, everyone speaking again: three in a grid for Ana.
        click_face(a, reports["Ana"], voice["Cy"])
        b.press("mute")
        c.press("mute")
        for s in (a, b, c):
            s.xdo("mousemove", 5, 5)
        until(lambda: drawn(reports["Ana"]).get("mode") == "Grid" and len(faces(reports["Ana"])) == 3
              and not any(x["pinned"] for x in faces(reports["Ana"]).values()), "a grid of three", 30)
        time.sleep(3)
        a.shot("gv-4-four-grid-ana.png", WIDE)
        b.shot("gv-5-four-bo.png", WIDE)
        c.shot("gv-6-four-cy-tall.png", (TALL[0] + 40, TALL[1]))
        d.shot("gv-7-four-dee-none.png", WIDE)
        check("unpinned and everyone speaking, Ana's window is a grid of three", True)
        dd = drawn(reports["Dee"])
        check("Dee's window shows no faces", not dd.get("faces"))

        # Bo's camera off: his picture goes from Ana's face of him, nothing asked.
        b.press("camera")
        b.xdo("mousemove", 5, 5)

        def bo_hidden():
            f = faces(reports["Ana"]).get(voice["Bo"]) or {}
            return f.get("camera") is False and f.get("picture") is None
        until(bo_hidden, "Bo's picture goes from Ana's window", 20)
        time.sleep(1.5)
        a.shot("gv-9-bo-camera-off-ana.png", WIDE)
        fa = faces(reports["Ana"])
        check("camera off hides: Bo's face in Ana's window has no picture, the others theirs",
              fa[voice["Bo"]]["picture"] is None and fa[voice["Cy"]]["picture"] and fa[voice["Dee"]]["picture"])
        check("and nothing is asked", drawn(reports["Ana"]).get("asks") is None
              and drawn(reports["Cy"]).get("asks") is None)

        for p in people:
            p.ask({"cmd": "call-end"})
        until(lambda: all(r.exists() for r in reports.values()), "reports", 20)
        r = {n: json.loads(reports[n].read_text()) for n in reports}
        for n in r:
            gv = r[n].get("group_video") or {}
            print(n, json.dumps({k: r[n].get(k) for k in ("video_sent", "video_shown", "frames", "lost")}),
                  json.dumps(gv)[:600])
        gd = r["Dee"]["group_video"]
        check("a window asking none is given none: Dee was shown no picture",
              r["Dee"]["video_shown"] == 0 and not gd["shown_of"])
        check("and asked each for nothing, plainly: level 0, never more",
              gd["levels_said"] and all(lv == 0 for _, lv in gd["levels_said"]))
        check("Dee's own pictures went out to those who asked", (r["Dee"]["video_sent"] or 0) > 50)
        ga, gb = r["Ana"]["group_video"], r["Bo"]["group_video"]
        check("Ana was asked for both sizes, and sent both",
              ga["sent_small"] > 50 and ga["sent_large"] > 50)
        check("Bo was given Ana's large and Cy's small",
              gb["shown_of"][voice["Ana"]][1] > 20 and gb["shown_of"][voice["Cy"]][0] > 20)
        said = [l for v, l in ga["levels_said"] if v == voice["Cy"]]
        check("Ana said Cy's level as it changed: nothing until her yes, then large in the grid, "
              "small, large pinned", said[:2] == [0, 2] and 1 in said[2:] and 2 in said[2:])
        check("key pictures were asked for as sizes started", all(r[n]["group_video"]["keys_asked"] > 0
                                                                 for n in ("Ana", "Bo", "Cy")))
        check("and made when asked", sum(r[n]["group_video"]["keys_made"] for n in r) > 0)
        tone = lambda rep: {int(t["hz"]): t["strength"] for t in rep["tones"]}
        check("sound went on beside it: Bo heard Ana", tone(r["Bo"])[440] > 0.01)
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
