#!/usr/bin/env python3
"""Keeping a copy of each other's things (D331 to D333), and how many
copies there are (D329, D330), and everything back from someone who keeps
it, by real clicks.

Ana has one device, with three files on it; Ben's, plugged in, can keep
copies for others. Ana's Preferences › Storage says her files have only one
copy, on this device, and that the 24 words would not bring them back by
themselves, with two ways to more: Add a device leads to Your devices, and
Ask someone to keep a copy… to her conversation with Ben, the words in its
field, sent only when she sends them. She asks for three copies, and lets
Cardinal choose again. On Ana's page Ben offers to keep a copy of her
things: he is told what he keeps and what she is told, a size with no unit
is refused beside the form, and he gives 50 MB. Her conversation shows it
as a card with what his devices see, "Yes, thank you" and "No thanks"; she
says yes, and both see how much is kept as it comes; a file she writes then
is said to be new until it is judged. Ben changes the room
to 60 MB with no new yes. Ana's Stop… says how many files would have one copy, and
she cancels; Ben stops, what he kept is still there, and he deletes it at
once. He offers again and she says no thanks. A last time she says yes, and then
her device is lost: from what he keeps for her, Ben's window leads to Help
Ana come back…, which says that everything he keeps comes back with the
code; her new device's window takes the code with her 24 words, and her
files are there, to the last byte (D341). Judged by what the services
hold and what the windows say, with screenshots. Same isolation as
scene.py.

    scripts/storage.py [shots-directory]

STORAGE_DISPLAYS names the two displays (default :191,:192).
"""
import os
import re
import sys
import tempfile
import time
import traceback
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
out_arg = sys.argv[1] if len(sys.argv) > 1 else None
sys.argv = sys.argv[:1]
import scene
import call
from call import check
from copies import content
from guardians import finish, found, lines, meet, tap, until_true, window, words_of
from helping import CODE, WORDS, texts, typed
from host_card import on_screen, shows, tap_under, under
from hosting import tap_line
from settings import prefs

# This drive says each device's conditions itself (`conditions`, on a
# connection held open: scene.py); a window says nothing of them, since a
# window's word replaces the drive's (D291).
os.environ.setdefault("CARDINAL_UI_METERED", "none")

OUT = Path(out_arg or scene.HERE / "shots")
call.OUT = OUT
DISPLAYS = os.environ.get("STORAGE_DISPLAYS", ":191,:192").split(",")
MAIN = "Cardinal Contact"
# Copies are made, looked at and counted every moment, and what is let go
# of stays the days agreed.
QUICK = {
    "CARDINAL2_TEST_FILL_GAP_MS": "200",
    "CARDINAL2_TEST_FILL_WHOLE_MS": "1500",
    "CARDINAL2_TEST_PULL_SECS": "2",
    "CARDINAL2_TEST_CHECK_INTERVAL_MS": "1000",
    # A file is new, and not judged, for ten seconds.
    "CARDINAL2_TEST_CHECK_MIN_AGE_MS": "10000",
    "CARDINAL2_TEST_SPREAD_INTERVAL_MS": "400",
    "CARDINAL2_TEST_SPREAD_AGAIN_MS": "1500",
}
ASK = "Could your always-on device keep a copy of my things?"


def storing(p, mine):
    """The last of `p`'s agreements to store one way, ended or not."""
    all_ = [s for s in p.ask({"cmd": "storing"})["storing"] or [] if s["mine"] == mine]
    return all_[-1] if all_ else {}


def held(s):
    return max([d.get("held") or 0 for d in s.get("devices") or []] or [0])


def field(screen, words, window_, text):
    """Types `text` in the field called `words`, in place of what is there."""
    tap(screen, words, window_)
    screen.xdo("key", "ctrl+a")
    screen.xdo("type", "--delay", "6", text)
    time.sleep(0.3)


