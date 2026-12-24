//! What the window says to the service, the old way by name and the typed
//! way, compared byte for byte (the first proof of `TYPED.md`): for every
//! request of the slice now asked typed, each as the window builds it, by
//! the same intent; and every frame of a call's media, both ways. The old
//! way's builders are the window's own (`api::encode_request`, `ui::about`,
//! `ui::with_formats`), kept for this.

#![cfg(test)]

use cardinal_interface::{self as iface, new};
use iface::typed::{Ask, Failed, Reference, Streamed};

use crate::api::{self, Frame, Value};
use crate::model;
use crate::named;
use crate::records::{self, ChatId};
use crate::ui;

/// A person's id as the service gives it, a group's, a message's.
const P: &str = "d0aeded7697d8bcc";
fn g() -> String {
    "27da117b2794e0a3a4b999c5569f57c655aceecf102765bdf0eaa6287a1022a6".to_owned()
}
const M: &str = "80b80d4105da1f425fb9ad71ad1b853c";

fn gkey() -> String {
    format!("{}{}", crate::model::GROUP_ID, g())
}

/// The bytes the old way sends for `old`.
fn by_name(old: &Value) -> Vec<u8> {
    api::encode_request(old).unwrap().1
}

/// The same request both ways: the same bytes.
fn same<A: Ask>(old: Value, new: A) {
    let typed = new.encode().unwrap();
    assert_eq!(
        by_name(&old),
        typed,
        "{}: by name {}, typed {}",
        A::REQUEST.name,
        iface::render_request(&by_name(&old)),
        iface::render_request(&typed)
    );
}

fn m() -> [u8; 16] {
    hex::decode(M).unwrap().try_into().unwrap()
}

/// Another person's id, and the bytes of each.
const Q: &str = "bb472ca8db10584e";
fn p() -> [u8; 8] {
    hex::decode(P).unwrap().try_into().unwrap()
}
fn q() -> [u8; 8] {
    hex::decode(Q).unwrap().try_into().unwrap()
}
fn gb() -> [u8; 32] {
    hex::decode(g()).unwrap().try_into().unwrap()
}

#[test]
fn requests_with_nothing_to_say() {
    same(named!({"cmd": "hello"}), iface::HelloArgs::new());
    same(named!({"cmd": "call"}), iface::CallArgs::new());
    same(named!({"cmd": "call-end"}), iface::CallEndArgs::new());
    same(named!({"cmd": "call-media"}), iface::CallMediaArgs::new());
    same(
        named!({"cmd": "conversations"}),
        iface::ConversationsArgs::new(),
    );
    same(named!({"cmd": "contacts"}), iface::ContactsArgs::new());
    same(named!({"cmd": "groups"}), iface::GroupsArgs::new());
    same(named!({"cmd": "status"}), iface::StatusArgs::new());
    // and its next page, as the crate asks it
    same(
        named!({"cmd": "status", "after": 3u64}),
        iface::StatusArgs {
            after: Some(3),
            ..iface::StatusArgs::new()
        },
    );
    // The watch, while the window is hidden and while it is shown.
    same(named!({"cmd": "watch"}), iface::WatchArgs { window: None });
    same(
        named!({"cmd": "watch", "window": true}),
        iface::WatchArgs { window: Some(true) },
    );
}

/// A list's next page, and the page past an item too large for a message,
/// as the old way asked them and the crate's paging does.
#[test]
fn pages_after_the_first() {
    let first = iface::ConversationsArgs::new();
    let page = iface::ConversationsReply {
        next: Some(3),
        ..new!(iface::ConversationsReply {
            conversations: Vec::new(),
            more: true
        })
    };
    same(
        named!({"cmd": "conversations", "after": 3u64}),
        first.next_page(&page).unwrap(),
    );
    let page = iface::ContactsReply {
        next: Some(40),
        ..new!(iface::ContactsReply {
            contacts: Vec::new(),
            more: true
        })
    };
    let next = iface::ContactsArgs::new().next_page(&page).unwrap();
    same(named!({"cmd": "contacts", "after": 40u64}), next);
    let page = iface::GroupsReply {
        next: Some(2),
        ..new!(iface::GroupsReply {
            groups: Vec::new(),
            offers: Vec::new(),
            more: true
        })
    };
    let next = iface::GroupsArgs::new().next_page(&page).unwrap();
    same(named!({"cmd": "groups", "after": 2u64}), next);
    let place = new!(iface::Place {
        kind: "mine".into()
    });
    let page = iface::FilesReply {
        next: Some(5000),
        ..new!(iface::FilesReply {
            files: Vec::new(),
            path: "Trip".into(),
            place,
            more: true
        })
    };
    let next = ui::files_in("Trip").next_page(&page).unwrap();
    same(
        named!({"cmd": "files", "path": "Trip", "after": 5000u64}),
        next,
    );
    // Past an item too large, as the crate asks past it: after one more
    // than its place, or before its id.
    let too_large = Failed {
        status: iface::status::TOO_LARGE,
        why: "too large".into(),
        at: Some(7),
        id: Some(m().to_vec()),
        choose_admins: None,
        relayed_for: None,
    };
    let past = ui::files_in("Trip").past(&too_large).unwrap();
    same(
        named!({"cmd": "files", "path": "Trip", "after": 8u64}),
        past,
    );
    let asked = iface::MessagesArgs {
        who: ChatId::of_key(P).who(),
        limit: Some(100),
        ..iface::MessagesArgs::new()
    };
    let past = asked.past(&too_large).unwrap();
    same(
        named!({"cmd": "messages", "who": api::id(P), "limit": 100u64, "before": api::id(M)}),
        past,
    );
}

#[test]
fn files_by_their_folder() {
    for path in ["", "People", "People/Ana", "Groups/Family/Trip"] {
        same(named!({"cmd": "files", "path": path}), ui::files_in(path));
    }
}

