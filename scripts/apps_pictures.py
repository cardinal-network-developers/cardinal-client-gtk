#!/usr/bin/env python3
"""Pictures of Apps (D372): the list, one of each application by its first
look, one opened, a sheet, a new one, and two applications Cardinal does not
know; wide and narrow, light and dark, small and large words. They go to
$OUT/apps-*.png, to be looked at."""
import json
import sys
import time

import apps_scene as scene
from apps_scene import LIB, Scene
from people import share
from unknown import EATEN, EATING, TRAVELLED, TRIPS

KNOWN = [(json.loads((LIB / f"data/{a}.json").read_text())["name"], f) for a, f in [("shopping", None), ("chores", None), ("recipes", "Sunday roast")]]
KNOWN += [(EATEN["name"], "The Brass Ladle"), (TRAVELLED["name"], "The lake house")]
# these bring no look, and stand with what other programs keep (D386)
FOOT = {EATEN["name"]: EATING["name"], TRAVELLED["name"]: TRIPS["name"]}


def main(only):
    with Scene("Ana", "Ben") as s:
        ana, ben = s.people
        for app, data, look in [("shopping", "shopping", "shopping-1"), ("chores", "chores", "chores-1"), ("recipes", "recipes", "recipes-1"), (EATING, EATEN, None), (TRIPS, TRAVELLED, None)]:
            share(ana, [ben], app, data, look=look)
        for tag, kw in [("light", dict(size="laptop")), ("dark", dict(size="laptop", dark=True)), ("narrow", dict(size="phone")), ("large", dict(size="phone", text=1.6)), ("narrow-dark", dict(size="phone", dark=True))]:
            if only and tag not in only:
                continue
            w = s.window(ana, still=True, **kw)
            w.tap("Apps")
            time.sleep(1)
            if w.has("Unfold: From other programs", "button"):
                w.tap("Unfold: From other programs", "button")
                w.find("Trips, 1", "list item")
            w.shot(f"apps-{tag}-list")
            names = [x[1] for x in w.all() if x[0] == "list item" and x[2] and x[2][2] > 0]
            # not the applications themselves, each with a way to begin another
            kinds = [x[1].removeprefix("New: ") for x in w.all() if x[1].startswith("New: ")]
            for k in kinds:
                if k in names:
                    names.remove(k)
            print(tag, names, flush=True)
            for i, (known, first) in enumerate(KNOWN):
                if known in FOOT:
                    w.tap(f"{FOOT[known]}, 1", "list item")
                    w.tap(known, "list item")
                else:
                    name = next(n for n in names if n.startswith(known))
                    # below its application, which may be called the same
                    w.tap(name, "list item", nth=kinds.count(name))
                w.find("More", "toggle button")
                time.sleep(1.2)
                w.shot(f"apps-{tag}-{i}")
                if first:
                    w.tap(first)
                    time.sleep(1.2)
                    w.shot(f"apps-{tag}-{i}-one")
                    w.key("Escape")
                if known in FOOT:
                    w.tap(f"Back to {FOOT[known]}", "button")
                w.tap("All apps", "button")
                w.find("Shopping", "list item")
            w.close()


if __name__ == "__main__":
    scene.own_bus()
    main(sys.argv[1:])
