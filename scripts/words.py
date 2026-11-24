"""Clicking by words, for drives that started their own window.

The window writes where each button, row, field and line is shown, by its
words, to the file `CARDINAL_UI_PLACES` names (see `note_places` in
src/ui.rs); `guardians.tap` clicks what shows given words once two reports
agree on where it is. `Win` is the little a drive's own window needs to be
used that way: its display, its places file, xdotool, and screenshots.
"""
import subprocess
import time
from pathlib import Path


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
        subprocess.run(["import", "-display", self.display, "-window", "root", str(self.out / name)],
                       timeout=20)
