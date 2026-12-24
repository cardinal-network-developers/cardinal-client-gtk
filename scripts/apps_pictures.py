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
            w.shot(f"apps-{tag}-list")
            names = [x[1] for x in w.all() if x[0] == "list item" and x[2] and x[2][2] > 0]
            print(tag, names, flush=True)
            for i, (known, first) in enumerate(KNOWN):
                name = next(n for n in names if n.startswith(known))
                w.tap(name, "list item")
                w.find("More", "toggle button")
                time.sleep(1.2)
                w.shot(f"apps-{tag}-{i}")
                if first:
                    w.tap(first)
                    time.sleep(1.2)
                    w.shot(f"apps-{tag}-{i}-one")
                    w.key("Escape")
                w.tap("All apps", "button")
                w.find(name, "list item")
            w.close()


if __name__ == "__main__":
    scene.own_bus()
    main(sys.argv[1:])
