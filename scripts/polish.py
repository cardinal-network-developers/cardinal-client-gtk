#!/usr/bin/env python3
"""Files sorted, searched, dragged and moved, with small pictures of
pictures and PDFs and who added what; the person's devices renamed; a
picture in a conversation shown in place of its name; a photo taken with
GStreamer's test source standing in for a camera, and one picked; and a
window that can find no camera, which does not offer one. By real clicks,
drags and keys, judged by what the services hold, with screenshots to read.
Presses in Files while messages come in are each taken.
Same isolation as scene.py; nothing is opened in another application.

    scripts/polish.py [shots-directory]

The window that finds no camera runs with a GStreamer of no plugins, so
that nothing can list a camera, and with PipeWire out of reach.
"""
import os
import shutil
import stat
import subprocess
import sys
import tempfile
import threading
import time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
out_arg = sys.argv[1] if len(sys.argv) > 1 else None
sys.argv = sys.argv[:1]
import copies
import guardians
import scene
from scene import CLIENT, Person
from words import Win

TOOLS = scene.HERE.parent / ".tools/root"
OUT = Path(out_arg or scene.HERE / "shots")
DISPLAY = scene.xdisplay(":91")
HOLD = os.environ.get("POLISH_HOLD")
results = []

# The window says where its buttons and lines are, by their words
# (scripts/words.py); a test clicks words, not places that move.
W = None


def until(f, what, secs=30):
    """scene's, with a picture of where it stopped."""
    try:
        scene.until(f, what, secs)
    except SystemExit:
        shot("stopped-polish.png")
        raise


def tap(words, window="Cardinal Contact", nth=0, secs=20):
    guardians.tap(W, words, window, nth=nth, secs=secs)


def place(words, label=True, window="Cardinal Contact", where=None, secs=20):
    """Where `words` show, once two reports agree: a line by default."""
    end = time.time() + secs
    last = None
    while time.time() < end:
        hits = [p for p in guardians.found(W, words, window, sensitive=None, label=label)
                if where is None or where(p)]
        if hits:
            at = (int(hits[0]["x"]), int(hits[0]["y"]))
            if at == last:
                return at
            last = at
            time.sleep(0.5)
            continue
        time.sleep(0.2)
    shot(f"stopped-{words[:20]}.png")
    raise SystemExit(f"nothing shows {words!r}")


def crumb_files():
    """Files, where the folder is: the first step of the path, not the
    place in the sidebar."""
    return place("Files", label=False, where=lambda p: p["x"] > 330)


def check(what, ok):
    results.append((what, bool(ok)))
    print(("PASS  " if ok else "FAIL  ") + what, flush=True)


def xdo(*args):
    env = {**os.environ, "DISPLAY": DISPLAY, "LD_LIBRARY_PATH": str(TOOLS / "usr/lib/x86_64-linux-gnu")}
    r = subprocess.run([str(TOOLS / "usr/bin/xdotool"), *map(str, args)], env=env,
                       capture_output=True, text=True, timeout=10)
    return r.stdout.strip()


def click(at, button=1):
    xdo("mousemove", at[0], at[1], "click", button)
    time.sleep(0.5)


def drag(start, end):
    """A drag as a hand makes it: press, move a little at a time, let go."""
    xdo("mousemove", *start)
    xdo("mousedown", 1)
    time.sleep(0.2)
    steps = 12
    for i in range(1, steps + 1):
        x = start[0] + (end[0] - start[0]) * i // steps
        y = start[1] + (end[1] - start[1]) * i // steps
        xdo("mousemove", x, y)
        time.sleep(0.05)
    time.sleep(0.4)
    xdo("mouseup", 1)
    time.sleep(0.8)


def type_text(text):
    xdo("type", "--delay", "6", text)
    time.sleep(0.2)


def key(name):
    xdo("key", name)
    time.sleep(0.25)


def shot(name):
    subprocess.run(["import", "-display", DISPLAY, "-window", "root", str(OUT / name)], timeout=20)