/// What the window asks of the Cardinal folder beyond listing a folder:
/// each as the old way built it, and the next page of each listing.
#[test]
fn files_requests_say_what_they_said_by_name() {
    let (from, to) = ("Trip/plan.txt", "Trip/old/the plan.txt");
    same(
        named!({"cmd": "move", "from": from, "to": to}),
        ui::move_to(from, to),
    );
    same(
        named!({"cmd": "mkdir", "path": "Trip/new"}),
        ui::mkdir("Trip/new"),
    );
    same(named!({"cmd": "remove", "path": from}), ui::remove(from));
    let disk = std::path::PathBuf::from("/home/a/Pictures/a beach.jpg");
    same(
        named!({"cmd": "put", "from": disk.clone(), "to": "Trip"}),
        ui::put(&disk.to_string_lossy(), "Trip"),
    );
    same(
        named!({"cmd": "put", "from": "/home/a/x.txt", "to": "People/Ana"}),
        ui::put("/home/a/x.txt", "People/Ana"),
    );
    same(
        named!({"cmd": "copy", "from": "People/Ana/x.txt", "to": ""}),
        ui::copy_to_mine("People/Ana/x.txt"),
    );
    let out = std::path::PathBuf::from("/home/a/.cache/cardinal2-gtk/open/17/plan.txt");
    same(
        named!({"cmd": "save", "path": from, "to": out.clone()}),
        ui::save_out(from, &out, None),
    );
    let version = 3u64;
    same(
        named!({"cmd": "save", "path": from, "to": out.clone(), "version": version}),
        ui::save_out(from, &out, Some(version)),
    );
    same(
        named!({"cmd": "history", "path": from}),
        ui::history_of(from),
    );
    let page = iface::HistoryReply {
        next: Some(2),
        ..new!(iface::HistoryReply {
            path: from.into(),
            versions: Vec::new(),
            more: true
        })
    };
    same(
        named!({"cmd": "history", "path": from, "after": 2u64}),
        ui::history_of(from).next_page(&page).unwrap(),
    );
    same(
        named!({"cmd": "restore", "path": from, "version": version}),
        ui::restore_version(from, version),
    );
    same(
        named!({"cmd": "deleted", "path": "Trip"}),
        ui::deleted_in("Trip"),
    );
    let page = iface::DeletedReply {
        next: Some(1),
        ..new!(iface::DeletedReply {
            files: Vec::new(),
            path: "Trip".into(),
            more: true
        })
    };
    same(
        named!({"cmd": "deleted", "path": "Trip", "after": 1u64}),
        ui::deleted_in("Trip").next_page(&page).unwrap(),
    );
    let mut old = named!({"cmd": "undelete", "path": "Trip/list.txt"});
    same(old.clone(), ui::undelete("Trip/list.txt", None));
    old["id"] = api::id(M);
    same(old, ui::undelete("Trip/list.txt", Some(&m())));
    same(named!({"cmd": "conflicts"}), iface::ConflictsArgs::new());
    let page = iface::ConflictsReply {
        next: Some(4),
        ..new!(iface::ConflictsReply {
            conflicts: Vec::new(),
            more: true
        })
    };
    same(
        named!({"cmd": "conflicts", "after": 4u64}),
        iface::ConflictsArgs::new().next_page(&page).unwrap(),
    );
    // Shared from Files, with words or none; and from the disk, the files
    // within the folder (the row's name: the start of their id, as text).
    let inside = vec!["Trip/plan.txt".to_owned(), "Trip".to_owned()];
    same(
        named!({"cmd": "share", "who": P, "paths": inside.clone()}),
        ui::share_paths(P, inside, None),
    );
    for text in ["for the trip", ""] {
        same(
            named!({"cmd": "share", "who": P, "paths": ["Trip"], "text": text}),
            ui::share_paths(P, vec!["Trip".to_owned()], Some(text)),
        );
    }
}

/// A conversation's messages, back from the newest, a person's and a
/// group's: the first page, and the one before the oldest had.
#[test]
fn messages_back_from_the_newest() {
    for key in [P.to_owned(), gkey()] {
        let chat = ChatId::of_key(&key);
        let mut old = ui::about("messages", &key, named!({}));
        old["limit"] = Value::Uint(100);
        let asked = iface::MessagesArgs {
            who: chat.who(),
            group: chat.group(),
            limit: Some(100),
            ..iface::MessagesArgs::new()
        };
        same(old.clone(), asked.clone());
        let page = iface::MessagesReply {
            next: Some(m()),
            ..new!(iface::MessagesReply {
                messages: Vec::new(),
                more: true
            })
        };
        old["before"] = api::id(M);
        same(old, asked.next_page(&page).unwrap());
    }
}

/// A message said, as Send says it: to a person or a group, replying or
/// not, with files or none (a list either way); and from Share with…,
/// where the person is named by their id as text.
#[test]
fn messages_said() {
    let files = vec!["/home/a/plan.pdf".to_owned(), "/tmp/photo.jpg".to_owned()];
    for key in [P.to_owned(), gkey()] {
        let chat = ChatId::of_key(&key);
        for reply in [None, Some(m())] {
            for attach in [Vec::new(), files.clone()] {
                let old = ui::about(
                    "say",
                    &key,
                    named!({"text": "lunch?", "reply_to": reply.map(|_| api::id(M)),
                            "attach": attach.clone()}),
                );
                same(old, ui::say_args(chat, "lunch?", reply, attach));
            }
        }
    }
    let old = named!({"cmd": "say", "who": P, "text": "a picture", "attach": files.clone()});
    let new = iface::SayArgs {
        who: Some(Reference::Typed(P.to_owned())),
        text: Some("a picture".into()),
        attach: Some(files),
        ..iface::SayArgs::new()
    };
    same(old, new);
}

#[test]
fn conversations_marked_read() {
    for key in [P.to_owned(), gkey()] {
        same(
            ui::about("mark-read", &key, named!({})),
            ui::mark_read(ChatId::of_key(&key)),
        );
    }
}

/// Every way the window starts, answers and rings a call.
#[test]
fn calls_say_what_they_said_by_name() {
    for video in [false, true] {
        // Call, from a conversation: a person's, a group's.
        for key in [P.to_owned(), gkey()] {
            let old = ui::with_formats(ui::about("call-start", &key, named!({})), video);
            same(old, ui::call_start_with(ChatId::of_key(&key), None, video));
        }
    }
    // A group's call again, from Calls; and after making its group.
    let group = g();
    same(
        named!({"cmd": "call-start", "group": api::id(&group)}),
        iface::CallStartArgs {
            group: Some(records::id(&gb())),
            ..iface::CallStartArgs::new()
        },
    );
    // Ringing some of its people into it: those added, or one beside
    // their name.
    let mut old = named!({"cmd": "call-start", "group": api::id(&group)});
    old["ring"] = Value::List(vec![api::id(P), api::id(Q)]);
    let new = iface::CallStartArgs {
        group: Some(records::id(&gb())),
        ring: Some(vec![records::id(&p()), records::id(&q())]),
        ..iface::CallStartArgs::new()
    };
    same(old, new);
    let mut old = named!({"cmd": "call-start", "group": api::id(&group)});
    old["ring"] = Value::List(vec![api::id(Q)]);
    let new = iface::CallStartArgs {
        group: Some(records::id(&gb())),
        ring: Some(vec![records::id(&q())]),
        ..iface::CallStartArgs::new()
    };
    same(old, new);
    // Answer, from the page or a notification; joining a group; with the
    // answer about the always-on device.
    let answer = || ui::with_formats(named!({"cmd": "call-answer"}), true);
    same(answer(), ui::call_answer());
    let mut old = answer();
    old["join"] = named!(true);
    same(
        old,
        iface::CallAnswerArgs {
            join: Some(true),
            ..ui::call_answer()
        },
    );
    for share in [false, true] {
        let mut old = answer();
        old["reach"] = named!(share);
        same(
            old.clone(),
            iface::CallAnswerArgs {
                reach: Some(share),
                ..ui::call_answer()
            },
        );
        old["join"] = named!(true);
        let new = iface::CallAnswerArgs {
            reach: Some(share),
            join: Some(true),
            ..ui::call_answer()
        };
        same(old, new);
    }
    // Show video and Hide video, between two: a new answer.
    for show in [false, true] {
        let old = named!({"cmd": "call-answer", "format_names": crate::model::taking(show)});
        let new = iface::CallAnswerArgs {
            format_names: Some(
                crate::model::taking(show)
                    .into_iter()
                    .map(str::to_owned)
                    .collect(),
            ),
            ..iface::CallAnswerArgs::new()
        };
        same(old, new);
    }
}

