#!/usr/bin/env python3
"""A list sorted for oneself (D385): from the menu, A to Z and an order of
one's own, where a thing and a whole aisle are dragged, or moved by the
keyboard and the menu; which changes nothing for whom it is shared with, is
there on her other computer, and after the window and the service were away.
Pictures go to $OUT/sort-*.png."""
import time

import apps_scene as scene
from apps_scene import Scene, until, xdo
from people import Person, share

FRUIT, DAIRY, BAKING, REST = "Fruit and vegetables", "Dairy", "Baking", "Everything else"
DOG = "Dog food, the kind in the green bag that he will actually eat"
AISLES = [FRUIT, DAIRY, BAKING, REST]
SORTS = ["List order", "A to Z", "My order"]
AGAIN = "Start again from the list order"


def step(name):
    print("-", name, flush=True)


def stands(w):
    """The names of the things and the aisles, from the top of the screen."""
    out = []
    for role, name, box, _ in w.all():
        if box and box[2] > 0 and (role == "check box" and not name.startswith("Not ") or role in ("label", "button") and name in AISLES):
            name = name.split(", ")[0]
            if name not in [n for _, n in out]:
                out.append((box[1], name))
    return [n for _, n in sorted(out)]


def order(w, *names, secs=15):
    """These stand in this order, whatever is between them."""
    last = []

    def look():
        last[:] = stands(w)
        at = [last.index(n) if n in last else -1 for n in names]
        return -1 not in at and at == sorted(at)
    try:
        until(look, "", secs)
    except SystemExit:
        raise SystemExit(f"in {w.person.name}'s window not {names}, but {last}")


def menu(w):
    """What the menu offers, and what has a mark at it."""
    A = w.screen.atspi
    w.tap("More", "toggle button")
    w.find("Look")
    time.sleep(0.4)
    all = [(x[1], x[3].get_state_set().contains(A.StateType.CHECKED)) for x in w.all() if x[0] == "menu item"]
    w.key("Escape")
    until(lambda: not any(x[0] == "menu item" for x in w.all()), "the menu is gone")
    return [n for n, _ in all], [n for n, on in all if on]


def sorted_by(w, how):
    got = menu(w)[1]
    assert how in got and not [s for s in SORTS if s != how and s in got], (how, got)


