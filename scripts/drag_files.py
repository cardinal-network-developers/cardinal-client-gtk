#!/usr/bin/python3
"""A stand-in for a file manager: a small window, its title "Drag files",
whose one line is dragged as Files drags files, a list of them
(text/uri-list), offering copy and move. When the drag ends it writes to
`report` whether the drop took the files away (a move) or not.

    scripts/drag_files.py report path...

Needs python3-gi with GTK 4 (the system's python3).
"""
import sys

import gi

gi.require_version("Gtk", "4.0")
gi.require_version("Gdk", "4.0")
from gi.repository import Gdk, Gio, GLib, GObject, Gtk  # noqa: E402

report, paths = sys.argv[1], sys.argv[2:]


def started(app):
    win = Gtk.ApplicationWindow(application=app, title="Drag files")
    win.set_default_size(180, 70)
    line = Gtk.Label(label=f"{len(paths)} to drag")
    files = Gdk.FileList.new_from_list([Gio.File.new_for_path(p) for p in paths])
    value = GObject.Value(Gdk.FileList, files)
    drag = Gtk.DragSource(actions=Gdk.DragAction.COPY | Gdk.DragAction.MOVE)
    drag.set_content(Gdk.ContentProvider.new_for_value(value))

    said = []

    def ended(_src, _drag, took):
        if not said:
            with open(report, "w") as f:
                f.write("moved\n" if took else "copied\n")

    def cancelled(_src, _drag, why):
        said.append(why)
        with open(report, "w") as f:
            f.write(f"cancelled {int(why)}\n")
        return False

    drag.connect("drag-end", ended)
    drag.connect("drag-cancel", cancelled)
    line.add_controller(drag)
    win.set_child(line)
    win.present()


app = Gtk.Application(application_id=None, flags=Gio.ApplicationFlags.NON_UNIQUE)
app.connect("activate", started)
GLib.set_prgname("drag-files")
sys.exit(app.run([sys.argv[0]]))