/// Every request the window makes of a group, as the old way built each:
/// its ids then hex the old way sent as bytes; who it names by the name
/// shown, as text; a group to rejoin by its id as text, as it was.
#[test]
fn group_requests_say_what_they_said_by_name() {
    let (group, gb, gkey) = (g(), gb(), gkey());
    let shown = ChatId::of_key(&gkey);
    // Join, from what waits or under Calls, with the answer about the
    // always-on device where it was asked; and No thanks.
    for reach in [None, Some(true), Some(false)] {
        let mut old = named!({"cmd": "group-join", "group": api::id(&group)});
        if let Some(share) = reach {
            old["reach"] = named!(share);
        }
        same(old, ui::group_join(&gb, reach));
    }
    same(
        named!({"cmd": "group-decline", "group": api::id(&group)}),
        ui::group_decline(&gb),
    );
    // Sharing the always-on device there or not: from what waits, a new
    // device's ticks, and About the group.
    for share in [false, true] {
        let old = named!({"cmd": "group-reach", "group": api::id(&group), "share": share});
        same(old, ui::share_with(&gb, share));
        same(
            ui::about("group-reach", &gkey, named!({"share": share})),
            ui::share_with(&gb, share),
        );
    }
    // New group, of contacts by their ids (a name may be another's too,
    // D141); and one made for a call, by ids.
    let mut old = named!({"cmd": "group-create", "name": "Choir"});
    old["people"] = Value::List(vec![api::id(P), api::id(Q)]);
    same(old, ui::group_create("Choir", &[p(), q()]));
    let mut old = named!({"cmd": "group-create", "name": "Ana, Bo, Cy", "for_call": true});
    old["people"] = Value::List(vec![api::id(P), api::id(Q)]);
    same(old, ui::call_group_create("Ana, Bo, Cy", &[p(), q()]));
    // Added to a call's group by id; Add people, by id too.
    let mut old = named!({"cmd": "group-add", "group": api::id(&group)});
    old["people"] = Value::List(vec![api::id(P), api::id(Q)]);
    same(old, ui::add_to_group(&gb, &[p(), q()]));
    let mut old = ui::about("group-add", &gkey, named!({}));
    old["people"] = Value::List(vec![api::id(P), api::id(Q)]);
    same(old, ui::add_ids(shown, &[p(), q()]));
    // Keep this group.
    same(
        ui::about(
            "group-set",
            &gkey,
            named!({"name": "Trio", "for_call": false}),
        ),
        ui::keep_call_group(shown, "Trio"),
    );
    // Make admin, Change role… and Take out…, by id.
    let mut old = named!({"cmd": "group-role", "group": api::id(&group), "role": "admin"});
    old["who"] = api::id(P);
    same(old, ui::make_admin_of(&gb, &p()));
    for role in ["owner", "admin", "member", "reader"] {
        let mut old = named!({"cmd": "group-role", "group": api::id(&group), "role": role});
        old["who"] = api::id(P);
        same(old, ui::role_of(&gb, &p(), role));
    }
    let mut old = named!({"cmd": "group-remove", "group": api::id(&group)});
    old["who"] = api::id(P);
    same(old, ui::take_out_of(&gb, &p()));
    // Ask to meet, by id.
    let mut old = named!({"cmd": "group-connect", "group": api::id(&group)});
    old["who"] = api::id(Q);
    same(old, ui::ask_to_meet(&gb, &q()));
    // The note of a move: OK to those another device made, with where each
    // went or not; Seen; Post again.
    let (a, b) = ("aa".repeat(32), "bb".repeat(32));
    let (ab, bb): ([u8; 32], [u8; 32]) = ([0xaa; 32], [0xbb; 32]);
    for went in [Vec::new(), vec![(b.clone(), bb), (a.clone(), ab)]] {
        let moves = vec![api::id(&a), api::id(&b)];
        let mut old =
            named!({"cmd": "group-confirm-move", "group": api::id(&group), "moves": moves});
        if !went.is_empty() {
            let to: Vec<_> = went.iter().map(|(h, _)| api::id(h)).collect();
            old["to"] = named!(to);
        }
        let to: Vec<[u8; 32]> = went.iter().map(|(_, b)| *b).collect();
        same(old, ui::confirm_moves(&gb, &[ab, bb], &to));
    }
    same(
        named!({"cmd": "group-moved-seen", "group": api::id(&group)}),
        ui::moved_seen(&gb),
    );
    same(
        named!({"cmd": "group-post-again", "group": api::id(&group)}),
        ui::post_again(&gb),
    );
    // Who is in it, and its next page; what leaving leaves behind.
    same(
        ui::about("group-members", &gkey, named!({})),
        ui::group_members(&gb),
    );
    let page = iface::GroupMembersReply {
        next: Some(1),
        ..new!(iface::GroupMembersReply {
            group: gb,
            members: Vec::new(),
            name: "Choir".into(),
            more: true
        })
    };
    same(
        named!({"cmd": "group-members", "group": api::id(&group), "after": 1u64}),
        ui::group_members(&gb).next_page(&page).unwrap(),
    );
    same(
        ui::about("group-leaving", &gkey, named!({})),
        ui::leaving_what(&gb),
    );
    // Leaving: plainly, choosing who looks after it, anyway, or both.
    for (admins, anyway) in [
        (vec![], false),
        (vec![p()], false),
        (vec![], true),
        (vec![p(), q()], true),
    ] {
        let mut old = ui::about("group-leave", &gkey, named!({}));
        if !admins.is_empty() {
            old["admins"] = Value::List(admins.iter().map(|a| api::id(&hex::encode(a))).collect());
        }
        if anyway {
            old["anyway"] = named!(true);
        }
        same(old, ui::leave(&gb, &admins, anyway));
    }
    // Back in one left, by its id as text.
    same(
        named!({"cmd": "group-rejoin", "group": group.clone()}),
        ui::rejoin(&gb),
    );
    // Introduce…, and two whom leaving would part, by id; with the name
    // the person introduces them as (D143).
    same(
        named!({"cmd": "introduce", "who": api::id(P), "to": api::id(Q)}),
        ui::introduce_ids(&p(), &q()),
    );
    let mut named_as = ui::introduce_ids(&p(), &q());
    named_as.name = Some("Robert from accounting".into());
    same(
        named!({"cmd": "introduce", "who": api::id(P), "to": api::id(Q), "name": "Robert from accounting"}),
        named_as,
    );
}

