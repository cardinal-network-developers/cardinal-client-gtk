# Typed records: how the window leaves the tree of names

The window moved from its own tree of names (`src/api/mod.rs` `Value`,
bytes as `Hex` text, requests made with `named!`, replies read as
`v["field"]`) onto the typed records of `cardinal-interface` (the node's
`crates/interface`, beside this checkout as `../node`; built and tested
against node main 4320b4e, which settled the client's paging, its refusals
and `new!`). Every request is typed now, `src/api/table.rs` is deleted
and `Value` lives on in the tests alone (step 7); nothing a person sees,
nor anything on the wire, changed, but for what the crate settled on
purpose (below).

## The pattern

- **Asking.** A request is its arguments' own type, built with struct
  update over `new()`, which takes only what is always sent:

      service::asked(iface::FilesArgs { path: Some(path.to_owned()), ..iface::FilesArgs::new() })

  `service::asked` (and `refused_typed`, which keeps the error's number)
  runs it on the one blocking worker (`service::on_worker`, written once
  for every request: each request's own part is a boxed job). A request
  whose reply comes whole is its message out and its reply back, read
  with `typed::read_reply` (`service::answer`, written once, with only
  `read_as::<A>` per request); one that comes in pages is asked through
  the crate's own client, `client::ask_past` over `service::Link`, the
  window's socket as a `client::Transport` (`service::whole_on`). Which
  of the two a request is, is known when it is compiled (`if const`), so
  that each is compiled with its own way alone. Small builders beside their callers
  (`ui::files_in`, `ui::say_args`, `ui::mark_read`, `ui::call_start_with`,
  `ui::call_answer`) keep each request's shape in one place, so that the
  same-bytes test can call the same one. A conversation is read back from
  the newest by `service::newest_typed`: the crate's
  `Pages::new(&args).every_page().past_too_large()`, driven with `next`
  and `took` until `so_far()` has enough, then `more()` and `whole()`.
- **Paging is the crate's.** Arguments that give their cursor or `limit`
  ask for that page alone; otherwise page after page, joined, with no
  `more` or `next` left. An item too large for a message on its own
  (error 4) is left out, the page from past it asked (one more than its
  place, or before its id: `Ask::past`), and how many were left out is said
  in the window's log; the place must move forward, so an error 4 naming
  an item before where its page began, or the very message asked before,
  is the answer. A page that adds nothing ends the asking. A listing whose
  every item is too large is answered empty.
- **Refusals.** The service's refusal is the crate's `Failed`, said in the
  window's words by `service::refusal`: its `why`, or, where it is empty,
  "the service refused <request> (<status>)", as the window always said
  it; a request the service does not know is said as one it doesn't know
  (`service::UNKNOWN_HERE`, D132). A reply that is not what the request answers (`Unreadable`), an
  error reply among them whose fields are not of their types, is said as
  what could not be read, never as the service's refusal nor as no service.
- **Reading.** The reply is its own type, read straight from its bytes
  (`typed::read_reply`, as the crate's client does). A record the window
  shows as it comes is held as the crate's record (`iface::Message`,
  `iface::File`, `iface::Call`, `iface::CallEnded`, `iface::Contact`): no
  copy type. Where the window makes one thing of several records
  (`model::Conversation`, a person's and a group's in one list;
  `model::Offer`, `model::Rejoin`, `model::Place`), it keeps its own type,
  filled in `src/records.rs` by `From`, field by field.
- **Optional fields** are `Option` and read where they are used:
  `e.category == Some(true)`, `call.seconds.unwrap_or(0)`. No defaults
  layer.
- **Records made by the window** (its frames) are struct literals naming
  every field, or `new!(Name { … })`, which names each field always sent,
  with the rest set after it by name; the tests' records are made so too
  (`records::test`).
- **Ids are bytes.** Text is made from an id (`records::hex`) only where
  text is all there is room for: the window's key for a conversation
  (`ChatId::key`: `<hex>` or `g:<hex>`), which goes into widget names the
  drives find rows by, action targets, notifications, the cache's folders
  and the colour of a face; and, until each is typed, a request still
  asked by name, at the line it is asked. A request about a conversation
  names it from `Conversation::chat` (`ChatId`, the bytes), and an id by
  its bytes (`records::id`). The window's own group types hold a group's
  id as `[u8; 32]` (`Conversation::group`, `was`, `confirm`,
  `did_not_stand`, `Offer::group`, `Rejoin::group`, a move's `group` and
  `to`), and a member is the crate's `iface::Member`, read by
  `model::still_in`, `model::taken_out`, `model::reach_words`. A person
  is named by id wherever the window has one, since any name may be
  another's too (D141): `group-create`, `group-add`, `group-role`,
  `group-remove`, `group-connect`, `group-hand-on` (D293), `introduce`, `accept`'s `for`,
  `guardians-ask`, `guardians-set` and every `guarding-*` (piece 5;
  `guarding-accept` by `guarding`'s `asked_ids` since node 1c40cff, D283).
  A request to introduce is answered by its own id (`introduction-accept`,
  D284). Where the way by name named someone by text and no id is at hand
  (someone who asked this person to guard them, from a service that gives
  no `asked_ids`), the typed way names them so too
  (`Reference::Typed`), so that the bytes stay the same; and
  `group-rejoin` still names its group by its id as text, on purpose
  (`ui::rejoin`).
- **Streams** are read by key 0: `watch`'s events with `Event::read`, and
  the frames of `call-media` with `call::frame_in` (`Frame::read`, and a
  viewport whose sides are not each between 1 and 65,535 is none, as
  before); frames out are the crate's records, `OtherFrame { .. }.message()`.
- **Lists after `watch`.** Nothing is kept between refreshes but what was
  kept before: each `Changed` asks again and redraws from the new replies,
  so a list is just the reply's `Vec`, or the window's type made from it.
- **Which services (the 2 line).** The window speaks to the 2 line alone:
  `hello`'s `api` 5 (`service::fits`), and a `version` of 0.2.0 or later
  (`service::new_enough`: read strictly as the crate reads a version, then
  held to the line's first, `service::FIRST`; the crate's own
  `MIN_SERVICE` is still 0.1.27). To any other, or one whose version
  cannot be read, the window says only `service::NOT_READ` ("Cardinal's
  service on this computer speaks something this window doesn't.") and
  asks it nothing more, never telling the person to update (D132); a
  request the service does not know is `service::UNKNOWN_HERE`. The 1
  line's interfaces 2 to 4 are no longer gated: what they lacked is
  always offered.

## Proving nothing changed, for each request converted

1. `src/same_bytes.rs`: the old builder (`named!`, `ui::about`,
   `ui::with_formats`) and the typed one, for the same intent, encode to
   the same bytes. Every shape the window builds, its next page, and the
   page past an item too large.
2. `src/same_reading.rs`: replies of real services, read the old way (kept
   there whole: the old types and the old functions over `Value`) and
   typed, and everything the window shows from them compared: every reply
   captured of every request read typed (`both_ways`), a refusal the same
   refusal. The captures are in `tests/replies`: the first piece's
   `*.bin` (`scripts/capture_replies.py`), and lines of a request's name,
   its message and the reply in hex: `services-0.1.27.txt`, 57 from three
   services of v0.1.27 (the review of the first pieces);
   `android-*.txt`, the Android client's drives and its states rarely
   reached; `states-*.txt`, this window's own
   (`scripts/capture_states.py`: an unreadable contact on v0.1.18, read
   markers off, introductions and connecting through a group, a second
   device asked to OK a move, a copy, files changed and deleted, hosting;
   and, in `states-groups-*`, every change the window makes to a group and
   to a contact, as it asks it, in `states-messages-*` to a message, with
   two introductions waiting and declined, and in `states-files-*` to the
   Cardinal folder: `CAPTURE_ONLY` takes just the steps named). Those are
   the 1 line's (2026-11-26 and 2026-12-04), kept: they still read both
   ways. The 2 line's are `*.bin`, captured again, and
   `states-2026-12-16.txt`, every step of `capture_states.py` against
   `cardinal2` (node 984613c, 0.2.0), and `states-refused-2026-12-17.txt`,
   its step "someone refused added to a group" against node e50664f
   (`refused_added`, then `group-refused-seen`); `the_rest_reads_the_same` holds that
   the window speaks to every `hello` of the 2 line captured and to none of
   the 1 line's.
   A request whose reply the window reads nothing of but that it was done
   is read both ways by `refused_the_same`. The window's own types whose
   ids are bytes now are read the old way through `same_reading::ids`
   (hex into bytes, strictly), in tests only.
   `every_optional_field_read_typed_is_seen_present` fails while an
   optional field of what is read typed, or of a record in it, is in no
   captured reply; `NEVER_SENT` names the few no service sends there,
   `NOT_CAPTURED` those no capture brings about (`scripts/trust.py` shows
   those a window MUST tell to the window from a stand-in), and `KNOWN_UNREAD` the 2 line's that no
   capture brings about and the window does not show yet, each with the
   piece of the port that will; each is held to be absent everywhere.
   `tests/replies/states-review-2026-12-17.txt` (626 replies, node
   d81014b) holds a lost device's removal and its review, and a recovery
   asked `review` and `contacts` with `seen` after Finish: `message.not_theirs`
   and `guarding`'s `lost_held` are read present there.
   `tests/replies/states-names-2026-12-17.txt` (327 replies, node d81014b)
   holds names and same names (piece 5): `same_name` of every reply and
   list that gives it but `group-rejoin`'s, with each source, `public_name`,
   `contacts` with `seen`, and `names` of each person seen and each member;
   `names_are_said_with_whose_each_is_from_what_services_send` reads it.
   `tests/replies/states-792078d-2026-12-17.txt` (858 replies, node
   792078d, a debug build) holds a contest, a freeze and a member locked
   out, brought about by the node's test switches (`CARDINAL2_TEST_CONTEST`,
   `CARDINAL2_TEST_LEAVE_OUT`), with D276's `contested` and `frozen` of a
   conversation and a member and `status`' `locked_out_notices`; and a
   recovery and a lost device's removal again, in 792078d's words.
   `the_steps_are_read_from_what_services_send` reads every `recover` and
   `contacts` captured as the steps of a recovery (`src/steps.rs`).
   `tests/replies/states-a715ea0-2026-12-17.txt` (562 replies, node
   a715ea0) holds a conversation moved to suite 2 and a group moved
   (`contact-move`, `group-move`, `messages`' `parts` with the old part's
   `cut`, the refusals), `starts-at-boot` and `journal-replace`
   (pieces 7 and 8), and again, in a715ea0's words, what is asked of the
   always-on device (it replaces `states-hosts-2026-12-17.txt`), the
   simplified interface and a lost device's removal: D282's
   `contact_name`, `contact_own`, a request's `introduced` and a share
   question's `space_name` are read present there.
   `moved_conversations_are_said_from_what_services_send` reads its parts
   as the dividers the window draws.
   `tests/replies/states-b20dc30-2026-12-22.txt` (113 replies, node
   b20dc302) holds a conversation and a group with `since`, when each came
   to be here, and a recovery sheet with a contact's device on it (`who`),
   which is not one of the person's own.
3. `service::tests`: the typed pager, against services of the tests' own
   on a real socket, asks and joins as the way by name did (pages, back
   from the newest, past an item too large, every item too large), and
   follows the crate where the two differ (a page that adds nothing, an
   item behind the page, refusals in the window's words).
4. The drives of the touched screens, unchanged.

`src/bench.rs` measures a big listing both ways (`cargo test --release
bench -- --ignored --nocapture --test-threads 1`). On Saint Joseph, release,
2026-11-26, best of 20: a folder of 5,000 entries 7.0 ms and 160,055
allocations by name, 1.7 ms and 10,020 typed; a conversation list of 300
1.5 ms and 31,528 allocations, 0.38 ms and 3,908.

**Size** (`cardinal-gtk`, release, stripped, on Saint Joseph, 2026-11-26;
main 112fa3a built the same way: 4,385,872). Typed through the crate's
client for every request, with the old tree gone: 5,533,232 (+26%).
The asking was then monomorphized per request: the crate's `Pages` and
`ask_past`, `whole_on`, a `spawn_blocking` closure, `asked` and
`refused_typed`, about 7 KB a request. With one worker and a reply that
comes whole carried as bytes (above): 4,643,680 (+5.9%), about 1.5 KB a
request (its job, `read_as`, `reply_of`, `asked`). What is left over main
is the typed records' own reading, monomorphized here from the crate:
`<Vec<T> as Wire>::read` 121 KB (41 item types), `typed::read_reply`
91 KB (79 replies), `typed::read_field` 56 KB (92), a record's
`read_fields` 25 KB, `invalid`/`measure`/`write` 36 KB, their drop glue
about 70 KB; and `Pages::took` 41 KB for the 15 requests that come in
pages. Writing those once in the crate (a list read over a `dyn` item
reader, as `Paging` is, and a field read over its row) is what would
bring the window under main; the crate is not changed here. With one
codegen unit (as the node builds its releases) both are smaller and
nearer: main 3,899,152, typed with the cut 3,968,656 (+1.8%).

## What is converted

hello, conversations, contacts, groups, messages, say, mark-read, call,
call-start, call-answer, call-end, call-media and all its frames, files,
watch and its event (the first piece, moved onto node 4320b4e);
**the groups' own requests** (group-members, -leaving, -create, -join,
-decline, -reach, -add, -set, -role, -remove, -connect, -moved-seen,
-post-again, -confirm-move, -leave, -rejoin), with `introduce` (asked by
name from Introduce…, and by id before leaving) and `contact` (whose
refusal names the groups that still see the address): every group id the
window holds is bytes, `call_members`, `call_names` and `call_group` are
keyed by them, the call's page knows whom it is with as a `ChatId`, and
the window's member is the crate's (the drives' widget names, made by
`ChatId::key`, are as they were);
**the other message requests and reaching a contact**: react,
edit-message, delete-message, save-attachment (a message's id held as
bytes wherever the window keeps one, `Chat::editing` among them; hex only
in the cache's file names), contact-status (`model::reach_now_line` and
`neighbour_line` over the crate's `SessionDevice`), introductions and the
answers to one (the crate's `iface::Introduction`, said by
`model::introduction_line` and `introduction_yes`); a request about the
conversation shown names it as `about` did, by `ui::whose` (bytes, or the
key as text), and `about` is kept only for the proofs;
**the files' other requests**: move, mkdir, remove, put, copy, save (as
it is, or as a version was), history (`model::FileVersion::of`, and
`versions_of`, which shows none where a version has no number, as the
way by name did), restore, deleted (`model::DeletedFile` from the crate's,
its id bytes), undelete, conflicts (how many), and share (whom by the
row's name, the start of their id, as text, as it always went); the old
`every_page` is gone, every page being the crate's; and
**the rest**: clip and clip-copy (`notify::clip_is_news` over the crate's
`ClipReply`), me, read-markers, bluetooth (the window's `Bluetooth` from
its own reply), router, network, hosting (`model::HostingList`, `Hosting`
and `Hostable` from the crate's, in `records.rs`: whom with, the message
it comes after and whose end it was in hex, as the window's keys for a
person and the host cards it keeps on disk name them), host-offer,
-accept, -end, space-usage (`model::SpaceUsage`, its space as bytes),
history-empty and keep-old, device-rename, invite, accept (with its
error 6, as before), pair-show, -status, -type, and what `cardinal store`
writes (`service::store_said`, the crate's `StoreReply`). A request
naming one of the window's keys held as hex (a host card's, a device's)
names it as the way by name did, by `records::held`: its bytes where it
is an id's length, the text otherwise. Nothing is asked by name.
**recovery and guardians**: guardians, guarding and every request of a
guardian's (guardians-ask, -set, -object; guarding-accept, -invite,
-caution, -confirm-change, -endorse, -confirm, -never), recover,
recover-start, -invite, -finish, -undo, -kept-seen, recovery-sheet, and
setup-begin and -finish. What the guardians part of Your devices shows is
worked out from the records in `model` (`model::mine_shown`,
`guarding_shown`: a list of `model::Shown`, each line with its look and
each button with what it does, which `ui::draw_shown` draws), so that the
old way's drawing, kept in `same_reading::old` as it read the tree, is
compared with it line for line, at every moment a wait could change what
is said; the same for how far a recovery has come (`model::progress`) and
what it shows once finished (`model::NewWords`). A kept change is the
crate's `iface::KeptChange` (`model::kept_change_line`, `kept_undoable`),
undone and dismissed by the group it moved to, as bytes. Whom a
guardian's request names goes by the name shown, as text, as it always
went; the recovery words' refusal (error 5) is said in the service's
words as before. The always-on devices of the recovery sheet are
`model::AlwaysOn`, its key the hex this window notes on disk of those it
asked about, made at the one place it is read (`records`).
**status** and all the window reads of it: the foot of the list of
people, what could not be saved, the copies and Your devices
(`model::DeviceShown`), the network and its question, the routers'
switches, Bluetooth where its own request is not answered (the window's
`Network`, `Routers` and `Bluetooth` made from the records), where the
folder is mounted, retention, the device's name, a metered link.
**Interface 4** (node `simplify` 7a68446, the simplified specification):
what is new is asked and read typed from the start, with no way by name
before it: app-questions (`spaces`), app-answer (`space`), approvals
(`space`), approval-revoke, invite's `meant_for`, accept's `again`,
`watch`'s `reached` and `new contact` (`service::news_of`), a device's
`old_software`. `same_reading` reads their captures both ways all the same
(the crate's tables by name know them), in
`what_the_simplified_interface_says_reads_the_same`; the captures are
`tests/replies/states-simplified-2026-12-04.txt`
(`CAPTURE_ONLY=simplified scripts/capture_states.py`, with the calendar
beside `CARDINAL_BIN`, as the 1 line named it, and v0.1.29 as
`CARDINAL_OLD_BIN`), from node
`simplify` 0d54260 (0.1.30): what is no longer used (`public`, an approval's
`family`, the policy's fields) no longer sent, and the programs' questions
saying "this device" and "a calendar".

**After a loss, help and far away** (D334 to D348): asked and read typed
from the start, with no way by name before them: invite's `from_afar`,
help-back, cancel-invitation, restore-with-help, delete-message's `back`,
recover-kept-seen's `members`, review-keep's changes in `not_me`. No capture
brings the new optional fields about; `same_reading::NOT_CAPTURED` names the
drive that does for each.

**Copies and storing** (D329 to D333, D353): asked and read typed from the
start too: copies, storing, store-offer, -accept, -end, -sheet, free-space,
and what `status` says under `copies` (`partly`, `tally`) and `old`
(`only_here`, `unchecked`). Their words are `storing.rs`'s, their widgets
`ui_storing.rs`'s; `scripts/storage.py` and `scripts/full.py` bring them
about.

## What is left, and in what order

Nothing is asked by name outside tests (2026-11-26, after the rest).
By the count of `"cmd": "` sites and `["field"]` reads in `ui.rs`: after
recovery and guardians 31 requests (20 names), 108 reads, 2 `from_value`;
after the files' other requests 61 requests, 39 names, 222 reads; after
the messages' other requests 79, 51; after the groups 85, 57; after
status 121, 75, with 247 reads and 13 `from_value`. In
this order, each a commit with its proofs:

1. ~~status~~ (done).
2. ~~The groups' own requests~~ (done, with `introduce` and `contact`).
3. ~~Messages' other requests~~ (done, with contact-status and
   introductions).
4. ~~Files' other requests~~ (done; history-empty and keep-old, which
   free space, go with space-usage).
5. ~~Recovery and guardians~~ (done; the pairing requests go with the
   next). In GTK no request is asked again after error 5: the words
   are asked on the page before (Choose guardians), and a refusal for
   want of them is said as the service says it, as before.
6. ~~Hosting, network, bluetooth, clip, me, read-markers, space-usage~~ (done)
   (with history-empty and keep-old), and invite, accept, device-rename.
7. ~~Delete the old tree~~ (done): `src/api/table.rs` is gone;
   `scripts/api.py` reads the tables from the crate's export
   (`../node/crates/interface/interface.txt`, its text rendering), and
   reads and writes every captured message as it did from the old copy
   (4,260 of them, the same but for `not_heard`, which the old copy
   lacked). `Value`, `named!`, `from_value` and the old encoding by name
   are `src/api/by_name.rs`, compiled for tests alone, over the crate's
   tables; the old pager (`service::pages`) likewise; the old `call`,
   `ask` and `refused` are deleted. In normal builds `api` is `Refused`
   and the errors' numbers.

**Found on the way, for the crate or the service:** `GroupReach.named` is
declared, and the window reads it, but no service sets it (node 4320b4e,
groups.rs `telling_of` always says `None`); and in `call` a member never
says how they are reached (`reach`, `through`, `reaches_you`) or that they
were taken out, which `group-members` does. The optional fields no capture
here brings about yet are listed with why in `same_reading::NOT_CAPTURED`
(a radio's, a router that maps a port, a folder that cannot be mounted,
old versions kept on one device, a pairing caught half way, a fetch that
failed, …). Two optional fields of the group and contact changes are sent
only in answer to arguments the window never gives (a contact's
`category`, a host taken out of a group by name) and are in `NEVER_SENT`;
posting again what waits since a group moved on was captured only as
refused (nothing was held back), and `group-leaving` only with nobody
relayed for, so its pairs are compared on records the test makes. Of
`contact-status`, four optional fields no capture brings about are in
`NOT_CAPTURED` (a device through a relay, an address not tried, a host
that is one of the contact's devices, an introduction made for a
recovery); the window reads only its devices and whether it is looking,
but reads the whole record strictly. No capture has files of two versions
(a conflict), so `conflicts`' next page is in `NOT_CAPTURED`.

**How long the old tree lives beside:** not in normal code (step 7). The
old way and the readers kept for the proofs (`api::by_name`,
`same_reading::old`, `api::Frame`, `service::pages`,
`service::back_from_newest`, `ui::with_formats`, `ui::about`) live in test
builds only, until a release has shipped typed; then they go with the
proofs that use them.
