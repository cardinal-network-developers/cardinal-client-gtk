#!/usr/bin/env python3
"""A photo chosen for a recipe, by real clicks, judged by what the others in
the space then have: the picture, the right way up, and nothing of where it
was taken, when, on what, or of the small picture a camera puts inside. One
that cannot be opened is refused in words, and is not there. The photos are
nobody's: node/crates/photo/tests/files. Pictures go to $OUT/photo-*.png.

TELLS=1 is for a window from before: it only prints what each one tells.
"""
import os
import time

import apps_scene as scene
from apps_scene import LIB, Scene, until
from people import share

PHOTOS = LIB.parent / "photo/tests/files"
TOLD = [b"home", b"GPS", b"Made-up", b"2026", b"THUMBNAIL", b"XMP", b"ftyp"]


def told(b):
    return [t.decode() for t in TOLD if t in b]


def look_at(path):
    """Its size and its first and last corner, as it is seen."""
    import gi
    gi.require_version("GdkPixbuf", "2.0")
    from gi.repository import GdkPixbuf
    p = GdkPixbuf.Pixbuf.new_from_file(str(path))
    p = p.apply_embedded_orientation() or p
    b, n, r = p.get_pixels(), p.get_n_channels(), p.get_rowstride()
    at = lambda x, y: tuple(b[y * r + x * n:y * r + x * n + 3])
    return (p.get_width(), p.get_height()), at(8, 8), at(8, p.get_height() - 9)


def main():
    before = os.environ.get("TELLS") == "1"
    with Scene("Ana", "Ben") as s:
        ana, ben = s.people
        there, space = share(ben, [ana], "recipes", {"name": "Ours", "nodes": [{"kind": "recipe", "name": "Soup"}]}, look="recipes-1")
        a = s.window(ana, "laptop")
        a.tap("Apps")
        until(lambda: a.has("Ours", "list item") or a.has("Soup", "button"), "the recipes")
        if a.has("Ours", "list item"):
            a.tap("Ours", "list item")
        a.tap("Soup", "button")

        def choose(path):
            a.tap("Change", "button")
            a.find("Name", "text")
            time.sleep(0.5)
            words = "Choose another…" if a.has("Choose another…", "button") else "Choose a picture…"
            a.tap(words, "button")
            a.find("Choose a picture", secs=20)
            time.sleep(1)
            # a window of its own, and nobody here to put it in front
            ids = scene.xdo("search", "--onlyvisible", "--pid", a.proc.pid).split()
            scene.xdo("windowfocus", "--sync", next(i for i in reversed(ids) if i != a.id))
            # its field for a path, as by hand
            scene.xdo("key", "slash")
            time.sleep(0.3)
            scene.xdo("key", "ctrl+a")
            scene.xdo("type", "--delay", 12, str(path))
            time.sleep(0.5)
            # and not what it would have it be
            scene.xdo("key", "shift+End", "Delete")
            time.sleep(0.3)
            scene.xdo("key", "Return")
            return words

        def photo():
            return there.things(space, "recipe")[0].get("photo")

        for name in ["photo.jpg", "photo.png", "photo.webp", "moves.gif", "photo.avif", "photo.heic"]:
            print("-", name, flush=True)
            was = photo()
            choose(PHOTOS / name)
            a.find(name, "button", secs=20)
            a.shot(f"photo-{name}")
            a.tap("Save", "button")
            a.no_sheet()
            until(lambda: photo() not in (None, was), "Ben has it")
            to = ben.home / f"got-{name}"
            there.ask({0: 10, 1: space, 2: photo(), 3: str(to)})
            b = to.read_bytes()
            print("    tells", told(b), look_at(to), len(b), "bytes, of", (PHOTOS / name).stat().st_size, flush=True)
            if before:
                continue
            assert not told(b) and told((PHOTOS / name).read_bytes())
            if name in ("photo.jpg", "photo.avif", "photo.heic"):
                size, top, foot = look_at(to)
                assert size == (96, 64) and top[0] > 200 and foot[2] > 200, "it lies on its side"
            if name in ("photo.avif", "photo.heic"):
                assert b.startswith(b"\xff\xd8\xff")

        print("- one that cannot be opened", flush=True)
        was = photo()
        bad = ana.home / "bad.jpg"
        bad.write_bytes(b"\xff\xd8\xff GPS home")
        words = choose(bad)
        if before:
            return
        a.find("That picture cannot be opened on this computer.")
        a.shot("photo-refused")
        a.find(words, "button")
        a.tap("Cancel", "button")
        time.sleep(1)
        assert photo() == was
        left = [f.name for f in ana.home.iterdir() if f.name.startswith("look-")]
        assert not left, left
    print("all of it")


if __name__ == "__main__":
    scene.own_bus()
    main()