/// Members of a shared space who are not contacts are named by their ids,
/// never by a name (round 1220d, "Found on the way" 1: `space-invite`'s
/// `who` "Carl" found nobody): Add as a contact, Withdraw and accepting,
/// an application's space's members, and whom leaving one makes admins.
#[test]
fn members_who_are_not_contacts_are_named_by_their_ids() {
    let gb = gb();
    let space = api::id(&g());
    same(
        named!({"cmd": "space-invite", "space": space.clone(), "who": api::id(P)}),
        ui::space_invite(&gb, &p()),
    );
    same(
        named!({"cmd": "space-invitation-accept", "id": api::id(M)}),
        ui::space_invitation_accept(&m()),
    );
    same(
        named!({"cmd": "space-invitation-withdraw", "id": api::id(M)}),
        ui::space_invitation_withdraw(&m()),
    );
    same(
        named!({"cmd": "app-members", "space": space.clone()}),
        ui::app_members(&gb),
    );
    same(
        named!({"cmd": "app-leave", "space": space.clone()}),
        ui::app_leave(&gb, &[], false),
    );
    let mut old = named!({"cmd": "app-leave", "space": space, "anyway": true});
    old["admins"] = Value::List(vec![api::id(P), api::id(Q)]);
    same(old, ui::app_leave(&gb, &[p(), q()], true));
    // A program's leave, and a copy, answered (D367, D368), and one kept.
    let mut old = named!({"cmd": "app-answer", "id": 4u64, "yes": true, "anyway": true});
    old["admins"] = Value::List(vec![api::id(P)]);
    same(old, crate::asking::leave_it(4, &[p()], true));
    same(
        named!({"cmd": "app-answer", "id": 4u64, "yes": true}),
        crate::asking::leave_it(4, &[], false),
    );
    let mut asked = iface::new!(iface::AppQuestion {
        asks: "share".into(),
        id: 4,
        name: "Lists".into(),
        program: "/usr/bin/lists".into(),
        what: String::new(),
    });
    same(
        named!({"cmd": "app-answer", "id": 4u64, "yes": true, "space": api::id(&g()), "copy": true}),
        crate::asking::copy_to(&asked, &gb),
    );
    asked.asks = "send-copy".into();
    same(
        named!({"cmd": "app-answer", "id": 4u64, "yes": true, "space": api::id(&g())}),
        crate::asking::copy_to(&asked, &gb),
    );
    same(
        named!({"cmd": "app-rename", "space": api::id(&g()), "name": "Baking"}),
        crate::asking::rename(&gb, " Baking "),
    );
    let set = |to: Option<&str>| iface::MyPictureArgs {
        picture: to.map(str::to_owned),
    };
    same(named!({"cmd": "my-picture"}), set(None));
    same(
        named!({"cmd": "my-picture", "picture": "/p/own.jpg"}),
        set(Some("/p/own.jpg")),
    );
    same(named!({"cmd": "my-picture", "picture": ""}), set(Some("")));
    same(
        named!({"cmd": "space-bring-back", "space": api::id(&g())}),
        crate::deleted::bring_back(&gb),
    );
    same(
        named!({"cmd": "space-erase", "space": api::id(&g()), "words": "abandon ability able"}),
        crate::deleted::erase(&gb, " abandon  ability able\n"),
    );
    same(
        named!({"cmd": "deleted-spaces"}),
        iface::DeletedSpacesArgs::new(),
    );
    let of = || ChatId::of_key(P).who();
    same(
        named!({"cmd": "copy-keep", "space": api::id(P), "message": api::id(M)}),
        ui::copy_keep(of(), &m(), None, false),
    );
    same(
        named!({"cmd": "copy-keep", "space": api::id(P), "message": api::id(M), "into": api::id(&g())}),
        ui::copy_keep(of(), &m(), Some(gb), false),
    );
    same(
        named!({"cmd": "copy-keep", "space": api::id(P), "message": api::id(M), "new": true}),
        ui::copy_keep(of(), &m(), None, true),
    );
    let typed = ui::app_leave(&gb, &[p()], false);
    assert!(
        typed
            .admins
            .iter()
            .flatten()
            .all(|a| matches!(a, iface::typed::Reference::Id(_))),
        "never by name"
    );
}

/// What the window asks about a message: a reaction given or taken back,
/// one taken back for everyone, one's own changed, a file that came with
/// one saved; in a person's conversation and a group's, and by a key the
/// old way named as text.
#[test]
fn message_changes_say_what_they_said_by_name() {
    for key in [P.to_owned(), gkey()] {
        let whose = ui::whose_of(ChatId::of_key(&key), &key);
        for text in ["👍", ""] {
            same(
                ui::about("react", &key, named!({"id": api::id(M), "text": text})),
                ui::react_to(whose.clone(), &m(), text),
            );
        }
        same(
            ui::about("delete-message", &key, named!({"id": api::id(M)})),
            ui::delete_message(whose.clone(), &m()),
        );
        same(
            ui::about(
                "edit-message",
                &key,
                named!({"id": api::id(M), "text": "lunch at one?"}),
            ),
            ui::edit_message(whose.clone(), &m(), "lunch at one?"),
        );
        let kept =
            std::path::PathBuf::from("/home/a/.cache/cardinal2-gtk/conversations/x/0/plan.pdf");
        for (index, to) in [
            (0usize, kept),
            (3, std::path::PathBuf::from("/tmp/a photo.jpg")),
        ] {
            same(
                ui::about(
                    "save-attachment",
                    &key,
                    named!({"id": api::id(M), "index": index, "to": to.clone()}),
                ),
                ui::save_attachment(whose.clone(), &m(), index, &to),
            );
        }
    }
    for key in ["g:not hex", "someone"] {
        same(
            ui::about("react", key, named!({"id": api::id(M), "text": "x"})),
            ui::react_to(ui::whose_of(ChatId::of_key(key), key), &m(), "x"),
        );
    }
}

