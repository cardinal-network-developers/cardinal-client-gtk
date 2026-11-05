# Cardinal for the Linux desktop

A window on the Cardinal service, in plain GTK 4. It speaks the service's JSON
interface over the local socket (`apps.md#the-local-interface` in the
specification) and links nothing else of Cardinal, so a client in any language
can do the same.

It uses GTK without libadwaita on purpose: colors, fonts and widgets come from
whatever theme the desktop provides, so it looks at home off GNOME too.

    cargo run

The service must be running, and must be new enough to answer `hello`.

## Tests

    cargo test             # the words a person sees
    scripts/scene.py       # real daemons, screenshots in every theme
    scripts/drive.py       # real clicks and keys, judged by the daemon's state
    scripts/call.py        # a call between two windows, with a tone each way, then
                           # one through the window's own sound code and a fake microphone
    scripts/messages.py    # react, reply, edit, take back and send files, by real clicks
    scripts/files.py       # a shared folder, open, keep, add, share, rename, delete, pictures

The scripts run their own daemons in a temporary directory and never touch a
person's own Cardinal. `CARDINAL_BIN` picks the daemon binary. The ones that
click need xdotool, unpacked under `../.tools/root`, and Xvfb.
`drive.py` reads the QR code off the screen as a camera would, with
`cargo build --example read_qr`.
