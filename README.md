# Cardinal Contact for the Linux desktop (the 2 line)

Cardinal Contact is the name a person sees: the window's title, About, the
welcome, notifications and the desktop entry. This is the window of the 2 line: it speaks to `cardinal2` (the post-quantum
line, from 0.2.0, interface 5) and to nothing else, and is installed beside
the 0.1.x window without either touching the other. Its program is
`cardinal2-gtk`, its application id `network.cardinal.Client2` (its desktop
entry, named "Cardinal Contact", and its autostart file are named by it), and its
own files are under `cardinal2-gtk` in the user's config, data and cache
directories. The 0.1.x window is `cardinal-gtk`, `network.cardinal.Client`
and `cardinal-gtk`, on the client's `main` branch. What the 2 line adds that
the window does not show yet is listed in
`night-builds/2026-12-16.1/survey-gtk.md` (pieces 3 to 8; piece 2, what a
window MUST tell, is below; so are pieces 7 and 8, suites and moved
conversations, and this device's small items).

A window on the Cardinal service, in GTK 4 and libadwaita. It speaks the service's
local interface (`apps.md#the-local-interface` in the specification): one
record in the base encoding to a message, over a Unix socket of type
`SOCK_SEQPACKET`, its fields numbered by the specification's tables. It links
only the base encoding of Cardinal (`cardinal-encoding`, from the node checked
out beside this one, `../node`), so a client in any language can do the same.

The window asks and reads typed records from the node's shared
`cardinal-interface` crate (`../node/crates/interface`), ids as bytes, for
the requests moved so far (TYPED.md says which, and how the rest follow);
the rest it still names by its own copy of the tables, `src/api/table.rs`,
holding ids, keys and hashes as hex, which go as bytes.
Bytes name an id and nothing else, so an id goes as bytes only as a reply
gave it, whole or in the short form the service hands out; what a person
typed goes as text. A reply that comes in pages is asked for page by page
until it is whole, but a conversation's messages: those come a hundred at a
time back from the newest, and a hundred more each time the person scrolls
to the top. An item too large for a message on its own (error 4, which says
which) is left out, and the rest is shown; how many were left out is said
in the window's log.
`cardinal2 api-trace --listen PATH`, with the window's `CARDINAL2_SOCKET` at
`PATH`, shows what the two say, by those names.

It uses libadwaita 1.5 (as in Ubuntu 24.04), GNOME's own widgets: plain GTK 4
looked at home nowhere, and libadwaita gives the split view that folds to one
pane on a narrow window, boxed lists, dialogs and toasts that people know.

    cargo run

The service must be running, of the 2 line: `hello` says interface 5, and a
version of 0.2.0 or later. To any other the window says only "Cardinal's
service on this computer speaks something this window doesn't.", and asks
it nothing more; it never tells the person to update (D132). It looks for
the service where `cardinal2` puts it: `CARDINAL2_SOCKET`, else
`$XDG_RUNTIME_DIR/cardinal2.sock`, else `~/.local/share/cardinal2/control.sock`.
When nothing answers, the window asks the `cardinal2` command what data is there
(`cardinal2 store`, which writes the one record `cardinald2 --store` does),
and says so where this
version cannot read what another version wrote: a socket says nothing of why
nothing listens on it. It also asks `cardinal status`, which says at once
whether a service holds the data and has not answered yet (it is starting),
or why the data cannot be locked. It asks only when the program would speak of the same
Cardinal as the window: with both `CARDINAL2_SOCKET` and `CARDINAL2_HOME` set,
or neither. `CARDINAL2_BIN` names the `cardinal2` command, for a test.

The "+" beside a message offers Take a photo, Photo or video, and File.
Take a photo uses this computer's camera through GStreamer, which every
Ubuntu desktop has: it finds the camera as GStreamer's device monitor lists
it (through PipeWire where the desktop runs it), shows what it sees, and
sends what is taken as a JPEG. It is offered only where a camera is found.
GStreamer, and poppler-glib, which draws the first page of a PDF small in
Files, are loaded when first wanted rather than linked, so the window runs
without them and offers less. Small pictures are made off the window's
thread and kept under `cardinal2-gtk/thumbs` in the user's cache directory.

What is opened for another program to show is a copy in that cache, for
reading only, so that the program offers to save what is changed somewhere
else. The copies go as the window starts, but for those made within the hour;
pictures shown in conversations, and small ones, once unused for thirty days;
and what came with a message, when it is deleted or taken down. A copy
somebody changed is never removed: the window's log says so (`src/copies.rs`).

A conversation with someone and the folder shared with them are one space,
so each leads to the other: Shared files in the conversation's header, and
on the page of a call with them, opens the folder, found by who it is shared
with as the service lists it; Open conversation in the folder goes back. A
call stepped aside for this stays in a bar above the page, with Back to
call. A group's files are not in the one folder yet, so a group has neither.

The service says nothing when an always-on device is new, and names it
unasked only in a relationship, never in a group, even one where everyone
else is the person's contact (D166, which replaced D75). So the window notes
the always-on devices it has seen, under `cardinal2-gtk` in the user's data
directory, and asks once about one that is new which groups to share it
with. Opened for the first time, it notes what is there and asks about none
of it. A group the person already shares it with comes ticked; unticked,
Share stops it there.

## The window's shape

Chats and the page beside it are an AdwNavigationSplitView, each with its
header bar; below 600 sp it folds to one pane, and it works down to 360 px
wide. A conversation's header has its face, name and presence (Online, Not
connected), and Call, Video and Details, which go into a menu at one
pane's width so that the name keeps its room. Details sits beside the
conversation, or over it below 900 sp: the person's picture and name with
Call, Video and Files; Name and picture; Keeping in touch; Connection, one
level down, for how they are reached; and Refuse, last (a group's
Leave group…, in red text, asks first). Preferences (Ctrl+,) is a dialog
of its own: General (Profile, with your name; Conversations; On
this computer; About Cardinal), Recovery, Storage, Helping others and
Network. In a call, Mute, Camera and End call are round buttons with
their words under them; they go over the picture, and fade, only while a
picture shows. Speaker is not offered: the window plays through the
system's default output, which GNOME's own sound menu chooses. The words are those of
`ui-review/design-language.md`, in `src/glossary.rs`, whose test fails on
the words never shown on everyday screens (hosts, envelopes, routers, …).
The conversation's text size (Ctrl+plus, minus and 0, Ctrl with the wheel,
or Preferences) is this device's, kept under `cardinal2-gtk` in the data
directory; Ctrl+? lists the shortcuts.

## Networks and settings

Where the service says to ask (`network`, `ask`), a dismissible row at the
top of Chats asks "Is this your network?", with No and "Yes, it's mine";
closed, it does not come back for that network. Left unanswered it is a
no, as the service takes it (D76). The answer is the service's to keep, for
all the person's devices. Preferences › Network says which network this is and whether it is the person's, with the same
question as a switch; asking routers on the person's networks, for all
their devices (`router`, `on`) and for this one (`this_device`); and "Let
others see when I've read their messages" (`read-markers`), on unless
turned off, shown only where the service can say.

Bluetooth (`carriers/ble.md`, D74) is optional, and last in Settings: two
switches, "Bluetooth: find people nearby with no network" and "Also while
Cardinal is closed", the second shown with the first on, set the service's
mode (`bluetooth`): `off`, `open` (on while Cardinal is open) or `always`.
The page asks the service each time it is shown, so that why the radio
cannot be used (`why_not`) is said under the switches in the service's
words, even while off: on Linux, for one, that BlueZ is to keep the
computer's address private (`Privacy = device` in
`/etc/bluetooth/main.conf`) and how. The words are the phone's too.
Where the radio is too old for the long (extended) advertisements
Cardinal needs (`too_old`), the page says so in plain words, "This
computer's Bluetooth is too old for Cardinal to find people nearby. Wi-Fi
and the internet still work.", and the switch stays off and cannot be
turned on.
"While Cardinal is open" means while this window is shown: its watch
connection says `"window": true` then, and watches again without it when
the window is hidden, and with it when shown (`service::Watching`).

