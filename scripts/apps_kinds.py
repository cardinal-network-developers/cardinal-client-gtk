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
    p, space = share(ben, [ana], BOOKS, CLUB)
    share(ben, [ana], THEIRS, CROWD)
    return p, space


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

        step("opened from Ben's Details, Back leads to those, one step at a time")
        a.tap("“Ben”, your contact")
        a.tap("Details", "toggle button")
        a.find("Family recipes", "list item")
        time.sleep(1)
        a.shot("kinds-4-details")
        a.tap("Family recipes", "list item")
        a.tap("Buttermilk pancakes", "button")
        a.find("Change", "button")
        a.tap("Back to Family recipes", "button")
        a.find("Sunday roast", "button")
        time.sleep(0.4)
        a.shot("kinds-5-from-ben")
        a.tap("Back to “Ben”" if a.has("Back to “Ben”", "button") else "Back to Ben", "button")
        a.find("Family recipes", "list item")
        until(lambda: not a.has("New: Recipes", "button"), "the page of them all is not there")
        time.sleep(0.6)
        a.shot("kinds-6-back")

        step("Escape does so too; and Apps at the side is all of them, from then on")
        a.tap("Family recipes", "list item")
        a.find("Sunday roast", "button")
        a.key("Escape")
        a.find("Family recipes", "list item")
        until(lambda: not a.has("New: Recipes", "button"), "Ben again")
        a.tap("Family recipes", "list item")
        a.find("Sunday roast", "button")
        a.tap("Apps")
        a.find("New: Recipes", "button")
        a.tap("Family recipes", "list item")
        a.tap("All apps", "button")
        a.find("New: Recipes", "button")

        step("taken away while it is open: the page of them all, and Back is still to Ben")
        a.tap("“Ben”, your contact")
        a.tap("Details", "toggle button")
        a.find("The reading club", "list item")
        time.sleep(1)
        a.tap("The reading club", "list item")
        a.find("The long winter")
        line = next(l for l in ana.cli("apps", "taken").splitlines() if "The reading club" in l)
        ana.cli("apps", "leave", re.search(r"\b[0-9a-f]{8,}\b", line)[0])
        a.find("New: Recipes", "button")
        time.sleep(0.5)
        a.shot("kinds-7-gone")
        a.tap("Back to “Ben”" if a.has("Back to “Ben”", "button") else "Back to Ben", "button")
        until(lambda: not a.has("New: Recipes", "button"), "Ben again")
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