def pdf(path):
    """A one-page PDF with two coloured blocks and a line of text, written by hand."""
    stream = (b"0.16 0.44 0.86 rg 40 500 515 220 re f 0.95 0.65 0.25 rg 40 80 300 300 re f "
              b"BT /F1 36 Tf 60 760 Td (Trip plan) Tj ET")
    objs = [
        b"<</Type/Catalog/Pages 2 0 R>>",
        b"<</Type/Pages/Kids[3 0 R]/Count 1>>",
        b"<</Type/Page/Parent 2 0 R/MediaBox[0 0 595 842]/Contents 4 0 R/Resources<</Font<</F1 5 0 R>>>>>>",
        b"<</Length %d>>stream\n" % len(stream) + stream + b"\nendstream",
        b"<</Type/Font/Subtype/Type1/BaseFont/Helvetica>>",
    ]
    out = bytearray(b"%PDF-1.4\n")
    offs = []
    for i, o in enumerate(objs, 1):
        offs.append(len(out))
        out += b"%d 0 obj\n" % i + o + b"\nendobj\n"
    x = len(out)
    out += b"xref\n0 %d\n0000000000 65535 f \n" % (len(objs) + 1)
    for o in offs:
        out += b"%010d 00000 n \n" % o
    out += b"trailer\n<</Size %d/Root 1 0 R>>\nstartxref\n%d\n%%%%EOF\n" % (len(objs) + 1, x)
    Path(path).write_bytes(bytes(out))


def dark(picture, box):
    """Whether anything dark is drawn in a box of a screenshot, such as an icon."""
    x, y, w, h = box
    r = subprocess.run(["convert", str(picture), "-crop", f"{w}x{h}+{x}+{y}", "-colorspace", "gray",
                        "-format", "%[fx:minima]", "info:"], capture_output=True, text=True, timeout=20)
    return float(r.stdout or 1) < 0.4


def names(p, path=""):
    return [f["name"] for f in p.ask({"cmd": "files", "path": path})["files"]]


def window(root, sock, extra, wrap=()):
    env = {**os.environ, "DISPLAY": DISPLAY, "GDK_BACKEND": "x11", "GSK_RENDERER": "cairo",
           "CARDINAL2_SOCKET": str(sock), "NO_AT_BRIDGE": "1",
           "CARDINAL_UI_ALWAYS_ACTIVE": "1", "XDG_DATA_HOME": str(root / "data"),
           "XDG_CACHE_HOME": str(root / "cache"), "XDG_CONFIG_HOME": str(root / "config"),
           "CARDINAL_UI_OPENED": str(root / "opened.txt"),
           "CARDINAL_UI_PLACES": str(root / "places.json"), **extra}
    env.pop("WAYLAND_DISPLAY", None)
    p = subprocess.Popen([*wrap, CLIENT], env=env, stdout=subprocess.DEVNULL,
                         stderr=open(root / "window.log", "ab"))
    time.sleep(2.5)
    return p


def stop(p):
    if p:
        p.terminate()
        try:
            p.wait(5)
        except subprocess.TimeoutExpired:
            p.kill()


