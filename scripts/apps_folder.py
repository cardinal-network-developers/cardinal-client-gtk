#!/usr/bin/env python3
"""A whole folder brought in at once (D380), by real clicks: it is got ready,
what an agent made of it is one list, all that is ready is kept with one press,
the rest one at a time with the page beside it; the same folder again brings
nothing twice, one that was read better changes words and no tick, and a window
that is killed on the way goes on. Pictures go to $OUT/folder-*.png. The pages
are those of node/crates/import/trial; the agent is this script."""
import re
import shutil
import subprocess
import time

import apps_scene as scene
from apps_patterns import down, opened, step
from apps_scene import LIB, Scene, until, xdo
from people import share

TRIAL = LIB.parent / "import/trial"
MADE = "Cardinal-import"


def answers(folder, results):
    """What an agent would have written, by the ids of the folder's files."""
    ids = re.findall(r"\[source: (.*?)\]\npages: (\d+)(?:\ntext: .*)?\nkey: .*\nfile: (.*)", (folder / MADE / "sources.txt").read_text())
    (folder / MADE / "results").mkdir(exist_ok=True)
    for id, pages, file in ids:
        for n, (text, on) in enumerate(results.get(file, []), 1):
            on = on or (f"1 to {pages}" if pages != "1" else "1")
            (folder / MADE / f"results/{id}-{n}.txt").write_text(f"[from: {id}, pages {on}]\n{text}")
    return {file: id for id, _, file in ids}


# what the pages say beside the rows, which the truths leave out
BESIDE = {
    "hat": "3.5 mm circular needle, 40 cm long, for the rib. 4 mm circular needle, 40 cm long, and 4 mm double-pointed "
    "needles for the crown. Change to double-pointed needles when there are too few stitches for the circular one.",
    "scarf": "Aran weight wool, 200 g (about 360 m). A crochet hook for the fringe, and a tapestry needle. It does not "
    "matter much. sl1 wyif slip one stitch purlwise with the yarn in front.",
}


def truth(name):
    text = (TRIAL / f"{name}.truth.txt").read_text()
    if name not in BESIDE:
        return text
    return re.sub(r"^(name: .*)$", lambda m: f"{m[1]}\nabout: {BESIDE[name]}", text, count=1, flags=re.M)


def pick_folder(w):
    """By its bookmark in the window for that: what is typed there is completed under the hand."""
    def asks():
        return xdo("search", "--onlyvisible", "--name", "^Choose a folder").split()
    until(asks, "a folder is asked for")
    time.sleep(1.5)
    xdo("mousemove", *w.middle(w.find("To bring in", "label")), "click", 1)
    time.sleep(1.5)
    xdo("mousemove", *w.middle(w.find("Select", "button")), "click", 1)
    until(lambda: not asks(), "it is chosen")


def titled(w, start):
    return until(lambda: next((x for x in w.all() if x[1].startswith(start)), None), f"{start!r}; there is {[x[:2] for x in w.all() if x[1]][:80]}", 60)


def folder_of(w):
    # not while the last one is still there
    for _ in range(6):
        if not any(x[1] in ("Another folder…", "Look again") for x in w.all()):
            break
        w.key("Escape")
        time.sleep(1.5)
    time.sleep(0.5)
    for _ in range(4):
        w.tap("More", "toggle button")
        time.sleep(1.5)
        if w.has("Bring in a whole folder…", "menu item"):
            break
        w.key("Escape")
        time.sleep(1)
    w.choose("Bring in a whole folder…")