Storage on this device (D85), after Bluetooth, says what this device holds
of each space (`space-usage`) as "Files X, history Y, log Z", and the
total. "Keep history for N days" sets how long old versions stay
(`keep-old`; the window suggests 30 where the service counts no days, a
default of this window's only), and Empty now drops the history of one
space, or of all (`history-empty`). The window reaches only its own
service, so it empties this device alone and says so: "Empty now on this
device".

How a person is reached, under their name, says "Connected nearby, on this
network" where the service says `nearby`. Where it says what they are told
of the person's always-on devices (a person's `reach`), About them ends with
whether to tell them, each one named to them with Take out, and the no
the person gave (D75); the service answers what became of it (`named`),
which the window says in words.

Under "How your devices reach them", About a person says plainly whether
they can be reached now, as `contact-status` says (D86): Reachable now (or
through an always-on device), Looking for them now, or when they were last
seen; and, where one of their devices is a neighbour of this one's, that it
keeps in touch with them so that news reaches both.

## Hosting a contact

A trusted contact can be hosted on the person's devices that can host, each
for what it can give (D87, `hosting`'s `devices`). About them ends with
Hosting: Host them…, which asks which of those devices host them (all, at
first), each with whether it is reachable from outside or only through its
own sessions, the services it gives (a mailbox, introductions, relay) and
what it sees; the envelopes that may wait and the megabytes relayed a day;
and says before offering that their trusted contacts will learn where these
devices are (`host-offer`). Once offered, the note says what the person
offered is told the devices see (the reply's `sees`). Only where no device
can give anything is the button greyed, with the service's `why_not` said
beneath it. An offer to the person waits above the list of people, and on
the host's page, with what the host's devices see, in the service's words
(`sees`), and Accept (`host-accept`) or Decline. Settings ends with Hosting:
whom the person hosts and who hosts them, on which devices, each device
serving with what it gives (`serving`), the quota, and what waits on this
device; Change… offers again with new numbers (adding devices, never
taking one away), and End, asked first, ends it either way (`host-end`).
The service gives the quota, not what was relayed, so the list says only
the quota.

Each hosting is also a card in the conversation with the other person,
where it came, and nowhere else: not above the chats, where the row's
preview says "Offers to keep your messages" and counts as unread. Only the
newest card of a relationship is live: "Daniel offers to keep your
messages while you're offline." with Accept, Decline and More info (a
dialog that says what it gives, the devices by name and what they see, in
plain words, with the service's own under Technical details); a pressed button shows a
spinner, and a failure is said beside the card. Every other card is one
centred line with its time: "✓ Daniel keeps your messages · 10:42", "You
declined Daniel's offer · Tue", "Daniel no longer keeps your messages · 12
Nov"; on the host's side "You offered to keep Grandma's messages ·
Waiting", then "Grandma accepted" or "Grandma declined". Where none
of the host's devices gives a mailbox, the card says it passes messages on
instead. An offer new here is told of as a message is. The service lists
only what stands, with no time and nothing of how one ended, so the window
keeps the cards it has seen, when it first saw each (a time the service
gives, `Hosting::at`, from 0.1.24, takes its place), under `cardinal2-gtk` in the
user's data directory: another
device of the person shows the same state, from the
relationship space, placed at the time it first saw it.

## Groups that move on

Nobody is taken out of a group in place: its owner moves it on, to one that
carries on without them, and everyone else's devices follow by themselves.
In About a group, the menu beside a member has Take out of the group…
(for its owner) and Change role… (reader, member or admin; an admin may
only give a higher one, and a lower one is the owner's and moves the group
on too). Each asks first, says what it does, and sends `group-remove` or
`group-role`; whatever the service says against it is shown as it says it.
A group open in the window is followed to its new id (`was`), with About
it as it was.

Under a group's name, quietly: who moved it on and what that changed
("Ana took Bo out of Choir", "Ana made you a reader in Choir"), from
`moved`, with OK (`group-moved-seen`), until the person has seen it or the
service drops it. The person's devices vouch for each other's moves by
themselves, but for a group handed on (D334): that the note asks about
(`to_confirm`), "Your phone handed Garden club to Bo. Was this you?",
naming the device (`device`). Yes, it was me is the person's word that it
stands (`group-confirm-move` with `moves`, the groups they left, and `to`,
where each went, exactly those shown; one that arrives after the note is
drawn is asked about again); No says that someone else may be using that
device, and leads to Your devices. Once that device is lost, "Your lost
phone handed Garden club to Bo. That was undone. Was it you?", with Yes, it
was me. A service that gives no `moved` and no `role` gets a
line that says only that it moved on (not to its owner). That it has
ended here, with the service's reason (`ended`), when the person was taken
out, and is then kept to read, with no field to write in and no call; a
group that moved on to something this version cannot check (D112) says
the service's sentence, "This app can't follow Garden club: it uses a
format this app doesn't read" (D132), that what was written stays to read,
and "This app can't follow it" in the list, not "Ended"; what this device wrote that what took the group's
place did not carry (`held_back`, D106): "2 things you wrote were not
carried into Garden club", with Send again (`group-post-again`), nothing
being sent again on its own; what was not carried and the person's role
no longer lets them send (`not_posted`); and each of the person's own changes that
did not take, one line each (`did_not_stand_changes`, or one line for
`did_not_stand` from an older service). A reader (`role` in `groups`) sees,
in place of the field, that they can read the group and not write in it.
Members taken out are listed beneath the others, apart from those who
left.

**Handing a group on, and starting it fresh** (D293-D295, D298). To its
owner, the menu beside each member still in it has Hand the group on…,
which asks first ("Bo is asked whether to take Barn on. If they say yes,
they own it and look after it, and you stay in it as an admin. Everyone in
Barn can see that you asked.") and sends `group-hand-on` with `ask`; About
the group then says "Bo hasn't taken it on yet." with Withdraw
(`asked_take_on`, `asked_take_on_ids`; `ask` false), and the menu says
Withdraw the ask. The member asked sees a card above the chats in
spaces.md's words, "Ana wants to hand Barn to you. You would look after
it. Take it on?", with Take it on and No thanks (`take_on`,
`group-take-on`); the others are offered the group handed on, as before.
About the group offers its owner Start fresh…, which says that what was
deleted is left behind before it sends `group-start-fresh`; the members it
moves are told so in the note of the move, "Ana started Barn fresh.
Messages and files that were deleted were left behind, and can't be
brought back here." (*group change* `fresh`, D305). Whom this person added
just as the group moved on, whom it no longer holds, is said beneath the
members, with Add *name* again, asked with the note on every add
(`not_added`, `not_added_ids`), and OK, which puts the note aside on this
device (`group-not-added-seen`, D305).

**A message the owner takes down** (D335). To the group's owner, the menu on
someone else's message has Remove for everyone, which says first who will
see what, and sends `delete-message`. Where it stood, in everyone's
window: "The group's owner removed a message from Ben", or "from you", and
"You removed a message from Ben" to an owner of a group that never moved on
(the service does not say who owned it then),
with Put back (`back`) for the owner. It is no message any more: not the
latest in the list, nor told of, and a reply to it says "Replying to a
message that was removed".

## Leaving a group, and coming back

Leave group… asks the service first what leaving would leave behind
(`group-leaving`, D89). An owner leaving others with nobody to look after
the group is asked "Who looks after Test Group?", with a tick for each of
the others; Leave stays greyed until one is ticked, and those ticked are
made its admins (`admins` in `group-leave`). Where this person's devices
have been passing messages between two members who name no host there
(`relayed_for`), the dialog says so by name, with "may", and offers Leave
anyway (`anyway`) and, where both are this person's contacts the group
introduces, Introduce them first (`introduce`), which leaves nothing.

Details names how this person reaches each member, from `reach` and
`through`: Contact, Through their host, Through Ana, or Can't reach. Where
nothing connects them with someone (`reach` `none`, or `reaches_you`
false), a quiet line above the field says so: "You can't reach Kids right
now: nobody in Test Group connects you." A group the person owned or looked
after and left is listed beneath the chats, under Groups you left, with
Rejoin (`rejoin` in `groups`, `group-rejoin`). Rejoining asks nothing: a
yes about the always-on device given before leaving stands (D280), and
the window says "Your always-on device is still shared with *group*",
with Change, which opens the group's Details.

## Guardians and recovery

Your devices adds a device by the code it shows; the person typing it
chooses there whether it joins as an admin ("It can manage your other
devices", `pair-type` `admin`). The new device, waiting, says the power it
will join at (`pair-status` `power`), and says it again once joined.
Where one device cannot find the other (another network, a VPN), both
sides have a closed "Advanced": where the code is shown, this device's
addresses (`pair-show` `addrs`), one to a line to copy, each the service
gives and in its order; or, where it gives none (D316: the device is on
no local network or VPN), that it is on none, that the other device may
still find it over Bluetooth, and that once it is on a network a new code
gives its address; where a code is typed (Your devices, and step 5's pair again), the
other device's address as `IP:PORT` (`pair-type` `at`), sent only when
typed. A refusal is shown as the service says it. The page with the code,
and the step that names the device before it, each have Back to the
start; leaving the code asks the service to stop it (`pair-stop`, D315),
and where the device is already being added the service's refusal is
said and the page stays (a service without `pair-stop` is left all the
same). A pairing that failed is said, its code and addresses no longer
shown, with "Show a new code" beside Back. Leaving it, by Back, "Show a
new code", closing the window or Quit, asks `pair-stop` too, which clears
the failure (D317), so that it does not come back when the window opens
again; a service from before D317 keeps it, and the window leaves the
page all the same (it does not take a failure up as it opens).
A window opened while a code is on show shows that code and its
addresses (`status` `pairing`) and follows it. Your devices also
says how many devices hold the person's files: a device that has not
answered lately is not heard from and not counted until it answers
(`unconfirmed`), and never said to be lost for being silent.

Guardians are in Preferences › Recovery. A person asks contacts they trust to be
guardians (`guardians-ask`); each accepts on their own device, under People
you guard (`guarding-accept`, by the id `guarding` gives, `asked_ids`,
D283). The page and the choosing dialog say who was asked and who accepted
(`asked`, `ready`), matched to each contact by id (`asked_ids`,
`ready_ids`, `ids`). The first guardians are chosen
with the 24 words; a later change asks none, and waits for the guardians in
office to confirm it: each change under way is shown as the service lists
it (`changes`), with "It is not me". So is a recovery of the person's.
One their guardians endorsed (`recoveries`' `pending`, D292, D298) is
shown on every device of theirs, above the chats, until it is in effect:
"A recovery of you is under way. If this isn't you, object.", who asked
and how far it got, and Object (`guardians-object`), and once they have,
that the guardians wait twice as long. So is a change of their guardians
that another of their devices made (*guardian change* `device`, D305), on
every device but that one: "Your phone asked to change your guardians. If
this isn't you, object.", the change as the guardians page says it, and
Object.

For the people they guard, a guardian gives a recovery invitation, as text
and a QR code (`guarding-invite`); refused (D316: this device is on no
local network or VPN, and has no host), the service's words are said whole
in the dialog instead. A recovery of someone shows the five
words its new device shows; Agree and, after the wait, Confirm first show
the service's warning (`caution`), word for word, and go on only with "I
understand" ticked and the five words typed as the person reads them.
"Never confirm this one" is for a recovery the person says is not theirs,
or a new device they lost; a second recovery is warned of in the service's
words; a change of their guardians is confirmed the same way, without words,
and one that names them says so (`named_in_change`, which the service lists
apart from `accepted`).
Someone whose guardians recovered them says so, quietly, under their name:
guardians they had chosen by a day this device saw (`recovered_seen`, said
in local time), after the guardians' wait (`recovered_delay`), or, where
those guardians were new to this device when the recovery came
(`recovered_new_guardians`), not quietly, a warning to check with them
another way. A service without `recovered_delay` is shown in its own words
(`recovered`).

A device, the person's own or a contact's, that speaks a Cardinal this one
cannot read is said plainly, in the service's sentence, as a warning: under
its name on Your devices (`unreadable` `says`), and under a contact's name
(`unreadable`). It clears by itself once they sync. A contact whose
identity moved to something this version cannot check is said so too, in
the service's words: "This app can't check Ben's identity: it uses a format
this app doesn't read" (D112, D132). One of the person's devices seen
running software that cannot sync with this one (`old_software`, D113)
says, under its name on Your devices, "Speaks something this app doesn't,
so the two sync nothing."; a 2 line service never meets that software
(D194), so it is not said there. Nothing the window says tells the person
to update (D132).

## Invitations and programs (from interface 4)

What the simplified specification brought (D102 to D113, interface 4 on
the 1 line) is always offered. Under Advanced, an invitation's address
may be typed (`invite` `address`); left empty, the always-on device is
named, else this device at its local network's or VPN's address, and on
neither the service refuses (D316). A refusal is said on the page, whole,
as a sentence, and opens Advanced where no address was typed.
Invite someone asks, optionally, who it is for: the name
goes with the invitation as `meant_for`, is never sent, and is what the
person's service calls whoever uses it; the window then says "Your
invitation for Bob is ready." When it is used by someone who calls
themselves otherwise, `watch` tells `new contact`, and the window says
"You meant this for Bob. They call themselves Thunder." An invitation
between two people who are each other's contacts already puts them back
in touch and makes nothing (D109): Use an invitation then says "Reached
Ana again." (`accept`'s `again`), and the inviter's window says the same
when `watch` tells `reached`. Each event names the contact by the start
of their identity, as `contacts` and `conversations` do, and its note has
Open, which opens the conversation with them. They are said only while
the window is shown: one no shown window was watching for is kept by the
service and told to the next watch with `window`, after the reply, and
the window says it then as it would have as it happened.

Under an invitation once it is made is from where it works (D348): "This
works while you are near each other, or on the same network." (`nearby`),
nothing where a device of the person's own can be reached. Where a
friend's always-on device could pass whoever uses it on (`could_pass_on`),
the page says so, and who sees its address, with Make it work from
anywhere, which makes the invitation again (`from_afar`) and then says
through whose device it works (`through`). It is asked for each invitation
and never remembered.

Where nobody at the other end is on (error 7), Use an invitation says so
and goes on trying, every 20 seconds for as long as the page is open, with
Stop; leaving the page or closing the window ends it too (`until_on`,
`model::Waiting`: once it has waited, five failures of another kind in a
row end it).

Groups are no longer public (D102), and nothing is
said of it: the service no longer sends `public`, nor an approval's
`family` (D105).

What programs ask of the person (`app-questions`, through the
application interface) waits as a card under the chats, in the service's
words, with which program asks: to start something of theirs, Allow or
Don't allow; to see or change one of the person's spaces of its kind,
the ones to pick from (`spaces`), one at most, and Allow only once one is
picked, which goes back as `space` (D105). The program waits for the
answer. What a program asks to share, copy, delete or leave has a window of
its own (`ui_asking.rs`; its words and what decides them in `asking.rs`):
the window stays until the service is done, and says why where it could
not, with the question still there.

- `share`: "Share it" or "Send a copy" (D368), then with whom, and for a
  share whether they can see it or see and change it, the program's
  suggestion first. A copy goes to one conversation or group; `send-copy`
  is the same with that choice alone.
- `leave` (D367): "Delete *name*?" where it is the person's alone, "Leave
  *name*?" where others keep it; where nobody who could look after it
  stays, who does; and what the service warns of (`relayed_for`), answered
  with Leave anyway. For how many days it can be brought back, whether it
  ended for the person, and who would have to add them again come from the
  service (*leaving*, D369), and are said in `asking.rs` and nowhere else.
  Preferences opens the same window, by a row that says Delete… where
  nobody else is in it and Leave… otherwise (`app-members`' `leaving`).

Recently deleted, under Preferences › Programs (D369; `deleted.rs`,
`ui_deleted.rs`), lists what the person deleted or left that this device
has not erased yet (`deleted-spaces`): the days left on this device, what
Bring back does (`space-bring-back`) or who can add them again, and Erase
now… (`space-erase`), whose window says what it does and does not reach
and asks for the 24 recovery words. They are typed hidden, go to the
service, and are kept nowhere. One left before there were deletions has
Clear away alone (`app-leave`).

Rename… above every Leave… or Delete… there gives an application's space the
person's own name for it, on all their devices (`app-rename`, D370); where
others are in it, the window says before it is given that they keep theirs
and that whoever it is shared with later gets this one. Spaces are told
apart by their ids: two may have one name. A question to share, to send a
copy or to leave is drawn afresh as the name changes.

The person's own picture (D371; `own_picture.rs`, `ui_own_picture.rs`) is
beside their name in Preferences › General: Choose a picture, Change and
Remove (`my-picture`), and beneath, who sees both. A window cuts a square of
the picture, which is dragged, sized and turned by pointer, touch or keys;
one a camera held on its side opens upright. It is made as large as looks
well in the 16 KB the service takes: 512 points a side where that needs no
quality below 55, and otherwise 448, 384 or 320, or 256 at what fits. Their
own picture stands for them wherever they are listed themselves. A contact's
Details say whose the picture is (`own_picture`): Their picture, with Use
this picture, which keeps it when they change theirs, or Your picture for
them, with Use theirs again. A picture is opened only where it says it is no
larger than a picture is, and one that cannot be is the initial.

A copy in a conversation is a card: what it is and holds, with Keep it, or
for one thing Add to *name*, or Keep it in… where there are several places
(`copy-keep`); once kept, In *name*, which opens it where the approved
program has one desktop entry. A program's space someone shared
with the person waits as a card, with Join (asking about the always-on
device where there is one) and No thanks (`app-decline`, D282), after
which it is listed no longer, offered again or not.

A program may ask to take someone out of a space it may change
(`unshare`) or to make them a reader or a writer (`set-role`, D321): the
card says it in the service's words, by the person's name for them
(`who`) and for the space (`space_name`), and, where it takes someone out
or lets them only see it, that the space is made again for the others,
with everything in it so far, since the base does that by succession. Its
yes says what it does ("Take Ben out", "Only let Ben see it", "Let Ben
change it"), and Don't allow is the no. A program may propose a message
for a conversation or group of the person's (`propose`, D318): the card's
Choose where… opens a window of its own, which first lists where it may
go, the conversations and groups the service gives (a group says so:
"Book club (group)"), then, after Next, what will be sent there: its text,
the files it attaches by name, and the card its node will be drawn as.
Send answers yes with the one picked (`space`), even where only one is
listed; Don't send is the no; closing the window leaves the question
waiting. The window keeps its width whatever it carries: a long link
wraps, and what is taller than it scrolls. Every question names the
program by the name it gave itself (`hello`), "Asked by Guests", never by
its file's path, which is under a closed Details ("Details of Guests" to a
screen reader, apart from a conversation's Details; G34).

A program may ask to hand a space it may change, which the person owns,
to a member and step out of it (`hand-on`, round 1220c): the card says it
in the service's words, with "Hand Boats to Ana" and Don't allow. The
member is asked above their chats, in spaces.md's words: "Ben wants to
hand Boats to you and step out of it. You would look after it. Take it
on?", with Take it on and No thanks (`app-take-on`; the owner is not told
of a no). Everyone else in it is offered the space in its place as the
service says it, "Ben handed Boats to Ana and stepped out of it.", in
place of who offered it (`app-offers`' `handed_on`), with Join.

Contacts from a shared space (D324): in a group's Details, a member who
is not a contact has Add as a contact (`space-invite`), which writes an
invitation for them alone in the group; until they answer the row says
so, with Withdraw. Asking whoever looks after the group to introduce them
(Ask to meet) is in the row's menu. The person invited is told once for
each inviter (`watch` event 8), above their chats: "“Bo” would like to be
a contact (as they call themselves), from Club.", by the name the inviter
gives themselves, with the other groups and spaces they share, and Accept
and No thanks. No thanks tells the inviter nothing. A newer invitation
from the same inviter tells nothing more: the window shows one notice for
each inviter while it is open, answering the newest. Invitations, in the
menu, lists those for the person, declined ones included, each with
Accept, and the person's own, each with Withdraw (`space-invitations`).
An application's space the person joined has Members, in Preferences ›
Programs, beside Revoke, Rename… and Leave…: a dialog of who is in it
(`app-members`, 236), by the names the person sees them by, with Add as a
contact and Withdraw beside those who are not contacts, as in a group.
Every request that names a member who is not a contact names them by the
start of their id, never by a name, which another may give too: Add as a
contact, and whom leaving an application's space makes its admins (the
ids its refusal gives, `choose_admins`). Where Accept meets an invitation
its inviter no longer takes (a newer one took its place: "they no longer
take that invitation…"), the notice goes with nothing said, and the
newer one is accepted as soon as `space-invitations` lists it, with no
second notice; if none is listed within 30 seconds, the service's words
are said, and a newer one that comes later is still accepted.

A note at the foot of the window (a toast) says all the service said, on
as many lines as it takes, no wider than about forty characters: what a
refusal says is often longer than libadwaita's own one line, which cut it
short ("this space needs a new key, and this device does not yet know one
of its members…", a short-lived refusal, is shown as it is).

A message with a link under it (`basics/links.md`) shows as a card: what
it is (field 1), what opens it on this computer, and Open, which hands
the URI (field 3) to that program, never on arrival. What opens it is
the desktop's default handler of the URI's scheme
(`x-scheme-handler/<scheme>`, which the application suite's programs
register, apps `docs/SUITE.md`; never this window, nor a `file:` or
`data:` link). Where nothing here handles it, the message shows as its
text, which says the same in plain words; field 4 (content handed over)
and field 5 (Get it) are not drawn yet. A letter (`basics/mail.md`)
shows its heading's subject over its text. Only a node the message's own
author made counts, the first of each kind. Since neither Basic is
published, so named by its hash, the window reads the kinds as the hash
of each draft's name, as the clipboard's is named: `cardinal basics
links, draft 1` and `cardinal basics mail, draft 1` (`src/programs.rs`;
`basic-nodes`, D297).

Preferences › Programs (`allowed.rs`, `ui_allowed.rs`) is a page for each
question, a step at a time, as Android shows what apps may have. The
first page only opens others:

- **Programs you allowed**: each program, on which device only where it is
  there twice, and what it has (`approvals`). Its page has a row for each
  application, with All, Some or None; that row's page is the one place to
  choose (`approval-set`, `approval-revoke`), also for what was refused.
  *Take everything back* is at the foot, and the file under Details. An
  approval of one space, from before D366, has Take back on the program's
  page.
- **Your things**: the spaces, by application, with how many. A thing's
  page has who is in it (`app-members`, with Add as a contact), a switch
  for each program that may see it, Rename… and Leave… or Delete…. What was
  joined and no program was given (`app-taken`) is among them: a thing
  whose programs are None.
- **Recently deleted**, with how many.

A change shows at once and is sent after those before it; what the service
then says is drawn, and a page whose subject is gone closes. A switch
turned off on a thing's page, for a program that has All, leaves it the
others as chosen, which the window says: new ones only if chosen.
`scripts/allowed.py` walks it all with much in it.

A request to introduce two people (`introductions`' `requests`) waits as
a card with Introduce them, the request's own yes (`introduction-accept`
of its id, D284), where the one it names is a contact, and No thanks. It
says, as the service does, that it was introduced and waits for the
other's answer (`introduced`), or that the other said no (`refused`,
D286), and is then not offered again.

Recovery is one guided sequence, step by step (clients.md), drawn from
`recover`, `status` and `contacts` (`src/steps.rs`): each page says which of
the seven steps it is, and the window lands on the step the service says
the recovery has got to, closed and opened again or not. On a new device,
"I lost my devices" offers "My guardians can help" and "I have my 24
words".

1. **Ask your guardians.** A guardian's invitation, or, for a guardian who
   is there, one made at once ("A guardian is here with me"): their
   window, taking it up under Add someone, asks whom it is for, of those
   they guard (`accept`, `for`).
2. **Read the words to each guardian.** The five words, and how far it has
   come, as `recover` says: guardians in touch, asked, agreed, confirmed, in
   effect, the account given back. Another guardian's invitation can be
   added, or one made here (`recover-invite`). Nothing is asked of when the
   devices were lost (D212).
3. **Wait**, once enough agreed: nothing needs doing, and about how long
   is left (`confirm_from_ms`, `now_ms`). In effect, Finish
   (`recover-finish`); with no account given back yet, it asks plainly
   before going on without it.
4. **Write down your new words.** The 24 words, then two of them asked
   back; right, the service is told (`recover-words-written`, D199) and
   forgets them. Until then a start asks `recover-finish` for them again.
5. **Pair your devices again.** The devices the account remembers
   (`pair_again`), each back as the service says (`back`, D270), or left
   off ("I no longer have it"); a code typed here pairs one. A removed
   device's own window offers "Pair it again" (`pair-again`, D268), on
   its own once it is told it was removed (D287), and then shows its code.
6. **Reach your people.** Every contact not reached yet (`unreached`), with
   the device that recorded them (`added_by`), and beside each Invite…,
   Ask someone… (a contact already reached, `group-connect` `via`), and
   Refuse.
7. **Review your spaces.** How many wait, and the review (piece 3's).

Steps 5 to 7 are tabs, each with what is left, Set this aside, and "Go to
your conversations", after which a line at the foot leads back. The
sequence ends once each is done or set aside. The sheet's way
(`restore-from-host`, the key sent as typed; the service reads and checks
it and says where it has a slip, D312) skips 1 to 4,
and step 5 there lists the person's other devices, still theirs, with I
still have it and Remove…. The steps set aside and the devices left off or
still had the service holds in the person's account (`recover-steps`,
D296), so that any device of theirs reads them back from `recover`; the
window notes in `recovery.json` in its config folder only the step looked
at last, being away, the names `pair_again` gave, and the end, and stands
in with its notes where a service holds nothing.

**With a contact's help** (D341, D343). The words' page has two ways: the
always-on device the sheet names, and "Get help from someone you know":
the code a contact shows, pasted or, where there is a camera, scanned
(`restore-with-help`). Every way it can go has its page
(`steps::Helped`): the account came back, and it goes on as by the sheet;
nobody who answered has it, and nothing was changed, with "One of them
still works", which goes to adding this device from it, "All of them are
gone", which asks once more, with the name people see (`all_gone`), and
"Try again later"; and with a new account, step 6 says that the list of
people did not come back, and lists the groups that did, each to join, with
who in it is no contact yet, to invite or to ask to meet, until it is set
aside. A contact who is not on is waited for, with Stop. The words and the
code leave the fields as the page is left, and are in no note or log.

The contact's side is under Details, Help *name* come back…: what is at
stake first, then the code (`help-back`) as text and QR, from where it
works, and that it ends as it is closed: by Done, the window closed, or
Quit (`cancel-invitation`).

After a loss, a card above the page lists what the lost devices did in the
person's groups that stands (`recover`): the group changes
(`kept_changes`, D334), "Your lost phone removed Cy from Garden club.",
with what Undo does in the service's words (`undo`) and Undo
(`recover-undo`, `to`) where the service can (`can_undo`; not for a group
handed on); and the people they added (`kept_members`, D338), "Your lost
phone added Cy to Allotment. Take them out, if this wasn't you.", with Take
them out, asked first, where the person owns the group (`mine`), and else
who to ask. OK (`recover-kept-seen`) names exactly those shown.

New recovery words whose key is gone (`recover`, `words_unreadable`) are
said above the chats in the service's words until I wrote them down
(`recover-words-written`); files that were being saved as the service
stopped (`status`, `recovered_files`) at the foot of the chats.

## Apps

Cardinal opens the space of any application itself (D372; `src/apps/`):
lists, chores and recipes by the looks that come with this, any other by the
look in the space, or by an arrangement made of its document. The work is the
node's `crates/opens`, which speaks the application interface over
`app-window` as a window that needs no approval, and `crates/look`, which says
where each box of a page goes; the Android window uses both. `boxes.rs` makes
widgets of the boxes near the part of the page that is seen, `hands.rs` is
what a hand or the keyboard does to them, `sheet.rs` the sheet of one thing
and `fields.rs` what each kind of field is asked for with (D382),
`pin.rs` an icon of a space's own (`cardinal-space:`, a desktop entry). The
look picked for a space on this computer is a file in
`~/.config/cardinal2-gtk/looks`, named by the start of its id; `from-lists`
beside them holds what the program for lists had, as it steps aside. A change
that waits to reach somebody is said under the space's name (`members`'
`waiting`).

A pattern is ticked row by row (D373): `work.rs` keeps the screen on, asks which
time round it is, and shows a page by itself, larger with the wheel or two fingers.
`bring.rs` brings pages in with an AI's answer. It keeps what was brought so far in
files (`opens::Desk`), so the window can be closed on the way. The pages of a PDF
are drawn by `pdftoppm` (poppler-utils), and without that photos can still be used.

## As a messaging app

Closing the window hides it; the program keeps running and watching, and
Quit, in the menu at the end of the title bar or Ctrl+Q, ends it (the
service goes on either way). Started again, from the desktop or the
command line, the program already running shows its window. Open at login,
in the same menu and off until chosen, writes
`~/.config/autostart/network.cardinal.Client2.desktop`, which starts it with
`--background`: watching, with no window. The desktop names an
application's notifications only by a desktop entry of its id, so where
there is none the program writes one to `~/.local/share/applications`,
pointing at itself.

That entry also says that the window opens `cardinal:` links
(`x-scheme-handler/cardinal`), and the program then runs
`update-desktop-database`, without which the desktop would not know. A link
opened brings the window to New chat with the invitation in the field of Use
an invitation, and connects nobody until Connect; so does Open on one sent
in a conversation, whatever else opens such links here. An entry the program
wrote before it opened links is brought up to date when the window starts:
the lines the person changed stay, and one whose command they changed, or
that they took the `MimeType` line out of, is left alone. Where another
program says that it opens these links, this one does not, and it never
writes itself into `mimeapps.list`. The entry of Cardinal 0.1, whose links
look the same, is not touched; that a link is from 0.1 is learnt by
connecting, so the service says so only while that device is on.

Share from Files, in the same menu and off until chosen, puts a script in
`~/.local/share/nautilus/scripts`, so that Files offers "Share with
Cardinal Contact…" under Scripts (one put there as "Share with Cardinal 2…"
is renamed when the window starts) in its right-click menu. It hands the chosen files
to the window (`cardinal2-gtk -- FILE…`), which asks who to share them with:
with a message they are sent in it, which also puts them in the folder
shared with that person; without one, files from elsewhere are copied into
that folder and files already in the Cardinal folder shared from there, and
the conversation shows nothing.

New messages and calls are told of through the desktop's notifications
(`GNotification`: GNOME's own, a portal's, or any freedesktop notification
server), by the Android app's rules. Each conversation has one
notification, which a new message replaces: who wrote it ("Sam in Walk" in
a group), the newest message, or "Sent a picture" or a file's name, and how
many are new. Clicked, it opens the conversation; it offers Mark as read
and Open. It goes when the conversation has nothing unread, whichever of
the person's devices read it. Nothing is told of the person's own
messages, of the conversation open in the window while the window is in
front, or of a message told of before: those told of are kept in
`cardinal2-gtk/notices.json` in the user's config directory, so a restart
tells nothing again. Started for the first time, and after setup, it notes
what is there and tells of none of it, nor of anything written before then
that comes in later. A call ringing is an urgent notification, "Sam is
calling", with Answer and Decline (a ring with video says so), taken
away when it stops ringing; one
that rang here and was neither answered nor declined here is told of as
missed, with Call back. GNOME plays no sound of its own for an
application's notification, so where `canberra-gtk-play` is installed the
sound theme's `message-new-instant` plays for a message, and
`phone-incoming-call` while a call rings, and `phone-outgoing-calling` while
one this person made rings; without it, there is no sound.

Seeing someone's video is the person's choice, each call, and nobody is
asked until a camera is on (`basics/video.md#cameras`). The window tells
the service whether its camera is on, when the call opens and as it
changes, and the service says whose are on in `call`. Answer takes a call
with voice alone. When another's camera comes on, a quiet line asks, "Sam
is sharing video. Show?"; nothing is asked at the start of a call with the
cameras off. Show is between two a new answer taking video, and Hide video
one taking voice alone again, said only when the person clicks, since
older software ends a call on an answer it did not expect. In a group every
sender is asked for nothing until then, and one Show covers everyone on
the call. With the person's own camera on nothing is asked and others'
video shows (between two the service takes it itself), until they say Hide
video; a camera going off takes its picture with it, and asks nothing. A
service from before cameras says nothing of them: then the line asks from
the start, "Video from Sam is hidden." (in a group, "Video from others is
hidden."), with Show video, as before. A call started with Video call
turns the camera on; the person's own camera stays off on answering until
they turn it on. Between two the
camera is encoded and sent only while the other side takes video (`call`'s
`they_take`), and always whole, whatever shape the other shows it in
(in a group too): the window that shows it cuts it to fill its view, and
shows all of it when clicked, which a picture cut before it was sent could
not do. Viewports are still said and heard, for the self-view. While there
is video, the call's buttons are one compact row over the bottom of the
picture, with who the call is with, how long it has gone, and Shared
files in it, so that nothing is stacked below the picture; slimmer in a
picture taller than wide, it fades after four seconds with nothing moving
and comes back when the pointer moves; a face's name it would cover sits
above it. The row, and the names on faces, are light words on a dark
backdrop, readable over a black, a white or a busy picture in either
theme; Leave call keeps its red.

A call with more than two people is a call in a group (D92 to D94).
New group call (in New
chat) picks two or more contacts and calls the group made for a call
that holds just them and the person, or makes one, named by the names
they suggest for themselves, the person's first, never by what the
person calls them. Such a group is shown everywhere by its other people
as the person names them ("Bo, Cy", "Bo, Cy and 2 others"), and listed
under Calls below the chats, not among them: the most recent call on this
device first, each with how it ended, Call and Remove from calls (the
leaving any group has, saying that its messages and files go with it);
one offered with Join and No thanks, "Missed group call from Ana" where
its call was missed. Nothing leaves one by itself. A group ring says it
is a group call, who is calling where the service says, who else is in
it, who looks after it, and that answering adds the person to it, asking
there about the always-on device where the service says to, with Answer
and share it and Answer without sharing it. Add people, on the page of a
call between two: one sheet says what happens, then the call ends and
everyone is rung in the call group. On a group call one button, Who is
in it ("Who" in the compact row over video), opens over the call, with
or without video, who is in the group: each with their role mark, On the
call, or Ring for a contact who is not, which rings them alone; and Add
people, for its owner and admins (others see it greyed and are told who
can), where whoever is added is told they can read what it holds, then
added and rung alone. Nothing of it is laid out under the call.
Details of a call group has Keep this group, for its owner and admins;
every group's members show Owner, Admin or Reader, with Make admin.

## What a window MUST tell

What the service says a window MUST tell its person is shown as it comes,
in clients.md's words where it gives them, and otherwise in the service's
or plain words of the same voice:

- **Above the chats, as cards until they no longer hold:** that what the
  person writes and offers waits while their own identity is contested or
  frozen (`status` `writes_wait`, in the service's words); a space they own
  with someone in it who can no longer be trusted (`succeed_without`); a
  space this device cannot read what is new in, with since when
  (`locked_out`, `locked_out_since`, D144), with Let everyone in again
  (`refresh`, on the person's word only, D145); every member who says they
  cannot read a space (`locked-out`, asked at most every 20 seconds), to
  readers too, with who last changed who can read it, and the yes only
  where `may_rotate` says, why not where not; "1 person you refused is in
  Choir" (`refused_added`, D179) until OK (`group-refused-seen`); a group
  handed on, in the service's words, with Stay in it and No thanks; and what
  `watch` told of an invitation refused (event 5, in the service's words),
  a key refused (event 6) and two moves at once (event 7, D219), each until
  OK. Event 4, a contact renamed by their folder, is said in passing:
  "Saved as Robert.", with Open.
- **People:** in the list, Can no longer be trusted (frozen) or Contested,
  from `contacts`, asked only while a conversation says `untrusted`; in the
  conversation, the service's words; and "Ana's identity says the device
  you met was removed. Meet Ana again to talk." (`met_device_removed`,
  D199). Beside a member's name in Details, the service's words.
- **Groups:** a member who can no longer be trusted, in clients.md's words,
  with Take them out (by their id, asked first) for the owner, and, where
  they own it, that nobody can take them out and any of them can start
  again; whom they added; how many people the person refused are in it;
  a group moved here by an owner who can no longer be trusted; and what it
  held before the person came, put there by someone on a state their
  devices could not check (`carried_by`), with "Put here by Hal; your
  devices could not check it" on each message and file it carried.
- **This device,** on Your devices: how its secrets are kept, and whether
  the disk they are on is encrypted, a warning where it is not or is not
  known to be (`secrets`, D147).

"Can no longer be trusted" is clients.md's phrase, so the glossary's check
lets it stand though "trusted" is a word never said on everyday screens.
The check is a note, never a failing test (D275).

## Suites and moved conversations

Details says which space suite a conversation or group uses (`suite`,
D206), "Suite 1" or "Suite 2", with what it holds against, beneath
Connection for a person and above Leave group for a group. Where the
service says a move is possible (`move_to` of a contact or a group, D290:
a suite this software has that replaces it, which every member's devices
list a key for, and of a group only for its owner), it offers Move to a
stronger suite…, asks first, and sends `contact-move` or `group-move`
only on the person's Move. A conversation that moved
draws a divider where each part ends (`messages`' `parts`, D225): what
changed ("Moved from suite 1 to suite 2", and what that holds against)
and, from the earlier part's `cut`, that nothing reaching it afterwards is
shown; above the first message of the later part, or after the last while
it has none. Events 6 and 7 are told as cards until seen.

On this computer, in Preferences, says whether this device starts before
anyone signs in (`starts-at-boot`), which the person turns on where the
computer starts Cardinal at boot, with how its secrets are then kept, as
the reply says. On Linux it also keeps the service going when the person logs
out. A computer set to stay on whose service would stop (`status`'
`stops_at_logout`, D376) says so there and above the chats, with Keep it
running, which asks first where the secrets would move into files. Storage
names the person's own spaces by their kind
(Your account, Your journal, Your files), as `space-usage` gives each
`kind` (D291), the journal with what it notes and Start afresh
(`journal-replace`). Whether the network is metered, from GNetworkMonitor,
is said (`conditions` with `metered` alone, D291) on the watch connection
before its `watch`, so that it stands while the window is open and lapses
as it closes; power is left to the service, which reads Linux's power
supplies itself. `CARDINAL_UI_METERED` (1, 0, or `none` to say nothing)
stands in for tests; the drives that say a device's conditions themselves
hold a connection open for them (`scene.Person.ask`) and set it to `none`,
since a window's word replaces theirs.

## After a loss: the review

clients.md's step 7, and what comes with removing a lost device:

- **The count** of spaces waiting for the person's review stands at the
  foot, under Your devices, on every device, until none wait
  (`reviews_waiting`, D243): "2 of your spaces wait for your review." It
  opens **Review your spaces**: each space `review` lists, with the latest
  of what the removed devices wrote there, “This wasn't me” under each,
  See them in the conversation (D281), and Keep all, which reads Keep the
  rest once any is marked, there or in the conversation, and sends
  `review-keep` with those marked (`not_me`). Nothing is written until the
  person presses it. The journal is one line, with the people and past
  names only the old devices noted, marked (`contacts` with `seen`,
  `old_devices`, D258); a space not here yet is reviewed when it arrives.
- **Keep everything** stands above the spaces where more than one waits
  here: asked once more, it keeps each as its own button would, leaving out
  what is marked; one that fails holds up no other, and the page says which
  is left, and why (D374). What is marked stays marked when the page is
  drawn again.
- **Marks in place:** a message `unconfirmed` or `not_theirs` says so in
  its bubble, in spaces.md's words, never hidden (D212, D230); each of the
  person's own awaiting review offers “Not me, from this one on” there (D281).
- **Removing a device:** Remove… beside each other device on Your devices,
  as no longer used or as lost or stolen, and then "Could somebody else have
  used it?", each answer with what follows under it (D374). None is chosen,
  and closing removes nothing; only "Yes, or I'm not sure" is sent as
  `lost`. While a removal takes long, the window says that it goes on.
  Where the service needs the recovery words (error 5) the window asks for
  them; what the removed device added that stays (`keys_added`, `members_added`), and what of its work a
  successor carried, which stays there, "What Phone wrote in Barn before
  the group moved on stays there: 1 message.", are said in the dialog that
  asks first, from the service's preview (`remove-device` `preview`, D305),
  and again after, with Delete its messages (`carried`, `delete-message`,
  D295). A preview refused as the removal would be is said instead; one
  that needs the words first leaves the dialog without it.
- **The way to the conversation:** a relationship's space leads to the
  contact the service names (`who`, D300), never by name alone.
- **Whom you guard:** after a "No", said by the window with what was removed;
  otherwise after a lost device's removal, on the removing device
  only, the service's words, first under People you guard and as a card
  above the chats until OK (`lost_held_words`, D247, D259).
- **What waits:** a group change of a lost device that no other vouched for
  (D334): "Your lost Phone removed Cy from Garden club, and the group waits
  for you to say so.", in the group with Review (`did_not_stand_changes`,
  `waits`), and first in its space of the review, with Keep and Not me
  (`changes`, sent by `id` in `not_me`). After Not me: "That was undone."
  (D252, D260). The dialog that removes a device says what it changed, and
  what becomes of that if somebody might have used it, and again after (`kept_changes`,
  `waiting_changes`, `kept_members`).

## Tests

    cargo test             # the words a person sees
    scripts/scene.py       # real daemons, screenshots in every theme
    scripts/drive.py       # real clicks and keys, judged by the daemon's state; a new device
                           # added from its welcome page, joining as an admin and saying so
    scripts/apps.py        # Join, and a recipe on the screen, timed; apps_rest.py the rest of Apps;
                           # apps_pictures.py wide and narrow, light and dark, with large words
    scripts/apps_kinds.py  # each application once with its spaces below it, a new one of each, also
                           # of what a friend made; Back to where a space was opened from
    scripts/apps_photo.py  # a photo chosen for a recipe says nothing to the others of where and
                           # when it was taken, stands the right way up, and one that cannot
                           # be opened is refused in words
    scripts/apps_days.py   # every kind of field on the sheet: days, times, choices, switches and
                           # files; and links and files opened, only when tapped
    scripts/apps_patterns.py  # a pattern ticked by clicks, and a PDF brought in with an AI's
                           # answer; LOOK_PHOTOS has the pages of the patterns
    scripts/call.py        # a call between two windows, with a tone each way, then
                           # one through the window's own sound code and a fake microphone
    scripts/video.py       # a video call: nobody asked until a camera is on, none while one's
                           # own is on; no video bytes reach a side, by its service's count,
                           # until Show, nor after Hide; a camera off hides; viewports, the
                           # compact row fading and back, its words light on a dark backdrop
                           # over a busy, a black and a white picture, in both themes; a sender of
                           # 208 by 360 (CARDINAL_UI_SEND_SIZE) whose ball stays round in
                           # wide and tall windows, filling and whole; OLD_CLIENTS for before
    scripts/group_video.py # a group video call of four: nothing asked before a camera is on,
                           # nor sent before Show or one's own camera; a camera off hides its
                           # face's picture; faces laid out by who speaks, a ball round in its face,
                           # names clear of the compact row, Who is in it in it, its list over the faces
    scripts/call_groups.py # New group call; a ring that joins, with the always-on question;
                           # Calls and its order; Keep this group; Make admin; Remove from calls
    scripts/call_add.py    # Add people on a call between two; Who is in it on a group call, its
                           # Add people and Ring, without video and over it
    scripts/messages.py    # react, reply, edit, take back and send files, by real clicks
    scripts/files.py       # a shared folder, open, keep, add, share, rename, delete, pictures
    scripts/share_from_files.py  # Files' right-click Share with Cardinal…, with and without a message
    scripts/groups.py      # a group made, joined and talked in, an introduction, and what a
                           # group is told of an always-on device: asked first, kept, stopped,
                           # a new one offered to the groups, named in none of them unasked
                           # (D166), and asked about on refusing someone; someone refused
                           # added to a group told of, naming nobody, until OK (D179)
    scripts/succession.py  # the owner takes someone out by clicks: the others follow and keep
                           # talking, the one taken out sees it ended; a role lowered the same way;
                           # the owner's second device says which moved it, and asks nothing (D334)
    scripts/taken_down.py  # Bo's message in Choir removed by Ana, its owner, asked first: the
                           # line where it stood in each window, nothing of what it said, only
                           # hers with Put back; put back, for everyone (D335)
    scripts/handing.py     # Barn started fresh from About the group (deleted things left
                           # behind); the phone removed, what the fresh start carried of it
                           # said before and after and deleted; Bo told it was a fresh
                           # start; Bo asked to take Barn on, Withdraw, asked again, and
                           # his Take it on hands it to him (D293-D295, D305); Ana, the old
                           # owner, offered it as everyone is, stays in it as an admin (D311)
    scripts/refused.py     # data another version wrote, or that cannot be read: said in words,
                           # and nothing changed; a service still starting, and data that
                           # cannot be locked
    scripts/copies.py      # a second device still copying, counted, then missing pieces, as
                           # Your devices says it (screenshots to read); and how its secrets
                           # are kept, with whether their disk is encrypted (D147)
    scripts/storage.py     # Ana's three files, one copy; three wanted, then Cardinal's choice;
                           # Ben asked in her words, his offer (keeps, sees, a size with no unit
                           # refused), her yes on the card, how much is there, a new file, more
                           # room with no new yes, Stop from each side, Delete it now, and No
                           # thanks (D329-D333); then Ana's laptop is lost, and Ben, who keeps
                           # her things, shows the code that brings her and her files back (D341)
    scripts/full.py        # Ana's full Laptop with the only copy of two films: the Desktop off,
                           # then on without room, then with room, which Look again finds; no
                           # button removes them anyway (D353)
    scripts/said.py        # a stand-in service: changes that could not be saved, and a yes
                           # that waits for the always-on device; someone nearby, with an
                           # always-on device named to them; settings with read markers off;
                           # and of what interface 4 brought: a group this app can't follow,
                           # an identity it can't check, a device on other software, a space
                           # to pick, Programs with an old approval; screenshots, and what
                           # watch tells said; a service of interface 4, and one of 5 before
                           # 0.2.0, said to speak something this window doesn't; files being
                           # saved as the service stopped, and recovery words it cannot read
    scripts/trust.py       # a stand-in service: what a window MUST tell that no request
                           # brings a real service to: writes that wait, spaces this device
                           # cannot read and members who cannot (refresh on Let everyone in
                           # again), someone refused added (group-refused-seen), a group
                           # handed on (Stay in it), people contested or frozen in the list,
                           # a conversation, a group (Take them out asks group-remove by id)
                           # and Details, a group moved by someone frozen, a message carried,
                           # a disk not encrypted, and watch's events 4 to 7
    scripts/settings.py    # "Is this your network?" answered No and Yes; Settings from the
                           # menu: the network marked and unmarked, routers off and on for all
                           # devices and this one, read markers off (not seen as read) and on;
                           # Bluetooth's two switches set the mode, why it cannot be used read
                           # off the page; run only where the service has no radio to use; a
                           # simulated radio too old, said plainly, its switch staying off;
                           # storage: each space's Files, history, log as the service counts
                           # them, and Empty now on this device emptying the history
    scripts/stays.py       # a computer set to stay on (D376), with a stand-in for loginctl:
                           # nothing said of a laptop; a host that would stop at logout, said
                           # above the chats and in Settings; its button, asking first, refused
                           # and allowed; the switch off again, and lingering that was on before
    scripts/simplified.py  # interface 4: an invitation meant for Bob, used by Thunder, both
                           # said; reached again both ways, nothing made; the calendar asks
                           # to see one of two (picked, the other then its with no question,
                           # D320), is told no, starts one (Allow) and shares it (Ben ticked,
                           # see and change); Programs by space, Revoke; the cross-version checks:
                           # with CARDINAL_OLD_BIN, an earlier 2 line release, a device of the
                           # person's on it that goes on syncing, nothing said of it; with
                           # software from before D113 (CARDINAL_PRE_D113_BIN) a device on it,
                           # said not to sync, from a pairing on and after a restart; with
                           # Cardinal 0.1 (CARDINAL_0_1_BIN, 0.1.31 or earlier) a code it shows,
                           # typed in Your devices, told in the service's words (D313). The 2
                           # line has no earlier release yet and never meets 1 line software
                           # (D194): without them each says CROSS-VERSION SKIPPED
    scripts/links.py       # cardinal: links opened as the desktop opens them (`gio open`), in a
                           # home of the drive's own: running, closed, not running, no owner
                           # yet, sent in a conversation, and from Cardinal 0.1
                           # (CARDINAL_0_1_BIN, or CROSS-VERSION SKIPPED); and the desktop
                           # entry: written, brought up to date, or left alone
    scripts/programs.py    # what programs ask and send (D318, D320, D321), by a program of
                           # the drive's own (scripts/program.py): Ben made a reader, said
                           # plainly, and taken out (Don't allow first); a message proposed,
                           # the picker first (Don't send writes nothing), then what goes,
                           # Back, Send; the link's card in the conversation, Open handing the
                           # URI to a desktop entry of the drive's own; a link nothing here
                           # opens as its text; a letter's subject; Picnic joined in the
                           # window, listed beside the approvals, revoked, and left
    scripts/pairing.py     # pairing by address, two windows: the new device's addresses
                           # under a closed Advanced, one to a line; Ana's service, not
                           # looking on the local network, refuses the code with no address
                           # and the window says so as said; typed again with the shown
                           # address under Advanced, the device joins; shots closed and open
    scripts/pair_stop.py   # a way out of pairing (D315): Back from naming the device; Back
                           # from the code stops it (pair-stop: idle, the old code typed at
                           # its address finds nothing); the window opened again shows the
                           # code on show and its addresses, follows it to a failure (typed
                           # wrong too often) and offers "Show a new code", which pairs
    scripts/pair_addrs.py  # the addresses a device offers (D316), services on 0.0.0.0 told
                           # their interfaces: a local network's then a VPN's shown under
                           # Advanced, never loopback or a carrier's; none, said found
                           # without one; an invitation refused for no address, said on
                           # the page whole, Advanced opened, then made with the address
                           # typed, and used; three shots
    scripts/far.py         # an invitation for someone far away (D348), Ana and Bo each behind a
                           # router that lets nobody in (scripts/nat.py): what Daniel's device,
                           # which hosts Ana, could do, Make it work from anywhere, not
                           # remembered; Ana's device off, Bo's waits, Stop, leaving the page,
                           # then connected as hers comes on; and an invitation for nearby alone
    scripts/names.py       # set up with a person's name, the device named after the machine;
                           # your name changed in Preferences' Profile; a contact's name cleared
                           # to theirs; a picture from the conversation, and one from Files,
                           # used as theirs and shown in the list of people; then whose each
                           # name is (D141): Your name for them kept and Bo told nothing, the
                           # list's lead, check mark and Calls themselves, Introduce as, the
                           # names sheet, Same name as in the list and in brackets on a group
                           # message that leads with Introduce as, and People you have seen
    scripts/notify.py      # closed, it keeps running; Sam's messages told of, replaced, marked
                           # read from the notification, withdrawn when read elsewhere, none
                           # for the conversation in front; started again it shows itself;
                           # Open at login; a ring with Answer and Decline, and a missed call
    scripts/polish.py      # Files sorted, searched, dragged and moved; files dropped from
                           # outside (scripts/drag_files.py stands in for Files), copied in,
                           # a folder left out; small pictures of
                           # pictures and PDFs; who added a file; renaming devices; a picture
                           # in a conversation; a photo taken (GStreamer's test source) and
                           # one picked; a conversation and its shared folder, both ways,
                           # also from a call; and no Take a photo where no camera can be found
    scripts/guardians.py   # asking, accepting, choosing guardians with the words, and changing
                           # them: the change waits, her phone alerts her that her laptop asked,
                           # with Object (D305), a guardian confirms it after the warning;
                           # the guardian left out is told he is no longer needed
    scripts/guarding.py    # a guardian's invitation read from its QR code; a recovery lost and
                           # started over: It is not me, Never, the warning, wrong words refused,
                           # agree and confirm after the wait; no account given back
                           # (CARDINAL2_TEST_GIVE_NO_ACCOUNT), so Finish asks first
    scripts/hosting.py     # Daniel hosts Grandma: her Host Daniel… greyed with why_not, his
                           # offer with the device picker and a quota, the sees sentence in
                           # her window and Accept, his Hosting list in Settings, a new quota;
                           # End from her page and from his list, and Decline
    scripts/host_card.py   # the offer as a card in the conversation, between the messages
                           # around it: Accept, Decline, More info, a notification; her
                           # second device sees it accepted; ended, offered again, declined
    scripts/recovering.py  # a whole recovery, step by step, from the welcome page through two
                           # guardians who are strangers, with no host: an invitation for the
                           # one there, who says whom it is for; Finish, asking nothing of when
                           # the devices were lost (D212); the new words proved; her laptop,
                           # started again, pairs again (D268); Dee reached by an invitation,
                           # Eve refused, Bo asked to put her back in touch with Fay; the
                           # review; closed and opened again at steps 2, 4 and 6, the same
                           # step; Bo's window says the device he met Ana through was removed
    scripts/helping.py     # both of Grandma's devices gone, nothing stored: Ben's Help Grandma
                           # come back…, ended as it is closed; her new device, a slip in the
                           # words, nobody with her account, Try again later, All of them are
                           # gone, Start again; the groups joined, Cy asked to meet; the review;
                           # her words in nothing her device wrote (D341)
    scripts/restoring.py   # back with the recovery sheet: the words, and the always-on device's
                           # address and key typed as copied (first with a slip, refused in the
                           # service's words); on at step 5, the nuc still had,
                           # the lost laptop removed with her words; the review; then done
    scripts/places.py      # Details scrolled down, Connection and back: where it was; someone
                           # else's Details at its top; the list of chats where it was
    scripts/moving.py      # Details says Suite 1 and offers the move, asks first; Move moves
                           # Bo's conversation and Shore to suite 2, both services; the divider
                           # after the last message, then between the parts; Dock, Bo's, no move
    scripts/could_somebody.py  # a phone nobody else could have used: cut off while it is on,
                           # nothing to review, what comes later asked about; a tablet somebody
                           # might have used, and Keep everything, with one refused (D374)
    scripts/kept.py        # what a lost phone did in three groups: said before it is removed and
                           # after; Undo, Take them out and OK above the chats; Barn handed on,
                           # asked about before and after the loss, and given to Bo on her word
    scripts/review.py      # a lost phone removed from Your devices; the count, whom she guards,
                           # the group change that waits, answered Not me; the phone's messages marked for Bo; Review
                           # your spaces: “This wasn't me”, Keep the rest, Keep all, to none

The scripts run their own daemons in a temporary directory and never touch a
person's own Cardinal. They ask the service as the window does, through
`scripts/api.py`, which reads the same tables from `src/api/table.rs`: a
request is a dict with its name in `cmd`, and a reply has `ok`, and on an
error `error` and `status`; a field left out reads as `None`. Each runs on a session bus of its own
(`dbus-run-session`, starting no services), so no notification reaches the
desktop, and with no sound (`CARDINAL_UI_SOUND=none`; `notify.py` names a
stand-in that notes what would play). `notify.py` owns
`org.freedesktop.Notifications` on that bus with a stand-in server that
shows nothing, notes each notification, and clicks an action with the
`ActionInvoked` signal; it needs python3-gi for `/usr/bin/python3`. A window
on a test service (`CARDINAL2_SOCKET`) is one of many unless
`CARDINAL_UI_UNIQUE` is set, as `notify.py` sets it to start it twice. `CARDINAL2_BIN` picks the daemon binary (`cardinal2`), and
`CARDINAL_TMP` where the temporary directory is made (`/tmp` if not given; it
must be short, since a socket's path is). A test service sees no router
unless `CARDINAL2_TEST_ROUTER_MAC` names one, and asks one only on loopback
(`CARDINAL2_TEST_GATEWAY`), so no real router is ever asked. `DRIVE_PORTS`
(such as `24000-25499`) keeps the services' ports in a block, each one free
for TCP and UDP; without it any free port is taken. The ones that click need xdotool,
unpacked under `../.tools/root`, and Xvfb. `refused.py` reads the window's
words from the selection, which needs python3-gi with GTK 4.
`drive.py` reads the QR code off the screen as a camera would, with
`cargo build --example read_qr`, as the guardian scripts do. Those click on
words, not places: `CARDINAL_UI_PLACES` names a file where the window
writes, twice a second, where each button, tick, box and drop-down is, by
its words, and each line that can be selected, marked `label`, so that a
script reads what it says. `CARDINAL_UI_CAMERA=test` stands
GStreamer's `videotestsrc` in for a camera. `polish.py` gives one window a
GStreamer with no plugins, so no device provider can list a camera, to see
it offer none.

`scripts/drives.py` runs the drives above as parts, one after another:
`--list` prints each part with its area words (the node's: basics, files,
groups, recovery, contacts, reach, calls, settings, apps);
`DRIVE_ONLY=drive,files` runs those parts and `DRIVE_AREA=groups` the parts
of an area. Each part prints `TIME <part> <seconds>` and the run ends with a
table. A part that runs past its time is stopped and counted as failed, and
the run goes on. With neither set it is the release run, where a part that
cannot run here, or skips something, fails; otherwise a skip is said as one.
The smoke is `DRIVE_ONLY=drive`.