/// Whether a contact can be reached now, and its next page; the
/// introductions waiting, and the answers to one.
#[test]
fn reaching_and_introductions_say_what_they_said_by_name() {
    same(
        ui::about("contact-status", P, named!({})),
        ui::contact_status(ChatId::of_key(P), P),
    );
    // Its next page, after a page a real service cut.
    let page = crate::same_reading::all_captured()
        .iter()
        .filter(|c| c.request == "contact-status")
        .filter_map(|c| {
            iface::typed::read_reply::<iface::ContactStatusArgs>(&c.reply)
                .ok()?
                .ok()
        })
        .find(|r| r.next.is_some())
        .expect("a page of contact-status with more after it");
    same(
        named!({"cmd": "contact-status", "who": api::id(P), "after": page.next.unwrap()}),
        ui::contact_status(ChatId::of_key(P), P)
            .next_page(&page)
            .unwrap(),
    );
    same(
        named!({"cmd": "introductions"}),
        iface::IntroductionsArgs::new(),
    );
    let page = iface::IntroductionsReply {
        next: Some(1),
        ..new!(iface::IntroductionsReply {
            introductions: Vec::new(),
            more: true
        })
    };
    same(
        named!({"cmd": "introductions", "after": 1u64}),
        iface::IntroductionsArgs::new().next_page(&page).unwrap(),
    );
    same(
        named!({"cmd": "introduction-accept", "id": api::id(M)}),
        ui::meet_through(&m()),
    );
    same(
        named!({"cmd": "introduction-decline", "id": api::id(M)}),
        ui::not_meet_through(&m()),
    );
}

/// Every request the window makes of a contact, by the conversation's key
/// as the old way named them (`api::id`): a person's as their id's bytes,
/// anything else as the text it is.
#[test]
fn contact_requests_say_what_they_said_by_name() {
    for key in [P.to_owned(), gkey(), "Ana".to_owned()] {
        let who = ui::who_of(ChatId::of_key(&key), &key);
        let old = |fields: Value| {
            let mut old = fields;
            old["cmd"] = named!("contact");
            old["who"] = api::id(&key);
            old
        };
        for setting in [
            "trust",
            "hosts-only",
            "refuse",
            "unrefuse",
            "name-hosts",
            "no-hosts",
        ] {
            same(
                old(named!({"setting": setting})),
                ui::contact_setting(who.clone(), setting),
            );
        }
        same(
            old(named!({"setting": "no-host", "host": "attic"})),
            ui::no_host(who.clone(), "attic"),
        );
        for from in ["", "/home/a/Pictures/bo.png", "People/Bo/beach.jpg"] {
            same(
                old(named!({"picture": from})),
                ui::contact_picture(who.clone(), from),
            );
        }
        for name in ["", "Bobby"] {
            same(
                old(named!({"name": name})),
                ui::contact_named(who.clone(), name),
            );
        }
        // Introduce as (D143): what this person calls them to others.
        for name in ["", "Robert from accounting"] {
            same(
                old(named!({"public_name": name})),
                ui::contact_public(who.clone(), name),
            );
        }
    }
}

/// Every frame the window sends, the same bytes; and every frame it is
/// sent, read the same.
#[test]
fn frames_both_ways() {
    let format = crate::call::draft_format_bytes(crate::call::VIDEO_FORMAT);
    let f32: [u8; 32] = format.clone().try_into().unwrap();
    let voice = vec![3u8; 8];
    let packet = vec![0x80, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12];
    let out: Vec<(Frame, Vec<u8>)> = vec![
        (
            Frame::Audio {
                audio: packet.clone(),
                from: None,
            },
            iface::AudioFrame {
                audio: packet.clone().into(),
                from: None,
            }
            .message(),
        ),
        (
            Frame::Other {
                frame: packet.clone(),
                format: format.clone(),
                from: None,
                size: None,
            },
            iface::OtherFrame {
                frame: packet.clone().into(),
                format: f32,
                from: None,
                size: None,
            }
            .message(),
        ),
        (
            Frame::Other {
                frame: packet.clone(),
                format: format.clone(),
                from: None,
                size: Some(2),
            },
            iface::OtherFrame {
                frame: packet.clone().into(),
                format: f32,
                from: None,
                size: Some(2),
            }
            .message(),
        ),
        (
            Frame::Camera { on: true },
            iface::CameraFrame { camera: true }.message(),
        ),
        (
            Frame::Camera { on: false },
            iface::CameraFrame { camera: false }.message(),
        ),
        (
            Frame::Viewport {
                width: 640,
                height: 360,
                from: None,
            },
            iface::ViewportFrame {
                width: 640,
                height: 360,
                from: None,
            }
            .message(),
        ),
        (
            Frame::Level {
                level: 1,
                from: voice.clone(),
            },
            iface::LevelFrame {
                level: 1,
                from: records::voice(&voice),
            }
            .message(),
        ),
        (
            Frame::Key {
                from: Some(voice.clone()),
                size: 2,
            },
            iface::KeyFrame {
                from: records::voice(&voice),
                size: 2,
            }
            .message(),
        ),
    ];
    for (old, new) in &out {
        assert_eq!(api::frame_message(old), *new, "{old:?}");
    }
    // What the service sends: sound and pictures from a voice, viewports,
    // what is asked of this window's camera.
    let came: Vec<Vec<u8>> = vec![
        iface::AudioFrame {
            audio: packet.clone().into(),
            from: Some([3; 8]),
        }
        .message(),
        iface::AudioFrame {
            audio: packet.clone().into(),
            from: None,
        }
        .message(),
        iface::OtherFrame {
            frame: packet.clone().into(),
            format: f32,
            from: Some([3; 8]),
            size: Some(1),
        }
        .message(),
        iface::ViewportFrame {
            width: 9,
            height: 16,
            from: Some([3; 8]),
        }
        .message(),
        iface::ViewportFrame {
            width: 0,
            height: 16,
            from: None,
        }
        .message(),
        iface::ViewportFrame {
            width: 70_000,
            height: 16,
            from: None,
        }
        .message(),
        iface::AskedFrame {
            small: true,
            large: false,
        }
        .message(),
        iface::KeyFrame {
            from: None,
            size: 2,
        }
        .message(),
        iface::KeyFrame {
            from: Some([3; 8]),
            size: 1,
        }
        .message(),
        iface::LevelFrame {
            level: 2,
            from: Some([3; 8]),
        }
        .message(),
        iface::CameraFrame { camera: true }.message(),
        cardinal_encoding::Record::new().with(0, 99u64).encode(),
        b"not a record".to_vec(),
    ];
    for msg in &came {
        let old = api::read_frame(msg);
        let new = crate::call::frame_in(msg);
        // What the window does with each: the same.
        let acted = |f: Option<&Frame>| match f {
            Some(Frame::Audio { audio, from }) => format!("audio {audio:?} {from:?}"),
            Some(Frame::Other {
                frame,
                format,
                from,
                size,
            }) => {
                format!("picture {frame:?} {format:?} {from:?} {size:?}")
            }
            Some(Frame::Viewport {
                width,
                height,
                from,
            }) => format!("view {width} {height} {from:?}"),
            Some(Frame::Asked { small, large }) => format!("asked {small} {large}"),
            Some(Frame::Key { from: None, size }) => format!("key {size}"),
            Some(Frame::Key { .. } | Frame::Level { .. } | Frame::Camera { .. }) | None => {
                "nothing".into()
            }
        };
        let acted_typed = match &new {
            Some(iface::Frame::Audio(a)) => {
                format!(
                    "audio {:?} {:?}",
                    a.audio.to_vec(),
                    a.from.map(|f| f.to_vec())
                )
            }
            Some(iface::Frame::Other(o)) => format!(
                "picture {:?} {:?} {:?} {:?}",
                o.frame.to_vec(),
                o.format.to_vec(),
                o.from.map(|f| f.to_vec()),
                o.size
            ),
            Some(iface::Frame::Viewport(v)) => {
                format!(
                    "view {} {} {:?}",
                    v.width,
                    v.height,
                    v.from.map(|f| f.to_vec())
                )
            }
            Some(iface::Frame::Asked(a)) => format!("asked {} {}", a.small, a.large),
            Some(iface::Frame::Key(k)) if k.from.is_none() => format!("key {}", k.size),
            Some(iface::Frame::Key(_) | iface::Frame::Level(_) | iface::Frame::Camera(_))
            | None => "nothing".into(),
        };
        assert_eq!(acted(old.as_ref()), acted_typed, "{msg:?}");
    }
}

