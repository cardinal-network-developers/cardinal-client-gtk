"""A shopping list at a person's service, as a program of the drive's own
writes it, with one thing deleted again: work a review says in the service's
words, not a message's. Used by review.py, and by the phone's drive."""
import os
import sys
from pathlib import Path

NODE = Path(os.environ.get("CARDINAL_NODE", Path(__file__).resolve().parents[2] / "node"))
sys.path.insert(0, str(NODE / "crates/look/scripts"))
import people  # noqa: E402


def program(who):
    """The drive's program at `who`, a `scene.Person`, who said yes to it."""
    class At:
        name, home, cli, answer = who.name, who.home, staticmethod(who.cli), people.Person.answer
    return people.Program(At(), "shopping")


def a_list(who, name="Shopping"):
    """`who` starts it; answers what they deleted from it again, last of all."""
    p = program(who)
    space = p.ask({0: 4, 1: p.app, 2: name})[2]
    made = {}
    for what in ("Butter", "Bread", "Milk", "Eggs from the farm on the hill", "A birthday cake for Saturday"):
        made[what] = p.write(space, [p.make(space, "item", what=what)])[0]
    p.ask({0: 8, 1: space, 2: [{0: 35, 1: made["Butter"]}]})
    p.s.close()
    return "Butter"


def on_it(p, name="Shopping"):
    """What is on the list where the program `p` is, once it is there."""
    space = next((s[1] for s in p.pages({0: 5}, 1, 3) if s.get(2) == name), None)
    return space and [i["what"] for i in p.things(space, "item") if "what" in i]
