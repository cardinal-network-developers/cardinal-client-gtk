#!/usr/bin/env python3
"""A real call between two windows. Each sends a tone of its own in place of a
microphone, through Opus and the link, and reports what it heard, so a tone
arriving at the far end shows the whole path works. No sound device is opened.
Same isolation as scene.py.

A second call goes through one window's own sound code, the code a person's
call uses, against a microphone made of a file. That window is given an ALSA
configuration of its own and no other, so no real sound card is even defined
for it.
"""
import json
import math
import os
import struct
import shutil
import subprocess
import sys
import tempfile
import threading
import time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
out_arg = sys.argv[1] if len(sys.argv) > 1 else None
sys.argv = sys.argv[:1]
import scene
import words
from scene import CLIENT, Person, until

TOOLS = scene.HERE.parent / ".tools/root"
OUT = Path(out_arg or scene.HERE / "shots")
CALL_BUTTON = (1047, 79)
results = []


def check(what, ok):
    results.append((what, bool(ok)))
    print(("PASS  " if ok else "FAIL  ") + what, flush=True)


def fake_microphone(root, hz):
    """An ALSA configuration whose only device plays a tone into whatever opens
    it, and throws away what is played to it. ALSA's null device keeps no time,
    so this microphone runs far faster than a real one: the window must keep
    the clock's pace itself and drop what it cannot send."""
    tone = Path(root) / "microphone.raw"
    os.mkfifo(tone)
    rate = 48000
    one = [int(9000 * math.sin(2 * math.pi * hz * n / rate)) for n in range(rate)]
    second = b"".join(struct.pack("<hh", v, v) for v in one)

    def play():
        try:
            with open(tone, "wb") as f:
                while True:
                    f.write(second)
        except OSError:
            pass

    threading.Thread(target=play, daemon=True).start()
    conf = Path(root) / "alsa.conf"
    conf.write_text(f"""pcm.microphone {{
    type file
    slave.pcm {{ type null }}
    file "/dev/null"
    infile "{tone}"
    format "raw"
}}
pcm.!default {{
    type plug
    slave {{ pcm "microphone"; format S16_LE; rate {rate}; channels 2 }}
}}
""")
    return conf


