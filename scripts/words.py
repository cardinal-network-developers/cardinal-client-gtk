"""Clicking by words, for drives that started their own window.

The window writes where each button, row, field and line is shown, by its
words, to the file `CARDINAL_UI_PLACES` names (see `note_places` in
src/ui.rs); `guardians.tap` clicks what shows given words once two reports
agree on where it is. `Win` is the little a drive's own window needs to be
used that way: its display, its places file, xdotool, and screenshots.
"""
import json
import re
import subprocess
import time
from pathlib import Path

# Pictures are kept, and recovery words are not: where a window shows them,
# or a field they are typed in as they are, that line of it is black.
SECRET = re.compile(r"\d+\. [a-z]+|Your 24 recovery words|Word")


def secret_lines(places):
    """How far down the screen each line with recovery words is."""
    try:
        listed = json.loads(Path(places).read_text())
    except (OSError, ValueError, TypeError):
        return set()
    return {int(p["y"]) for p in listed if SECRET.fullmatch(p["words"]) and p.get("in_view", True)}


def picture(display, out, places=None, crop=()):
    """The screen, as a picture without any recovery words."""
    before = secret_lines(places)
    seen = subprocess.run(["import", "-display", display, "-window", "root", "miff:-"], capture_output=True,
                          timeout=20).stdout
    black = [a for y in sorted(before | secret_lines(places))
             for a in ("-draw", f"rectangle 0,{y - 20} 9999,{y + 20}")]
    subprocess.run(["convert", "miff:-", "-fill", "black", *black, *crop, str(out)], input=seen, timeout=20)


class Win:
    def __init__(self, display, places, xdo, out):
        self.display = display
        self.places = Path(places)
        self._xdo = xdo
        self.out = Path(out)

    def xdo(self, *args):
        return self._xdo(*args)

    def click(self, at):
        self._xdo("mousemove", at[0], at[1], "click", 1)
        time.sleep(0.35)

    def shot(self, name):
        picture(self.display, self.out / name, self.places)