/// What the window asks of guardians, of a recovery and in setting up,
/// each shape it builds, as the old way built it: whom they name by the
/// name shown, as text (one that looks like an id among them), and a kept
/// change by the group it moved to, as bytes.
#[test]
fn guardian_and_recovery_requests_say_what_they_said_by_name() {
    for cmd in [
        "guardians",
        "guarding",
        "recover",
        "recovery-sheet",
        "recover-invite",
        "setup-begin",
    ] {
        let old = by_name(&named!({ "cmd": cmd }));
        let typed = match cmd {
            "guardians" => iface::GuardiansArgs::new().encode(),
            "guarding" => iface::GuardingArgs::new().encode(),
            "recover" => iface::RecoverArgs::new().encode(),
            "recovery-sheet" => iface::RecoverySheetArgs::new().encode(),
            "recover-invite" => iface::RecoverInviteArgs::new().encode(),
            _ => iface::SetupBeginArgs::new().encode(),
        };
        assert_eq!(old, typed.unwrap(), "{cmd}");
    }
    // Someone accepted as a guardian is named as `guarding` names them, by
    // name: it lists those who asked by name alone.
    for n in ["Bo", "Bo Smith", P, "", "Élise"] {
        same(
            named!({"cmd": "guarding-accept", "who": n}),
            ui::guarding_accept(n, None),
        );
    }
    // A contact asked to be a guardian, by id; someone guarded, by their
    // identity whole, as `guarding` gives it (a name may be another's too,
    // D141).
    same(
        named!({"cmd": "guardians-ask", "who": api::id(P)}),
        ui::guardians_ask(&p()),
    );
    for whole in [[7u8; 32], [0xe1; 32]] {
        let n = api::id(&hex::encode(whole));
        let w = &whole;
        same(
            named!({"cmd": "guarding-invite", "who": n.clone()}),
            ui::guarding_invite(w),
        );
        same(
            named!({"cmd": "guarding-caution", "who": n.clone()}),
            ui::guarding_caution(w),
        );
        for print in ["apple brick cloud dune ember", "", " two  spaces "] {
            same(
                named!({"cmd": "guarding-never", "who": n.clone(), "fingerprint": print}),
                ui::guarding_never(w, print),
            );
            for understood in [true, false] {
                // As heed built them: a change with its fingerprint where it
                // has one, a recovery with the words typed.
                let mut change = named!({
                    "cmd": "guarding-confirm-change", "who": n.clone(), "understood": understood,
                });
                same(change.clone(), ui::confirm_change(w, None, understood));
                change["fingerprint"] = named!(print);
                same(change, ui::confirm_change(w, Some(print), understood));
                for (cmd, act) in [
                    ("guarding-endorse", model::Heed::Endorse),
                    ("guarding-confirm", model::Heed::Confirm),
                ] {
                    let old = named!({
                        "cmd": if act == model::Heed::Endorse { "guarding-endorse" } else { "guarding-confirm" },
                        "who": n.clone(),
                        "fingerprint": print.trim(),
                        "understood": understood,
                    });
                    assert_eq!(old["cmd"].as_str(), Some(cmd));
                    match act {
                        model::Heed::Endorse => same(old, ui::endorse(w, print.trim(), understood)),
                        _ => same(old, ui::confirm_recovery(w, print.trim(), understood)),
                    }
                }
            }
        }
    }
    for print in ["apple brick cloud dune ember", ""] {
        same(
            named!({"cmd": "guardians-object", "fingerprint": print}),
            ui::guardians_object(print),
        );
    }
    // Choosing: the first take the words, typed as they are; a change none.
    // Contacts by id.
    let who = [p(), q()];
    for (threshold, days) in [(2u64, 7u64), (1, 1), (3, 30)] {
        let mut old =
            named!({"cmd": "guardians-set", "threshold": threshold, "delay": days * 86_400});
        old["who"] = Value::List(vec![api::id(P), api::id(Q)]);
        same(
            old.clone(),
            ui::guardians_set(&who, threshold, days * 86_400, None),
        );
        for words in ["one two three", ""] {
            let mut first = old.clone();
            first["words"] = named!(words);
            same(
                first,
                ui::guardians_set(&who, threshold, days * 86_400, Some(words.to_owned())),
            );
        }
    }
    same(
        named!({"cmd": "guardians-set", "who": Vec::<String>::new(), "threshold": 1u64, "delay": 86_400u64}),
        ui::guardians_set(&[], 1, 86_400, None),
    );
    // Starting, by a guardian's invitation or before any; finishing.
    same(named!({"cmd": "recover-start"}), ui::recover_start(None));
    for code in ["cardinal:AAAA", ""] {
        same(
            named!({"cmd": "recover-start", "code": code}),
            ui::recover_start(Some(code)),
        );
    }
    // Nothing says when the devices were lost (D212): `lost_at` is gone.
    for without in [false, true] {
        let mut old = named!({"cmd": "recover-finish"});
        if without {
            old["without_account"] = named!(true);
        }
        same(old, ui::recover_finish(without));
    }
    // The words written down (D199); a removed device pairs again (D268).
    same(
        named!({"cmd": "recover-words-written"}),
        iface::RecoverWordsWrittenArgs::new(),
    );
    same(named!({"cmd": "pair-again"}), iface::PairAgainArgs::new());
    // The page with a code on show left (D315).
    same(named!({"cmd": "pair-stop"}), iface::PairStopArgs::new());
    // The sheet's way: the key as the person typed it, as text in 3, for
    // the service to read and check (D312); nothing in 4.
    let key = "AB12 CD34-ef56";
    same(
        named!({"cmd": "restore-from-host", "words": "w", "at": "192.168.1.20:7171",
                "key": key}),
        ui::restore_from_host("w", "192.168.1.20:7171", key),
    );
    let sent = cardinal_encoding::Record::decode(
        &ui::restore_from_host("w", "x:1", key).encode().unwrap(),
    )
    .unwrap();
    assert_eq!(sent.get(3).and_then(|k| k.as_text()), Some(key));
    assert_eq!(sent.get(4), None, "the key in bytes is no longer used");
    // Back in touch through a contact already reached, both by id (D244).
    for note in ["", "it's me, new phone"] {
        let mut old = named!({"cmd": "group-connect"});
        old["who"] = api::id(Q);
        if !note.is_empty() {
            old["note"] = named!(note);
        }
        old["via"] = api::id(P);
        same(old, ui::reconnect_via(&p(), &q(), note));
    }
    // A kept change, by the group it moved to; those shown, seen.
    same(
        named!({"cmd": "recover-undo", "to": api::id(&g())}),
        ui::recover_undo(&gb()),
    );
    let other = [7u8; 32];
    for shown in [vec![], vec![gb()], vec![gb(), other]] {
        let to: Vec<_> = shown.iter().map(|t| api::id(&hex::encode(t))).collect();
        same(
            named!({"cmd": "recover-kept-seen", "to": to}),
            ui::kept_seen(&shown, &[]),
        );
    }
    for (name, answers) in [("Ana", ["apple", "brick"]), ("", ["", ""])] {
        let answers = answers.map(str::to_owned);
        same(
            named!({"cmd": "setup-finish", "name": name, "answers": answers}),
            ui::setup_finish(name, &answers),
        );
    }
}

