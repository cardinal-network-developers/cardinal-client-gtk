#!/usr/bin/env python3
"""The page of Apps (D384): each application once, with its spaces below it and
a way to begin a new one, also of what only came from a friend; and Back, which
leads to where a space was opened from. Pictures go to $OUT/kinds-*.png."""
import os
import re
import time

import apps_scene as scene
from apps_scene import Scene, until
from people import share

# made up here: no window comes with it
BOOKS = {"name": "Books we have read, and those we mean to read one day", "sentence": "What we have read, and who has it now.",
         "words": "A book has a name.\n",
         "kinds": [{"kind": 1, "name": "book", "within": [0], "fields": [{"key": 1, "name": "name", "type": "text"}]}]}
# what its spaces bring, as whoever made it would have them seen: without one
# it would be a thing of some other program's
BOOKS_LOOK = bytes.fromhex(
    "1d010d053b23613633643565022d0c200d28132b62726f61641a150c300d301c141d0d18143363656e7472651d141d0e0826236e616d65"
    "303b646973706c61790d2408250d181a150d203c102923626f6f6b3b350a080c200d180f2363617264143363656e7472651d0c1d0d080e"
    "081c0c1520236e616d65303b68656164696e67030c150123626f6f6b022d0c200d30133b72656164696e671a0d0c301c0c150d181c0c15"
    "0d001c14252123426f6f6b302b736d616c6c3433636f6c6f757237081520236e616d65303b646973706c6179")
CLUB = {"name": "The reading club", "nodes": [{"kind": "book", "name": "The long winter"}]}
# of the name of one that comes with this, and another all the same
THEIRS = {**BOOKS, "name": "Recipes", "sentence": "Dishes for a crowd."}
CROWD = {"name": "Street party", "nodes": [{"kind": "book", "name": "Soup for sixty"}]}
LONG = {"name": "Everything we need for the summer house before anybody goes there", "nodes": [{"kind": "item", "what": "Candles"}]}


def step(name):
    print("-", name, flush=True)


def order(w, *names):
    """These stand on the page in this order, from its top."""
    def look():
        # the page may be made anew while it is read
        all = [x[1] for x in w.all()]
        at = [all.index(n) if n in all else -1 for n in names]
        return -1 not in at and at == sorted(at)
    until(look, f"in this order: {names}", 10)


def seed(ana, ben):
    share(ana, [], "shopping", {"name": "Groceries", "nodes": [{"kind": "item", "what": "Bananas"}]})
    share(ana, [], "shopping", LONG)
    share(ben, [ana], "recipes", "recipes", look="recipes-1")
    p, space = share(ben, [ana], BOOKS, CLUB, look=BOOKS_LOOK)
    share(ben, [ana], THEIRS, CROWD, look=BOOKS_LOOK)
    return p, space


def with_ben(a, name="Family recipes"):
    """What is shared with Ben, by the button beside Files on his page."""
    a.tap("“Ben”, your contact")
    a.tap("Details", "toggle button")
    a.tap("Apps shared with Ben", "button")
    a.find("Apps with Ben")
    a.find(name, "list item")


