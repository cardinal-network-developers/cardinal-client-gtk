#!/usr/bin/env python3
"""Many spaces of one application (D386): the few used last stand below it, and
do not move while they are looked at; the application's own page has them all;
what other programs keep stands folded away at the foot; and the same of what
is shared with somebody. Pictures go to $OUT/few-*.png; with BEFORE=1 only one
of the page as it was, with MANY=500 how a page of so many does."""
import os
import subprocess
import time

import apps_scene as scene
import suite
from apps_scene import Scene, until
from people import share

NAMES = ["Attic", "Bakery", "Chemist", "Dinner on Friday", "Farm shop", "Garden centre", "Hardware", "Market"]
FOOT = "From other programs"


def step(name):
    print("-", name, flush=True)


def on(w, name, role="list item"):
    """The keyboard is there."""
    end = time.time() + 15
    while w.focused() != (role, name):
        if time.time() > end:
            w.shot("few-failed")
            raise SystemExit(f"the keyboard is on {w.focused()}, and not {name!r}")
        time.sleep(0.1)


def below(w, head, names=NAMES):
    """Those of these that stand on the page after this, from its top."""
    all = [x[1] for x in w.all() if x[0] == "list item"]
    return [n for n in all[all.index(head) + 1:] if n in names] if head in all else None


def lists(person, names, by=None):
    spaces = []
    for n in names:
        by, space = share(person, [], "shopping", {"name": n, "nodes": [{"kind": "item", "what": "Bananas"}]}, by=by)
        spaces.append(space)
    return by, spaces


def many(s, ana, n):
    """How long a page of so many takes, and what the window takes up."""
    began = time.time()
    p, _ = lists(ana, [f"List {i:03}" for i in range(n)])
    print(f"  {n} made in {time.time() - began:.1f} s", flush=True)
    w = s.window(ana, "laptop")

    def takes():
        out = subprocess.run(["ps", "-o", "rss=", "-p", str(w.proc.pid)], capture_output=True, text=True).stdout
        return f"{int(out) // 1024} MB"
    w.find("Apps", secs=30)
    time.sleep(2)
    print("  at first", takes())
    began = time.time()
    w.tap("Apps")
    w.find(f"All {n}: Shopping list", "list item", secs=60, all=False)
    print(f"  the page of them all: {time.time() - began:.2f} s, {takes()}")
    time.sleep(1)
    began = time.time()
    w.tap(f"All {n}: Shopping list", "list item")
    w.find("List 003", "list item", all=False)
    print(f"  its own page: {time.time() - began:.2f} s, {takes()}")
    time.sleep(1)
    w.shot("few-500-own")
    rows = sum(x[1].startswith("List ") and x[0] == "list item" for x in w.all())
    print("  rows made of", n, "on the screen:", rows)
    w.key("ctrl+f")
    began = time.time()
    w.type("37")
    until(lambda: w.has("List 037") and not w.has("List 003"), "found")
    print(f"  found by a word: {time.time() - began:.2f} s, with typing")
    time.sleep(0.4)
    w.shot("few-500-found")
    w.key("ctrl+a")
    w.key("BackSpace")
    w.find("List 003", "list item", all=False)
    x, y = w.middle(w.find("List 003", "list item", all=False))
    began = time.time()
    for _ in range(120):
        scene.xdo("mousemove", x, y, "click", 5)
    until(lambda: not w.has("List 003"), "turned")
    print(f"  120 turns of the wheel: {time.time() - began:.2f} s, {takes()}")
    time.sleep(0.5)
    w.shot("few-500-turned")
    row = next(r for r in w.all() if r[1].startswith("List ") and r[0] == "list item" and r[2][1] > 300)
    w.tap(row[1], "list item")
    w.find("Bananas")
    w.tap("Back to Shopping list", "button")
    back = w.find(row[1], "list item")
    assert abs(back[2][1] - row[2][1]) < 120, (row, back)
    time.sleep(0.5)
    w.shot("few-500-back")