def drag(w, name, to, after=True, shot=None):
    """Takes what is called so in the hand and puts it past another: a thing by
    its line, and an aisle by its name, as the whole of it has that name too."""
    x, y = w.middle(w.find(name, "button" if name in AISLES else None))
    _, ty = w.middle(w.find(to, "button" if to in AISLES else None))
    x = w.at[0] + 190
    xdo("windowfocus", w.id)
    xdo("mousemove", x, y, "mousedown", 1)
    end = ty + (18 if after else -18)
    for i in range(1, 13):
        xdo("mousemove", x, y + (end - y) * i // 12)
        time.sleep(0.04)
    time.sleep(0.4)
    if shot:
        w.shot(shot)
    xdo("mouseup", 1)
    time.sleep(0.5)


def main():
    with Scene("Ana", "Ben") as s:
        try:
            drive(s)
        except BaseException:
            for w in s.windows:
                if w.proc.poll() is None:
                    w.shot(f"sort-failed-{w.at[0]}")
            raise
    print("all of it")


def drive(s):
    ana, ben = s.people
    p, space = share(ana, [ben], "shopping", "shopping")
    also = Person(s.root, "Ana", also=ana)
    s.people.append(also)
    a = s.window(ana, (440, 900))
    b = s.window(ben, (440, 900), at=(460, 0), beside=True)
    for w in (a, b):
        w.tap("Apps")
        w.tap("Shopping", "list item")
        order(w, FRUIT, "Bananas", "Carrots", DAIRY, "Buttermilk", "Butter", BAKING, "Rye flour", REST, "Light bulbs")
    was = stands(b)
    things = sorted(p.things(space, "item"), key=lambda t: t["id"])

    step("the menu has the three ways, and the list stands as everyone has it")
    a.tap("More", "toggle button")
    a.find("A to Z", "menu item")
    time.sleep(0.5)
    a.shot("sort-1-menu")
    a.key("Escape")
    got = menu(a)[0]
    assert [x for x in got if x in SORTS] == SORTS and AGAIN not in got, got
    sorted_by(a, "List order")
    a.shot("sort-2-list-order")

    step("A to Z: one run by name, without the aisles, what is got in its place among them, and nothing to drag")
    a.pick("A to Z")
    order(a, "Bananas", "Birthday candles", "Butter", "Buttermilk", "Carrots", DOG.split(", ")[0], "Eggs", "Light bulbs", "Rye flour", "Spinach")
    assert not [x for x in stands(a) if x in AISLES], stands(a)
    time.sleep(0.5)
    a.shot("sort-3-a-to-z")
    drag(a, "Bananas", "Butter")
    order(a, "Bananas", "Birthday candles", "Butter")
    sorted_by(a, "A to Z")

    step("what is ticked there stays where it is")
    a.tap("Eggs", "check box")
    time.sleep(1)
    order(a, "Carrots", "Eggs", "Light bulbs")
    a.tap("Eggs", "check box")

    step("My order begins as the list is; a thing is dragged, and then a whole aisle")
    a.pick("My order")
    order(a, FRUIT, "Bananas", "Carrots", DAIRY, "Buttermilk", "Butter", BAKING, "Rye flour", REST, "Light bulbs")
    assert AGAIN not in menu(a)[0], "there is nothing to begin again from yet"
    drag(a, "Buttermilk", "Butter", shot="sort-4-thing-in-hand")
    order(a, DAIRY, "Butter", "Buttermilk", BAKING)
    drag(a, BAKING, DAIRY, after=False, shot="sort-5-aisle-in-hand")
    order(a, BAKING, "Rye flour", "Birthday candles", DAIRY, "Butter", "Buttermilk")
    time.sleep(0.5)
    a.shot("sort-6-my-order")

    step("by the keyboard: an aisle, with Alt and an arrow; and by its menu")
    for _ in range(60):
        if a.focused() and a.focused()[1] == REST:
            break
        a.key("Tab")
    assert a.focused()[1] == REST, a.focused()
    a.shot("sort-7-keyboard")
    a.key("alt+Up")
    order(a, REST, "Light bulbs", DAIRY, "Butter")
    a.key("alt+Up")
    a.key("alt+Up")
    a.key("alt+Up")
    order(a, REST, "Light bulbs", FRUIT, "Bananas", BAKING, DAIRY)
    assert a.focused()[1] == REST, a.focused()
    x, y = a.middle(a.find(REST, "button"))
    a.click(x, y, 3)
    a.find("Move down", "menu item")
    time.sleep(0.4)
    a.shot("sort-8-aisle-menu")
    assert not a.has("Move up", "menu item") and not a.has("Delete", "menu item")
    a.choose("Move down")
    order(a, FRUIT, "Bananas", REST, "Light bulbs", BAKING, DAIRY, "Butter", "Buttermilk")
    mine = stands(a)

    step("Ben's list stands as it did, and nothing was written in it")
    time.sleep(4)
    assert stands(b) == was, stands(b)
    b.shot("sort-9-bens")
    assert sorted(p.things(space, "item"), key=lambda t: t["id"]) == things

    step("her other computer has it so, with nothing asked")
    c = s.window(also, (440, 900), at=(920, 0), beside=True)
    c.tap("Apps")
    c.find("Shopping", "list item", secs=90)
    c.tap("Shopping", "list item")
    until(lambda: stands(c) == mine, f"as here: {mine}", 60)
    sorted_by(c, "My order")

    step("moved there, it moves here, while both are open")
    drag(c, "Butter", "Buttermilk")
    order(c, "Buttermilk", "Butter")
    order(a, "Buttermilk", "Butter", secs=30)

    step("what Ben adds comes in where his list has it; and in an aisle of its own, after those")
    p.write(space, [p.make(space, "item", what="Yoghurt", aisle=DAIRY)])
    p.write(space, [p.make(space, "item", what="Stamps", aisle="Counter")])
    order(a, BAKING, DAIRY, "Butter", "Yoghurt", "Stamps")
    order(b, DAIRY, "Buttermilk", "Butter", "Yoghurt", BAKING)

    step("closed at once after a move, and the service away too: it is all there again")
    drag(a, "Bananas", "Carrots")
    order(a, FRUIT, "Carrots", "Bananas")
    mine = stands(a)
    a.key("ctrl+q")
    time.sleep(1.5)
    a.close()
    ana.stop()
    ana.serve()
    a = s.window(ana, (440, 900))
    a.tap("Apps")
    a.tap("Shopping", "list item")
    until(lambda: stands(a) == mine, f"as it was: {mine}", 20)
    sorted_by(a, "My order")

    step("the list order is there as it was, and one's own again after it")
    a.pick("List order")
    order(a, FRUIT, "Bananas", "Carrots", DAIRY, "Buttermilk", "Butter", "Yoghurt", BAKING, "Rye flour", REST, "Light bulbs")
    a.pick("My order")
    until(lambda: stands(a) == mine, f"as it was: {mine}", 20)

    step("and begun again from the list order, with a way to take that back")
    a.pick(AGAIN)
    order(a, FRUIT, "Bananas", "Carrots", DAIRY, "Buttermilk", "Butter", "Yoghurt", BAKING, "Rye flour", REST)
    time.sleep(0.4)
    a.shot("sort-10-begun-again")
    a.click(*a.middle(a.find("Undo", "button")))
    until(lambda: stands(a) == mine, f"as it was: {mine}", 20)
    a.close()
    b.close()
    c.close()

    step("the menu and an order of one's own with large words, and at night")
    for name, how in (("large", {"text": 1.6}), ("night", {"dark": True})):
        a = s.window(ana, (440, 900), **how)
        a.tap("Apps")
        a.tap("Shopping", "list item")
        a.find("More", "toggle button")
        time.sleep(1)
        a.shot(f"sort-{name}")
        a.tap("More", "toggle button")
        time.sleep(1)
        a.shot(f"sort-{name}-menu")
        a.key("Escape")
        a.close()

    step("what one may only read is sorted all the same")
    q, theirs = share(ben, [], "shopping", {"name": "The club's list", "nodes": [{"kind": "item", "what": w, "aisle": i} for w, i in (("Pears", "Fruit"), ("Apples", "Fruit"), ("Tea", "Drinks"))]})
    q.send({0: 11, 1: theirs})
    ben.answer("--with", "Ana", "--role", "reader")
    q.recv()
    until(lambda: "The club's list" in ana.cli("apps", "offers"), "Ana is offered it")
    ana.cli("apps", "join", "The club's list")
    a = s.window(ana, (440, 900))
    a.tap("Apps")
    a.tap("The club's list", "list item")
    a.pick("My order")
    AISLES.extend(["Fruit", "Drinks"])

    def names():
        return [n for n in ("Pears", "Apples", "Tea") if a.has(n)] and [x[1] for x in sorted((x for x in a.all() if x[1] in ("Pears", "Apples", "Tea", "Fruit", "Drinks") and x[0] in ("label", "button", "check box", "list item")), key=lambda x: x[2][1])]
    until(lambda: names() and names()[0] == "Fruit", "his list", 20)
    drag(a, "Pears", "Apples")
    until(lambda: (n := names()) and n.index("Apples") < n.index("Pears"), f"moved, {names()}", 10)
    drag(a, "Drinks", "Fruit", after=False)
    until(lambda: (n := names()) and n[0] == "Drinks", "the aisle is moved", 10)
    time.sleep(0.5)
    a.shot("sort-11-reader")


if __name__ == "__main__":
    scene.own_bus()
    main()
