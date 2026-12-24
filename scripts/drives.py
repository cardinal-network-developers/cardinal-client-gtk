#!/usr/bin/env python3
"""Runs the window's drives, as parts, by name or by area.

    scripts/drives.py            every part: the release run
    scripts/drives.py --list     the parts, with their areas, running nothing
    DRIVE_ONLY=drive,files scripts/drives.py      just those parts
    DRIVE_AREA=groups,calls scripts/drives.py     the parts of those areas

Each part is one of the scripts here, run on its own: it starts its own
services, display and window, so it needs nothing an earlier part left.
The area words are the node's (scripts/test-tier in the node): basics,
files, groups, recovery, contacts, reach, calls, settings, apps.

Each part ends with a line `TIME <part> <seconds>`, and the run with a
table of every part. A part that does not finish within its time is
stopped, counted as failed, and the run goes on to the next. Each part's
output is kept in DRIVE_LOGS (default target/drives/<time>/<part>.log).

With no DRIVE_ONLY and no DRIVE_AREA the run is a release run, which
does not pass by skipping: a part that cannot run here (no Xvfb, no
xdotool, no GStreamer, a script that says SKIP) is counted as failed, with
the reason. Otherwise a skip is said as one, and is not a pass.

A cross-version check with nothing to run against (the 2 line has no
earlier release yet, and never meets 1 line software, D194) says
CROSS-VERSION SKIPPED: the part still passes on its other checks, even
in a release run, and the table and the last line say what was skipped.

CARDINAL2_BIN, CARDINAL_TMP, DRIVE_PORTS (the block of ports the services
listen on, scripts/scene.py) and the scripts' other settings pass through.
Each part uses fixed X display numbers; DRIVE_DISPLAY_OFFSET (default 0)
adds to every one, so that two runs on one machine can each have their own.
"""
import os
import re
import threading
import shutil
import signal
import subprocess
import sys
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent
AREAS = ("basics", "files", "groups", "recovery", "contacts", "reach", "calls", "settings", "apps")

# name, areas, most seconds it may take, what it needs beyond the window,
# a display and xdotool. Release order: the smoke first. The seconds are
# about three times a run on Saint Joseph, and at least three minutes.
PARTS = [
    ("drive", ("basics", "contacts"), 300, ("read_qr",)),
    ("messages", ("basics",), 240, ()),
    ("opening", ("basics",), 300, ()),
    ("writing", ("basics",), 180, ()),
    ("said", ("basics",), 180, ()),
    ("trust", ("basics", "contacts", "groups"), 180, ()),
    ("names", ("basics", "contacts"), 240, ()),
    ("simplified", ("contacts", "apps", "settings"), 400, ()),
    ("pairing", ("basics", "reach"), 240, ()),
    ("pair_stop", ("basics",), 240, ()),
    ("pair_addrs", ("basics", "reach"), 240, ()),
    ("notify", ("basics",), 240, ("gi",)),
    ("clipboard", ("basics",), 180, ()),
    ("refused", ("basics",), 240, ("gi",)),
    ("files", ("files",), 300, ()),
    ("share_from_files", ("files",), 180, ()),
    ("copies", ("files",), 180, ()),
    ("storage", ("files", "contacts"), 400, ()),
    ("full", ("files",), 300, ()),
    ("groups", ("groups",), 400, ()),
    ("succession", ("groups",), 240, ()),
    ("handing", ("groups",), 300, ()),
    ("adding", ("groups", "apps"), 300, ()),
    ("programs", ("apps",), 300, ()),
    ("links", ("contacts", "basics"), 400, ()),
    ("one_question", ("apps", "settings"), 400, ()),
    ("allowed", ("apps", "settings"), 600, ()),
    ("leaving", ("apps", "settings"), 500, ()),
    ("giving", ("apps", "basics"), 600, ()),
    ("renaming", ("apps", "settings"), 400, ()),
    ("deleted", ("apps", "settings", "recovery"), 600, ()),
    ("own_picture", ("contacts", "settings"), 900, ()),
    ("taken_down", ("groups", "basics"), 240, ()),
    ("invited", ("contacts", "groups"), 300, ()),
    ("far", ("contacts", "reach"), 400, ()),
    ("app_members", ("apps", "contacts"), 600, ()),
    ("taking_on", ("apps",), 400, ()),
    ("places", ("contacts", "basics"), 240, ()),
    ("moving", ("contacts", "groups"), 360, ()),
    ("guardians", ("recovery",), 300, ("read_qr",)),
    ("guarding", ("recovery",), 240, ("read_qr",)),
    ("recovering", ("recovery", "contacts"), 600, ("read_qr",)),
    ("review", ("recovery", "groups"), 400, ()),
    ("could_somebody", ("recovery", "basics"), 500, ()),
    ("kept", ("recovery", "groups"), 400, ()),
    ("restoring", ("recovery",), 400, ()),
    ("helping", ("recovery", "contacts"), 400, ()),
    ("hosting", ("reach",), 400, ()),
    ("host_card", ("reach",), 240, ()),
    ("settings", ("settings", "reach"), 300, ()),
    ("call", ("calls",), 240, ("gst",)),
    ("video", ("calls",), 600, ("gst",)),
    ("group_video", ("calls", "groups"), 400, ("gst",)),
    ("call_groups", ("calls", "groups"), 400, ("gst",)),
    ("call_add", ("calls", "groups"), 400, ("gst",)),
    ("polish", ("files", "calls"), 400, ("gst",)),
]
BY_NAME = {p[0]: p for p in PARTS}
SUMMARY = re.compile(r"^\s*(\d+) passed, (\d+) failed\s*$", re.MULTILINE)
SKIP = re.compile(r"^SKIP\b.*$", re.MULTILINE)
CROSS = re.compile(r"^CROSS-VERSION SKIPPED (.*)$", re.MULTILINE)