class Screen:
    def __init__(self, display, person, hz, report, opening, alsa=None, size="1120x720",
                 client=None, env=None):
        """With `alsa`, the window uses its own sound code against that
        configuration; without, it sends a tone of `hz` and reports to `report`.
        `size` is the screen's; the window starts at its usual size. `client`
        is another build of the window, and `env` more of its environment.
        The window says where its call's buttons are (`press`)."""
        display = scene.xdisplay(display)
        self.display = display
        self.buttons_file = person.home / f"buttons{display.strip(':')}.json"
        self.buttons_file.unlink(missing_ok=True)
        self.report = report
        self.errors = []
        self.xvfb = subprocess.Popen(["Xvfb", display, "-screen", "0", f"{size}x24", "-nolisten", "tcp"],
                                     stderr=subprocess.DEVNULL)
        time.sleep(0.6)
        env = {**os.environ, "DISPLAY": display, "GDK_BACKEND": "x11", "GSK_RENDERER": "cairo",
               "CARDINAL2_SOCKET": str(person.sock), "NO_AT_BRIDGE": "1", "XDG_DATA_HOME": str(person.home / "data"), "XDG_CACHE_HOME": str(person.home / "cache"),
               # the window's own notes, the person's: never the real ones
               "XDG_CONFIG_HOME": str(person.home / "config"),
               "CARDINAL_UI_ALWAYS_ACTIVE": "1", "CARDINAL_UI_OPEN": opening,
               "CARDINAL_UI_BUTTONS": str(self.buttons_file), **(env or {})}
        # libadwaita draws its own look: a GTK theme named here would be
        # laid over it, half-applied.
        if not env.get("GTK_THEME"):
            env.pop("GTK_THEME", None)
        if alsa:
            env["ALSA_CONFIG_PATH"] = str(alsa)
        else:
            env["CARDINAL_UI_AUDIO"] = f"tone:{hz}:{report}"
        env.pop("WAYLAND_DISPLAY", None)
        self.client = subprocess.Popen([client or CLIENT], env=env, stdout=subprocess.DEVNULL,
                                       stderr=subprocess.PIPE, text=True)
        time.sleep(1.8)

    def xdo(self, *args):
        env = {**os.environ, "DISPLAY": self.display,
               "LD_LIBRARY_PATH": str(TOOLS / "usr/lib/x86_64-linux-gnu")}
        subprocess.run([str(TOOLS / "usr/bin/xdotool"), *map(str, args)], env=env,
                       capture_output=True, timeout=10)

    def resize(self, w, h):
        """The window to `w` by `h`, as a person dragging its corner would."""
        self.xdo("search", "--name", "^Cardinal Contact$", "windowsize", "%@", w, h)
        time.sleep(0.5)

    def click(self, at):
        self.xdo("mousemove", at[0], at[1], "click", 1)
        time.sleep(0.3)

    def buttons(self):
        """Where the window says each of its call's buttons is now."""
        try:
            return json.loads(self.buttons_file.read_text())
        except (OSError, ValueError):
            return {}

    def tap(self, at):
        """Moves to `at` as a person would, which brings back a call's faded
        buttons, then clicks there."""
        self.xdo("mousemove", at[0] + 3, at[1] + 2)
        time.sleep(0.15)
        self.xdo("mousemove", at[0], at[1])
        time.sleep(0.5)
        self.click(at)

    def press(self, name, secs=10):
        """Clicks the call's button `name` (answer, mute,
        camera, hide, show, end, call, video_call) where the window draws it,
        once it does."""
        end = time.time() + secs
        last = None
        while time.time() < end:
            b = self.buttons().get(name)
            at = b and (round(b[0] + b[2] / 2), round(b[1] + b[3] / 2))
            # Clicked once two reports agree on where it is: the first is
            # written as the page is laid out, and a tap there can land
            # where the button was (an Answer lost, under load).
            if at and at == last:
                self.tap(at)
                return
            last = at
            time.sleep(0.3)
        self.shot(f"press-{name}-failed.png")
        raise SystemExit(f"{self.display}: no {name} button: {self.buttons()}")

    def shot(self, name, size=None):
        """The screen, or with `size` (w, h) its top left, where the window is."""
        crop = ["-crop", f"{size[0]}x{size[1]}+0+0", "+repage"] if size else []
        words.picture(self.display, OUT / name, getattr(self, "places", None), crop)

    def close(self):
        self.client.terminate()
        try:
            _, err = self.client.communicate(timeout=6)
            for line in err.splitlines():
                print("client:", line[:150])
                self.errors.append(line)
        except subprocess.TimeoutExpired:
            self.client.kill()
        self.xvfb.terminate()
        self.xvfb.wait(5)


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    root = tempfile.mkdtemp(prefix="cc", dir=scene.TMP)
    people, screens = [], []
    try:
        ana, sam = Person(root, "Ana"), Person(root, "Sam")
        people = [ana, sam]
        for p in people:
            p.cli("init", "--yes", "--name", p.name)
            until(lambda: p.ask({"cmd": "status"}).get("mounted"), f"{p.name} mounts")
        code = ana.ask({"cmd": "invite", "address": f"127.0.0.1:{ana.port}", "name": "Ana"})["code"]
        sam.cli("accept", code, "--name", "Ana")
        until(lambda: ana.ask({"cmd": "contacts"})["contacts"] and
              ana.ask({"cmd": "contacts"})["contacts"][0]["connected"], "connected")
        name = ana.ask({"cmd": "contacts"})["contacts"][0]["name"]

        heard_a = Path(root) / "ana.json"
        heard_s = Path(root) / "sam.json"
        said = Path(root) / "ana-said.txt"
        os.environ["CARDINAL_UI_SAID"] = str(said)
        a = Screen(":173", ana, 440, heard_a, f"person:{name}")
        os.environ.pop("CARDINAL_UI_SAID")
        s = Screen(":174", sam, 660, heard_s, "person:Ana")
        screens = [a, s]

        a.press("call")
        until(lambda: sam.ask({"cmd": "call"})["call"], "the call rings", 10)
        time.sleep(0.8)
        a.shot("call-1-calling.png")
        s.shot("call-2-ringing.png")
        check("clicking call rings the other person", sam.ask({"cmd": "call"})["call"]["state"] == "ringing")
        s.press("answer")
        until(lambda: (ana.ask({"cmd": "call"})["call"] or {}).get("state") == "live", "answered", 10)
        check("clicking answer connects the call", True)
        time.sleep(5)
        a.shot("call-3-live.png")
        check("the clock runs", (ana.ask({"cmd": "call"})["call"] or {}).get("seconds", 0) >= 3)
        a.press("end")
        until(lambda: sam.ask({"cmd": "call"})["call"] is None, "hung up", 10)
        check("hanging up ends it on both sides", ana.ask({"cmd": "call"})["call"] is None)
        until(lambda: heard_a.exists() and heard_s.exists(), "reports", 10)
        ra, rs = json.loads(heard_a.read_text()), json.loads(heard_s.read_text())
        tone = lambda r: {int(t["hz"]): round(t["strength"], 4) for t in r["tones"]}
        print("ana sent", ra["sent"], "heard", ra["frames"], "lost", ra["lost"], tone(ra))
        print("sam sent", rs["sent"], "heard", rs["frames"], "lost", rs["lost"], tone(rs))
        check("sound reached Ana", ra["frames"] > 150)
        check("sound reached Sam", rs["frames"] > 150)
        check("Ana heard Sam's tone and not her own", tone(ra)[660] > 10 * tone(ra)[440])
        check("Sam heard Ana's tone and not his own", tone(rs)[440] > 10 * tone(rs)[660])
        check("hardly a frame was lost", ra["lost"] + rs["lost"] < 5)

        # Sam on a call with Cy: Ana's call meets him busy, and her window says so.
        cy = Person(root, "Cy")
        people.append(cy)
        cy.cli("init", "--yes", "--name", "Cy")
        code = sam.ask({"cmd": "invite", "address": f"127.0.0.1:{sam.port}", "name": "Sam"})["code"]
        cy.cli("accept", code, "--name", "Sam")
        until(lambda: any(c["connected"] for c in cy.ask({"cmd": "contacts"})["contacts"]), "Cy meets Sam")
        sam_at_cy = cy.ask({"cmd": "contacts"})["contacts"][0]["name"]
        cy.ask({"cmd": "call-start", "who": sam_at_cy})
        until(lambda: (sam.ask({"cmd": "call"})["call"] or {}).get("state") == "ringing", "Cy rings Sam", 10)
        a.press("call")
        until(lambda: (ana.ask({"cmd": "call"})["ended"] or {}).get("how") == "busy", "busy", 15)
        until(lambda: said.exists() and f"{name} is on another call." in said.read_text(), "said so", 10)
        a.shot("call-busy.png")
        check("a call that meets someone on another call says they are", True)
        check("and Sam's call with Cy goes on", (sam.ask({"cmd": "call"})["call"] or {}).get("state") == "ringing")
        cy.ask({"cmd": "call-end"})
        until(lambda: sam.ask({"cmd": "call"})["call"] is None, "Cy hangs up", 10)
        for screen in screens:
            screen.close()

        # Ana's window now uses the sound code a person's call does.
        heard_s.unlink()
        a = Screen(":173", ana, None, None, f"person:{name}", alsa=fake_microphone(root, 880))
        s = Screen(":174", sam, 660, heard_s, "person:Ana")
        screens = [a, s]
        a.press("call")
        until(lambda: sam.ask({"cmd": "call"})["call"], "the second call rings", 10)
        time.sleep(0.8)
        s.press("answer")
        until(lambda: (ana.ask({"cmd": "call"})["call"] or {}).get("state") == "live", "answered again", 10)
        time.sleep(5)
        a.shot("call-4-own-sound.png")
        a.press("end")
        until(lambda: sam.ask({"cmd": "call"})["call"] is None, "hung up again", 10)
        until(heard_s.exists, "Sam's report", 10)
        rs = json.loads(heard_s.read_text())
        print("sam heard", rs["frames"], "lost", rs["lost"], tone(rs))
        a.close()
        check("a call through the window's own sound code carries its microphone",
              tone(rs)[880] > 10 * max(tone(rs)[440], tone(rs)[660]) and tone(rs)[880] > 0.02)
        check("and sends in time with it, no faster", 150 < rs["frames"] < 450)
        check("the window's microphone and speakers open without complaint",
              not any(e.startswith(("microphone", "speakers", "call sound")) for e in a.errors))
    finally:
        for s in screens:
            s.close()
        for p in people:
            p.stop()
        time.sleep(0.3)
        shutil.rmtree(root, ignore_errors=True)
    failed = [w for w, ok in results if not ok]
    print(f"{len(results) - len(failed)} passed, {len(failed)} failed")
    return 1 if failed or not results else 0


if __name__ == "__main__":
    sys.exit(main())