def main():
    with Scene("Ana", "Ben") as s:
        ana, ben = s.people
        prog, space = share(ben, [ana], "patterns", {"name": "Knitting", "nodes": []})
        folder = ana.home / "Patterns"
        (folder / "cards").mkdir(parents=True)
        for f in ("hat.pdf", "scarf.pdf", "mittens.pdf", "whale.pdf", "folder/jumper.pdf", "folder/cookbook.pdf"):
            shutil.copy(TRIAL / f, folder)
        shutil.copy(TRIAL / "card-1.png", folder / "cards")
        (folder / "notes.docx").write_bytes(b"PK")
        for of in ("gtk-3.0", "gtk-4.0"):
            (ana.home / "config" / of).mkdir(parents=True, exist_ok=True)
            (ana.home / "config" / of / "bookmarks").write_text(f"{folder.as_uri()} To bring in\n")

        step("a folder is chosen, and got ready")
        a = s.window(ana, "laptop")
        opened(a)
        time.sleep(1)
        folder_of(a)
        a.find("Many at once", secs=20)
        time.sleep(0.7)
        a.shot("folder-1-start")
        a.tap("Choose a folder…", "button")
        pick_folder(a)
        began = time.time()
        a.find("Now an agent reads it", secs=90)
        print(f"    ready after {time.time() - began:.1f} s", flush=True)
        time.sleep(1)
        a.shot("folder-2-agent")
        assert (folder / MADE / "READ-ME-FIRST.txt").exists()

        step("an agent has done it, and one list says how each stands")
        hat = truth("hat")
        results = {
            "hat.pdf": [(hat, None)],
            "scarf.pdf": [(truth("scarf"), None)],
            "mittens.pdf": [(truth("mittens"), None)],
            "whale.pdf": [(truth("whale").replace("[end]", "[unsure: the tail, a number is blurred]\n[end]"), None)],
            "jumper.pdf": [("[cardinal: Patterns]\n[pattern\nnothing of use", None)],
            "cookbook.pdf": [((TRIAL / f"folder/cookbook-{n}.truth.txt").read_text(), on) for n, on in ((1, "1"), (2, "1, 2"), (3, "2"))],
        }
        answers(folder, results)
        a.tap("Look again", "button")
        titled(a, "Look at these")
        time.sleep(1.5)
        a.shot("folder-3-list")
        down(a, "Nothing came of these (1)", tap=False)
        time.sleep(0.7)
        a.shot("folder-4-list-end")

        step("all that is ready, with one press")
        a.close()
        a = s.window(ana, "laptop")
        opened(a)
        folder_of(a)
        press = titled(a, "Keep all")
        print("   ", press[1], flush=True)
        a.tap(press[1], "button")
        time.sleep(0.6)
        a.shot("folder-5-keeping")
        many = int(re.search(r"\d+", press[1])[0])
        titled(a, f"There already ({many})")
        time.sleep(1)
        a.shot("folder-6-kept")
        names = until(lambda: (n := sorted(t["name"] for t in prog.things(space, "pattern"))) and len(n) >= 2 and n, "Ben has them", 60)
        print("    Ben has", names, flush=True)

        step("one with a question, and its page beside it")
        whale = re.search(r"^name: (.*)$", results["whale.pdf"][0][0], re.M)[1]
        a.tap(whale)
        a.find("Look at this on the page")
        time.sleep(2)
        a.shot("folder-7-one")
        a.tap("Larger", "button")
        a.tap("The next page", "button")
        time.sleep(1)
        a.shot("folder-8-larger")
        a.tap("Keep it in Knitting", "button")
        until(lambda: whale in [t["name"] for t in prog.things(space, "pattern")], "Ben has the whale", 60)
        time.sleep(1)

        step("the same folder again brings nothing twice")
        a.close()
        a = s.window(ana, "laptop")
        opened(a)
        before = len(prog.things(space, "pattern"))
        folder_of(a)
        titled(a, f"There already ({many + 1})")
        assert not any(x[1].startswith("Keep ") for x in a.all()), "nothing is to be kept"
        a.shot("folder-9-again")

        step("one that was read better: words change, and no tick")
        there = prog.things(space, "row")
        ticked = there[:5]
        prog.write(space, [{0: 33, 1: t["id"], 2: next(f["key"] for f in prog.kinds["row"]["fields"] if f["name"] == "done"), 3: True} for t in ticked])
        line = next(l for l in hat.splitlines() if l.startswith("words: ") and re.search(r"\d", l))
        new = re.sub(r"\d+", lambda m: str(int(m[0]) + 2), line, count=1)
        results["hat.pdf"] = [(hat.replace(line, new, 1), None)]
        answers(folder, results)
        a.key("Escape")
        folder_of(a)
        titled(a, "Read better since (1)")
        time.sleep(0.5)
        name = re.search(r"^name: (.*)$", hat, re.M)[1]
        # the tile behind this page has that name too
        rows = [x for x in a.all() if x[1] == name and x[0] == "label" and x[2]]
        a.click(*a.middle(rows[-1]))
        a.find("Change this one", "button", secs=30)
        time.sleep(1.5)
        a.shot("folder-10-better")
        a.tap("Change this one", "button")
        until(lambda: new[7:] in [t.get("words") for t in prog.things(space, "row")], "Ben has the new words", 60)
        now = {t["id"]: t for t in prog.things(space, "row")}
        assert all(now[t["id"]].get("done") for t in ticked), "the ticks stay"
        assert len(prog.things(space, "pattern")) == before and len(now) == len(there), "and nothing is there twice"

        step("the window is killed while it puts them in, and goes on")
        many = 6
        for n in range(many):
            # each a set of photos of its own
            (folder / f"throw-{n}").mkdir()
            for m in (1, 2):
                shutil.copy(TRIAL / f"card-{m}.png", folder / f"throw-{n}/{m}.png")
                with open(folder / f"throw-{n}/{m}.png", "ab") as f:
                    f.write(f"{n}".encode())
        # it goes on to the next that is to be looked at, or back to the list
        time.sleep(1.5)
        if a.has("Back to the list", "button"):
            a.tap("Back to the list", "button")
        titled(a, "There already")
        a.tap("Get new files in it ready", "button") if a.has("Get new files in it ready", "button") else down(a, "Get new files in it ready")
        until(lambda: (folder / MADE / "sources.txt").read_text().count("throw-") >= many, "they are ready", 120)
        throw = truth("throw")
        name = re.search(r"^name: (.*)$", throw, re.M)[1]
        for n in range(many):
            results[f"throw-{n}/1.png"] = [(throw.replace(f"name: {name}", f"name: Throw {n}", 1), None)]
        time.sleep(2)
        ids = answers(folder, results)
        for n in range(many):
            # typed up: every page has all of the words
            words = [l.split(": ", 1)[-1] for l in results[f"throw-{n}/1.png"][0][0].splitlines() if l[:1] != "["]
            for m in (1, 2):
                (folder / MADE / ids[f"throw-{n}/1.png"] / f"page-0{m}.txt").write_text("\n".join(words))
        a.key("Escape")
        folder_of(a)
        a.tap(titled(a, f"Keep all {many}")[1], "button")
        until(lambda: len(prog.things(space, "pattern")) >= before + 2, "two are there", 90)
        a.proc.kill()
        a.proc.wait()
        half = [t["name"] for t in prog.things(space, "pattern")]
        print("    killed with", half[before:], flush=True)
        a = s.window(ana, "laptop")
        opened(a)
        folder_of(a)
        press = titled(a, "Keep ")
        a.shot("folder-11-goes-on")
        a.tap(press[1], "button")
        until(lambda: len([1 for t in prog.things(space, "pattern") if t["name"].startswith("Throw ")]) == many, "all of them are there", 120)
        time.sleep(3)
        names = sorted(t["name"] for t in prog.things(space, "pattern"))
        assert len(names) == before + many and len(set(names)) == len(names), names
        a.shot("folder-12-all")
        assert not subprocess.run(["find", str(ana.home / "data"), "-path", "*folders/pages*"], capture_output=True, text=True).stdout, "no pages are left behind"
    print("all of it")


if __name__ == "__main__":
    scene.own_bus()
    main()