def pressed(bo, times=20):
    """In and out of a folder, each press as long as a hand's, while Bo
    writes all the while: every one is taken, though the page is looked at
    again as each message comes."""
    row = place("Trip")
    done = threading.Event()

    def write():
        n = 0
        while not done.is_set() and n < 40 * times:
            n += 1
            bo.cli("say", "Ana", f"line {n}")

    def comes(words):
        end = time.time() + 4
        while time.time() < end:
            if guardians.found(W, words, "Cardinal Contact", sensitive=None, label=True):
                return True
            time.sleep(0.1)
        return False

    writer = threading.Thread(target=write)
    writer.start()
    lost = 0
    try:
        for _ in range(times):
            # Each waits for what is only where it leads: Trip is the name of
            # the folder in it, too.
            for at, then in ((row, "todo.txt"), (None, "plan.txt")):
                at = at or crumb_files()
                xdo("mousemove", *at)
                xdo("mousedown", 1)
                time.sleep(0.12)
                xdo("mouseup", 1)
                if not comes(then):
                    lost += 1
                    click(at)
                    comes(then)
                time.sleep(0.3)
    finally:
        done.set()
        writer.join(60)
    check(f"each of {2 * times} presses in Files is taken while messages come in ({lost} lost)", lost == 0)


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    root = Path(tempfile.mkdtemp(prefix="cp", dir=scene.TMP))
    people, xvfb, client = [], None, None
    try:
        ana, bo, desk = Person(root, "Ana"), Person(root, "Bo"), Person(root, "Desk")
        people = [ana, bo, desk]
        for p in (ana, bo):
            p.cli("init", "--yes", "--name", p.name)
            until(lambda: p.ask({"cmd": "status"}).get("mounted"), f"{p.name} mounts")
        copies.pair(ana, desk)
        until(lambda: len(ana.ask({"cmd": "devices"})["devices"]) == 2, "Ana has two devices")
        code = ana.ask({"cmd": "invite", "address": f"127.0.0.1:{ana.port}", "name": "Ana"})["code"]
        bo.cli("accept", code, "--name", "Ana")
        until(lambda: ana.ask({"cmd": "conversations"})["conversations"], "met")
        who = ana.ask({"cmd": "conversations"})["conversations"][0]["id"]
        ana.ask({"cmd": "contact", "who": who, "name": "Bo"})

        # Ana's files: a folder, a little text, something big, a picture and a PDF.
        ana.ask({"cmd": "mkdir", "path": "Trip"})
        (root / "plan.txt").write_text("the plan\n")
        (root / "big.bin").write_bytes(os.urandom(300_000))
        subprocess.run(["convert", "-size", "640x400", "gradient:#2a6fdb-#f2a541", str(root / "photo.jpg")],
                       check=True, timeout=20)
        pdf(root / "map.pdf")
        for n in ("plan.txt", "big.bin", "photo.jpg", "map.pdf"):
            ana.ask({"cmd": "put", "from": str(root / n), "to": ""})
            time.sleep(1.1)  # each a little newer than the last
        (root / "list.txt").write_text("socks\n")
        bo.ask({"cmd": "put", "from": str(root / "list.txt"), "to": "People/Ana"})
        until(lambda: "list.txt" in names(ana, "People/Bo"), "Bo's file at Ana's", 20)

        global W
        W = Win(DISPLAY, root / "places.json", xdo, OUT)
        guardians.call.OUT = OUT
        xvfb = subprocess.Popen(["Xvfb", DISPLAY, "-screen", "0", "1120x720x24", "-nolisten", "tcp"],
                                stderr=subprocess.DEVNULL)
        time.sleep(0.6)
        client = window(root, ana.sock, {"CARDINAL_UI_CAMERA": "test",
                                         "CARDINAL_UI_PICK": str(root / "photo.jpg"),
                                         # a tone, not this computer's microphone
                                         "CARDINAL_UI_AUDIO": f"tone:520:{root / 'tone.json'}"})
        if HOLD:
            print("holding: DISPLAY", DISPLAY, "root", root, flush=True)
            time.sleep(int(HOLD))
            return 0
        thumbs = root / "cache/cardinal2-gtk/thumbs"
        files_drawn = lambda: [t for t in thumbs.glob("file-*.png")] if thumbs.exists() else []

        # Files: small pictures, two columns, who added what.
        tap("Files")
        until(lambda: len(files_drawn()) == 2, "the picture and the PDF drawn small", 20)
        time.sleep(1)
        shot("polish-gtk-1-files.png")
        check("a picture and a PDF are drawn small, and nothing else", len(files_drawn()) == 2)
        tap("Size")
        shot("polish-gtk-2-by-size.png")
        tap("Modified")
        shot("polish-gtk-3-by-modified.png")
        tap("Name")
        tap("Search this folder")
        type_text("pla")
        time.sleep(1)
        shot("polish-gtk-4-search.png")
        key("ctrl+a")
        key("BackSpace")
        time.sleep(1)

        # Dragged onto a folder, and onto where the folder is.
        drag(place("plan.txt"), place("Trip"))
        until(lambda: "plan.txt" in names(ana, "Trip"), "plan.txt dragged into Trip", 10)
        check("a file dragged onto a folder moves into it", "plan.txt" not in names(ana))
        click(place("Trip"))
        time.sleep(1)
        shot("polish-gtk-5-in-trip.png")
        drag(place("plan.txt"), crumb_files())
        until(lambda: "plan.txt" in names(ana), "plan.txt dragged back up", 10)
        check("and dragged onto Files, where it is, moves it back", "plan.txt" not in names(ana, "Trip"))
        click(crumb_files())
        time.sleep(1)

        # Move to…, from a right click.
        click(place("big.bin"), 3)
        shot("polish-gtk-6-menu.png")
        tap("Move to…")
        time.sleep(1)
        tap("Trip", "Move big.bin")
        time.sleep(1)
        shot("polish-gtk-7-move-to.png")
        tap("Move here", "Move big.bin")
        until(lambda: "big.bin" in names(ana, "Trip"), "big.bin moved", 10)
        check("Move to… moves a file into the folder chosen", "big.bin" not in names(ana))

        # Files from outside, as Files drags them: dropped on the folder
        # shown, a file is added as Add files adds it, copied, never taken
        # from where it was; a folder is said and left out. Dropped on a
        # folder's row, a file goes into that folder.
        (root / "outside").mkdir()
        (root / "outside/Album").mkdir()
        subprocess.run(["convert", "-size", "300x200", "gradient:#3c9a5f-#e0e0e0",
                        str(root / "outside/beach.png")], check=True, timeout=20)
        (root / "outside/todo.txt").write_text("buy milk\n")
        dropped = root / "dropped.txt"

        def drag_in(paths, to):
            dropped.unlink(missing_ok=True)
            env = {**os.environ, "DISPLAY": DISPLAY, "GDK_BACKEND": "x11"}
            src = subprocess.Popen(["/usr/bin/python3", str(scene.HERE / "scripts/drag_files.py"),
                                    str(dropped), *map(str, paths)], env=env,
                                   stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
            try:
                find = lambda: xdo("search", "--onlyvisible", "--name", "^Drag files$")
                until(find, "the window to drag from", 10)
                win = find().split()[0]
                xdo("windowmove", win, 40, 600)
                time.sleep(0.8)
                drag((110, 635), to)
                until(dropped.exists, "the drag ended", 10)
                return dropped.read_text().strip()
            finally:
                src.terminate()
                src.wait(5)

        drawn_before = len(files_drawn())
        how = drag_in([root / "outside/beach.png", root / "outside/Album"], place("map.pdf"))
        until(lambda: "beach.png" in names(ana), "beach.png dropped in", 15)
        check(f"a picture dropped from outside is added to the folder shown ({how})", how == "copied")
        check("and copied: it is still where it came from", (root / "outside/beach.png").exists())
        time.sleep(1.5)
        check("a folder dropped with it is left out", "Album" not in names(ana))
        until(lambda: len(files_drawn()) > drawn_before, "the dropped picture drawn small", 20)
        time.sleep(1)
        shot("polish-gtk-7b-dropped.png")
        check("the picture dropped is drawn small", True)
        how = drag_in([root / "outside/todo.txt"], place("Trip"))
        until(lambda: "todo.txt" in names(ana, "Trip"), f"todo.txt dropped into Trip ({how})", 15)
        check(f"a file dropped on a folder's row goes into that folder ({how})",
              how == "copied" and "todo.txt" not in names(ana))

        pressed(bo)

        # Who added a file, where someone else did.
        click(place("People"))
        time.sleep(0.8)
        click(place("Bo", where=lambda p: p["x"] > 330))
        time.sleep(1)
        shot("polish-gtk-8-added-by.png")
        listed = ana.ask({"cmd": "files", "path": "People/Bo"})["files"]
        check("the service says who added a file", next(f for f in listed if f["name"] == "list.txt")
              .get("added_by") == "Bo")
        click(crumb_files())

        # Devices: this one and the other, renamed.
        tap("Your devices")
        time.sleep(1)
        shot("polish-gtk-9-devices.png")
        for nth, now in ((1, "Desk"), (0, "Laptop")):
            tap("Rename", nth=nth)
            # typed only once its window stands
            until(lambda: guardians.found(W, "Rename", "Rename device"), "the window to rename in", 20)
            time.sleep(0.3)
            key("ctrl+a")
            type_text(now)
            key("Return")
            time.sleep(1)
        called = lambda p: sorted(d["name"] for d in p.ask({"cmd": "devices"})["devices"])
        until(lambda: called(ana) == ["Desk", "Laptop"], "both renamed", 10)
        check("this device and another are renamed", True)
        until(lambda: called(desk) == ["Desk", "Laptop"], "the other device has the names", 20)
        check("and the other device has the new names", True)
        time.sleep(1)
        shot("polish-gtk-10-renamed.png")

        # A picture in the conversation, in place of its name.
        bo.ask({"cmd": "say", "who": "Ana", "text": "a picture", "attach": [str(root / "photo.jpg")]})
        until(lambda: ana.ask({"cmd": "conversations"})["conversations"][0]["unread"], "the picture arrives", 15)
        tap("Bo")
        said = ana.ask({"cmd": "messages", "who": who})["messages"]
        until(lambda: list(thumbs.glob("*-" + said[-1]["id"] + "-0.png")), "the picture drawn small", 15)
        time.sleep(1.5)
        shot("polish-gtk-11-picture.png")
        check("a picture in a conversation is drawn small", True)
        click(place("photo.jpg", label=False))
        opened = root / "opened.txt"
        until(opened.exists, "the picture opened", 10)
        seen = Path(opened.read_text().split()[-1])
        check(f"a click on it opens it, under its own name ({seen.name})", seen.name == "photo.jpg")
        check("kept in a folder of the conversation's, as it came",
              (root / "cache/cardinal2-gtk/conversations") in seen.parents
              and seen.read_bytes() == (root / "photo.jpg").read_bytes())
        click(place("photo.jpg", label=False), 3)
        shot("polish-gtk-11b-picture-menu.png")
        key("Escape")

        # A file that is not a picture opens under its own name, from its
        # menu; two of one name in two messages are two files.
        notes = root / "notes.txt"
        for n, text in enumerate(("first notes\n", "second notes\n")):
            notes.write_text(text)
            bo.ask({"cmd": "say", "who": "Ana", "text": f"notes {n}", "attach": [str(notes)]})
        tiles = lambda: guardians.found(W, "notes.txt", "Cardinal Contact", sensitive=None, label=True)
        until(lambda: len(tiles()) == 2, "both notes shown", 15)
        time.sleep(1)
        got = []
        for nth in (0, 1):
            opened.write_text("")
            at = tiles()[nth]
            click((int(at["x"]), int(at["y"])), 3)
            time.sleep(0.6)
            shot(f"polish-gtk-11c-file-menu-{nth}.png")
            tap("Open")
            until(lambda: opened.read_text().strip(), "the notes opened", 10)
            got.append(Path(opened.read_text().split()[-1]))
        check(f"a file from the conversation opens under its own name ({[g.name for g in got]})",
              [g.name for g in got] == ["notes.txt", "notes.txt"])
        check("two files of one name are two files, each as it came",
              got[0] != got[1] and sorted(g.read_text() for g in got) == ["first notes\n", "second notes\n"])
        check("they are for reading only, and by this person alone",
              all(stat.S_IMODE(g.stat().st_mode) == 0o400 for g in got))
        # One of them is changed all the same, and both are of two hours
        # ago: what becomes of them is seen when the window starts again.
        edited, untouched = got
        edited.chmod(0o600)
        edited.write_text("my own notes\n")
        for g in got:
            ago = g.stat().st_mtime_ns - 2 * 3600 * 10**9
            os.utime(g, ns=(ago, ago))

        # The picture is deleted by who sent it: the copies of it go too.
        its = said[-1]["id"]
        kept_of_it = lambda: [f for f in (root / "cache/cardinal2-gtk").rglob("*") if its in f.name]
        check("the picture and its small one are kept", len(kept_of_it()) == 2)
        m = next(m for m in bo.ask({"cmd": "messages", "who": "Ana"})["messages"] if m["text"] == "a picture")
        bo.ask({"cmd": "delete-message", "who": "Ana", "id": m["id"]})
        check("deleted with its message, nothing of it is left in the cache",
              guardians.until_true(lambda: not kept_of_it(), 20) or print("  ", kept_of_it()))

        # The "+": a photo from the camera (GStreamer's test source), and one picked.
        tap("Add a photo or file")
        time.sleep(1.5)
        shot("polish-gtk-12-plus.png")
        check("with a camera, the + offers Take a photo",
              guardians.until_true(lambda: guardians.found(W, "Take a photo", "Cardinal Contact"), 5))
        tap("Take a photo")
        time.sleep(3)
        shot("polish-gtk-13-camera.png")
        tap("Take photo", None)
        time.sleep(1.5)
        type_text("from the camera")
        key("Return")
        theirs = lambda: bo.ask({"cmd": "messages", "who": "Ana"})["messages"]
        until(lambda: any(m["text"] == "from the camera" for m in theirs()), "the photo at Bo's", 15)
        m = next(m for m in theirs() if m["text"] == "from the camera")
        a = (m["attachments"] or [{}])[0]
        check("the photo goes as a JPEG", a.get("name", "").startswith("Photo ") and a.get("type") == "image/jpeg")
        got = root / "camera.jpg"
        bo.ask({"cmd": "save-attachment", "who": "Ana", "id": m["id"], "index": 0, "to": str(got)})
        size = subprocess.run(["identify", "-format", "%w %h", str(got)], capture_output=True, text=True,
                              timeout=20).stdout
        check("of what the camera saw", size == "320 240")
        check("and is not kept beside it once sent", not list((root / "cache/cardinal2-gtk/camera").iterdir()))
        time.sleep(2)
        shot("polish-gtk-14-sent.png")
        tap("Add a photo or file")
        tap("Photo or video")
        type_text("picked")
        key("Return")
        until(lambda: any(m["text"] == "picked" for m in theirs()), "the picked photo at Bo's", 15)
        m = next(m for m in theirs() if m["text"] == "picked")
        check("Photo or video sends a photo picked", [x["name"] for x in m["attachments"]] == ["photo.jpg"])

        # The conversation and its shared folder, both ways, and from a call.
        opened = root / "opened.txt"
        seen_open = lambda: (opened.read_text().split() or [""])[-1] if opened.exists() else ""
        # Files shared with Bo: from the conversation's Details, its Shared
        # files row.
        tap("Details")
        time.sleep(0.8)
        shot("polish-gtk-15b-details.png")
        tap("Shared files")
        time.sleep(1.5)
        shot("polish-gtk-16-shared-from-chat.png")
        click(place("list.txt"))
        until(lambda: seen_open().endswith("list.txt"), "Bo's file opened", 10)
        check("Shared files in a conversation opens the folder shared with them", True)
        tap("Open conversation")
        time.sleep(1)
        type_text("back here")
        key("Return")
        until(lambda: any(m["text"] == "back here" for m in theirs()), "said in the conversation", 10)
        check("Open conversation in the folder goes back to the conversation", True)
        tap("Call")
        until(lambda: bo.ask({"cmd": "call"})["call"], "Bo rung", 15)
        bo.ask({"cmd": "call-answer"})
        live = lambda: (ana.ask({"cmd": "call"})["call"] or {}).get("state") == "live"
        until(live, "the call live", 15)
        time.sleep(1.5)
        shot("polish-gtk-17-call.png")
        tap("Shared files")
        # The folder, in the call: its line says so. Until then the places
        # reported are the call's page, and a click on list.txt where the
        # folder was before the call went to nothing.
        until(lambda: any(l.startswith("On a call with Bo") for l in guardians.lines(W, "Cardinal Contact")),
              "the folder shown in the call", 20)
        time.sleep(0.5)
        shot("polish-gtk-18-shared-from-call.png")
        opened.write_text("")
        # Where the row was said to be may be from just before the call's
        # line pushed the list down: clicked again where it then is.
        for _ in range(3):
            click(place("list.txt"))
            if guardians.until_true(lambda: seen_open().endswith("list.txt"), 5):
                break
            shot("polish-gtk-18b-not-opened.png")
        until(lambda: seen_open().endswith("list.txt"), "Bo's file opened in the call", 5)
        check("from a call, Shared files opens the folder, and the call goes on", live())
        tap("Open conversation")
        time.sleep(1.2)
        shot("polish-gtk-19-conversation-in-call.png")
        type_text("during the call")
        key("Return")
        until(lambda: any(m["text"] == "during the call" for m in theirs()), "said in the call", 10)
        check("and Open conversation goes to the conversation, the call still on", live())
        tap("Back to call")
        time.sleep(1.2)
        shot("polish-gtk-20-back-to-call.png")
        bo.ask({"cmd": "call-end"})
        until(lambda: not ana.ask({"cmd": "call"})["call"], "the call ended", 15)
        stop(client)
        client = None

        # The same window where no camera can be found. GStreamer is given
        # no plugins at all, so no device provider (v4l2, PipeWire,
        # libcamera) is there to list or probe one, and PipeWire is out of
        # reach too. Nothing of the computer's is opened or looked at, and
        # it needs no user namespace, which Saint Joseph does not allow.
        run = root / "run"
        run.mkdir()
        none = root / "no-plugins"
        none.mkdir()
        client = window(root, ana.sock, {"XDG_RUNTIME_DIR": str(run),
                                         "GST_PLUGIN_SYSTEM_PATH_1_0": str(none),
                                         "GST_PLUGIN_PATH_1_0": str(none),
                                         "GST_REGISTRY_1_0": str(root / "no-plugins.bin"),
                                         "GST_REGISTRY_FORK": "no"})
        check("as the window starts, a copy opened two hours ago is gone, its folder too",
              guardians.until_true(lambda: not untouched.parent.exists(), 10))
        check("and one that was changed is left as it is, and the log says so",
              edited.read_text() == "my own notes\n"
              and guardians.until_true(lambda: "not written by this window: 1\n" in (root / "window.log").read_text(), 5))
        tap("Bo")
        tap("Add a photo or file")
        time.sleep(2.5)
        shot("polish-gtk-15-no-camera.png")
        check("where no camera is found, Take a photo is not offered",
              guardians.found(W, "Photo or video", "Cardinal Contact")
              and not guardians.found(W, "Take a photo", "Cardinal Contact"))
    finally:
        stop(client)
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