def words(var):
    return [w.strip() for w in os.environ.get(var, "").split(",") if w.strip()]


def chosen():
    only, areas = words("DRIVE_ONLY"), words("DRIVE_AREA")
    for n in only:
        if n not in BY_NAME:
            raise SystemExit(f"DRIVE_ONLY: no part {n!r} (parts: {', '.join(BY_NAME)})")
    for a in areas:
        if a not in AREAS:
            raise SystemExit(f"DRIVE_AREA: no area {a!r} (areas: {', '.join(AREAS)})")
    if not only and not areas:
        return PARTS, True
    return [p for p in PARTS if p[0] in only or set(p[1]) & set(areas)], False


def missing(needs):
    """Why a part cannot run here, or None."""
    tools = ROOT.parent / ".tools/root/usr/bin/xdotool"
    client = ROOT / "target/debug/cardinal2-gtk"
    daemon = Path(os.environ.get("CARDINAL2_BIN", ROOT.parent / "node/target/debug/cardinal2"))
    if not client.is_file():
        return f"no window built at {client}"
    if not daemon.is_file():
        return f"no service at {daemon} (CARDINAL2_BIN)"
    if not shutil.which("Xvfb"):
        return "no Xvfb"
    if not shutil.which("dbus-run-session"):
        return "no dbus-run-session"
    if not tools.is_file():
        return f"no xdotool at {tools}"
    if not shutil.which("import"):
        return "no ImageMagick import"
    qr = ROOT / "target/debug/examples/read_qr"
    if "read_qr" in needs and not qr.is_file():
        return f"no {qr} (cargo build --example read_qr)"
    if "gst" in needs and not shutil.which("gst-launch-1.0"):
        return "no gst-launch-1.0"
    if "gi" in needs:
        r = subprocess.run(["/usr/bin/python3", "-c", "import gi"], capture_output=True)
        if r.returncode:
            return "no python3-gi for /usr/bin/python3"
    return None