def main():
    n = int(os.environ.get("MANY", 0))
    if n:
        with Scene("Ana") as s:
            return many(s, s.people[0], n)
    with Scene("Ana", "Ben") as s:
        ana, ben = s.people
        lists(ana, NAMES[:5])
        share(ana, [ben], "recipes", "recipes", look="recipes-1")
        suite.keep(ana, [ben], circles=30)
        for n in ["Camping", "Cabin", "Cellar", "Car", "Cake sale", "Choir"]:
            share(ana, [ben], "shopping", {"name": n, "nodes": [{"kind": "item", "what": "Rope"}]})
        both = ["Cabin", "Cake sale", "Camping", "Car", "Cellar", "Choir"]
        if os.environ.get("BEFORE"):
            for size, high in (("laptop", 800), ("phone", 800)):
                a = s.window(ana, size)
                a.tap("Apps") if size == "laptop" else a.tap("Apps")
                a.find("Trip to the lake", "list item", secs=60)
                time.sleep(1.5)
                a.shot(f"few-before-{size}")
                scene.xdo("mousemove", *a.middle((0, 0, (0, 0, *a.size))), "click", "--repeat", 12, 5)
                time.sleep(1)
                a.shot(f"few-before-{size}-below")
                a.tap("“Ben”, your contact") if size == "laptop" else None
                if size == "laptop":
                    a.tap("Details", "toggle button")
                    time.sleep(1.5)
                    a.shot("few-before-details")
                a.close()
            return
        a = s.window(ana, "laptop")
        a.tap("Apps")

        step("eleven lists: five of them, and the way to all")
        a.find("All 11: Shopping list", "list item", secs=60)
        seen = below(a, "Shopping list", NAMES + both)
        assert len(seen) == 5, seen
        # nothing is known of when any of them was used, on a device that looks for the first time
        assert seen == sorted(NAMES[:5] + both)[:5], seen
        assert not a.has("Trip to the lake") and not a.has("Mail, 30"), "what other programs keep is folded away"
        time.sleep(1)
        a.shot("few-1-page")

        step("what changes or comes while the page is looked at moves nothing on it")
        by, spaces = lists(ana, NAMES[5:])
        a.find("All 14: Shopping list", "list item")
        assert below(a, "Shopping list", NAMES + both) == seen
        by.write(spaces[0], [by.make(spaces[0], "item", what="String")])
        time.sleep(1.5)
        assert below(a, "Shopping list", NAMES + both) == seen
        a.tap("Files")
        time.sleep(0.5)
        a.tap("Apps")
        def latest():
            now = below(a, "Shopping list", NAMES + both)
            return now[0] == "Garden centre" and sorted(now[1:3]) == ["Hardware", "Market"]
        until(latest, "the latest first", 15)
        assert below(a, "Shopping list", NAMES + both)[3:] == seen[:2]

        step("the application's own page: all of them by name, and to look for one")
        a.tap("Shopping list", "list item")
        a.find("Attic", "list item")
        a.find("Choir", "list item")
        rows = [x[1] for x in a.all() if x[0] == "list item" and x[1] in NAMES + both]
        assert rows == sorted(NAMES + both)[:len(rows)] and len(rows) > 7, rows
        time.sleep(0.8)
        a.shot("few-2-own")
        a.key("ctrl+f")
        a.type("ben")
        until(lambda: not a.has("Attic", "list item") and a.has("Choir", "list item"), "those with Ben")
        a.key("ctrl+a")
        a.type("ma")
        until(lambda: a.has("Market", "list item") and not a.has("Choir", "list item"), "by its name")
        time.sleep(0.4)
        a.shot("few-3-found")
        a.key("ctrl+a")
        a.type("zebra")
        a.find("None of them has that name.")
        a.key("Escape")
        a.find("Attic", "list item")

        step("a space from there, by the keyboard, and Back to its line")
        a.tab_to("list item", "Attic")
        a.key("Down", "Down")
        on(a, "Cabin")
        a.key("Return")
        a.find("Rope")
        a.tap("Back to Shopping list", "button")
        on(a, "Cabin")
        a.tap("All apps", "button")
        until(lambda: below(a, "Shopping list", NAMES + both)[:1] == ["Cabin"], "it is the latest")
        on(a, "Shopping list")

        step("one more from there, and Back to that page")
        a.key("Return")
        a.tap("New: Shopping list", "button")
        a.find("Start it", "button")
        a.key("ctrl+a")
        a.type("Zoo")
        a.key("Return")
        a.find("Nothing here yet. Begin with the + button.")
        a.tap("Back to Shopping list", "button")
        on(a, "Zoo")
        a.key("Escape")
        a.find("All 15: Shopping list", "list item")

        step("folded away, by the keyboard, and so the next time")
        a.tab_to("button", "Fold: Shopping list")
        a.key("space")
        until(lambda: below(a, "Shopping list", ["Zoo", "Cabin"]) == [], "folded away")
        assert a.focused() == ("button", "Unfold: Shopping list"), a.focused()
        assert a.has("Family recipes", "list item") and a.has("New: Shopping list", "button")
        time.sleep(0.5)
        a.shot("few-4-folded")

        step("what other programs keep: one line for each, and nothing of 30 circles but their number")
        a.tap(f"Unfold: {FOOT}", "button")
        a.find("Mail, 30", "list item")
        order = [x[1] for x in a.all() if x[0] == "list item"]
        order = order[order.index("Calendar, 1"):]
        assert order[:6] == ["Calendar, 1", "Family, 1", "Mail, 30", "Photos, 1", "Family private, 1", "Mail private, 1"], order
        assert not a.has("Trip to the lake") and not a.has("New: Mail", "button")
        x, y = a.seen("Mail private, 1", "list item")
        time.sleep(0.5)
        a.shot("few-5-programs")
        a.tap("Mail, 30", "list item")
        a.find("Bread oven", "list item")
        assert not a.has("New: Mail", "button")
        time.sleep(0.5)
        a.shot("few-6-mail")
        a.key("ctrl+f")
        a.type("lake")
        a.tap("Trip to the lake", "list item")
        a.find("Trip to the lake", "label")
        time.sleep(0.6)
        a.shot("few-7-circle")
        a.tap("Back to Mail", "button")
        a.find("Trip to the lake", "list item")
        a.tap("All apps", "button")
        a.find("Mail private, 1", "list item")
        a.close()

        step("the same with Ben: nothing of it in Details, five on the page, his folding his own")
        a = s.window(ana, "laptop")
        a.tap("Apps")
        a.find("Mail, 30", "list item", secs=60)
        assert a.has("Unfold: Shopping list", "button"), "kept as it was"
        a.tap("“Ben”, your contact")
        a.tap("Details", "toggle button")
        a.find("Shared apps", "list item")
        time.sleep(1)
        a.shot("few-8-details")
        a.tap("Apps shared with Ben", "button")
        a.find("All 6: Shopping list", "list item")
        with_him = below(a, "Shopping list", NAMES + both)
        assert len(with_him) == 5 and with_him[0] == "Cabin" and not set(with_him) - set(both), with_him
        assert a.has(f"Unfold: {FOOT}", "button") and not a.has("Mail, 2")
        time.sleep(0.5)
        a.shot("few-9-with-ben")
        a.tap(f"Unfold: {FOOT}", "button")
        a.find("Mail, 2", "list item")
        a.find("Family, 1", "list item")
        assert not a.has("Mail private, 1", "list item")
        a.tap("All 6: Shopping list", "list item")
        a.find("Choir", "list item")
        assert not a.has("Attic") and not a.has("New: Shopping list", "button")
        time.sleep(0.5)
        a.shot("few-10-own-with-ben")
        a.tap("Choir", "list item")
        a.find("Rope")
        a.tap("Back to Shopping list", "button")
        a.find("Car", "list item")
        a.tap("Apps with Ben", "button")
        a.find("Family recipes", "list item")
        a.tap("Back to Ben", "button")
        a.find("Shared apps", "list item")
        a.close()

        for name, size, text, dark in (("small", "small", 1.0, False), ("large", "small", 1.6, False), ("night", "phone", 1.0, True), ("wide-night", "laptop", 1.0, True)):
            step(f"as it looks: {name}")
            a = s.window(ana, size, text=text, dark=dark)
            a.tap("Apps")
            a.find("New: Shopping list", "button", secs=60)
            if a.has("Unfold: Shopping list", "button"):
                a.tap("Unfold: Shopping list", "button")
            a.find("All 15: Shopping list", "list item")
            time.sleep(0.8)
            a.shot(f"few-look-{name}")
            a.tap("Shopping list", "list item")
            a.find("Attic", "list item")
            time.sleep(0.8)
            a.shot(f"few-look-{name}-own")
            a.tap("All apps", "button")
            a.find("Mail private, 1", "list item")
            a.seen("Mail private, 1", "list item")
            time.sleep(0.5)
            a.shot(f"few-look-{name}-foot")
            a.close()
    print("all of it")


if __name__ == "__main__":
    scene.own_bus()
    main()