/// What the window asks of its settings, hosting, pairing and invitations,
/// each shape it builds, as the old way built it: a host card's or a
/// device's key, held as hex, as bytes where it is an id's length and as
/// text where it is not, as `api::id` sent it.
#[test]
fn settings_hosting_and_pairing_say_what_they_said_by_name() {
    for cmd in [
        "clip",
        "me",
        "read-markers",
        "bluetooth",
        "router",
        "network",
        "hosting",
        "space-usage",
        "pair-status",
    ] {
        let old = by_name(&named!({ "cmd": cmd }));
        let typed = match cmd {
            "clip" => iface::ClipArgs::new().encode(),
            "me" => iface::MeArgs::new().encode(),
            "read-markers" => iface::ReadMarkersArgs::new().encode(),
            "bluetooth" => iface::BluetoothArgs::new().encode(),
            "router" => iface::RouterArgs::new().encode(),
            "network" => iface::NetworkArgs::new().encode(),
            "hosting" => iface::HostingArgs::new().encode(),
            "space-usage" => iface::SpaceUsageArgs::new().encode(),
            _ => iface::PairStatusArgs::new().encode(),
        };
        assert_eq!(old, typed.unwrap(), "{cmd}");
    }
    // and space-usage's next page, as the crate asks it
    let page = iface::SpaceUsageReply {
        next: Some(1),
        ..new!(iface::SpaceUsageReply {
            spaces: Vec::new(),
            more: true
        })
    };
    same(
        named!({"cmd": "space-usage", "after": 1u64}),
        iface::SpaceUsageArgs::new().next_page(&page).unwrap(),
    );
    for text in ["for my other devices", "", "two\nlines"] {
        same(
            named!({"cmd": "clip-copy", "text": text}),
            ui::clip_copy(text),
        );
    }
    for name in ["Ana", ""] {
        same(
            named!({"cmd": "me", "name": name}),
            iface::MeArgs {
                name: Some(name.to_owned()),
            },
        );
    }
    for on in [true, false] {
        same(
            named!({"cmd": "read-markers", "on": on}),
            iface::ReadMarkersArgs { on: Some(on) },
        );
        same(named!({"cmd": "network", "mine": on}), ui::network_mine(on));
        same(named!({"cmd": "router", "on": on}), ui::router(on, false));
        same(
            named!({"cmd": "router", "on": on, "this_device": true}),
            ui::router(on, true),
        );
    }
    for (nearby, closed) in [(false, false), (true, false), (true, true)] {
        let mode = model::bluetooth_mode(nearby, closed);
        same(
            named!({"cmd": "bluetooth", "mode": mode}),
            ui::bluetooth_set(mode),
        );
    }
    same(named!({"cmd": "history-empty"}), ui::history_empty(None));
    same(
        named!({"cmd": "history-empty", "space": api::id(&g())}),
        ui::history_empty(Some(&gb())),
    );
    for days in [30, 1, 0] {
        same(
            named!({"cmd": "keep-old", "keep": days.to_string()}),
            ui::keep_old(days),
        );
    }
    // A host card's key: a whole identity, its start, or no id at all.
    let whole = hex::encode([0x5a; 32]);
    for who in [whole.as_str(), P, "Grandma", "", "abc"] {
        for devices in [
            vec!["attic".to_owned()],
            vec!["attic".to_owned(), "Saint Joseph".to_owned()],
        ] {
            let list = Value::List(devices.iter().map(Value::from).collect());
            same(
                named!({"cmd": "host-offer", "who": api::id(who), "devices": list, "envelopes": 256u64, "relay_mb": 50u64}),
                ui::host_offer(who, &devices, 256, 50),
            );
        }
        same(
            named!({"cmd": "host-accept", "who": api::id(who)}),
            iface::HostAcceptArgs {
                who: Some(records::held(who)),
            },
        );
        same(
            named!({"cmd": "host-end", "who": api::id(who)}),
            iface::HostEndArgs {
                who: Some(records::held(who)),
            },
        );
        same(
            named!({"cmd": "device-rename", "device": api::id(who), "name": "Ana's phone"}),
            ui::device_rename(who, "Ana's phone"),
        );
    }
    for hosts_only in [false, true] {
        same(
            named!({"cmd": "invite", "hosts_only": hosts_only}),
            ui::invite(hosts_only, ""),
        );
        same(
            named!({"cmd": "invite", "hosts_only": hosts_only, "address": "127.0.0.1:7000"}),
            ui::invite(hosts_only, "127.0.0.1:7000"),
        );
    }
    for code in ["cardinal:AAAA", ""] {
        same(
            named!({"cmd": "accept", "code": code}),
            ui::accept(code, None),
        );
        // Whom of those guarded, by their identity whole.
        let whole = [7u8; 32];
        same(
            named!({"cmd": "accept", "code": code, "for": api::id(&hex::encode(whole))}),
            ui::accept(code, Some(&whole)),
        );
        same(
            named!({"cmd": "pair-type", "code": code}),
            ui::pair_type(code, "", false),
        );
        same(
            named!({"cmd": "pair-type", "code": code, "admin": true}),
            ui::pair_type(code, "", true),
        );
        // The other device's address, typed under Advanced: sent in `at`,
        // as typed less the spaces around it; only spaces, none is sent.
        same(
            named!({"cmd": "pair-type", "code": code}),
            ui::pair_type(code, "  ", false),
        );
        same(
            named!({"cmd": "pair-type", "code": code, "at": "10.8.0.2:41234"}),
            ui::pair_type(code, " 10.8.0.2:41234 ", false),
        );
        same(
            named!({"cmd": "pair-type", "code": code, "at": "[fd00::7]:41234", "admin": true}),
            ui::pair_type(code, "[fd00::7]:41234", true),
        );
    }
    same(named!({"cmd": "pair-show"}), ui::pair_show(""));
    same(
        named!({"cmd": "pair-show", "device": "Ana's laptop"}),
        ui::pair_show("Ana's laptop"),
    );
}

