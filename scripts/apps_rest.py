#!/usr/bin/env python3
"""Apps on the desktop (D372), after Join (apps.py): one of a person's own from
the first thing in it to its end, with every question asked in a window of
Cardinal's; the 24 recovery words; looks, for one person and for everyone; an
icon of its own; and what Ben, who looks after another, does to it meanwhile.
Pictures go to $OUT/rest-*.png."""
import re
import subprocess
import time

import apps_scene as scene
from apps_scene import Scene, Window, until, xdo
from people import Program, share

SEND, COPY, WHO, ICON, NO_ICON, RENAME, DELETE, LEAVE, ALL = ("Send someone a copy…", "Make my own copy", "Who is in it", "Give it an icon of its own",
                                                             "Take its icon away", "Rename…", "Delete it…", "Leave it…", "Use this look for everyone")
ASKED = (1830, 0)
# the usual ones for a test, of nobody's
WORDS = "abandon " * 23 + "art"


def step(name):
    print("-", name, flush=True)


class Asked(Window):
    """A question's own window, by its title."""

    def __init__(self, main, title):
        self.screen, self.person, self.proc, self.title = main.screen, main.person, main.proc, title
        self.id = until(lambda: (self.ids() or [None])[-1], f"it asks {title!r}")
        self.at, self.size = ASKED, (560, 900)
        xdo("windowmove", self.id, *self.at)
        time.sleep(0.6)

    def ids(self):
        return xdo("search", "--onlyvisible", "--name", f"^{re.escape(self.title)}$").split()

    def app(self):
        a = super().app()
        return a and next((c for i in range(a.get_child_count()) if (c := a.get_child_at_index(i)) and c.get_name() == self.title), None)

    def answer(self, shot, *taps):
        """Taps each in turn, as soon as it can be: a yes waits until the
        question has been there long enough to be read. Someone who only
        says their own name stands in quotes."""
        states = self.screen.atspi.StateType

        def there(words, state=states.SENSITIVE):
            return next((x for x in self.all() if x[0] in ("button", "check box") and x[1] in (words, f"“{words}”")
                         and x[2] and x[3].get_state_set().contains(state)), None)
        for i, words in enumerate(taps):
            it = until(lambda: there(words), f"{words!r} can be tapped in {self.title!r}; there is {[x[:2] for x in self.all() if x[1]]}")
            if i == len(taps) - 1:
                self.shot(shot)
            self.click(*self.middle(it))
            time.sleep(0.3)
            if it[0] == "check box" and not there(words, states.CHECKED):
                self.click(*self.middle(there(words)))  # the window was still finding its size
        until(lambda: not self.ids(), f"{self.title!r} is answered, and goes; there is {[x[1] for x in self.all() if x[1]]}")


def words_in(node):
    """What is written in a field."""
    try:
        return a.get_text(0, a.get_character_count()) if (a := node.get_text_iface()) else ""
    except Exception:
        return ""


def items(w, shot=None):
    """What the menu offers."""
    w.tap("More", "toggle button")
    w.find("Look")
    time.sleep(0.4)
    if shot:
        w.shot(shot)
    got = [x[1] for x in w.all() if x[0] == "menu item"]
    w.key("Escape")
    until(lambda: not any(x[0] == "menu item" for x in w.all()), "the menu is gone")
    return got


def pick(w, what):
    w.tap("More", "toggle button")
    w.choose(what)


def says(w, words, secs=20):
    return until(lambda: next((x[1] for x in w.all() if words in x[1]), None), f"it says {words!r}; there is {[x[1] for x in w.all() if x[1]]}", secs)


def spaces(p, name):
    return [x[1] for x in p.ask({0: 5}).get(2, []) if x[2] == name]


def look_of(p, space):
    """The look that is everyone's."""
    return p.ask({0: 20, 1: space}).get(3)


