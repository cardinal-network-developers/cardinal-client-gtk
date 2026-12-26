#!/usr/bin/env python3
"""Every kind of field on the sheet of a thing (D382), by real clicks, judged by
what another one in the space then has: a day, a time that begins at now, a
choice, a switch, a file by its name, a thing without a word; and what is in
one opened by the programs of this computer, and only when tapped.
Pictures go to $OUT/days-*.png."""
import datetime
import time

import apps_scene as scene
from apps_scene import Scene, until
from people import share
from unknown import HOUSE

NOTE = "Ask at office@example.org or 555 010 0199, or see https://example.org/bills."


def step(name):
    print("-", name, flush=True)


def main():
    with Scene("Ana", "Ben") as s:
        ana, ben = s.people
        there, space = share(ben, [ana], HOUSE, {"name": "The house", "nodes": [
            {"kind": "bill", "name": "Rent", "due": 0, "how": "Cash", "note": NOTE}]})
        a = s.window(ana, "laptop")
        a.tap("Apps")
        # it brings no look, and so stands with what other programs keep
        a.tap("Unfold: From other programs", "button")
        a.tap(f"{HOUSE['name']}, 1", "list item")
        a.tap("The house", "list item")
        a.find("Rent")
        opened = ana.home / "opened"
        time.sleep(0.5)
        a.shot("days-1-before")

        def bill(name):
            return next((b for b in there.things(space, "bill") if b["name"] == name), None)

        step("nothing in it is said so, and is not there")
        a.tap("Add to this", "button")
        a.find("Name", "text")
        time.sleep(0.6)
        a.tap("Add", "button")
        a.find("There is nothing in it yet.")

        step("a day, a choice, a switch and a file")
        a.type("Water")
        a.tap("Choose a day…", "toggle button")
        a.find("Today", "button")
        time.sleep(0.5)
        a.shot("days-2-day")
        # it is over the window, and not in it: by the keyboard, as a menu
        a.tab_to("button", "Today")
        a.key("Return")
        a.find(datetime.date.today().strftime("%-d %B %Y"), "toggle button")
        a.tap("Cash", "toggle button")
        a.tap("Card", "toggle button")
        a.tap("Every month", "check box")
        paper = ana.home / "Water bill, March.pdf"
        paper.write_bytes(b"%PDF-1.4\n% made up\n")
        a.tap("Choose a picture or file…", "button")
        a.pick_file(paper)
        a.find(paper.name, "button", secs=20)
        time.sleep(0.4)
        a.shot("days-3-sheet")
        a.tap("Add", "button")
        b = until(lambda: bill("Water"), "Ben has it")
        print("   ", b)
        today = (int(time.time()) + time.localtime().tm_gmtoff) // 86400
        assert not a.has("There is nothing in it yet.")
        assert (b["due"], b["how"], b["every month"]) == (today, "Card", True) and not b.get("paid")
        a.tap("Done", "button")
        a.no_sheet()

        step("a thing without a word, whose time begins at now")
        a.tap("Add to this", "button")
        a.tap("Reading", "toggle button")
        a.tap("Choose a day and time…", "toggle button")
        a.find("Hour", "spin button")
        time.sleep(0.5)
        a.shot("days-4-time")
        a.key("Escape")
        time.sleep(0.3)
        a.tap("Units", "text")
        a.type("4417")
        a.shot("days-5-time-set")
        a.tap("Add", "button")
        r = until(lambda: there.things(space, "reading"), "Ben has the reading")[0]
        print("   ", r)
        assert r["units"] == 4417 and abs(r["when"] - time.time() * 1000) < 120_000
        a.tap("Done", "button")
        a.no_sheet()
        time.sleep(0.5)
        a.shot("days-6-list")

        step("what is in one opens when it is tapped, and not before")
        assert not opened.exists()
        a.tap("Water")
        a.find("Change", "button")
        time.sleep(0.5)
        a.shot("days-7-water")
        a.tap(paper.name, "button")
        file = until(lambda: opened.exists() and opened.read_text().splitlines(), "the paper is opened")[0]
        assert file.endswith("/" + paper.name)
        with open(file, "rb") as f:
            assert f.read() == paper.read_bytes()
        a.tap("Back to The house", "button")
        a.tap("Rent")
        found = a.find(NOTE)
        time.sleep(0.5)
        a.shot("days-8-rent")
        x, y, w, h = found[2]
        print("    the note is a", found[0], found[2])
        # along both of its lines
        for part in range(80):
            a.click(a.at[0] + x + 5 + part % 40 * w // 40, a.at[1] + y + (12 if part < 40 else 38))
            time.sleep(0.12)
            if a.has("Delete", "button"):
                a.key("Escape")
                time.sleep(0.3)
        lines = opened.read_text().splitlines()[1:]
        print("   ", sorted(set(lines)))
        assert set(lines) == {"mailto:office@example.org", "tel:5550100199", "https://example.org/bills"}

        step("what is not touched on the sheet stays as it is, a day long ago too")
        a.tap("Change", "button")
        a.find("1 January 1970", "toggle button")
        time.sleep(0.4)
        a.shot("days-9-rent-sheet")
        a.tap("Save", "button")
        a.no_sheet()
        time.sleep(1)
        assert (bill("Rent")["due"], bill("Rent")["how"]) == (0, "Cash")
    print("all of it")


if __name__ == "__main__":
    scene.own_bus()
    main()