/// Piece 7 and 8 (D206, D147, D249): a move to a stronger suite, of a
/// person's conversation and of a group, by id; starting before anyone
/// signs in, said and asked; the journal started afresh.
#[test]
fn moves_and_this_devices_settings_are_the_same_both_ways() {
    same(
        named!({"cmd": "contact-move", "who": api::id(P), "suite": 2u64}),
        ui::contact_move(&p(), 2),
    );
    same(
        named!({"cmd": "group-move", "group": api::id(&g()), "suite": 2u64}),
        ui::group_move(&gb(), 2),
    );
    for on in [true, false] {
        same(
            named!({"cmd": "starts-at-boot", "on": on}),
            ui::starts_at_boot(on),
        );
    }
    same(
        named!({"cmd": "starts-at-boot"}),
        iface::StartsAtBootArgs::new(),
    );
    same(
        named!({"cmd": "journal-replace"}),
        iface::JournalReplaceArgs::new(),
    );
}

/// This round's (D282, D283, D284, D291, D296): a program's space declined;
/// a guardianship accepted by the id `guarding` gives; a request's own yes,
/// by its id; what the window says of a metered network, alone; and what
/// the person sets aside of steps 5 to 7, and the devices they no longer
/// have or still have.
#[test]
fn this_rounds_requests_are_the_same_both_ways() {
    same(
        named!({"cmd": "app-decline", "space": api::id(&g())}),
        ui::app_decline(&gb()),
    );
    same(
        named!({"cmd": "guarding-accept", "who": api::id(P)}),
        ui::guarding_accept("Bo", Some(&p())),
    );
    same(
        named!({"cmd": "introduction-accept", "id": api::id(M)}),
        ui::meet_through(&m()),
    );
    for metered in [true, false] {
        same(
            named!({"cmd": "conditions", "metered": metered}),
            crate::service::conditions_said(metered),
        );
    }
    for (step, aside) in [(5u8, true), (6, false), (7, true)] {
        same(
            named!({"cmd": "recover-steps", "step": u64::from(step), "set_aside": aside}),
            ui::recover_step_aside(step, aside),
        );
    }
    for had in [true, false] {
        same(
            named!({"cmd": "recover-steps", "device": api::id(P), "had": had}),
            ui::recover_device(&p(), had),
        );
    }
}

/// D293-D295: handing a group on, asked and taken back, and the member's
/// answer; starting it fresh; and what a successor carried of a removed
/// device's, deleted there.
#[test]
fn handing_on_starting_fresh_and_carried_work_are_the_same_both_ways() {
    for ask in [true, false] {
        same(
            named!({"cmd": "group-hand-on", "group": api::id(&g()), "who": api::id(P), "ask": ask}),
            ui::hand_on(&gb(), &p(), ask),
        );
    }
    for yes in [true, false] {
        same(
            named!({"cmd": "group-take-on", "group": api::id(&g()), "yes": yes}),
            ui::take_on(&gb(), yes),
        );
    }
    same(
        named!({"cmd": "group-start-fresh", "group": api::id(&g())}),
        ui::start_fresh(&gb()),
    );
    let carried = iface::CarriedWork {
        group: gb(),
        name: "Garden club".into(),
        messages: vec![m()],
        other: 2,
    };
    let deletions = ui::carried_deletions(&[carried]);
    assert_eq!(deletions.len(), 1);
    same(
        named!({"cmd": "delete-message", "id": api::id(M), "group": api::id(&g())}),
        deletions[0].clone(),
    );
}

/// D305: a removal's preview, and the not-added note put aside.
#[test]
fn a_removal_previewed_and_the_not_added_note_put_aside_are_the_same_both_ways() {
    let key = "0123456789abcdef";
    same(
        named!({"cmd": "remove-device", "who": api::id(key), "preview": true}),
        ui::removal(key, None, None, true),
    );
    same(
        named!({"cmd": "remove-device", "who": api::id(key), "lost": false}),
        ui::removal(key, Some(false), None, false),
    );
    same(
        named!({"cmd": "group-not-added-seen", "group": api::id(&g())}),
        ui::not_added_seen(&gb()),
    );
}