def says(screen, start, secs=20):
    """Waits until a line that starts so is shown."""
    return until_true(lambda: shows(screen, start), secs)


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    root = tempfile.mkdtemp(prefix="st", dir=scene.TMP)
    everyone, screens, said = [], [], {}
    try:
        for n in ("Ana", "Ben"):
            p = scene.Person(root, n, env=QUICK)
            everyone.append(p)
            said[n] = p.cli("init", "--yes", "--name", n)
            scene.until(lambda: p.ask({"cmd": "status"}).get("mounted"), f"{n} mounts")
        ana, ben = everyone
        ana.ask({"cmd": "conditions", "plugged_in": True, "metered": False})
        ben.ask({"cmd": "conditions", "plugged_in": True, "metered": False})
        meet(ben, ana)
        for i, n in enumerate(("Boat.jpg", "Garden.jpg", "Letter.odt")):
            (ana.mount / n).write_bytes(content(400_000 + i, 7 + i))
        ana.cli("flush")
        check("Ana's service counts her files",
              until_true(lambda: ((ana.ask({"cmd": "status"}).get("copies") or {}).get("tally") or {})
                         .get("files") == 3, 30))
        check("Ben's says his device can keep copies for others",
              until_true(lambda: ben.ask({"cmd": "storing"}).get("can"), 30))

        a = window(DISPLAYS[0], ana, root, "storage")
        b = window(DISPLAYS[1], ben, root, "about:Ana")
        screens = [a, b]

        # Whether there are enough.
        check("Storage says in one sentence that her files have one copy",
              says(a, "3 files have only one copy, on this device."))
        check("and that the words would not bring them back",
              until_true(lambda: any("If you lost this device, your 24 words would not bring them back by "
                                     "themselves." in l for l in lines(a, MAIN)), 10))
        check("with the two ways to more",
              found(a, "Add a device", MAIN) and found(a, "Ask someone to keep a copy…", MAIN))
        check("nobody keeps a copy for anybody yet",
              says(a, "You keep a copy for nobody, and nobody keeps one for you."))
        time.sleep(0.5)
        a.shot("storage-1-one-copy.png")

        # How many are wanted.
        check("Cardinal chose how many", says(a, "On all your devices together. Cardinal chose this"))
        check("so nothing offers to let it choose", not found(a, "Let Cardinal choose", MAIN))
        field(a, "Copies of what you write (number)", MAIN, "3")
        a.xdo("key", "Tab")
        # `copies_chosen`: Cardinal chose it, for want of a word of hers.
        want = lambda: ana.ask({"cmd": "copies"})
        check("she asks for three", until_true(lambda: want()["copies"] == 3 and not want()["copies_chosen"], 10))
        check("and the number is no longer Cardinal's",
              until_true(lambda: "On all your devices together" in lines(a, MAIN), 10))
        time.sleep(0.5)
        a.shot("storage-2-three.png")
        tap(a, "Let Cardinal choose", MAIN)
        check("Let Cardinal choose: Cardinal's again",
              until_true(lambda: want()["copies_chosen"], 10)
              and says(a, "On all your devices together. Cardinal chose this"))

        # The ways to more: a device, or a person, asked by her.
        a.xdo("mousemove", 560, 400)
        a.xdo("click", "--repeat", "20", 4)
        tap(a, "Add a device", MAIN)
        check("Add a device opens Your devices",
              until_true(lambda: any("code" in p["words"].lower() for p in on_screen(a)), 10))
        time.sleep(1)
        a.shot("storage-3-add-a-device.png")
        prefs(a, "Storage")
        tap(a, "Ask someone to keep a copy…", MAIN)
        title = "Ask someone to keep a copy"
        tap(a, "Ben", title)
        a.shot("storage-4-whom-to-ask.png")
        tap(a, "Write to them", title)
        time.sleep(1.5)
        a.shot("storage-5-the-words.png")
        check("nothing is sent by itself", not any(ASK in m for m in texts(ben, "Ana")))
        a.xdo("key", "Return")
        check("she sends it, and Ben has it",
              until_true(lambda: any(m.startswith(ASK) for m in texts(ben, "Ana")), 20))

        # Ben offers.
        offer = "Keep a copy of Ana's things…"
        tap(b, offer, MAIN)
        title = "Keep a copy of Ana's things"
        kept = ben.ask({"cmd": "storing"})
        check("the offer says what he keeps, in the service's words",
              until_true(lambda: kept["keeps"] in lines(b, title), 10))
        check("and what she is told", f"Ana is told: {kept['sees']}" in lines(b, title))
        time.sleep(0.5)
        b.shot("storage-6-ben-offers.png")
        size = "Keep up to (size)"
        field(b, size, title, "100")
        tap(b, "Offer", title)
        check("a size with no unit is refused beside the form",
              until_true(lambda: "Give a size, such as 100 GB." in lines(b, title), 10))
        field(b, size, title, "50 MB")
        tap(b, "Offer", title)
        check("he offers 50 MB",
              until_true(lambda: storing(ana, False).get("bytes") == 50_000_000, 30))
        check("his page says it waits",
              says(b, "You offered to keep a copy of Ana's things on "))

        # The card, and her yes.
        card = "Ben offers to keep a copy of your things on one of their devices, up to 50.0 MB."
        check("Ana's conversation shows the offer as a card", says(a, card, 30))
        check("with what his devices see", storing(ana, False)["sees"] in lines(a, MAIN))
        for w in ("Yes, thank you", "No thanks"):
            check(f"with {w} on it", until_true(lambda: found(a, w, MAIN), 10))
        time.sleep(1)
        a.shot("storage-7-the-card.png")
        tap(a, "Yes, thank you", MAIN)
        check("she says yes", until_true(lambda: storing(ben, True).get("accepted"), 20))
        check("Ben's device comes to hold her things",
              until_true(lambda: held(storing(ben, True)) > 1_200_000, 60))
        check("his page says how much, of the room he gives",
              until_true(lambda: any(re.fullmatch(r"You keep a copy of Ana's things, 1\.\d MB of 50\.0 MB\.",
                                                  l) for l in lines(b, MAIN)), 30))
        time.sleep(0.5)
        a.shot("storage-8-accepted.png")
        b.shot("storage-9-ben-keeps.png")
        prefs(a, "Storage")
        check("her Storage says everything has two copies",
              says(a, "Everything you wrote has 2 copies or more.", 60))
        check("with nothing more to do", not found(a, "Add a device", MAIN))
        check("and that Ben's device keeps them", "Ben's device" in lines(a, MAIN))
        line = "Ben keeps a copy of your things, 1."
        check("and how much he keeps", says(a, line))
        time.sleep(0.5)
        a.shot("storage-10-two-copies.png")
        (ana.mount / "Recipe.odt").write_bytes(content(200_000, 20))
        ana.cli("flush")
        check("a new file is said to be new, not to have all its copies",
              says(a, "1 file is new, and still being copied.")
              and any("Everything else you wrote has 2 copies or more." in l for l in lines(a, MAIN)))
        time.sleep(0.3)
        a.shot("storage-10b-a-new-file.png")
        check("and once it is there, everything has two again",
              says(a, "Everything you wrote has 2 copies or more.", 60))

        # Ben changes the room.
        mine = "You keep a copy of Ana's things"
        whole = lambda s, start: next(p["words"] for p in on_screen(s) if p["words"].startswith(start))
        tap(b, whole(b, mine), MAIN)
        check("what stands opens, with what can be done",
              until_true(lambda: found(b, "Change…", MAIN) and found(b, "Stop…", MAIN), 10))
        time.sleep(0.7)
        b.shot("storage-11-what-stands.png")
        tap(b, "Change…", MAIN)
        field(b, size, title, "60 MB")
        time.sleep(0.3)
        b.shot("storage-12-change.png")
        tap(b, "Save", title)
        check("60 MB, with no new yes",
              until_true(lambda: storing(ana, False).get("bytes") == 60_000_000
                         and storing(ana, False)["accepted"], 20))
        time.sleep(1)
        # Ana's Stop says what it leaves; she thinks better of it.
        tap(a, whole(a, line), MAIN)
        tap(a, "Stop…", MAIN)
        check("Stop says what it leaves with one copy",
              says(a, "Ben will stop keeping a copy of your things. 4 files would then have only one copy."))
        time.sleep(0.7)
        a.shot("storage-14-stop.png")
        tap(a, "Cancel", MAIN)
        check("Cancel stops nothing", not storing(ana, False)["ended"])

        # Ben stops, and then deletes what he kept.
        time.sleep(1)
        tap(b, whole(b, mine), MAIN)
        tap(b, "Stop…", MAIN)
        check("his Stop says that she is told, and when it goes",
              says(b, "You will stop keeping a copy of Ana's things. Ana is told, and what is here goes after"))
        time.sleep(0.7)
        b.shot("storage-15-ben-stops.png")
        tap(b, "Stop", MAIN)
        check("it ends, for both", until_true(lambda: storing(ana, False)["ended"], 30))
        left = "What you kept of Ana's things is still here, "
        check("what he kept is still there, and said to be", says(b, left, 30))
        time.sleep(4)
        b.shot("storage-16-still-here.png")
        tap(b, "Delete it now", MAIN)
        check("Delete it now deletes it", until_true(lambda: held(storing(ben, True)) == 0, 20))
        check("and the line goes", until_true(lambda: not shows(b, left), 20))
        check("Ana's Storage says again that her files have one copy",
              says(a, "4 files have only one copy", 60))
        a.xdo("key", "Escape")
        check("and her conversation that Ben no longer keeps one",
              says(a, "Ben no longer keeps a copy of your things"))

        # Again, and no thanks.
        time.sleep(5)
        tap(b, offer, MAIN)
        field(b, size, title, "20 MB")
        tap(b, "Offer", title)
        check("a new offer is a card of its own", says(a, "Ben offers to keep a copy of your things", 30))
        tap(a, "No thanks", MAIN)
        check("No thanks ends it",
              until_true(lambda: storing(ben, True)["ended"] and not storing(ben, True)["accepted"], 20))
        check("her card reads that she declined", says(a, "You declined Ben's offer"))
        time.sleep(4)
        a.shot("storage-17-declined.png")
        b.shot("storage-18-ben-declined.png")

        # Kept again, and then her laptop is lost.
        ben.ask({"cmd": "store-offer", "who": "Ana", "bytes": 50_000_000})
        scene.until(lambda: not storing(ana, False)["ended"], "the offer is heard of", 30)
        ana.ask({"cmd": "store-accept", "who": "Ben"})
        scene.until(lambda: held(storing(ben, True)) > 1_400_000, "Ben's device holds her things", 60)
        # Reached from outside, his device is on her recovery sheet: it is
        # his, and she is not asked which groups to share it with.
        ana.ask({"cmd": "group-create", "name": "Walks", "people": ["Ben"]})
        ben.cli("host", "--address", f"127.0.0.1:{ben.port}")
        sheet = lambda: ana.ask({"cmd": "recovery-sheet"})["hosts"]
        scene.until(sheet, "her sheet names Ben's device", 60)
        print("her sheet:", sheet(), flush=True)
        scene.until(lambda: shows(a, "Walks"), "Walks in her window", 20)
        time.sleep(8)
        a.shot("storage-18b-his-device.png")
        check("Ben's device, on her recovery sheet, is not taken for a new one of hers",
              not any("with your groups?" in l for l in lines(a, MAIN))
              or print("  ", [l for l in lines(a, MAIN) if "with your groups?" in l]))
        ben.cli("host", "--off")
        time.sleep(3)
        had = {f.name: f.read_bytes() for f in ana.mount.iterdir() if f.is_file()}
        check("Ana has four files", len(had) == 4 or print("  ", sorted(had)))
        who = ana.ask({"cmd": "status"})["identity"]
        a.close()
        screens.remove(a)
        ana.stop()
        everyone.remove(ana)
        scene.until(lambda: shows(b, mine), "his page says what he keeps", 20)
        tap(b, whole(b, mine), MAIN)
        tap_under(b, "Change…", "Help Ana come back…")
        comes = "Everything you keep for Ana comes back with it."
        check("Help Ana come back… says what is at stake, and that everything comes back with the code",
              until_true(lambda: any("Do this only if you are sure it is Ana" in l for l in lines(b, MAIN))
                         and any(comes in l for l in lines(b, MAIN)), 10) or print("  ", lines(b, MAIN)))
        time.sleep(0.7)
        b.shot("storage-19-help-asks.png")
        tap(b, "Show the code", MAIN)
        shown = "Help Ana come back"
        check("and so does the page with the code",
              until_true(lambda: any(l.startswith("cardinal:") for l in lines(b, shown))
                         and comes in lines(b, shown), 20) or print("  ", lines(b, shown)))
        time.sleep(0.7)
        b.shot("storage-20-help-code.png")
        code = next(l for l in lines(b, shown) if l.startswith("cardinal:"))
        new = scene.Person(root, "New", env=QUICK)
        everyone.append(new)
        n = window(DISPLAYS[0], new, root, "")
        screens.append(n)
        tap(n, "I lost my devices")
        tap(n, "I have my 24 words")
        scene.until(lambda: found(n, WORDS), "the page for the words", 10)
        typed(n, WORDS, words_of(said["Ana"]))
        typed(n, CODE, code)
        tap(n, "Come back")
        check("her new device is hers, and nobody asks whether the others are gone",
              until_true(lambda: new.ask({"cmd": "status"}).get("identity") == who, 60)
              and not found(n, "All of them are gone") or print("  ", lines(n)))

        def same():
            try:
                return all((new.mount / k).read_bytes() == b for k, b in had.items())
            except OSError:  # listed before any of it has come
                return False
        check("and her files are there, to the last byte", until_true(same, 60)
              or print("  ", sorted(p.name for p in new.mount.iterdir())))
        check("with Ben among her people",
              until_true(lambda: any(c["name"] == "Ben" for c in new.ask({"cmd": "contacts"})["contacts"]), 30))
        time.sleep(1)
        n.shot("storage-21-back.png")
    except SystemExit as stopped:
        check(f"stopped: {stopped.code}", False)
    except Exception:
        traceback.print_exc()
        check("stopped by an error", False)
    finally:
        finish(screens, everyone)


if __name__ == "__main__":
    main()