def run(part, logs, release):
    name, areas, secs, needs = part
    why = missing(needs)
    began = time.monotonic()
    log = logs / f"{name}.log"
    if why:
        r = {"name": name, "secs": 0.0, "passed": 0, "failed": 0,
             "state": "FAIL" if release else "SKIP", "why": f"cannot run here: {why}"}
        log.write_text(r["why"] + "\n")
    else:
        print(f"=== {name} ({','.join(areas)}), at most {secs} s", flush=True)
        with open(log, "w") as out:
            p = subprocess.Popen([sys.executable, str(HERE / f"{name}.py")], cwd=ROOT,
                                 stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
                                 start_new_session=True, text=True, errors="replace")
            timer_hit = []

            def stop():
                timer_hit.append(True)
                try:
                    os.killpg(p.pid, signal.SIGTERM)
                    time.sleep(3)
                    os.killpg(p.pid, signal.SIGKILL)
                except ProcessLookupError:
                    pass

            timer = threading.Timer(secs, stop)
            timer.start()
            for line in p.stdout:
                out.write(line)
                out.flush()
                sys.stdout.write(f"  {line}")
                sys.stdout.flush()
            code = p.wait()
            timer.cancel()
            # Whatever the part left running in its process group (a service
            # started before it stopped, that it never came to stop) ends with it.
            try:
                os.killpg(p.pid, signal.SIGTERM)
            except ProcessLookupError:
                pass
        text = log.read_text(errors="replace")
        sums = SUMMARY.findall(text)
        if sums:
            passed, failed = int(sums[-1][0]), int(sums[-1][1])
        else:
            # Stopped before its summary: the checks it printed.
            passed = len(re.findall(r"^PASS\b", text, re.MULTILINE))
            failed = len(re.findall(r"^FAIL\b", text, re.MULTILINE))
        skips = SKIP.findall(text)
        cross = CROSS.findall(text)
        r = {"name": name, "secs": time.monotonic() - began, "passed": passed, "failed": failed,
             "cross": cross}
        if timer_hit:
            r["state"], r["why"] = "FAIL", f"timed out after {secs} s"
        elif code != 0:
            last = [l for l in text.splitlines() if l.strip()][-1:] or ["no output"]
            r["state"], r["why"] = "FAIL", f"exit {code}: {last[0][:120]}"
        elif not sums:
            r["state"], r["why"] = "FAIL", "no summary line"
        elif skips and release:
            r["state"], r["why"] = "FAIL", f"a release run does not skip: {skips[0]}"
        elif skips:
            r["state"], r["why"] = "SKIP", f"passed, but skipped: {skips[0]}"
        elif cross:
            r["state"], r["why"] = "ok", f"cross-version skipped: {'; '.join(cross)}"
        else:
            r["state"], r["why"] = "ok", ""
    print(f"TIME {name} {r['secs']:.0f}", flush=True)
    if r["state"] != "ok" or r["why"]:
        print(f"{r['state']} {name}: {r['why']}", flush=True)
    return r


def main():
    if "--list" in sys.argv[1:]:
        parts, _ = chosen()
        for name, areas, secs, needs in parts:
            print(f"{name:<18} {','.join(areas):<16} at most {secs:>3} s"
                  + (f"  needs {', '.join(needs)}" if needs else ""))
        return 0
    if sys.argv[1:]:
        raise SystemExit(__doc__.strip())
    parts, release = chosen()
    logs = Path(os.environ.get("DRIVE_LOGS") or ROOT / "target/drives" / time.strftime("%Y%m%d-%H%M%S"))
    logs.mkdir(parents=True, exist_ok=True)
    print(f"drives: {len(parts)} parts{' (release run)' if release else ''}, logs in {logs}", flush=True)
    began = time.monotonic()
    rs = [run(p, logs, release) for p in parts]
    print("\npart               s   checks   result")
    for r in rs:
        print(f"{r['name']:<16} {r['secs']:>5.0f}  {r['passed']:>4}/{r['failed']:<3}  {r['state']}"
              + (f"  {r['why']}" if r["why"] else ""))
    bad = [r for r in rs if r["state"] == "FAIL"]
    skipped = [r for r in rs if r["state"] == "SKIP"]
    cross = sum(len(r.get("cross", ())) for r in rs)
    print(f"\n{len(rs) - len(bad) - len(skipped)} parts passed, {len(bad)} failed, {len(skipped)} skipped; "
          f"{sum(r['passed'] for r in rs)} checks passed, {sum(r['failed'] for r in rs)} failed; "
          f"{cross} cross-version checks skipped, with nothing to run against; "
          f"{time.monotonic() - began:.0f} s")
    return 1 if bad or not rs else 0


if __name__ == "__main__":
    sys.exit(main())