def main():
    with Scene("Ana", "Ben") as s:
        ana, ben = s.people
        books, club = seed(ana, ben)
        if os.environ.get("BEFORE"):
            a = s.window(ana, "laptop")
            a.tap("Apps")
            a.find("Family recipes", "list item", secs=60)
            time.sleep(1.5)
            a.shot("kinds-before")
            return

        step("each application once, with its spaces below it")
        a = s.window(ana, "laptop")
        a.tap("Apps")
        a.find("The reading club", "list item", secs=60)
        a.find("Street party", "list item")
        a.find("Groceries", "list item")
        time.sleep(1)
        a.shot("kinds-1-page")
        order(a, "New: Shopping list", LONG["name"], "Groceries", "New: Recipes", "Family recipes", f"New: {BOOKS['name']}", "The reading club", "Street party")
        until(lambda: sorted(x[1] for x in a.all() if x[0] == "button" and x[1] != "New chat" and x[1].startswith("New"))
              == sorted(["New: Shopping list", "New: Recipes", "New: Recipes", "New: Chores", "New: Patterns", f"New: {BOOKS['name']}"]), "one way to begin each", 10)

        step("one more of an application that has some, by the keyboard alone")
        a.tab_to("button", "New: Shopping list")
        a.key("Return")
        a.find("Start it", "button")
        time.sleep(0.4)
        a.shot("kinds-2-name")
        a.key("ctrl+a")
        a.type("Hardware")
        a.key("Return")
        a.find("Nothing here yet. Begin with the + button.")
        a.tap("All apps", "button")
        a.find("Hardware", "list item")
        order(a, "Groceries", "Hardware", "New: Recipes")

        step("and one of what only came from Ben, which is another of the same")
        a.tap(f"New: {BOOKS['name']}", "button")
        a.find("Start it", "button")
        a.key("ctrl+a")
        a.type("To read")
        a.tap("Start it", "button")
        a.find("To read", "label")
        time.sleep(0.5)
        a.shot("kinds-3-theirs")
        a.tap("All apps", "button")
        a.find("To read", "list item")
        order(a, f"New: {BOOKS['name']}", "The reading club", "To read")

        step("opened from what is shared with Ben, Back leads to that and to him, one step at a time")
        a.tap("“Ben”, your contact")
        a.tap("Details", "toggle button")
        a.find("Shared apps", "list item")
        time.sleep(1)
        assert not a.has("Family recipes"), "none of them stands in his Details"
        a.shot("kinds-4-details")
        with_ben(a)
        assert not a.has("Groceries"), "only what he is in"
        assert not any(x[1].startswith("New:") for x in a.all()), "nothing new begins there"
        time.sleep(0.5)
        a.shot("kinds-4-with-ben")
        a.tap("Family recipes", "list item")
        a.tap("Buttermilk pancakes", "button")
        a.find("Change", "button")
        a.tap("Back to Family recipes", "button")
        a.find("Sunday roast", "button")
        time.sleep(0.4)
        a.shot("kinds-5-from-ben")
        a.tap("Apps with Ben", "button")
        a.find("The reading club", "list item")
        assert not a.has("New: Recipes", "button"), "the page of them all is not there"
        a.tap("Back to Ben", "button")
        a.find("Shared apps", "list item")
        time.sleep(0.6)
        a.shot("kinds-6-back")

        step("Escape does so too; and Apps at the side is all of them, from then on")
        a.tap("Shared apps", "list item")
        a.tap("Family recipes", "list item")
        a.find("Sunday roast", "button")
        a.key("Escape")
        a.find("The reading club", "list item")
        a.key("Escape")
        a.find("Shared apps", "list item")
        with_ben(a)
        a.tap("Family recipes", "list item")
        a.find("Sunday roast", "button")
        a.tap("Apps")
        a.find("New: Recipes", "button")
        a.tap("Family recipes", "list item")
        a.tap("All apps", "button")
        a.find("New: Recipes", "button")

        step("taken away while it is open: what else is shared with Ben, and Back is still to him")
        with_ben(a, "The reading club")
        a.tap("The reading club", "list item")
        a.find("The long winter")
        line = next(l for l in ana.cli("apps", "taken").splitlines() if "The reading club" in l)
        ana.cli("apps", "leave", re.search(r"\b[0-9a-f]{8,}\b", line)[0])
        a.find("Apps with Ben")
        a.find("Street party", "list item")
        assert not a.has("The reading club", "list item")
        time.sleep(0.5)
        a.shot("kinds-7-gone")
        a.tap("Back to Ben", "button")
        a.find("Shared apps", "list item")
        a.close()

        step("large words in a narrow window, and at night")
        a = s.window(ana, "phone", text=1.6)
        if not a.has("Apps"):
            a.find("Apps", secs=30)
        a.tap("Apps")
        a.find("New: Shopping list", "button")
        time.sleep(1)
        a.shot("kinds-8-large")
        a.close()
        a = s.window(ana, "laptop", dark=True)
        a.tap("Apps")
        a.find("New: Shopping list", "button")
        time.sleep(1)
        a.shot("kinds-9-night")
    print("all of it")


if __name__ == "__main__":
    scene.own_bus()
    main()
