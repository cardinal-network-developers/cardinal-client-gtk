#!/usr/bin/env python3
"""Apps (D372): Cardinal opens an application's space itself, with no other
program there, by real clicks. Pictures go to $OUT/apps-*.png."""
import time

import apps_scene as scene
from apps_scene import Scene, until
from people import share


def step(name):
    print("-", name, flush=True)


def main():
    with Scene("Ana", "Ben") as s:
        ana, ben = s.people
        share(ben, [ana], "recipes", "recipes", look="recipes-1", take=False)

        step("Join, and there is a recipe on the screen, with nothing asked")
        a = s.window(ana, "laptop")
        a.find("Join", "button", secs=60)
        time.sleep(1)
        a.shot("apps-1-offered")
        began = time.time()
        a.tap("Join", "button")
        a.find("Sunday roast", "button")
        took = time.time() - began
        print(f"    {took:.2f} s", flush=True)
        assert took < 10 and not any(ana.cli("approve")[:1].isdigit() for _ in [0])
        time.sleep(1.5)
        a.shot("apps-2-joined")

        step("a tap opens one with all of it, and there is a way back out to all of them")
        a.tap("Buttermilk pancakes", "button")
        a.find("Change", "button")
        time.sleep(1)
        a.shot("apps-3-one")
        a.tap("Back to Family recipes", "button")
        a.find("Sunday roast", "button")
        a.tap("All apps", "button")
        a.find("Family recipes", "list item")
        time.sleep(0.5)
        a.shot("apps-4-list")
    print("all of it")


if __name__ == "__main__":
    scene.own_bus()
    main()
