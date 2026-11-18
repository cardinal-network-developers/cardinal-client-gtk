# Cardinal for the Linux desktop

A window on the Cardinal service, in plain GTK 4. It speaks the service's JSON
interface over the local socket (`apps.md#the-local-interface` in the
specification) and links nothing else of Cardinal, so a client in any language
can do the same.

It uses GTK without libadwaita on purpose: colors, fonts and widgets come from
whatever theme the desktop provides, so it looks at home off GNOME too.

    cargo run

The service must be running, and must be new enough to answer `hello`. When
nothing answers, the window asks the `cardinal` command what data is there
(`cardinal store`), and says so where this
version cannot read what another version wrote: a socket says nothing of why
nothing listens on it. It also asks `cardinal status`, which says at once
whether a service holds the data and has not answered yet (it is starting),
or why the data cannot be locked. It asks only when the program would speak of the same
Cardinal as the window: with both `CARDINAL_SOCKET` and `CARDINAL_HOME` set,
or neither. `CARDINAL_BIN` names the `cardinal` command, for a test.

The "+" beside a message offers Take a photo, Photo or video, and File.
Take a photo uses this computer's camera through GStreamer, which every
Ubuntu desktop has: it finds the camera as GStreamer's device monitor lists
it (through PipeWire where the desktop runs it), shows what it sees, and
sends what is taken as a JPEG. It is offered only where a camera is found.
GStreamer, and poppler-glib, which draws the first page of a PDF small in
Files, are loaded when first wanted rather than linked, so the window runs
without them and offers less. Small pictures are made off the window's
thread and kept under `cardinal-gtk/thumbs` in the user's cache directory.

A conversation with someone and the folder shared with them are one space,
so each leads to the other: Shared files in the conversation's header, and
on the page of a call with them, opens the folder, found by who it is shared
with as the service lists it; Open conversation in the folder goes back. A
call stepped aside for this stays in a bar above the page, with Back to
call. A group's files are not in the one folder yet, so a group has neither.

The service says nothing when an always-on device is new, and shares it with
no group by itself. So the window notes the always-on devices it has seen,
under `cardinal-gtk` in the user's data directory, and asks once about one
that is new which groups to share it with. Opened for the first time, it
notes what is there and asks about none of it.

## Tests

    cargo test             # the words a person sees
    scripts/scene.py       # real daemons, screenshots in every theme
    scripts/drive.py       # real clicks and keys, judged by the daemon's state
    scripts/call.py        # a call between two windows, with a tone each way, then
                           # one through the window's own sound code and a fake microphone
    scripts/messages.py    # react, reply, edit, take back and send files, by real clicks
    scripts/files.py       # a shared folder, open, keep, add, share, rename, delete, pictures
    scripts/groups.py      # a group made, joined and talked in, an introduction, and what a
                           # group is told of an always-on device: asked first, kept, stopped,
                           # a new one offered to the groups, and asked about on refusing someone
    scripts/refused.py     # data another version wrote, or that cannot be read: said in words,
                           # and nothing changed; a service still starting, and data that
                           # cannot be locked
    scripts/copies.py      # a second device still copying, counted, then missing pieces, as
                           # Your devices says it (screenshots to read)
    scripts/said.py        # a stand-in service: changes that could not be saved, and a yes
                           # that waits for the always-on device; screenshots, nothing judged
    scripts/names.py       # set up with a person's name, the device named after the machine;
                           # your name changed under Your devices; a contact's name cleared
                           # to theirs; a picture from the conversation, and one from Files,
                           # used as theirs and shown in the list of people
    scripts/polish.py      # Files sorted, searched, dragged and moved; small pictures of
                           # pictures and PDFs; who added a file; renaming devices; a picture
                           # in a conversation; a photo taken (GStreamer's test source) and
                           # one picked; a conversation and its shared folder, both ways,
                           # also from a call; and no Take a photo where no camera can be found

The scripts run their own daemons in a temporary directory and never touch a
person's own Cardinal. `CARDINAL_BIN` picks the daemon binary, and
`CARDINAL_TMP` where the temporary directory is made (`/tmp` if not given; it
must be short, since a socket's path is). The ones that click need xdotool,
unpacked under `../.tools/root`, and Xvfb. `refused.py` reads the window's
words from the selection, which needs python3-gi with GTK 4.
`drive.py` reads the QR code off the screen as a camera would, with
`cargo build --example read_qr`. `CARDINAL_UI_CAMERA=test` stands
GStreamer's `videotestsrc` in for a camera. `polish.py` hides this
computer's cameras from one window, in a user namespace (`unshare`), to see
it offer no camera.
