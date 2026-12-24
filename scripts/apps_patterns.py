#!/usr/bin/env python3
"""Patterns on the desktop (D373), by real clicks: a large target that ticks,
no wrong second click, one back, the time round, a page by itself; and pages
brought in with an AI's answer: a PDF, how it will look, and keeping it, with
the window closed on the way. Pictures go to $OUT/pat-*.png. The pages are
those of node/crates/import/trial; LOOK_PHOTOS has those of data/patterns.json."""
import shutil
import signal
import subprocess
import sys
import time

import apps_scene as scene
from apps_scene import DISPLAY, LIB, Scene, until, xdo
from people import share

PAGES = LIB.parent / "import/trial"
HOLD = """
import sys, gi
gi.require_version("Gtk", "3.0"); gi.require_version("Gdk", "3.0")
from gi.repository import Gtk, Gdk
c = Gtk.Clipboard.get(Gdk.SELECTION_CLIPBOARD)
if len(sys.argv) > 1:
    print(c.wait_for_text() or ""); sys.exit()
c.set_text(sys.stdin.read(), -1); c.connect("owner-change", lambda *_: None)
print("held", flush=True); Gtk.main()
"""


def step(name):
    print("-", name, flush=True)


def copied(text):
    """Another program has this on the clipboard, until it is stopped."""
    p = subprocess.Popen([sys.executable, "-c", HOLD], stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True)
    p.stdin.write(text)
    p.stdin.close()
    assert p.stdout.readline().strip() == "held"
    return p


def clipboard():
    return subprocess.run([sys.executable, "-c", HOLD, "read"], capture_output=True, text=True, timeout=20).stdout


def often(t):
    n = t.get("lap") or 0
    return max(v[1] for v in n) if isinstance(n, list) else n


def laps(prog, space):
    return {t["id"]: (often(t), bool(t.get("done"))) for k in ("row", "section") for t in prog.things(space, k)}


def opened(w, name="Knitting"):
    w.find("Apps", "label", secs=60)
    w.tap("Apps", "label")
    w.find(name, "list item", secs=30)
    w.tap(name, "list item")


def pick(w, path, title):
    """A file, in the window for that: its folder is typed there, and it is clicked."""
    one = until(lambda: (xdo("search", "--onlyvisible", "--name", f"^{title}$").split() or [None])[-1], f"{title!r} is asked")
    time.sleep(1)
    xdo("windowfocus", "--sync", one)
    xdo("key", "ctrl+l")
    time.sleep(0.5)
    xdo("key", "ctrl+a")
    xdo("type", "--delay", 12, f"{path.parent}/")
    time.sleep(0.7)
    xdo("key", "Return")
    time.sleep(1)
    x, y = w.middle(w.find(path.name))
    xdo("mousemove", x, y, "click", 1)
    time.sleep(0.3)
    xdo("mousemove", *w.middle(w.find("Open", "button")), "click", 1)


def down(w, name, tap=True):
    """Turns the page until that is there: far down, nothing is made yet."""
    for _ in range(60):
        if w.has(name):
            return tap and w.tap(name)
        xdo("mousemove", w.at[0] + w.size[0] - 200, w.at[1] + 400, "click", "--repeat", 3, 5)
        time.sleep(0.2)
    raise SystemExit(f"{name!r} is nowhere on the page")


def band(w):
    """The large one that is ticked: the first box that ticks and is wide."""
    return until(lambda: next((x for x in w.all() if x[0] == "check box" and x[2] and x[2][2] > 150), None), "the row that is ticked")


