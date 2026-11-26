# Typed records: how the window leaves the tree of names

The window is moving from its own tree of names (`src/api/mod.rs` `Value`,
bytes as `Hex` text, requests made with `named!`, replies read as
`v["field"]`) onto the typed records of `cardinal-interface` (the node's
`crates/interface`, node main 4ded0c3 or later, beside this checkout as
`../node`). When it is done the window deletes `src/api/table.rs` and
`Value`, and nothing a person sees, nor anything on the wire, changes.

## The pattern

- **Asking.** A request is its arguments' own type, built with struct
  update over `new()`, which takes only what is always sent:

      service::asked(iface::FilesArgs { path: Some(path.to_owned()), ..iface::FilesArgs::new() })

  `service::asked` (and `refused_typed`, which keeps the error's number)
  runs it on a blocking worker as `ask` does, joins every page with the
  crate's own paging (`next_page`, `join`, `whole`), and leaves out an item
  too large for a message as the old way did. Small builders beside their
  callers (`ui::files_in`, `ui::say_args`, `ui::mark_read`,
  `ui::call_start_with`, `ui::call_answer`) keep each request's shape in one
  place, so that the same-bytes test can call the same one.
- **Reading.** The reply is its own type. A record the window shows as it
  comes is held as the crate's record (`iface::Message`, `iface::File`,
  `iface::Call`, `iface::CallEnded`, `iface::Contact`): no copy type. Where
  the window makes one thing of several records (`model::Conversation`, a
  person's and a group's in one list; `model::Offer`, `model::Rejoin`,
  `model::Place`), it keeps its own type, filled in `src/records.rs` by
  `From`, field by field.
- **Optional fields** are `Option` and read where they are used:
  `e.category == Some(true)`, `call.seconds.unwrap_or(0)`. No defaults
  layer.
- **Ids are bytes.** Text is made from an id (`records::hex`) only where
  text is all there is room for: the window's key for a conversation
  (`ChatId::key`: `<hex>` or `g:<hex>`), which goes into widget names the
  drives find rows by, action targets, notifications, the cache's folders
  and the colour of a face; and, until each is typed, a request still
  asked by name, at the line it is asked. A request about a conversation
  names it from `Conversation::chat` (`ChatId`, the bytes). Where an id
  still comes from a reply read by name, `records::id_ref` turns its hex
  into the typed `ref` exactly as `api::id` would; it goes when that reply
  is typed.
- **Frames** of `call-media` are the crate's records both ways:
  `OtherFrame { .. }.message()` out, `records::read_frame` in (by key 0,
  a viewport outside 1..=65,535 is none, as before).
- **Lists after `watch`.** Nothing is kept between refreshes but what was
  kept before: each `Changed` asks again and redraws from the new replies,
  so a list is just the reply's `Vec`, or the window's type made from it.

## Proving nothing changed, for each request converted

1. `src/same_bytes.rs`: the old builder (`named!`, `ui::about`,
   `ui::with_formats`) and the typed one, for the same intent, encode to
   the same bytes. Every shape the window builds, its next page, and the
   page past an item too large.
2. `src/same_reading.rs`: replies of a real service captured by
   `scripts/capture_replies.py` into `tests/replies/*.bin` (run it against
   the node's debug `cardinal`; it starts its own services), read the old
   way (kept there whole: the old types and the old functions over
   `Value`) and typed; everything the window shows from them compared.
   Add the request's replies to the capture, present and absent optional
   fields both.
3. The drives of the touched screens, unchanged.

`src/bench.rs` measures a big listing both ways (`cargo test --release
bench -- --ignored --nocapture --test-threads 1`). On Saint Joseph, release,
2026-11-26, best of 20: a folder of 5,000 entries 7.0 ms and 160,055
allocations by name, 1.7 ms and 10,020 typed; a conversation list of 300
1.5 ms and 31,528 allocations, 0.38 ms and 3,908. The binary is larger while
both ways are in it: `cardinal-gtk` stripped 4,383,760 bytes on main,
4,558,112 here (+4.0%); the crate's readers are about 160 KB, the way by
name still about 185 KB and serde 130 KB, which go as the rest is typed.

## What is converted

hello, conversations, contacts, groups, messages, say, mark-read, call,
call-start, call-answer, call-end, call-media and all its frames, files,
watch and its event.

## What is left, and in what order

By name, outside tests: `ui.rs` 127 requests (75 request names), 262
reads by name, 16 `from_value`, 21 functions taking a `Value`;
`model.rs` 21 reads, 4 `from_value`, 13 functions over a `Value`
(status's lines, usage, kept changes); `service.rs` the old `call`/
`pages`; `notices.rs` `clip`. In this order, each a commit with its proofs:

1. **status** and what hangs off it (`sync_line`, `not_saved_line`,
   `draw_network`, `draw_devices`, `look_for_new_devices`, Settings): the
   most read reply, and the largest; every refresh asks it.
2. **The groups' own requests** (group-members, -add, -remove, -join,
   -leave, -reach, -role, -create, ...): then `model::Member` and the
   group ids the window keeps as hex (`Conversation::group`, `Offer::group`,
   `call_members`, `call_names`) become bytes, and `records::id_ref` goes.
   Risky: map keys and widget names are made from them; keep the keys'
   text the same.
3. **Messages' other requests** (edit-message, delete-message, react,
   save-attachment) and contact-status, contact, introductions.
4. **Files' other requests** (put, move, remove, copy, mkdir, save,
   share, history, restore, deleted, conflicts, undelete).
5. **Recovery and guardians** (recover*, guardians*, guarding*,
   recovery-sheet, setup-*, pair-*): many fields, rarely seen states, the
   ones to capture with most care.
6. **Hosting, network, bluetooth, clip, me, read-markers, space-usage**.
7. Then delete `src/api/table.rs`, `Value`, `named!`, `api::from_value`;
   move the kept old readers into the tests only, or delete them once a
   release has run typed. `scripts/api.py` reads the tables from
   `src/api/table.rs`: point it at the crate's export
   (`crates/interface/interface.txt`) before deleting it.

**How long the old tree lives beside:** in normal code, until the last
request in it is typed (step 7). The old readers kept for the proofs
(`same_reading::old`, `api::Frame`, `service::back_from_newest`,
`ui::with_formats`) live in test builds only, until a release has shipped
typed; then they go with the proofs that use them.

**What a strict reader changes:** a typed reply missing a field the crate
says is always sent is unreadable, where the old reading showed what it
had. The crate holds every field added since the last release (v0.1.27) to
`Option`, so every service from 0.1.27 on is read; one older than that
which lacks such a field (voices without `camera`, say) would show nothing
for that request. The window still says it fits interface versions 2 and 3.