def main():
    with Scene("Ana", "Ben") as s:
        ana, ben = s.people
        a = s.window(ana, "laptop")
        a.find("“Ben”, your contact", secs=60)

        step("where there is none: what there can be, and one of them begun")
        a.tap("Apps")
        a.find("New: Shopping list", "button")
        time.sleep(0.5)
        a.shot("rest-1-none")
        a.tap("New: Shopping list", "button")
        a.find("Start it", "button")
        time.sleep(0.5)
        a.shot("rest-2-name")
        a.key("ctrl+a")
        a.type("Groceries")
        a.tap("Start it", "button")
        a.find("Nothing here yet. Begin with the + button.")
        a.tap("New item", "button")
        a.find("What", "text")
        for what in ("Bananas", "Rye flour", "Oat milk"):
            a.type(what)
            a.key("Return")
            time.sleep(0.4)

        step("the 24 recovery words are not kept, and what they are is said")
        a.type(WORDS)
        a.key("Return")
        # no picture of this one: a drive stores none of recovery words
        a.find("These look like your 24 recovery words")
        time.sleep(0.5)
        a.tap("Take them out", "button")
        until(lambda: not any("abandon" in (words_in(x[3]) + x[1]) for x in a.all()), "the field is empty")
        a.key("Escape")
        a.find("Oat milk", "check box")
        for f in ana.home.rglob("*"):
            if f.is_file() and not f.is_socket() and b"abandon abandon" in f.read_bytes():
                raise SystemExit(f"they are in {f}")

        step("one is changed, and one deleted, from its own sheet")
        a.sheet("Rye flour")
        a.shot("rest-4-sheet")
        a.key("ctrl+a")
        a.type("Rye flour, dark")
        a.tap("Save", "button")
        a.no_sheet()
        a.find("Rye flour, dark", "check box")
        a.sheet("Oat milk")
        a.tap("Delete", "button")
        a.no_sheet()
        until(lambda: not a.has("Oat milk", "check box"), "it is gone")
        a.shot("rest-4-undo")
        a.key("ctrl+z")
        a.find("Oat milk", "check box")

        step("hers alone: what the menu has, and another name")
        got = items(a, "rest-5-menu")
        assert {SEND, COPY, ICON, RENAME, DELETE} <= set(got) and not {WHO, LEAVE, ALL, NO_ICON} & set(got), got
        pick(a, RENAME)
        w = Asked(a, "Rename Groceries")
        w.key("ctrl+a")
        w.type("Saturday")
        w.answer("rest-6-rename", "Rename")
        a.find("Saturday", "label")

        step("shared from here, and Ben takes it")
        pick(a, "Share…")
        w = Asked(a, "Share Saturday")
        said = " ".join(x[1] for x in w.all())
        assert "wants" not in said, said
        w.answer("rest-7-share", "Ben", "Share")
        until(lambda: "Saturday" in ben.cli("apps", "offers"), "Ben is offered it")
        ben.cli("apps", "join", "Saturday")
        b = Program(ben, "shopping")
        his = until(lambda: spaces(b, "Saturday"), "Ben has it")[0]
        until(lambda: len(b.things(his, "item")) == 3, "with what is in it")
        b.write(his, [b.make(his, "item", what="Candles")])
        a.find("Candles", "check box")
        got = until(lambda: (g := items(a)) and WHO in g and g, "he is in it")
        assert LEAVE in got and DELETE not in got, got
        pick(a, WHO)
        says(a, "Ben")
        time.sleep(0.5)
        a.shot("rest-8-who")
        a.key("Escape")

        step("a look for her alone, and then for everyone, as hers is the word on it")
        was = look_of(b, his)
        looks = [i for i in items(a) if i not in (SEND, COPY, WHO, ICON, RENAME, LEAVE, "Share…", "Undo", "Clear finished", ALL)]
        print("   ", looks)
        pick(a, looks[-1])
        time.sleep(1.5)
        a.shot("rest-9-look")
        assert look_of(b, his) == was, "it is hers alone"
        assert ALL in items(a)
        pick(a, ALL)
        says(a, "Everyone sees it this way now")
        until(lambda: look_of(b, his) != was, "Ben is given it")

        step("and a tap on Share again, answered with no, leaves it as it was")
        pick(a, "Share…")
        Asked(a, "Share Saturday").answer("rest-10-again", "Cancel")
        a.find("Candles")

        step("Ben's device is off: whom a tick waits for is said, and no longer once he has it")
        ben.stop()
        a.tap("Bananas", "check box")
        t = time.time()
        a.find("Waiting to reach Ben", secs=30)
        print(f"    said {time.time() - t:.0f} s later")
        time.sleep(0.3)
        a.shot("rest-10-waiting")
        ben.serve()
        t = time.time()
        until(lambda: not a.has("Waiting to reach Ben"), "he has it", 90)
        print(f"    and {time.time() - t:.0f} s after his device was on again, no longer")
        b = Program(ben, "shopping")

        step("an icon of its own: it opens it, in the window that is there")
        pick(a, ICON)
        entry = until(lambda: next(iter((ana.home / "data/applications").glob("*space-*.desktop")), None), "the icon")
        words = entry.read_text()
        assert "Name=Saturday" in words, words
        a.tap("All apps", "button")
        a.find("Saturday", "list item")
        uri = re.search(r"cardinal-space:\S+", words)[0]
        r = subprocess.run([scene.CONTACT, uri], env=a.env, capture_output=True, text=True, timeout=20)
        assert r.returncode == 0, r.stderr
        a.find("Candles")

        step("on the page of the one it is shared with, to open")
        a.tap("“Ben”, your contact")
        time.sleep(1)
        a.tap("Details", "toggle button")
        time.sleep(1)
        a.tap("Apps shared with Ben", "button")
        a.find("Apps with Ben")
        a.find("Saturday", "list item")
        a.shot("rest-11-person")
        a.tap("Saturday", "list item")
        a.find("Candles")

        step("a copy of her own, which is hers alone, and is deleted after a no")
        pick(a, COPY)
        time.sleep(3)
        a.shot("rest-12-copied")
        got = items(a)
        assert DELETE in got and WHO not in got, got
        pick(a, DELETE)
        Asked(a, "Delete Saturday (copy)?").answer("rest-13-delete", "Cancel")
        a.find("Candles")
        pick(a, DELETE)
        Asked(a, "Delete Saturday (copy)?").answer("rest-14-delete", "Delete")
        a.find("Saturday", "list item")
        a.shot("rest-15-deleted")

        step("Ben's, where he looks after it: she can wear a look, and not say it for everyone; and he has it go on without her")
        r, recipes = share(ben, [ana], "recipes", "recipes", look="recipes-1")
        a.tap("Family recipes", "list item")
        a.find("Sunday roast", "button", secs=60)
        assert ALL not in items(a)
        pick(a, SEND)
        Asked(a, "Send a copy of Family recipes").answer("rest-16-send", "Ben", "Send")
        until(lambda: "cardinal2 keep" in ben.cli("messages", "Ana"), "Ben has the copy")

        step("she leaves it: he has to be asked nothing")
        pick(a, LEAVE)
        Asked(a, "Leave Family recipes?").answer("rest-17-leave", "Leave")
        until(lambda: not a.has("Family recipes", "list item") and a.has("Saturday", "list item"), "it is gone from the page")

        step("she looks after Saturday, and leaves it to Ben; its icon goes too")
        a.tap("Apps")
        a.tap("Saturday", "list item")
        a.find("Candles")
        pick(a, LEAVE)
        Asked(a, "Leave Saturday?").answer("rest-18-leave", "Ben", "Leave")
        a.find("Lists and more, for you alone or with people you know. Start with one of these.")
        until(lambda: not entry.exists(), "the icon is gone")
        assert spaces(b, "Saturday"), "Ben keeps his"
    print("all of it")


if __name__ == "__main__":
    scene.own_bus()
    main()