def main():
    with Scene("Ana", "Ben") as s:
        ana, ben = s.people
        prog, space = share(ben, [ana], "patterns", "patterns")
        was = laps(prog, space)

        def new(what, secs=10):
            nonlocal was
            began = time.time()
            now = until(lambda: (n := laps(prog, space)) != was and n, what, secs)
            got = {k: (was.get(k), v) for k, v in now.items() if was.get(k) != v}
            was = now
            return got, time.time() - began

        step("a pattern, and what is ticked in it")
        a = s.window(ana, "laptop")
        opened(a)
        a.find("Boathouse Throw", secs=30)
        time.sleep(1)
        a.shot("pat-1-all")
        a.tap("Boathouse Throw", "button")
        a.find("One back")
        time.sleep(1)
        a.shot("pat-2-one")
        x, y = a.middle(band(a))
        a.click(x, y)
        got, took = new("Ben has the tick")
        assert len(got) == 1, got
        print(f"    Ben has it after {took:.2f} s", flush=True)
        time.sleep(1)
        xdo("mousemove", x, y, "click", "--repeat", 2, "--delay", 90, 1)
        got, _ = new("one more")
        time.sleep(1.5)
        assert len(got) == 1 and laps(prog, space) == was, "a second click at once is none"
        a.shot("pat-3-ticked")
        for _ in range(2):
            a.tap("One back")
            got, _ = new("one less")
            assert len(got) == 1 and all(p[0] > n[0] for p, n in got.values()), got
            time.sleep(0.7)

        step("the whole pattern, and I am here, with which time it is")
        a.tap("The whole pattern")
        time.sleep(1)
        a.shot("pat-4-whole")
        ring = until(lambda: next((x[1] for x in a.all() if x[0] == "button" and x[1].startswith("I am here, Ribbed Edge 1, Side Fern 7")), None), "the ring of Row 15")
        a.tap(ring, "button")
        time.sleep(1)
        a.shot("pat-5-which")
        a.tap("I am here", "button")
        got, _ = new("it is elsewhere")
        time.sleep(1)
        a.shot("pat-6-here")
        assert a.has("Row 15"), "and the window is at the top again, at that row"

        step("a page that is on a device which can't be reached now")
        away = "on another device, which can't be reached now."
        ben.proc.send_signal(signal.SIGSTOP)
        ana.without_files()
        down(a, "The whole pattern")
        down(a, "The pages")
        down(a, "Page 2", tap=False)
        page = until(lambda: next((x for x in a.all() if x[1].endswith(away)), None), "it says so in its place")
        x, y = a.seen(page[1], page[0])
        time.sleep(0.5)
        a.shot("pat-7-away")
        ben.proc.send_signal(signal.SIGCONT)
        for _ in range(20):
            a.click(x, y)
            time.sleep(2)
            if not any(w in x[1] for x in a.all() for w in (away, "Looking for it")):
                break
        else:
            raise SystemExit("it did not come when it was tried again")
        assert not a.has("Larger", "button"), "it is looked for, and not looked at"

        step("a page by itself, and larger")
        time.sleep(1)
        down(a, "Page 1", tap=False)
        page = until(lambda: next((x for x in a.all() if x[1].startswith("Picture of") and x[2] and x[2][2] > 100), None), "the picture of a page")
        x, y = a.seen(page[1], page[0])
        time.sleep(0.5)
        a.shot("pat-7-pages")
        a.click(x, y)
        time.sleep(1.5)
        a.shot("pat-7-page")
        a.find("Larger", "button")
        for _ in range(3):
            a.tap("Larger", "button")
            time.sleep(0.3)
        time.sleep(0.7)
        a.shot("pat-7-larger")
        a.key("Escape")
        time.sleep(0.5)

        step("pages brought in: a PDF, and the window closed meanwhile")
        a.close()
        a = s.window(ana, "laptop")
        opened(a)
        a.find("Boathouse Throw", secs=30)
        a.tap("More", "toggle button")
        a.choose("Bring in from a PDF or photos…")
        a.tap("Choose a PDF or photos…", "button")
        (ana.home / "pages").mkdir()
        shutil.copy(PAGES / "mittens.pdf", ana.home / "pages")
        pick(a, ana.home / "pages/mittens.pdf", "Choose a PDF or photos")
        a.find("2 pages", secs=30)
        time.sleep(1)
        a.shot("pat-8-pages")
        a.tap("Copy the text", "button")
        time.sleep(0.5)
        said = clipboard()
        assert "[cardinal: Patterns]" in said and len(said) > 4000, said[:200]
        a.close()
        a = s.window(ana, "laptop")
        opened(a, "Pages for Knitting")
        a.find("2 pages", secs=30)
        held = copied((PAGES / "mittens.answer.txt").read_text())
        a.tap("Paste the answer", "button")
        a.find("This is what came")
        held.terminate()
        time.sleep(1)
        a.shot("pat-9-came")
        a.tap("See how it looks", "button")
        time.sleep(1.5)
        a.shot("pat-10-look")
        # the one under how it looks, which is on top
        keeps = [x for x in a.all() if x[:2] == ("button", "Keep it in Knitting")]
        a.click(*a.middle(keeps[-1]))
        a.find("One back", secs=60)
        time.sleep(1.5)
        a.shot("pat-11-kept")
        names = [t["name"] for t in prog.things(space, "pattern")]
        until(lambda: len(prog.things(space, "pattern")) == 5, f"Ben has it too, beside {names}", 60)
        assert not any((ana.home / "data").rglob("import/*")), "nothing of it is left behind"
    print("all of it")


if __name__ == "__main__":
    scene.own_bus()
    main()
