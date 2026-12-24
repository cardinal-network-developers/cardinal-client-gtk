//! The window: layout A of the design, people on the left and a conversation
//! beside them. Everything here draws what the service said; `refresh` asks
//! again whenever the service says something changed.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use crate::api;
#[cfg(test)]
use crate::api::Value;
#[cfg(test)]
use crate::named;
use adw::prelude::*;
use gtk::accessible::Property;
use gtk::{gdk, gio, glib};

use crate::call::CallAudio;
use crate::camera;
use crate::copies;
use crate::model::{self, Conversation, FileEntry, Heed, Message};
use crate::notices::{self, Notices};
use crate::own_picture;
use crate::programs;
use crate::qr::{self, Qr};
use crate::records::{self, hex, ChatId};
use crate::service::{self, News};
use crate::thumbs;
use crate::times;
use cardinal_interface as iface;
use cardinal_interface::typed::Reference;

#[path = "ui_asking.rs"]
mod asking_ui;
#[path = "ui_deleted.rs"]
mod deleted_ui;
#[path = "ui_own_picture.rs"]
mod own_picture_ui;
#[path = "ui_steps.rs"]
mod steps_ui;
#[path = "ui_storing.rs"]
pub(crate) mod storing_ui;

/// How long a note stays up.
const NOTE_FOR: u64 = 7;
/// The most characters a note's line holds before it goes on to the next.
const NOTE_WIDTH: i32 = 40;
/// How many pixels each square of a QR code takes on screen.
const QR_PIXELS: usize = 4;

#[derive(Clone, Debug, PartialEq)]
enum View {
    /// Nothing chosen yet.
    Nobody,
    /// A conversation, by the person's id.
    Chat(String),
    Files,
    Devices,
    Add,
    /// Network and messages settings.
    Settings,
}

struct State {
    view: View,
    /// The person's own picture (D371), a file on this computer.
    my_picture: Option<String>,
    conversations: Vec<Conversation>,
    /// The folder being shown.
    path: String,
    /// What it is, and what is in it, as the service last said.
    place: model::Place,
    listed: Vec<FileEntry>,
    /// Pictures being fetched to show in a conversation.
    fetching: std::collections::HashSet<std::path::PathBuf>,
    /// How the folder is sorted, whether the folder is shown on disk, and
    /// how much of the person's files this device keeps.
    sort: model::Sort,
    mounted: bool,
    retention: String,
    /// Small pictures of files still to make, one at a time, and whether
    /// one is being made.
    thumbs_to_make: std::collections::VecDeque<Thumb>,
    making_thumbs: bool,
    /// The call page has stepped aside for the rest of the window.
    call_aside: bool,
    /// Who a refusal could be undone for.
    undo: Option<String>,
    refreshing: bool,
    /// Something changed during a refresh.
    stale: bool,
    /// Controls are being set to what the service says, not by the person.
    drawing: bool,
    invitation: Option<String>,
    /// Who to open once the list of people has arrived, and whether to open
    /// what is known of them too.
    opening: Option<(String, bool)>,
    /// How many times in a row the service was looked for and not found.
    gone: u32,
    /// Someone just refused, by what the person calls them, and the groups
    /// where they still see the always-on device's address: asked about
    /// once, here, as part of refusing.
    refused: Option<(String, Vec<iface::GroupShown>)>,
    /// Always-on devices that are new, and whose data they are: the
    /// person is asked once which groups to share each with.
    new_devices: Vec<model::AlwaysOn>,
    /// Every always-on device of this person's, as last listed.
    always_on: Vec<model::AlwaysOn>,
    whose: String,
    /// The last call that ended, as first seen: one that ends while the
    /// window looks is told of, not one from before.
    ended: Option<Option<[u8; 16]>>,
    /// The groups the person ticked or unticked for a new always-on device,
    /// by device and group: news draws the question again, and must not
    /// undo a tick.
    ticked: std::collections::HashMap<(String, [u8; 32]), bool>,
    /// What the person picked in a program's question, by the question's
    /// id, so that news drawing its card again keeps it: the space (D105).
    app_space: std::collections::HashMap<u64, [u8; 32]>,
    /// The window of each message a program proposes that is open, by the
    /// question's id: asked again, it is shown, not opened twice (D318).
    proposing: std::collections::HashMap<u64, gtk::Window>,
    /// The small window of a program's one question that is open (D366),
    /// by the question's id, and the questions whose window has been shown:
    /// each comes up by itself once.
    allowing: std::collections::HashMap<u64, adw::AlertDialog>,
    allow_shown: std::collections::HashSet<u64>,
    /// The same for a share, a copy and a leaving (D367, D368); and those
    /// whose yes is under way, with what is said meanwhile.
    asking: std::collections::HashMap<u64, asking_ui::Open>,
    answering: std::collections::HashMap<u64, String>,
    /// How keeping the copy a message carries goes, by the message.
    keeping: std::collections::HashMap<[u8; 16], crate::asking::Keeping>,
    /// Whom this person hosts and who hosts them, and which of their
    /// devices can host someone (D87), as last listed; none from a service
    /// that cannot say.
    hosting: Option<model::HostingList>,
    /// Who keeps a copy of whose things, and which of this person's
    /// devices can (D331), as last listed.
    storing: Option<iface::StoringReply>,
    /// What `status` last said of the copies of the person's files, what
    /// this device is called, and whether it is full with the only copy of
    /// something (D353); and that the person has seen the last.
    copies: Option<iface::Copies>,
    this_device: Option<String>,
    full: Option<crate::storing::Full>,
    full_seen: bool,
    /// How many copies the person wants, as `copies` last said.
    copies_wanted: Option<iface::CopiesReply>,
    /// Each hosting as a card in the conversation, as this device saw it,
    /// and whose they are (kept under `cardinal2-gtk` in the data directory).
    host_cards: Vec<model::HostCard>,
    host_cards_whose: Option<String>,
    /// The network this device is on, by its router, as last said.
    network: Option<String>,
    /// The conversation's text size, in percent of the system's
    /// (design language §6): this device's, kept in its data directory.
    text_size: u32,
    /// What was written and not sent, per conversation.
    drafts: std::collections::HashMap<String, String>,
    /// Preferences is open: what it shows is asked for.
    prefs_open: bool,
    /// The window is narrow: one pane.
    narrow: bool,
    /// Files is too narrow for its time column, beside Chats or alone.
    files_narrow: bool,
    /// Who is in each group made for a call, and each one offered, by the
    /// group's id, as `group-members` last said: how each is shown, and
    /// which holds just the people wanted.
    call_members: std::collections::HashMap<[u8; 32], Vec<iface::Member>>,
    /// How each group made for a call is shown, by its id: its people, as
    /// this person names them.
    call_names: std::collections::HashMap<[u8; 32], String>,
    /// Who is in the group whose call is under way, and its id.
    call_group: Option<([u8; 32], Vec<iface::Member>)>,
    /// What `watch` told that a window MUST tell (events 5 to 7), each
    /// shown until the person says OK.
    told: Vec<String>,
    /// Invitations to be a contact from a shared space (D324): the
    /// notices `watch` event 8 told, one for each inviter, and what
    /// `space-invitations` last listed, the person's own and theirs.
    invited: crate::invited::Notices,
    space_invitations: Vec<iface::SpaceInvitation>,
    /// The Invitations dialog while it is open, with its list, drawn
    /// again as what is listed changes.
    invitations_open: Option<(adw::Dialog, gtk::Box)>,
    /// The members of an application's space the person took, while their
    /// dialog is open from Preferences › Programs (`app-members`, 236):
    /// drawn again as they, or the person's invitations, change.
    app_members_open: Option<AppMembersOpen>,
    /// The spaces `status` says this device cannot read what is new in.
    locked_you: Vec<iface::SpaceShown>,
    /// What `status` says while it is so, each a card above the chats:
    /// that what the person writes waits, and spaces they own with someone
    /// in them who can no longer be trusted.
    trust_lines: Vec<String>,
    /// The new recovery words this device can no longer read, as the
    /// service words it, until the person says they have them on paper.
    words_unreadable: Option<String>,
    /// The code to help someone come back that is on show: its window, and
    /// what ends it.
    helping: Option<(gtk::Window, [u8; 16])>,
    /// The spaces this device cannot read what is new in, and the members
    /// who say they cannot (`locked-out`), as last asked; and when it was
    /// asked, so that it is not asked on every refresh.
    locked: Option<iface::LockedOutReply>,
    locked_asked: Option<std::time::Instant>,
    /// How many members' notices `locked-out` would list, as `status`
    /// last said (D276): none, and it is not asked.
    locked_notices: Option<u64>,
    /// After a loss: what the review and the removal of a device need.
    after_loss: AfterLoss,
    /// Each space held here by the start of its id, and its kind, as
    /// `status` last said: Storage names the person's own by them.
    space_kinds: Vec<([u8; 8], String)>,
}

/// The page a call takes over.
struct CallPage {
    picture: gtk::Box,
    name: gtk::Label,
    standing: gtk::Label,
    /// What has gone wrong with this computer's sound, if anything.
    trouble: gtk::Label,
    /// Takes the call with voice alone: video comes only after Show video.
    answer: gtk::Button,
    mute: gtk::ToggleButton,
    end: gtk::Button,
    /// Stops showing their video, once shown.
    hide: gtk::Button,
    /// The call's buttons: a row below the call, or while there is video a
    /// compact one over the bottom of the picture that fades when nothing
    /// moves (`compact`).
    buttons: gtk::Box,
    compact: Cell<bool>,
    /// Whether the pointer rests on the row: then it stays.
    row_hover: gtk::EventControllerMotion,
    /// When the pointer last moved over the call, or it was clicked; and
    /// whether the compact row has faded for want of that.
    stirred: Rc<Cell<std::time::Instant>>,
    faded: Rc<Cell<bool>>,
    /// The quiet line that asks before anything of theirs is shown, once
    /// their camera is on: "Ana is sharing video. Show?"; or from a service
    /// from before cameras, "Video from Ana is hidden." and Show video.
    ask_line: gtk::Box,
    ask_says: gtk::Label,
    ask_show: gtk::Button,
    /// The call these answers are for, by id: a new call asks again.
    call_id: RefCell<Option<[u8; 16]>>,
    /// Whether the person said to show others' video on this call.
    shows: Cell<bool>,
    /// Whose cameras are on, of the others on the call, as the service last
    /// said (`model::call_cameras`); none from one from before cameras.
    cameras: RefCell<Option<Vec<model::Camera>>>,
    /// The person said Hide video, and has not turned their camera on since:
    /// others' video waits for their Show.
    hid: Cell<bool>,
    /// Between two, a Show or Hide video said to the service and not yet
    /// answered: another click waits for it.
    answering: Cell<bool>,
    /// The call was started here as a video call: the camera comes on when
    /// it goes live.
    camera_first: Cell<bool>,
    /// The folder shared with the one called, while the call goes on.
    shared: gtk::Button,
    /// Over video, the compact row's own: who, how the call stands, and
    /// Shared files, in place of the lines below the picture.
    row_title: gtk::Box,
    row_name: gtk::Label,
    row_line: gtk::Label,
    row_shared: gtk::Button,
    /// Over video, the call's button to its people in the compact row, in
    /// place of the one below the picture: on a group call Who is in it,
    /// between two Add people.
    row_add: gtk::Button,
    /// Whether that button is offered on this call now, and whether this
    /// person may add people (`draw_group_call`); where it shows follows
    /// the row (`show_add`).
    add_offered: Cell<(bool, bool)>,
    /// The call is in a group: the button is Who is in it, and opens
    /// `people_pop`.
    in_group: Cell<bool>,
    /// Whom the call is with: the person, or the group.
    with: RefCell<Option<ChatId>>,
    /// The sound, while the call is live.
    sound: RefCell<Option<CallAudio>>,
    /// Their video, and this person's, while there is some.
    theirs: gtk::Picture,
    /// Where their video goes: the room for it, kept from the moment a call
    /// with video goes live, with their face in it until a picture comes,
    /// so that nothing moves when it does.
    stage: gtk::Overlay,
    stage_face: gtk::Box,
    /// The call page, which fills the room while there is video.
    page: gtk::Box,
    /// The self-view: the picture this person sends, cut to what those who
    /// see it keep, with in a group the part everyone keeps marked.
    mine_view: gtk::Overlay,
    mine: gtk::Picture,
    reticle: gtk::DrawingArea,
    reticle_at: Rc<Cell<Option<crate::viewport::Crop>>>,
    /// Whether their whole picture is shown, with bars, rather than filling
    /// the room; the person's choice, by clicking it.
    whole: Rc<Cell<bool>>,
    camera: gtk::ToggleButton,
    /// On a group call, the faces shown, each where the layout puts it
    /// (`basics/video.md#groups`).
    faces: gtk::Fixed,
    tiles: RefCell<std::collections::HashMap<crate::faces::Voice, FaceTile>>,
    /// Who each voice on a group call is, as `call` last said.
    voices: RefCell<std::collections::HashMap<crate::faces::Voice, model::CallVoice>>,
    /// While a group call rings: that it is one, who is calling, who else
    /// is in the group, who looks after it, and whether answering joins it.
    group_lines: gtk::Box,
    /// Where the always-on device must be asked about, the two answers.
    reach_answers: gtk::Box,
    answer_share: gtk::Button,
    answer_no_share: gtk::Button,
    /// The call's button to its people below the call, while there is no
    /// video: on a group call Who is in it, between two Add people.
    add: gtk::Button,
    /// On a group call, the list Who is in it opens, over the call: the
    /// group as it is shown; who is in it, each with their role mark, on
    /// the call or with Ring; Add people, and under it who may, where this
    /// person may not.
    people_pop: gtk::Popover,
    people_title: gtk::Label,
    people: gtk::Box,
    people_drawn: RefCell<String>,
    people_add: gtk::Button,
    add_why: gtk::Label,
    /// The ring shown joins a group only offered (`joins`): answering says
    /// so, with `join`.
    joins: Cell<bool>,
}

/// One face of a group call: their newest picture, cut to fill it, or
/// their picture or initial in its place until one comes; named along the
/// bottom, and marked when pinned.
struct FaceTile {
    root: gtk::Overlay,
    picture: gtk::Picture,
    waiting: gtk::Box,
    name: gtk::Label,
    /// Who the face was last drawn as, and the size of what waits.
    named: RefCell<Option<(Option<model::CallVoice>, i32)>>,
    pin: gtk::Label,
    rect: Cell<Option<(i32, i32, i32, i32)>>,
    frame: RefCell<Option<crate::camera::Frame>>,
}

/// What a person's hosting part was drawn from: who they are, what they
/// are called, whether trusted, whether open, and the list.
type HostingDrawn = (
    String,
    String,
    bool,
    bool,
    Option<model::HostingList>,
    Option<iface::StoringReply>,
);

/// Whose members were drawn: the conversation, whether it is open, this
/// person's role there, and who is in it.
type MembersDrawn = (String, bool, String, Vec<iface::Member>);

/// The hosting cards among the messages were drawn from: the
/// conversation, the cards, and the lines said of them.
type HostCardsDrawn = (String, Vec<model::HostCard>, Vec<String>);

/// The ticks of a dialog, each with whom it is for.
type Ticked<T> = Rc<RefCell<Vec<T>>>;

struct Chat {
    /// Their picture, beside their name above the conversation.
    face: gtk::Box,
    /// The folder shared with the person, which is the same space.
    shared: gtk::Button,
    call: gtk::Button,
    /// A call with this person's camera on from the start: their choice.
    video_call: gtk::Button,
    title: gtk::Label,
    standing: gtk::Label,
    /// Under the name of someone their guardians recovered, as the service
    /// says it.
    recovered: gtk::Label,
    /// Under the name of someone whose device speaks a Cardinal this one
    /// cannot read, as the service says it; it clears once they sync.
    unreadable: gtk::Label,
    /// Under the name of someone this device knows to be contested or
    /// frozen, as the service says it, and of someone the device this
    /// person met them through was removed from (D199).
    trust: gtk::Label,
    /// Above the field in a group: whom nothing connects this person to
    /// there, as their own device finds it (D89).
    no_route: gtk::Label,
    /// Under a group's name: that it moved on, ended, or holds back what
    /// this person wrote, as the service says.
    moves: gtk::Box,
    /// The field and what is above it: not shown where nothing can be
    /// written.
    compose: gtk::Box,
    /// In its place for a reader, who cannot write.
    reading: gtk::Label,
    /// This person's role in the group shown, by its id, as the service
    /// last listed its members.
    my_role: RefCell<(String, String)>,
    empty: gtk::Label,
    scroller: gtk::ScrolledWindow,
    /// The conversation: a list whose rows are its messages and cards,
    /// each one item to the keyboard and a screen reader.
    messages: gtk::ListBox,
    /// How many of the messages shown, the oldest, have no row yet: the
    /// newest are drawn first, and the rest as the window has time.
    undrawn: Cell<usize>,
    /// Counts what [`fill`] draws for, so that one left behind ends.
    filling: Cell<u64>,
    /// What each conversation last showed, its newest page, and whether
    /// anything is older: shown at once when it is opened again, and then
    /// brought up to date.
    kept: RefCell<std::collections::HashMap<String, (Vec<Message>, bool)>>,
    /// The number of the last asking for messages, and of the last drawn:
    /// an answer later than a newer one is not drawn over it.
    asked: Cell<u64>,
    drawn: Cell<u64>,
    /// What each conversation was marked read at: its count of unread and
    /// its last message, as the list said them then ([`model::mark_again`]).
    marked: RefCell<std::collections::HashMap<String, model::MarkedAt>>,
    /// Whose members are drawn, and from what: the conversation and its
    /// name, whether it
    /// is open, this person's role there, and who is in it.
    members_drawn: RefCell<Option<MembersDrawn>>,
    /// The members of the group shown, as asked before its messages were
    /// drawn, for Details to draw without asking again.
    members_now: RefCell<Option<([u8; 32], Vec<iface::Member>)>>,
    /// Each member of the group shown, and how the group names them, for
    /// its messages' writers.
    writers: RefCell<Vec<(iface::Member, model::MemberNamed)>>,
    /// The hosting cards among the messages, and what they were drawn from.
    host_cards: RefCell<Vec<gtk::Widget>>,
    host_cards_drawn: RefCell<Option<HostCardsDrawn>>,
    entry: crate::writing::Writing,
    send: gtk::Button,
    about: gtk::ToggleButton,
    /// The conversation's face, name and presence, in the header bar.
    head: gtk::Box,
    /// Details beside the conversation, or over it when narrow.
    panel: adw::OverlaySplitView,
    /// "Text size 130% · Reset", for a moment.
    size_pill: gtk::Revealer,
    size_says: gtk::Label,
    size_reset: gtk::Button,
    size_gen: Cell<u32>,
    panel_title: gtk::Label,
    name: adw::EntryRow,
    /// The name they gave themselves, where it differs.
    their_row: adw::ActionRow,
    /// Introduce as: the name this person gives them to others (D143).
    public: adw::EntryRow,
    /// Whose name the Introduce as field was last given, and what it was.
    public_named: RefCell<(String, String)>,
    /// Same name as …, where a warning stands (D141).
    same_row: adw::ActionRow,
    /// Their names, every one with whose it is (`names`).
    names_row: adw::ActionRow,
    /// The hero at the top of Details.
    hero_name: gtk::Label,
    hero_presence: gtk::Label,
    hero_call: gtk::Button,
    hero_call_box: gtk::Box,
    hero_video: gtk::Button,
    hero_video_box: gtk::Box,
    hero_files: gtk::Button,
    hero_files_box: gtk::Box,
    /// Shared files: the conversation's folder in Files, for a person and
    /// for a group (D88).
    shared_row: adw::ActionRow,
    group_shared_row: adw::ActionRow,
    /// Keeping in touch: a line per direction, and Introduce.
    hosting_rows: gtk::ListBox,
    /// Details, and Connection one level down.
    details_nav: adw::NavigationView,
    /// What Details is scrolled in: back at its top for someone else.
    details_scroll: gtk::ScrolledWindow,
    connection_row: adw::ActionRow,
    conn_state: gtk::Label,
    /// The space suite of a person's conversation, beneath Connection,
    /// and of a group, with Move to a stronger suite… where one is
    /// offered (D206).
    suite_row: adw::ActionRow,
    move_suite: gtk::Button,
    group_suite_row: adw::ActionRow,
    group_move_suite: gtk::Button,
    /// Where a moved conversation's parts meet (D225): the dividers of
    /// the conversation on show, by its key, and those after its last
    /// message.
    dividers: RefCell<(String, Vec<model::PartDivider>)>,
    /// The cards drawn under messages of the conversation shown, by the
    /// message: a letter's subject and a link, with what opens it here
    /// (`basics/links.md`, `basics/mail.md`).
    cards: RefCell<(String, Cards)>,
    /// What opens the copies kept in it here (D368), by their application;
    /// and which desktop entry starts each program, as found.
    openers: RefCell<asking_ui::Openers>,
    /// What the cards of copies in it were last drawn from, beside their
    /// messages.
    copies_drawn: RefCell<Vec<asking_ui::Drawn>>,
    starts: RefCell<(String, std::collections::HashMap<String, Option<String>>)>,
    moved_end: gtk::Box,
    /// Back to the name they gave themselves.
    clear_name: gtk::Button,
    /// The picture this person sees for them, and what changes it.
    picture: gtk::Box,
    set_picture: gtk::Button,
    clear_picture: gtk::Button,
    /// Whose it is, and to make theirs one's own for them (D371).
    whose_picture: gtk::Label,
    use_picture: gtk::Button,
    /// Whose name the field was last given, and what it was, so a person's
    /// typing is not undone by news.
    named: RefCell<(String, String)>,
    direct: gtk::CheckButton,
    hosts_only: gtk::CheckButton,
    /// "Let others reach you through them".
    reach_through: adw::SwitchRow,
    told_nothing: gtk::Label,
    /// Whether they are told where this person's always-on devices are
    /// (D75), each one named to them, and what is said under it.
    hosts: gtk::Box,
    tell_where: gtk::CheckButton,
    named_list: gtk::Box,
    said_no: gtk::Label,
    /// Whether their devices can be reached now, and whether this device
    /// keeps in touch with them as a neighbour (D86), as `contact-status`
    /// says.
    reach_now: gtk::Label,
    neighbour: gtk::Label,
    /// Hosting them, or being hosted by them (D87): only for a trusted
    /// contact, and where the service can say.
    hosting: gtk::Box,
    hosting_list: gtk::Box,
    /// What the hosting part was last drawn from.
    hosting_drawn: RefCell<Option<HostingDrawn>>,
    refuse: gtk::Button,
    /// The panel for a person, and the one for a group.
    person: gtk::Box,
    group: gtk::Box,
    members: gtk::Box,
    add_people: gtk::Button,
    /// In a group made for a call, for its owner and admins.
    keep: gtk::Button,
    /// Whether the group's people have where this person's always-on
    /// device is: the same choice as when joining, later. It is shown,
    /// with the line under it, only where there is one to share.
    share_here: gtk::CheckButton,
    /// Under it: a yes that waits for the always-on device.
    share_waits: gtk::Label,
    /// And whose devices a yes names besides the person's own: those of
    /// contacts who keep their messages (D328).
    share_names: gtk::Label,
    sharing: gtk::Box,
    /// For the group's owner and admins: whether their devices introduce
    /// people who ask, unasked (D167). Shown only where the service says.
    introduce_unasked: adw::SwitchRow,
    leave: gtk::Button,
    /// Beneath the members: whom the owner asked to take the group on,
    /// with Withdraw (D293), and whom this person added that a move left
    /// out, with Add again (D295).
    handing: gtk::Box,
    /// To the owner: Start fresh… (D294).
    start_fresh: gtk::Button,
    /// How the two met.
    met: gtk::Label,
    introduce: adw::ActionRow,
    /// A code for them to come back with, having lost every device (D341).
    help_back: gtk::Button,
    /// The view follows the newest message.
    pinned: Cell<bool>,
    /// The messages the list was drawn from; none where it is to be drawn
    /// again whatever comes, as for another conversation. An empty one is
    /// a conversation drawn with no messages, not one not drawn.
    shown: RefCell<Option<Vec<Message>>>,
    /// How many of the newest messages are asked for, for the conversation
    /// whose id is beside it: a page more each time the person scrolls to
    /// the top, where `older` says there are more.
    wanted: RefCell<(String, usize)>,
    older: Cell<bool>,
    /// Above the field: what is being answered or changed.
    doing: gtk::Box,
    doing_says: gtk::Label,
    doing_stop: gtk::Button,
    /// The message being answered.
    /// The message a reply answers, by its id.
    replying: RefCell<Option<[u8; 16]>>,
    /// The message of this person's being changed.
    editing: RefCell<Option<[u8; 16]>>,
    /// What the "+" beside the field offers: a photo taken now (only
    /// where there is a camera), one from the pictures, or any file.
    attach_pop: gtk::Popover,
    take_photo: gtk::Button,
    pick_photo: gtk::Button,
    pick_any: gtk::Button,
    /// Above the field: the files that go with the next message.
    attached: gtk::Box,
    attached_says: gtk::Label,
    attached_stop: gtk::Button,
    attaching: RefCell<Vec<String>>,
}

struct Files {
    title: gtk::Label,
    note: gtk::Label,
    add: gtk::Button,
    new_folder: gtk::Button,
    open: gtk::Button,
    /// What was deleted from the folder shown, to bring back.
    deleted: gtk::Button,
    /// In a folder shared with someone: the conversation with them.
    talk: gtk::Button,
    /// Where the folder is, each step a place to go and to drop on.
    crumbs: gtk::Box,
    /// The line of it, with `talk`: shown inside a folder.
    crumbs_line: gtk::Box,
    search: gtk::SearchEntry,
    /// Above the list, what it can be sorted by.
    by_name: gtk::Button,
    by_time: gtk::Button,
    by_size: gtk::Button,
    list: gtk::ListBox,
    two: gtk::Label,
    /// The whole page: files from this computer dropped anywhere on it go
    /// into the folder shown.
    page: gtk::ScrolledWindow,
    /// What the steps and the rows were last drawn from. They are drawn
    /// again only when that changes: a row taken away under the pointer
    /// loses the click on it, and what is being dragged to it.
    crumbs_drawn: RefCell<String>,
    drawn: RefCell<String>,
    /// Small pictures whose files could not be read yet, asked for again as
    /// the folder is next looked at.
    thumbs_wait: RefCell<Vec<Thumb>>,
}

struct Devices {
    /// The name this person gives themselves, and what changes it: in
    /// Preferences › General › Profile, not on this page.
    you: adw::ActionRow,
    change_you: gtk::Button,
    /// Beside it, the person's own picture (D371).
    picture: own_picture_ui::Line,
    copies: gtk::Label,
    list: gtk::Box,
    /// What the list was last drawn from, so that its buttons stay under
    /// the pointer until that changes.
    list_drawn: RefCell<String>,
    code: gtk::Entry,
    add: gtk::Button,
    /// The power the device added joins at, chosen here, on the side that
    /// types the code: ticked, it can manage the person's other devices.
    add_admin: gtk::CheckButton,
    /// The new device's address, under Advanced (`pair-type`, `at`).
    add_at: gtk::Entry,
    said: gtk::Label,
    /// Who this person's guardians are, and what to do about them: ask
    /// someone, choose them, or change them.
    guardians: gtk::Label,
    ask_guardians: gtk::Button,
    choose_guardians: gtk::Button,
    /// Who was asked and has not answered, and who accepted and can be
    /// chosen.
    ready: gtk::Label,
    /// Each change of guardians under way, waiting for the guardians in
    /// office.
    changing: gtk::Box,
    /// A recovery of this person's identity under way, if any.
    recovering: gtk::Box,
    /// The people this person guards, and those who asked them to.
    guarding: gtk::Box,
    /// What the guardians part was last drawn from, so that it is drawn
    /// again only when that changes.
    drawn: RefCell<String>,
}

/// The approvals last drawn, and which of their spaces the person may leave.
type ApprovalsDrawn = (Vec<iface::ApprovalShown>, Vec<Mine>);

/// Network settings and the read-marker setting.
struct SettingsPage {
    /// The page of guardians, for a test or a link to open on.
    recovery_page: adw::PreferencesPage,
    /// Starts before anyone signs in (`starts-at-boot`), and how its
    /// secrets are kept, as the reply says; hidden where the service
    /// does not answer it.
    boot_row: adw::ActionRow,
    boot: gtk::Switch,
    boot_said: gtk::Label,
    network: gtk::Label,
    router: gtk::Label,
    mine_row: adw::ActionRow,
    mine: gtk::Switch,
    everywhere: gtk::Switch,
    this_device: gtk::Switch,
    read_markers_row: adw::ActionRow,
    read_markers: gtk::Switch,
    /// Bluetooth (D74): shown where the service has it.
    bluetooth: adw::PreferencesGroup,
    nearby: gtk::Switch,
    closed_too_row: adw::ActionRow,
    closed_too: gtk::Switch,
    /// Why it cannot be used, or that it is on.
    bluetooth_said: gtk::Label,
    /// What this device holds of each space (D85), where the service says.
    storage: adw::PreferencesGroup,
    storage_page: adw::PreferencesPage,
    /// Above it: how many copies there are, and for each other.
    storing: storing_ui::Page,
    /// "Files X, history Y, log Z", in all.
    storage_total: gtk::Label,
    storage_spaces: gtk::Box,
    retention: gtk::Label,
    keep_days: gtk::SpinButton,
    keep: gtk::Button,
    empty_all: gtk::Button,
    storage_said: gtk::Label,
    /// Whom this person hosts and who hosts them (D87), where the service
    /// says.
    hosting: adw::PreferencesGroup,
    hosting_list: gtk::Box,
    /// What the list was last drawn from.
    hosting_drawn: RefCell<Option<Option<model::HostingList>>>,
    /// The programs the person allowed, by what each may see (D105).
    /// Each program and what it has of each application (D366), and what
    /// that was last drawn from.
    programs: adw::PreferencesGroup,
    programs_list: gtk::Box,
    programs_drawn: RefCell<Option<Vec<programs::ProgramShown>>>,
    /// What programs keep of the person's, to leave, and as last drawn.
    yours: adw::PreferencesGroup,
    yours_list: gtk::Box,
    yours_drawn: RefCell<Vec<Mine>>,
    approvals: adw::PreferencesGroup,
    approvals_list: gtk::Box,
    approvals_drawn: RefCell<Option<ApprovalsDrawn>>,
    /// Beside them, what the person joined for their programs (D320), with
    /// Revoke and Leave (D321).
    taken: adw::PreferencesGroup,
    taken_list: gtk::Box,
    taken_drawn: RefCell<Option<Vec<iface::AppTaken>>>,
    /// Those of them nobody else is in.
    taken_standing: RefCell<Vec<Standing>>,
    /// What was deleted, and is not erased here yet (D369).
    deleted: deleted_ui::Page,
    /// Text size in conversations, with its preview.
    text_size: Option<gtk::Scale>,
}

struct Add {
    /// Whom the invitation is for, as the person calls them (D110).
    meant_for: gtk::Entry,
    /// "Your invitation (for Bob) is ready."
    ready: gtk::Label,
    hosts_only: gtk::CheckButton,
    address: gtk::Entry,
    /// "Advanced", which holds the address.
    advanced: gtk::Expander,
    /// Why no invitation was made, on the page, in full.
    refused: gtk::Label,
    make: gtk::Button,
    made: gtk::Box,
    code: gtk::Label,
    copy: gtk::Button,
    show_qr: gtk::Button,
    /// The raw code, hidden until asked for.
    show_code: gtk::Button,
    qr: gtk::DrawingArea,
    /// From where the invitation works, and what could make it work from
    /// anywhere (D348); and what the one shown was made of, to make it
    /// again.
    reach: gtk::Box,
    made_of: RefCell<(bool, String, String)>,
    page: gtk::ScrolledWindow,
    accept: gtk::Entry,
    connect: gtk::Button,
    said: gtk::Label,
    /// Ends waiting for someone who is not on; and the wait itself, by a
    /// number: one whose number has gone ends.
    stop: gtk::Button,
    using: Cell<u64>,
}

/// First-time setup, in steps.
struct Setup {
    steps: gtk::Stack,
    name: gtk::Entry,
    begin: gtk::Button,
    add_device: gtk::Button,
    /// Adding this device to the person's others: what to call it.
    device: gtk::Entry,
    show_code: gtk::Button,
    /// Back to the start from the device's name.
    device_back: gtk::Button,
    words: gtk::Grid,
    written: gtk::Button,
    first_asks: gtk::Label,
    first: gtk::Entry,
    second_asks: gtk::Label,
    second: gtk::Entry,
    finish: gtk::Button,
    said: gtk::Label,
    /// What to do with the code, and the code: hidden, with its
    /// addresses, once its pairing failed.
    pair_how: gtk::Label,
    code: gtk::Label,
    /// This device's addresses, under Advanced (`pair-show`, `addrs`).
    addrs_more: gtk::Expander,
    addrs: gtk::Box,
    joining: gtk::Label,
    /// Back to the start, the code on show stopped (`pair-stop`, D315);
    /// where pairing failed, a new code beside it; and what the service
    /// said where it would not stop.
    pair_back: gtk::Button,
    pair_new: gtk::Button,
    pair_said: gtk::Label,
    /// Each time a code is followed, a new number: a loop following one
    /// whose number has gone ends. Whether one is followed now, and the
    /// code the person left, which is not taken up again.
    follow: Cell<u64>,
    following: Cell<bool>,
    left: RefCell<Option<String>>,
    /// Lost every device: guardians help the person back, starting from a
    /// guardian's recovery invitation, or the recovery sheet does.
    lost: gtk::Button,
    /// Which of the seven steps a page is (clients.md, "Recovery, step by
    /// step"): step 1's, and steps 2 and 3's, which share a page.
    recover_step: gtk::Label,
    reading_step: gtk::Label,
    reading_title: gtk::Label,
    /// Step 3: the guardians' delay runs, and nothing needs doing.
    wait_says: gtk::Label,
    recover_invitation: gtk::Entry,
    recover_start: gtk::Button,
    /// A guardian beside the person: an invitation made here, before any
    /// guardian's was used.
    here_first: gtk::Button,
    recover_said: gtk::Label,
    recover_back: gtk::Button,
    /// The five words the person reads to each guardian, and how far the
    /// recovery has come.
    fingerprint: gtk::Label,
    progress: gtk::Box,
    /// Shown once the recovery is in effect: Finish. Nothing is asked of
    /// when the devices were lost: the review after it replaces that (D212).
    finishing: gtk::Box,
    recover_finish: gtk::Button,
    finish_said: gtk::Label,
    /// More guardians: their invitation, or one made here for a guardian
    /// who is here.
    another_code: gtk::Entry,
    another: gtk::Button,
    invite_here: gtk::Button,
    new_words: gtk::Grid,
    recovered: gtk::Button,
    /// The rest of the steps: the sheet's way, step 4's proof, steps 5 to
    /// 7, and a removed device's offer to pair again.
    more: steps_ui::Pages,
    /// Sets the service said the guardians gave back, as last asked.
    held: RefCell<u64>,
    /// A finish is under way.
    busy: Cell<bool>,
}

/// What a lost device did in the person's groups that stands: the changes,
/// and those it added.
type Kept = (Vec<iface::KeptChange>, Vec<iface::KeptMember>);

struct Ui {
    app: gtk::Application,
    window: adw::ApplicationWindow,
    /// The window is one pane wide.
    one_pane: adw::Breakpoint,
    /// Files is too narrow for its time column.
    files_narrow: adw::Breakpoint,
    /// Preferences, a dialog of its own (Ctrl+,).
    prefs: adw::PreferencesDialog,
    /// Notes for a moment, at the bottom (`say`).
    toasts: adw::ToastOverlay,
    /// The note on show, so a newer one replaces it.
    toast: RefCell<Option<adw::Toast>>,
    /// Chats beside the page, or one of them when narrow.
    split: adw::NavigationSplitView,
    /// The window as a whole: the two panes, setup, or "isn't running".
    whole: gtk::Stack,
    /// The page's title in the content's header bar, or the chat's head.
    header_title: gtk::Stack,
    page_title: adw::WindowTitle,
    /// At one pane's width, the conversation's Call, Video and Details.
    head_more: gtk::MenuButton,
    /// "No chats yet", with Invite someone.
    no_chats: adw::StatusPage,
    /// Beneath the chats: groups this person left and may come back to,
    /// which they owned or looked after (D89), each with Rejoin.
    left_groups: gtk::Box,
    /// What that was last drawn from.
    left_drawn: RefCell<Vec<model::Rejoin>>,
    invite_first: gtk::Button,
    network_close: gtk::Button,
    /// What the desktop is told of new messages and calls.
    notices: RefCell<Notices>,
    /// Above the page, while the call has stepped aside: who it is with,
    /// and the way back to it.
    call_bar: gtk::Box,
    call_bar_says: gtk::Label,
    call_bar_back: gtk::Button,
    /// Above the page, quietly: "Is this your network?" (D76).
    network_bar: gtk::Box,
    network_yes: gtk::Button,
    network_no: gtk::Button,
    /// Above the page after a loss: the group changes the person's lost
    /// devices made that stand, to undo (D84), and those they added who
    /// stay (D338).
    kept_bar: gtk::Box,
    /// What the bar shows, as the service last listed it.
    kept_shown: RefCell<Kept>,
    search: gtk::SearchEntry,
    waiting: gtk::Box,
    people: gtk::ListBox,
    /// Under Calls: the groups made for a call, and those offered.
    calls_box: gtk::Box,
    calls: gtk::ListBox,
    calls_drawn: RefCell<String>,
    places: gtk::ListBox,
    sync: gtk::Label,
    /// Changes in the folder that could not be saved, where there are any.
    not_saved: gtk::Label,
    /// Files put back after Cardinal stopped while they were being saved.
    recovered_files: gtk::Label,
    /// How many spaces wait for the person's review, until none (D243).
    review: gtk::Button,
    /// After a recovery, while steps 5 to 7 are left and the person went to
    /// their conversations: what is left, leading back to them.
    getting_back: gtk::Button,
    stack: gtk::Stack,
    away: gtk::Label,
    /// The page it is on, whose title says whether a service answers.
    away_page: adw::StatusPage,
    /// That the service is late with an answer.
    late: gtk::Label,
    /// The look at the service under way, and when it began: one that is
    /// late is let go of when what it asks about is left ([`leave_look`]).
    look: RefCell<Option<(glib::JoinHandle<()>, std::time::Instant)>>,
    chat: Chat,
    files: Files,
    devices: Devices,
    settings: SettingsPage,
    add: Add,
    setup: Setup,
    calling: CallPage,
    state: RefCell<State>,
}

fn label(text: &str, classes: &[&str]) -> gtk::Label {
    let l = gtk::Label::new(Some(text));
    l.set_xalign(0.0);
    l.set_wrap(true);
    l.set_wrap_mode(gtk::pango::WrapMode::WordChar);
    for c in classes {
        l.add_css_class(c);
    }
    l
}

fn one_line(text: &str, classes: &[&str]) -> gtk::Label {
    let l = label(text, classes);
    l.set_wrap(false);
    l.set_ellipsize(gtk::pango::EllipsizeMode::End);
    l
}

fn column(spacing: i32) -> gtk::Box {
    gtk::Box::new(gtk::Orientation::Vertical, spacing)
}

fn row(spacing: i32) -> gtk::Box {
    gtk::Box::new(gtk::Orientation::Horizontal, spacing)
}

/// Where a pairing code is typed: the other device's address, under a
/// closed "Advanced", for when this device cannot find it.
fn pair_at_field() -> (gtk::Expander, gtk::Entry) {
    let inner = column(6);
    inner.append(&label(model::PAIR_AT_SAYS, &["dim-label"]));
    let at = gtk::Entry::new();
    at.set_placeholder_text(Some(model::PAIR_AT_PLACEHOLDER));
    at.update_property(&[Property::Label("The other device's address")]);
    inner.append(&at);
    let more = gtk::Expander::new(Some("Advanced"));
    more.set_child(Some(&inner));
    (more, at)
}

/// Where a pairing code is shown: this device's addresses, under a closed
/// "Advanced", each on a line of its own to copy. Filled by
/// [`show_pair_addrs`].
fn pair_addrs_field() -> (gtk::Expander, gtk::Box) {
    let lines = column(4);
    let more = gtk::Expander::new(Some("Advanced"));
    more.set_child(Some(&lines));
    (more, lines)
}

fn show_pair_addrs(lines: &gtk::Box, addrs: &[String]) {
    while let Some(c) = lines.first_child() {
        lines.remove(&c);
    }
    let said = model::pair_addrs_lines(addrs);
    let given = said.len() > 1;
    for (i, line) in said.iter().enumerate() {
        if given && i > 0 {
            let l = label(line, &["mono"]);
            l.set_selectable(true);
            lines.append(&l);
        } else {
            // Bounded, as the recovery pages' words are: the page is
            // measured at the words' own width, and a line that wraps
            // more where the page is narrower ran into Back below it.
            let l = label(line, &["dim-label"]);
            l.set_max_width_chars(WORDS_WIDE);
            lines.append(&l);
        }
    }
}

fn margins(w: &impl IsA<gtk::Widget>, top: i32, side: i32) {
    w.set_margin_top(top);
    w.set_margin_bottom(top);
    w.set_margin_start(side);
    w.set_margin_end(side);
}

fn icon_button(icon: &str, name: &str) -> gtk::Button {
    let b = gtk::Button::from_icon_name(icon);
    b.set_tooltip_text(Some(name));
    b.update_property(&[Property::Label(name)]);
    b.add_css_class("flat");
    b
}

/// An item of a menu: an icon and words, flat.
fn menu_item(words: &str, icon: &str) -> gtk::Button {
    let line = row(10);
    line.append(&gtk::Image::from_icon_name(icon));
    line.append(&label(words, &[]));
    let b = gtk::Button::new();
    b.set_child(Some(&line));
    b.add_css_class("flat");
    b.update_property(&[Property::Label(words)]);
    note_words(&b, words);
    b
}

/// The label of a choice, wrapped.
fn choice(text: &str) -> gtk::CheckButton {
    let b = gtk::CheckButton::new();
    let l = label(text, &[]);
    b.set_child(Some(&l));
    b
}

/// A page of the window: a column 600 px wide at most (design language
/// §7), scrolled.
fn page() -> (gtk::ScrolledWindow, gtk::Box) {
    let inner = column(18);
    margins(&inner, 18, 12);
    let clamp = adw::Clamp::builder()
        .maximum_size(600)
        .child(&inner)
        .build();
    let s = gtk::ScrolledWindow::builder()
        .hscrollbar_policy(gtk::PolicyType::Never)
        .vexpand(true)
        .hexpand(true)
        .child(&clamp)
        .build();
    (s, inner)
}

fn avatar(text: &str, size: i32) -> gtk::Label {
    let a = gtk::Label::new(Some(text));
    a.set_size_request(size, size);
    // The initial is about 0.42 of the circle, in pixels: it grows with
    // the circle, not with the text size (design language §7).
    let attrs = gtk::pango::AttrList::new();
    attrs.insert(gtk::pango::AttrSize::new_size_absolute(
        (f64::from(size) * 0.42 * f64::from(gtk::pango::SCALE)) as i32,
    ));
    a.set_attributes(Some(&attrs));
    a.set_halign(gtk::Align::Center);
    a.set_valign(gtk::Align::Center);
    a.add_css_class("avatar");
    a
}

/// Someone's picture: the one this person set for them, where there is
/// one and it is on this computer, and else their initial.
fn face(initial: &str, picture: Option<&str>, size: i32) -> gtk::Widget {
    // The middle square of it, so that the face is round and exactly the
    // size asked, centred where it is put, whatever the picture's shape: a
    // picture wider than tall would otherwise ask for its own width. One
    // that is not here, or cannot be opened, is as none.
    let file = picture.map(std::path::Path::new).filter(|p| p.is_file());
    let Some(texture) = file.and_then(|f| square_of(f, size)) else {
        let a = avatar(initial, size);
        if size >= 96 {
            a.add_css_class("large");
        }
        return a.upcast();
    };
    let pic = gtk::Image::from_paintable(Some(&texture));
    pic.set_pixel_size(size);
    pic.set_size_request(size, size);
    pic.set_halign(gtk::Align::Center);
    pic.set_valign(gtk::Align::Center);
    pic.set_overflow(gtk::Overflow::Hidden);
    pic.add_css_class("avatar");
    pic.add_css_class("face");
    pic.upcast()
}

/// The middle square of the picture in `file`, twice `size` across at most
/// (for a screen of two pixels to a point), read no larger than it needs;
/// none of one that says it is larger than any picture is. It may be a
/// stranger's.
fn square_of(file: &std::path::Path, size: i32) -> Option<gdk::Texture> {
    let most = (size * 2).max(1);
    let (kind, w, h) = gtk::gdk_pixbuf::Pixbuf::file_info(file)?;
    let bytes = std::fs::metadata(file).ok()?.len();
    if !own_picture::may_open(bytes, kind.name().as_deref() == Some("jpeg"), w, h) {
        return None;
    }
    let p = if w.max(h) > most * 4 {
        gtk::gdk_pixbuf::Pixbuf::from_file_at_scale(file, most * 4, most * 4, true).ok()?
    } else {
        gtk::gdk_pixbuf::Pixbuf::from_file(file).ok()?
    };
    let side = p.width().min(p.height()).max(1);
    let square = p.new_subpixbuf((p.width() - side) / 2, (p.height() - side) / 2, side, side);
    let px = most.min(side);
    let small = square.scale_simple(px, px, gtk::gdk_pixbuf::InterpType::Bilinear)?;
    Some(gdk::Texture::for_pixbuf(&small))
}

/// Puts someone's picture in a place kept for it.
fn show_face(slot: &gtk::Box, initial: &str, picture: Option<&str>, size: i32) {
    clear(slot);
    slot.append(&face(initial, picture, size));
}

fn initial_of(name: &str) -> String {
    name.chars().next().unwrap_or('?').to_uppercase().collect()
}

fn clear(b: &gtk::Box) {
    while let Some(c) = b.first_child() {
        b.remove(&c);
    }
}

/// A chat's row in Chats (design language §3, draft 2): the face, the name,
/// the time of the last message, the preview, and the unread badge, named
/// "4 unread"; the name and preview bold while unread.
fn fill_person_row(
    r: &gtk::ListBoxRow,
    c: &Conversation,
    offer: Option<(&str, u64)>,
    same: Option<&str>,
) {
    let (preview, unread) = model::row_preview(c, offer);
    let line = row(12);
    margins(&line, 6, 6);
    line.append(&face_of(
        &c.id,
        &c.initial(),
        c.picture.as_deref(),
        40,
        c.is_group(),
    ));
    let words = column(2);
    words.set_hexpand(true);
    words.set_valign(gtk::Align::Center);
    let top = row(6);
    // Which name leads, and whose it is, by its typography (D141): the
    // person's own plain, the name they give themselves in quotation
    // marks; a contact with the check mark.
    let lead = model::list_lead(c);
    let name = one_line(&c.name, &["heading"]);
    name.set_markup(&lead.markup());
    top.append(&name);
    if !c.is_group() {
        top.append(&contact_mark());
    }
    let gap = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    gap.set_hexpand(true);
    top.append(&gap);
    let now = glib::DateTime::now_local().unwrap_or_else(|_| glib::DateTime::now_utc().unwrap());
    if let Some(t) = c.last.as_ref().and_then(|l| l.time) {
        top.append(&one_line(
            &model::short_when(t, &now),
            &["dim-label", "caption"],
        ));
    }
    words.append(&top);
    // Beneath it, the name they give themselves; and the same-name
    // warning, where one stands.
    if let Some(theirs) = model::list_beneath(c) {
        words.append(&one_line(&theirs, &["dim-label", "caption"]));
    }
    if let Some(same) = same {
        words.append(&one_line(same, &["warning", "caption"]));
    }
    let bottom = row(6);
    // Someone this device knows to be contested or frozen says so here,
    // in place of what was said last (clients.md, identity.md).
    let mark = c.untrusted_mark();
    let preview = match &mark {
        Some(m) => format!("{m}. {preview}"),
        None => preview,
    };
    let shown = one_line(
        mark.as_deref().unwrap_or(&preview),
        if mark.is_some() {
            &["warning"]
        } else if unread > 0 {
            &["unread"]
        } else {
            &["dim-label"]
        },
    );
    shown.set_hexpand(true);
    bottom.append(&shown);
    let mut says = lead.text();
    if !c.is_group() {
        says = format!("{says}, {}", model::CONTACT_MARK_SAYS.to_lowercase());
    }
    if let Some(same) = same {
        says = format!("{says}, {same}");
    }
    if unread > 0 {
        let badge = gtk::Label::new(Some(&unread.to_string()));
        badge.add_css_class("badge");
        badge.set_valign(gtk::Align::Center);
        badge.update_property(&[Property::Label(&model::unread_words(unread))]);
        bottom.append(&badge);
        says = format!("{says}, {}", model::unread_words(unread));
    }
    words.append(&bottom);
    line.append(&words);
    r.set_widget_name(&c.id);
    r.set_child(Some(&line));
    note_words(r, &c.name);
    r.update_property(&[Property::Label(&says), Property::Description(&preview)]);
}

/// The check mark the person's own contacts carry wherever people are
/// listed: a glyph, never a colour alone (D141).
fn contact_mark() -> gtk::Label {
    let mark = gtk::Label::new(Some(model::CONTACT_MARK));
    mark.add_css_class("dim-label");
    mark.set_tooltip_text(Some(model::CONTACT_MARK_SAYS));
    mark.update_property(&[Property::Label(model::CONTACT_MARK_SAYS)]);
    mark
}

fn widget_key(w: &gtk::Widget) -> String {
    // SAFETY: set by `set_widget_key` as a String.
    unsafe { w.data::<String>("cardinal-key").map(|p| p.as_ref().clone()) }.unwrap_or_default()
}

fn set_widget_key(w: &gtk::Widget, key: String) {
    // SAFETY: read back as a String by `widget_key`.
    unsafe { w.set_data("cardinal-key", key) };
}

fn row_key(r: &gtk::ListBoxRow) -> String {
    // SAFETY: set by `set_row_key` as a String.
    unsafe { r.data::<String>("cardinal-row").map(|p| p.as_ref().clone()) }.unwrap_or_default()
}

fn set_row_key(r: &gtk::ListBoxRow, key: String) {
    // SAFETY: read back as a String by `row_key`.
    unsafe { r.set_data("cardinal-row", key) };
}

/// Someone's face: the picture this person chose for them, or their
/// initial on their colour, the same in every client (design language §7),
/// with a small group glyph on a group's.
fn face_of(id: &str, initial: &str, picture: Option<&str>, size: i32, group: bool) -> gtk::Widget {
    let f = face(initial, picture, size);
    if let Some(l) = f.downcast_ref::<gtk::Label>() {
        l.add_css_class(&format!("avatar-c{}", model::avatar_colour(id)));
    }
    if !group {
        return f;
    }
    let o = gtk::Overlay::new();
    o.set_child(Some(&f));
    let glyph = gtk::Image::from_icon_name("system-users-symbolic");
    glyph.set_pixel_size((size / 3).max(10));
    glyph.add_css_class("group-glyph");
    glyph.set_halign(gtk::Align::End);
    glyph.set_valign(gtk::Align::End);
    glyph.set_accessible_role(gtk::AccessibleRole::Presentation);
    o.add_overlay(&glyph);
    o.set_halign(gtk::Align::Center);
    o.set_valign(gtk::Align::Center);
    o.upcast()
}

fn place_row(name: &str, icon: &str, id: &str) -> gtk::ListBoxRow {
    let line = row(10);
    margins(&line, 10, 10);
    line.append(&gtk::Image::from_icon_name(icon));
    line.append(&one_line(name, &[]));
    let r = gtk::ListBoxRow::new();
    r.set_widget_name(id);
    r.set_child(Some(&line));
    note_words(&r, name);
    r
}

/// Where a message stands among its neighbours (design language §4):
/// whether it starts a day, and whether it starts or ends a run (one
/// sender's messages within five minutes).
#[derive(Debug, PartialEq)]
struct Place {
    new_day: Option<String>,
    first: bool,
    last: bool,
}

/// Five minutes, in milliseconds: a run's longest gap.
const RUN_GAP: u64 = 5 * 60 * 1000;

fn place_of(all: &[Message], i: usize, now: &glib::DateTime) -> Place {
    let m = &all[i];
    let same = |a: &Message, b: &Message| {
        !model::is_taken_down(a)
            && !model::is_taken_down(b)
            && a.mine == b.mine
            && a.from == b.from
            && a.author == b.author
            && match (a.time, b.time) {
                (Some(x), Some(y)) => x.abs_diff(y) <= RUN_GAP && model::same_day(x, y),
                _ => true,
            }
    };
    let before = i.checked_sub(1).map(|j| &all[j]);
    let after = all.get(i + 1);
    let new_day = match (before.and_then(|b| b.time), m.time) {
        (Some(b), Some(t)) if model::same_day(b, t) => None,
        (_, Some(t)) => Some(model::day_line(t, now)),
        _ => None,
    };
    Place {
        first: new_day.is_some() || before.is_none_or(|b| !same(b, m)),
        last: after.is_none_or(|a| {
            !same(m, a)
                || a.time
                    .zip(m.time)
                    .is_some_and(|(x, y)| !model::same_day(x, y))
        }),
        new_day,
    }
}

/// One message (design language §4): a day separator where a day starts;
/// the sender's name in a group, at the start of a run; the bubble, with
/// the reply quote, the files and pictures inside it, and the time and
/// status inside the last bubble of a run; then the reactions as pills.
/// The bubble is at most 80% of the column (88% at large text). The
/// message is one item to the keyboard and a screen reader, whose actions
/// open with the Menu key or Shift+F10.
fn message_widget(
    ui: &Rc<Ui>,
    m: &Message,
    all: &[Message],
    name: &str,
    now: &glib::DateTime,
) -> gtk::ListBoxRow {
    let i = all.iter().position(|o| o.id == m.id).unwrap_or(0);
    let at = place_of(all, i, now);
    let outer = column(2);
    outer.set_widget_name(&hex(&m.id));
    outer.add_css_class("message-row");
    // Where a moved conversation's next part begins (D225).
    if let Some(d) = divider_above(ui, m) {
        outer.append(&divider_widget(&d));
    }
    if let Some(day) = &at.new_day {
        let d = label(day, &["day-separator"]);
        d.set_xalign(0.5);
        d.set_margin_top(12);
        d.set_margin_bottom(6);
        outer.append(&d);
    }
    // Runs apart; within a run a little room, clearly less.
    if at.first && at.new_day.is_none() {
        outer.set_margin_top(8);
    } else if !at.first {
        outer.set_margin_top(3);
    }
    if model::is_taken_down(m) {
        return taken_down_row(ui, m, &outer);
    }
    let side = if m.mine {
        gtk::Align::End
    } else {
        gtk::Align::Start
    };
    // Who wrote it, by the name the group leads with, with whose it is
    // and the same-name warning in brackets, which stands on every
    // message; the first of a run has the name they give themselves
    // beneath (clients.md, "Names").
    let named = writer_of(ui, m);
    let warned = named.as_ref().is_some_and(|n| n.same.is_some());
    if let (Some(from), false, true) = (&m.from, m.mine, at.first || warned) {
        let by = one_line(from, &["caption-heading", "dim-label"]);
        if let Some(n) = &named {
            by.set_markup(&model::writer_line(n));
        }
        by.set_halign(side);
        by.set_margin_start(12);
        outer.append(&by);
        let theirs = named
            .as_ref()
            .and_then(|n| n.self_given.as_ref())
            .filter(|_| at.first);
        if let Some(t) = theirs {
            let l = one_line(&t.text(), &["caption", "dim-label"]);
            l.set_halign(side);
            l.set_margin_start(12);
            outer.append(&l);
        }
    }
    let bubble = column(4);
    bubble.add_css_class("bubble-box");
    if m.mine {
        bubble.add_css_class("mine");
    }
    if !at.last {
        bubble.add_css_class(if m.mine { "run-mine" } else { "run-theirs" });
    }
    if let Some(to) = &m.reply_to {
        let original = all.iter().find(|o| &o.id == to);
        // In a group, what a reply quotes says who wrote it.
        let by = original.and_then(|o| o.from.as_deref()).unwrap_or(name);
        let quote = label(
            &model::replying_to(original, by),
            &["bubble-quote", "small"],
        );
        quote.set_lines(2);
        quote.set_ellipsize(gtk::pango::EllipsizeMode::End);
        bubble.append(&quote);
    }
    // A letter's subject over its text; a link that opens here as its
    // card, in place of the text that says the same in plain words.
    let cards = cards_under(ui, m);
    if let Some(subject) = cards.as_ref().and_then(|c| c.0.subject.as_deref()) {
        let s = label(subject, &["heading"]);
        s.set_xalign(0.0);
        s.set_wrap(true);
        s.set_selectable(true);
        bubble.append(&s);
    }
    let link = cards
        .as_ref()
        .and_then(|(c, by)| c.link.as_ref().zip(by.as_deref()));
    // A copy sent here (D368), its card in place of the text that says the
    // same, for whoever cannot draw one.
    let by = m.from.as_deref().unwrap_or(name);
    let copy = asking_ui::copy_card(ui, m, by);
    let copy_says = |c: &iface::MessageCopy| crate::asking::card_says_it(&m.text, c);
    let said_by_copy = m.copy.as_deref().is_some_and(copy_says);
    let text = label(&m.text, &["bubble"]);
    text.set_visible(
        (!m.text.is_empty() || m.attachments.is_empty()) && link.is_none() && !said_by_copy,
    );
    text.set_wrap(true);
    text.set_natural_wrap_mode(gtk::NaturalWrapMode::Word);
    // The least width of a long text is otherwise found by breaking it at
    // every letter, which takes longer than all else about the row.
    if m.text.lines().any(|l| l.chars().count() >= 4 * LEAST_CHARS) {
        text.set_width_chars(LEAST_CHARS as i32);
    }
    bubble.append(&text);
    if let Some((l, by)) = link {
        bubble.append(&link_card(ui, l, Some(by), true));
    }
    if let Some(card) = &copy {
        bubble.append(card);
    }
    for (i, a) in m.attachments.iter().enumerate() {
        let tile = row(8);
        tile.add_css_class("file-tile");
        tile.append(&gtk::Image::from_icon_name(model::file_icon(&a.r#type)));
        let words = column(0);
        words.append(&one_line(&a.name, &[]));
        if let Some(n) = a.size {
            words.append(&one_line(&model::size(n), &["caption"]));
        }
        tile.append(&words);
        let save = gtk::Button::new();
        save.set_child(Some(&tile));
        save.add_css_class("flat");
        save.add_css_class("file-button");
        save.set_tooltip_text(Some(&format!("Save {}", a.name)));
        save.update_property(&[Property::Label(&format!("Save {}", a.name))]);
        note_words(&save, "Save");
        let (u, id, n) = (ui.clone(), m.id, a.name.clone());
        save.connect_clicked(move |_| save_file(&u, &id, i, &n));
        // A right click or a long press: Open, under its own name, and Save.
        let menu = gtk::GestureClick::new();
        menu.set_button(3);
        let (u, at, msg, n) = (ui.clone(), save.clone(), m.clone(), a.name.clone());
        menu.connect_pressed(move |g, _, _, _| {
            g.set_state(gtk::EventSequenceState::Claimed);
            act_on(&u, at.upcast_ref(), &msg, Some((i, n.clone())));
        });
        save.add_controller(menu);
        let press = gtk::GestureLongPress::new();
        let (u, at, msg, n) = (ui.clone(), save.clone(), m.clone(), a.name.clone());
        press.connect_pressed(move |_, _, _| {
            act_on(&u, at.upcast_ref(), &msg, Some((i, n.clone())))
        });
        save.add_controller(press);
        // A picture this device holds is shown instead of its name.
        if a.r#type.starts_with("image/") {
            let file = row(0);
            file.append(&save);
            bubble.append(&picture(ui, m, i, &a.name, gtk::Align::Start, &file));
            bubble.append(&file);
        } else {
            bubble.append(&save);
        }
    }
    let when = m.time.map(model::clock).unwrap_or_default();
    let (mark, status) = model::status_mark(m, name);
    if at.last {
        let foot = row(4);
        foot.set_halign(gtk::Align::End);
        let mut shown = Vec::new();
        if m.edited {
            shown.push("Edited".to_owned());
        }
        shown.push(when.clone());
        let time = one_line(&shown.join(" · "), &["bubble-time"]);
        foot.append(&time);
        if let Some(mark) = mark {
            let s = one_line(&mark, &["bubble-time"]);
            s.update_property(&[Property::Label(&status)]);
            s.set_tooltip_text(Some(&status));
            foot.append(&s);
        }
        bubble.append(&foot);
    }
    // Put here on a state this person's devices could not check
    // (clients.md), by whom the group says.
    if m.carried == Some(true) {
        let by = who(ui)
            .and_then(|id| person(ui, &id))
            .and_then(|c| c.carried_by);
        let carried = label(&model::carried_line(by.as_deref()), &["bubble-time"]);
        carried.set_halign(gtk::Align::End);
        bubble.append(&carried);
    }
    // Written with a device since removed: marked in place, never hidden,
    // until its author's review, and after it where they said it was not
    // them (`spaces.md#authors`, D212, D230).
    let recovered = who(ui)
        .filter(|id| !id.starts_with(model::GROUP_ID))
        .and_then(|id| ui.state.borrow().after_loss.recovered.get(&id).copied());
    if let Some(mark) = model::set_aside_mark(m, m.from.as_deref().unwrap_or(name), recovered) {
        let marked = label(&mark, &["bubble-time"]);
        marked.set_halign(gtk::Align::End);
        bubble.add_css_class("set-aside");
        bubble.append(&marked);
    }
    // One of the person's own awaiting their review: Not me from here, on
    // every one, here where it is shown (D281); the review's Keep leaves
    // out what is marked, and what came after it.
    if model::awaits_review(m) {
        let not_me = gtk::CheckButton::with_label(model::NOT_ME);
        not_me.set_halign(gtk::Align::End);
        not_me.add_css_class("bubble-time");
        let text = if m.text.trim().is_empty() {
            "A file"
        } else {
            m.text.as_str()
        };
        not_me.update_property(&[Property::Label(&format!("{}: {text}", model::NOT_ME))]);
        not_me.set_active(ui.state.borrow().after_loss.marked.contains_key(&m.id));
        let (u, id) = (ui.clone(), m.id);
        not_me.connect_toggled(move |c| {
            {
                // Asked before the state is borrowed to change it: `who`
                // reads it too.
                let chat = who(&u).unwrap_or_default();
                let mut s = u.state.borrow_mut();
                if c.is_active() {
                    s.after_loss.marked.insert(id, chat);
                } else {
                    s.after_loss.marked.remove(&id);
                }
            }
            if u.state.borrow().after_loss.page.is_some() {
                draw_review(&u);
            }
        });
        bubble.append(&not_me);
    }
    // At most 80% of the column, 88% at large text.
    let large = ui.state.borrow().text_size >= 150;
    outer.append(&fraction_of(
        &bubble,
        m.mine,
        if large { 0.88 } else { 0.8 },
    ));
    if !m.reactions.is_empty() {
        let shown = row(4);
        shown.set_halign(side);
        shown.set_margin_start(10);
        shown.set_margin_end(10);
        for r in &m.reactions {
            let words = if r.count > 1 {
                format!("{} {}", r.text, r.count)
            } else {
                r.text.clone()
            };
            let one = gtk::ToggleButton::with_label(&words);
            one.set_active(r.mine);
            one.add_css_class("reaction-pill");
            one.update_property(&[Property::Label(&model::reaction_words(r))]);
            // Taking one's own back, or giving the same.
            let (u, id, text, mine) = (ui.clone(), m.id, r.text.clone(), r.mine);
            one.connect_clicked(move |_| react(&u, &id, if mine { "" } else { &text }));
            shown.append(&one);
        }
        outer.append(&shown);
    }
    if at.last {
        outer.set_margin_bottom(6);
    }
    // One item to the keyboard and a screen reader: "Sam, 10:42: Hello. Read."
    let r = gtk::ListBoxRow::new();
    r.set_child(Some(&outer));
    r.set_activatable(false);
    r.set_widget_name(&hex(&m.id));
    let who = if m.mine {
        "You".to_owned()
    } else {
        m.from.clone().unwrap_or_else(|| name.to_owned())
    };
    let mut says = format!("{who}, {when}: {}", m.text);
    for a in &m.attachments {
        says.push_str(&format!(" {}.", a.name));
    }
    if !status.is_empty() {
        says.push_str(&format!(" {status}."));
    }
    r.update_property(&[Property::Label(&says)]);
    // The message's actions: right click, a long press, the Menu key or
    // Shift+F10.
    // Bubbling, so that a picture in it offers its own menu first.
    let click = gtk::GestureClick::new();
    click.set_button(3);
    let (u, w, msg) = (ui.clone(), bubble.clone(), m.clone());
    click.connect_pressed(move |g, _, _, _| {
        g.set_state(gtk::EventSequenceState::Claimed);
        act_on(&u, w.upcast_ref(), &msg, None);
    });
    bubble.add_controller(click);
    let press = gtk::GestureLongPress::new();
    let (u, w, msg) = (ui.clone(), bubble.clone(), m.clone());
    press.connect_pressed(move |_, x, y| {
        // Not one on a button in it, whose press this never hears the end
        // of: the menu would come up over what the button did.
        let on = w.pick(x, y, gtk::PickFlags::DEFAULT);
        let button = |b: gtk::Widget| b.is::<gtk::Button>() || b.is::<gtk::ToggleButton>();
        let mut at = on;
        while let Some(b) = at.take().filter(|b| b != w.upcast_ref::<gtk::Widget>()) {
            at = b.parent();
            if button(b) {
                return;
            }
        }
        act_on(&u, w.upcast_ref(), &msg, None)
    });
    bubble.add_controller(press);
    let keys = gtk::EventControllerKey::new();
    let (u, w, msg) = (ui.clone(), bubble.clone(), m.clone());
    keys.connect_key_pressed(move |_, key, _, mods| {
        let menu = key == gdk::Key::Menu
            || (key == gdk::Key::F10 && mods.contains(gdk::ModifierType::SHIFT_MASK));
        if menu {
            act_on(&u, w.upcast_ref(), &msg, None);
            return glib::Propagation::Stop;
        }
        glib::Propagation::Proceed
    });
    r.add_controller(keys);
    // A click gives the message the keyboard, as a list's row takes it.
    let focus = gtk::GestureClick::new();
    let w = r.clone();
    focus.connect_pressed(move |_, _, _, _| {
        w.grab_focus();
    });
    r.add_controller(focus);
    r
}

/// Where a message its group's owner took down stood (D335): who removed
/// it and whose it was, across the conversation, not in a bubble; and, for
/// the owner, Put back.
fn taken_down_row(ui: &Rc<Ui>, m: &Message, outer: &gtk::Box) -> gtk::ListBoxRow {
    let (says, puts_back) = taken_down(ui, m);
    let line = label(&says, &["dim-label", "small"]);
    line.set_xalign(0.5);
    line.set_justify(gtk::Justification::Center);
    line.set_halign(gtk::Align::Center);
    line.set_selectable(true);
    line.set_focusable(false);
    outer.append(&line);
    if puts_back {
        let b = gtk::Button::with_label(model::PUT_BACK);
        b.add_css_class("flat");
        b.set_halign(gtk::Align::Center);
        b.update_property(&[Property::Label(&format!("{}: {says}", model::PUT_BACK))]);
        note_words(&b, model::PUT_BACK);
        let (u, id) = (ui.clone(), m.id);
        b.connect_clicked(move |b| {
            b.set_sensitive(false);
            change_message(&u, |of| put_back(of, &id));
        });
        outer.append(&b);
    }
    outer.set_margin_bottom(6);
    let r = card_row(outer.upcast_ref());
    r.set_widget_name(&hex(&m.id));
    r.update_property(&[Property::Label(&says)]);
    r
}

/// What stands where a message was taken down, and whether this person,
/// who owns the group, can put it back.
fn taken_down(ui: &Ui, m: &Message) -> (String, bool) {
    let c = who(ui).and_then(|id| person(ui, &id));
    let mine = c
        .as_ref()
        .is_some_and(|c| c.role.as_deref() == Some("owner"));
    let from = (!m.mine).then(|| m.from.as_deref().unwrap_or("someone"));
    let you = c.as_ref().is_some_and(model::took_it_down);
    (
        model::taken_down_line(you, from),
        mine && c.is_some_and(|c| c.open()),
    )
}

/// A card among the messages, in a row of its own that does not take the
/// keyboard itself: its buttons do.
fn card_row(w: &gtk::Widget) -> gtk::ListBoxRow {
    let r = gtk::ListBoxRow::new();
    r.set_child(Some(w));
    r.set_activatable(false);
    r.set_focusable(false);
    r
}

/// Where a row is in the conversation, to put another before it.
fn row_index(w: &gtk::Widget) -> i32 {
    w.downcast_ref::<gtk::ListBoxRow>()
        .map_or(-1, |r| r.index())
}

/// Holds `child` at most `fraction` of the width it is given, at its start
/// or its end, never less than its own minimum: a bubble's width as a
/// fraction of the column, not a fixed size (design language §4).
fn fraction_of(child: &impl IsA<gtk::Widget>, end: bool, fraction: f64) -> gtk::Widget {
    let holder = adw::Bin::new();
    holder.set_child(Some(child));
    let layout = crate::fraction::Fraction::new(fraction, end);
    holder.set_layout_manager(Some(layout));
    holder.upcast()
}

/// The divider drawn above `m`, where a later part of a moved
/// conversation begins with it (D225).
fn divider_above(ui: &Rc<Ui>, m: &Message) -> Option<model::PartDivider> {
    let all = ui.chat.dividers.borrow();
    let mut here = all.1.iter().filter(|d| d.before == Some(m.id));
    let first = here.next()?.clone();
    // Two moves with nothing said between: one line, the later's suite.
    Some(here.fold(first, |a, b| model::PartDivider {
        title: b.title.clone(),
        cut: b.cut.clone().or(a.cut),
        ..a
    }))
}

/// What the row of `all[i]` was drawn from, in every place that draws
/// one: the message and its neighbours, who wrote it as the group shows
/// them, and the divider above it.
fn message_row_key(ui: &Rc<Ui>, all: &[Message], i: usize, name: &str, size: u32) -> String {
    let marked = ui.state.borrow().after_loss.marked.contains_key(&all[i].id);
    let down = model::is_taken_down(&all[i]).then(|| taken_down(ui, &all[i]));
    format!(
        "{}{:?}{:?}{marked}{:?}{down:?}{:?}",
        message_key(all, i, name, size),
        writer_of(ui, &all[i]),
        divider_above(ui, &all[i]),
        cards_under(ui, &all[i]),
        asking_ui::drawn_from(ui, &all[i])
    )
}

/// The cards of a message (`basics/links.md`, `basics/mail.md`): a
/// letter's subject, and a link with what opens it on this computer.
type Cards = std::collections::HashMap<[u8; 16], (programs::Cards, Option<String>)>;

/// The cards drawn under `m`, of the conversation shown.
fn cards_under(ui: &Ui, m: &Message) -> Option<(programs::Cards, Option<String>)> {
    let cards = ui.chat.cards.borrow();
    (who(ui).as_deref() == Some(cards.0.as_str()))
        .then(|| cards.1.get(&m.id).cloned())
        .flatten()
}

/// The cards of a conversation's messages: the nodes of a link's kind and
/// of a letter's heading's in its space (`basic-nodes`, D297), those the
/// message's own author made, and for a link what opens it here. A
/// service that answers none draws none: the messages show as their text.
async fn cards_of(c: &Conversation, said: &[Message]) -> Cards {
    let space = c.chat.who().or_else(|| c.chat.group());
    let nodes = |kind: [u8; 32]| iface::BasicNodesArgs {
        space: space.clone(),
        kind: Some(kind.to_vec().into()),
        ..iface::BasicNodesArgs::new()
    };
    let links = service::asked(nodes(programs::link_kind())).await;
    let headings = service::asked(nodes(programs::letter_kind())).await;
    let (links, headings) = (
        links.map(|v| v.nodes).unwrap_or_default(),
        headings.map(|v| v.nodes).unwrap_or_default(),
    );
    if links.is_empty() && headings.is_empty() {
        return Cards::new();
    }
    programs::cards(said, &links, &headings, c.chat.person())
        .into_iter()
        .map(|(id, cards)| {
            let by = cards
                .link
                .as_ref()
                .and_then(|l| link_handler(&l.uri))
                .map(|a| a.display_name().to_string());
            (id, (cards, by))
        })
        .collect()
}

/// What opens a link's URI on this computer: the desktop's handler of
/// its scheme (`x-scheme-handler/<scheme>`, as the suite's programs
/// register, apps `docs/SUITE.md`), never this window, and never for a
/// scheme that opens this computer's own files.
fn link_handler(uri: &str) -> Option<gio::AppInfo> {
    let scheme = programs::scheme_of(uri).filter(|s| programs::may_open(s))?;
    gio::AppInfo::default_for_uri_scheme(&scheme)
        .filter(|a| a.id().is_none_or(|id| !id.starts_with(crate::APP_ID)))
}

/// A link's card: what it is, what opens it here, and Open, where
/// `open`; drawn the same where a program proposes it (D318).
fn link_card(ui: &Rc<Ui>, link: &programs::Link, by: Option<&str>, open: bool) -> gtk::Box {
    let outer = column(0);
    outer.add_css_class("card");
    outer.add_css_class("link-card");
    let card = column(4);
    margins(&card, 8, 10);
    outer.append(&card);
    let title = if link.title.is_empty() {
        link.uri.as_str()
    } else {
        link.title.as_str()
    };
    let t = label(title, &["heading"]);
    t.set_xalign(0.0);
    t.set_wrap(true);
    card.append(&t);
    if let Some(by) = by {
        let app = label(&programs::opens_in(by), &["dim-label", "caption"]);
        app.set_xalign(0.0);
        app.set_selectable(true);
        card.append(&app);
    }
    if open {
        let b = gtk::Button::with_label(programs::LINK_OPEN);
        b.set_halign(gtk::Align::Start);
        // Told apart by what it opens, to a screen reader and a test.
        let says = format!("{} {title}", programs::LINK_OPEN);
        b.update_property(&[Property::Label(&says)]);
        note_words(&b, &says);
        let (u, uri) = (ui.clone(), link.uri.clone());
        b.connect_clicked(move |_| open_link(&u, &uri));
        card.append(&b);
    }
    outer
}

/// Hands a link to what opens it here; never on arrival, only on Open.
fn open_link(ui: &Rc<Ui>, uri: &str) {
    let opened = link_handler(uri).map(|a| a.launch_uris(&[uri], None::<&gio::AppLaunchContext>));
    match opened {
        Some(Ok(())) => {}
        Some(Err(e)) => {
            eprintln!("a link was not opened: {e}");
            say(ui, programs::LINK_GONE, None);
        }
        None => say(ui, programs::LINK_GONE, None),
    }
}

/// What a message widget was drawn from: drawn again only when it changes.
fn message_key(all: &[Message], i: usize, name: &str, size: u32) -> String {
    let near = |j: Option<usize>| {
        j.and_then(|j| all.get(j))
            .map(|o| {
                format!(
                    "{}{:?}{:?}{:?}{:?}",
                    o.mine, o.from, o.author, o.time, o.taken_down
                )
            })
            .unwrap_or_default()
    };
    format!(
        "{:?}|{}|{}|{name}|{size}",
        all[i],
        near(i.checked_sub(1)),
        near(Some(i + 1))
    )
}

/// The least width of a long message's text, in characters: well inside a
/// bubble in the narrowest window at the largest text.
const LEAST_CHARS: usize = 8;

/// How large a picture in a conversation is drawn, at most.
const PICTURE_SIZE: i32 = 240;

/// A picture that came with a message, shown small in the conversation in
/// place of `file`, its name, once this device holds it: until then the name
/// stays. The picture is kept in this window's cache, with a small copy to
/// show. A click opens it; a right click or a long press offers Open and
/// Save beside what can be done with the message.
fn picture(
    ui: &Rc<Ui>,
    m: &Message,
    index: usize,
    name: &str,
    side: gtk::Align,
    file: &gtk::Box,
) -> gtk::Picture {
    let pic = gtk::Picture::new();
    pic.set_can_shrink(true);
    pic.set_content_fit(gtk::ContentFit::Contain);
    pic.set_halign(side);
    pic.add_css_class("picture");
    pic.update_property(&[Property::Label(name)]);
    pic.set_tooltip_text(Some(name));
    note_words(&pic, name);
    let who = who(ui).unwrap_or_default();
    let kept = attached_file(&who, &m.id, index, name);
    // The cache's own name for it, in hex.
    let small = cache("thumbs").join(format!("{who}-{}-{index}.png", hex(&m.id)));
    if small.exists() {
        copies::used(&small);
        copies::used(&kept);
        show_picture(&pic, &small);
        file.set_visible(false);
    } else {
        pic.set_visible(false);
        if ui.state.borrow_mut().fetching.insert(kept.clone()) {
            make_parent(&kept);
            let req = save_attachment(whose(ui, &who), &m.id, index, &kept);
            let (u, weak, row) = (ui.clone(), pic.downgrade(), file.downgrade());
            let (k, s, n) = (kept.clone(), small.clone(), name.to_owned());
            glib::spawn_future_local(async move {
                let got = if k.exists() {
                    Ok(())
                } else {
                    service::asked(req).await.map(|_| copies::wrote(&k))
                };
                let made = match got {
                    Ok(_) => {
                        let (k, s2) = (k.clone(), s.clone());
                        gio::spawn_blocking(move || thumbs::make(&k, &n, &s2, PICTURE_SIZE * 2))
                            .await
                            .is_ok_and(|r| r.is_ok())
                    }
                    Err(_) => false,
                };
                u.state.borrow_mut().fetching.remove(&k);
                if !made {
                    return;
                }
                match (weak.upgrade(), row.upgrade()) {
                    (Some(p), Some(r)) => {
                        show_picture(&p, &s);
                        p.set_visible(true);
                        r.set_visible(false);
                    }
                    // Drawn again meanwhile: draw what is there now.
                    _ => refresh(&u),
                }
            });
        }
    }
    let click = gtk::GestureClick::new();
    let (u, k, id) = (ui.clone(), kept.clone(), m.id);
    click.connect_released(move |_, _, _, _| open_picture(&u, &id, index, &k));
    pic.add_controller(click);
    let menu = gtk::GestureClick::new();
    menu.set_button(3);
    let (u, at, msg, n) = (ui.clone(), pic.clone(), m.clone(), name.to_owned());
    menu.connect_pressed(move |g, _, _, _| {
        g.set_state(gtk::EventSequenceState::Claimed);
        act_on(&u, at.upcast_ref(), &msg, Some((index, n.clone())));
    });
    pic.add_controller(menu);
    let press = gtk::GestureLongPress::new();
    let (u, at, msg, n) = (ui.clone(), pic.clone(), m.clone(), name.to_owned());
    press.connect_pressed(move |_, _, _| {
        act_on(&u, at.upcast_ref(), &msg, Some((index, n.clone())))
    });
    pic.add_controller(press);
    pic
}

/// Shows a small picture at the size it is drawn at: made twice as large
/// as it is shown, for sharp screens, and never wider than [`PICTURE_SIZE`]
/// nor taller than three quarters of it.
fn show_picture(pic: &gtk::Picture, small: &std::path::Path) {
    if let Some((_, w, h)) = gtk::gdk_pixbuf::Pixbuf::file_info(small) {
        let (w, h) = (f64::from(w.max(1)), f64::from(h.max(1)));
        let most = f64::from(PICTURE_SIZE);
        let scale = (most / w).min(most * 0.75 / h).min(0.5);
        pic.set_size_request((w * scale).round() as i32, (h * scale).round() as i32);
    }
    pic.set_filename(Some(small));
}

/// Where a file that came with a message is kept to be opened: under its
/// own name, in a folder of the conversation's.
/// Where a file that came with message `message` is kept: in folders of
/// the cache named by the conversation's key and the message's id in hex.
fn attached_file(who: &str, message: &[u8; 16], index: usize, name: &str) -> std::path::PathBuf {
    model::attachment_file(&cache("conversations"), who, &hex(message), index, name)
}

fn make_parent(file: &std::path::Path) {
    if let Some(dir) = file.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
}

/// Lets go of the files kept of the conversation `id`'s messages that are
/// taken down, or were in `was`, what it showed last, and are deleted now.
fn let_go_of_gone(id: &str, was: &[Message], now: &[Message], whole: bool) {
    let ids = |of: &[Message]| of.iter().map(|m| m.id).collect::<Vec<_>>();
    let mut gone = copies::gone(&ids(was), &ids(now), whole);
    // Those that were down already when shown last have been let go of.
    let known = |m: &Message| was.iter().any(|w| w.id == m.id && model::is_taken_down(w));
    let down = now.iter().filter(|m| model::is_taken_down(m) && !known(m));
    gone.extend(down.map(|m| m.id));
    copies::forget(&cache(""), id, &gone);
}

/// Opens a file that came with a message, under its own name, fetching it
/// first if this window's cache does not hold it.
fn open_picture(ui: &Rc<Ui>, message: &[u8; 16], index: usize, kept: &std::path::Path) {
    if kept.exists() {
        copies::used(kept);
        return launch(ui, kept);
    }
    let Some(who) = who(ui) else { return };
    make_parent(kept);
    let req = save_attachment(whose(ui, &who), message, index, kept);
    let (u, k) = (ui.clone(), kept.to_path_buf());
    glib::spawn_future_local(async move {
        match service::asked(req).await {
            Ok(_) => {
                copies::wrote(&k);
                launch(&u, &k);
            }
            Err(e) => say(&u, &e, None),
        }
    });
}

/// What can be done with a message: answer it, react, copy it, and change or
/// take back one's own.
fn act_on(ui: &Rc<Ui>, at: &gtk::Widget, m: &Message, file: Option<(usize, String)>) {
    // Drawn anew while it was held: a long press ends on what is gone, and
    // a menu there would take the window with it.
    if at.root().is_none() {
        return;
    }
    let pop = gtk::Popover::new();
    pop.set_parent(at);
    let menu = column(4);
    margins(&menu, 6, 6);
    // On a file: open it or save it, first.
    let opens = file.map(|(index, name)| {
        let kept = attached_file(&who(ui).unwrap_or_default(), &m.id, index, &name);
        (index, name, kept)
    });
    let reactions = row(2);
    for e in model::REACTIONS {
        let b = gtk::Button::with_label(e);
        b.add_css_class("flat");
        b.update_property(&[Property::Label(&format!("React with {e}"))]);
        let (u, p, id) = (ui.clone(), pop.clone(), m.id);
        b.connect_clicked(move |_| {
            p.popdown();
            react(&u, &id, e);
        });
        reactions.append(&b);
    }
    menu.append(&reactions);
    let item = |words: &str| {
        let b = gtk::Button::with_label(words);
        b.add_css_class("flat");
        if let Some(l) = b.child().and_downcast::<gtk::Label>() {
            l.set_xalign(0.0);
        }
        menu.append(&b);
        b
    };
    if let Some((index, name, kept)) = opens {
        let open = item("Open");
        let (u, p, id, k) = (ui.clone(), pop.clone(), m.id, kept.clone());
        open.connect_clicked(move |_| {
            p.popdown();
            open_picture(&u, &id, index, &k);
        });
        let save = item("Save…");
        save.update_property(&[Property::Label(&format!("Save {name}"))]);
        let (u, p, id, n) = (ui.clone(), pop.clone(), m.id, name.clone());
        save.connect_clicked(move |_| {
            p.popdown();
            save_file(&u, &id, index, &n);
        });
        // A picture, with one person: their picture, as this person sees
        // them.
        let with = who(ui)
            .and_then(|w| person(ui, &w))
            .filter(|c| !c.is_group() && thumbs::is_picture(&name));
        if let Some(c) = with {
            let use_it = item(&format!("Use as picture for {}", c.name));
            let (u, p, id) = (ui.clone(), pop.clone(), m.id);
            use_it.connect_clicked(move |_| {
                p.popdown();
                picture_from_message(&u, &c.id, &id, index, &kept);
            });
        }
    }
    let reply = item("Reply");
    let (u, p, msg) = (ui.clone(), pop.clone(), m.clone());
    reply.connect_clicked(move |_| {
        p.popdown();
        start_doing(&u, Some(msg.id), None, &msg.text);
    });
    if !m.text.is_empty() {
        let copy = item("Copy");
        let (p, text, l) = (pop.clone(), m.text.clone(), at.clone());
        copy.connect_clicked(move |_| {
            p.popdown();
            l.clipboard().set_text(&text);
        });
        // Part of it, chosen: the bubble itself is not a text field.
        let select = item("Select text…");
        let (u, p, text) = (ui.clone(), pop.clone(), m.text.clone());
        select.connect_clicked(move |_| {
            p.popdown();
            select_text(&u, &text);
        });
    }
    if m.mine {
        let change = item("Edit");
        let (u, p, msg) = (ui.clone(), pop.clone(), m.clone());
        change.connect_clicked(move |_| {
            p.popdown();
            start_doing(&u, None, Some(msg.id), &msg.text);
        });
        let gone = item("Delete for everyone");
        gone.add_css_class("destructive-text");
        let (u, p, id) = (ui.clone(), pop.clone(), m.id);
        gone.connect_clicked(move |_| {
            p.popdown();
            // Confirmed, saying what the others will see (draft 2, §3).
            let others = who(&u)
                .and_then(|w| person(&u, &w))
                .map(|c| c.name)
                .unwrap_or_default();
            let u2 = u.clone();
            asking(
                &u,
                "Delete for everyone?",
                &format!(
                    "It goes from {others}'s devices and yours. {others} may have read it already."
                ),
                None,
                "Delete",
                true,
                move || take_back(&u2, &id),
            );
        });
    }
    // Another's, in a group this person owns: taken down for everyone,
    // asked first (D335).
    let owned = who(ui)
        .and_then(|w| person(ui, &w))
        .filter(|c| model::may_take_down(m, c));
    if let Some(c) = owned {
        let gone = item(model::TAKE_DOWN);
        gone.add_css_class("destructive-text");
        let (u, p, id) = (ui.clone(), pop.clone(), m.id);
        let from = m.from.clone().unwrap_or_else(|| "Its writer".to_owned());
        gone.connect_clicked(move |_| {
            p.popdown();
            let u2 = u.clone();
            asking(
                &u,
                &format!("{}?", model::TAKE_DOWN),
                &model::take_down_says(&c.name, &from),
                None,
                "Remove",
                true,
                move || take_back(&u2, &id),
            );
        });
    }
    pop.set_child(Some(&menu));
    let u = ui.clone();
    pop.connect_closed(move |p| {
        // Back to the field, not to the message, which would select its text.
        u.chat.entry.grab_focus_without_selecting();
        let p = p.clone();
        glib::idle_add_local_once(move || p.unparent());
    });
    pop.popup();
}

/// Picks files to go with the next message: photos and videos, starting in
/// the person's pictures, or anything. `CARDINAL_UI_PICK` names one
/// instead, for tests that cannot work a file dialog.
fn pick_file(ui: &Rc<Ui>, media: bool) {
    if let Some(path) = std::env::var_os("CARDINAL_UI_PICK") {
        add_file(ui, &path.to_string_lossy());
        return;
    }
    let dialog = gtk::FileDialog::new();
    if media {
        dialog.set_title("Photo or video");
        let filter = gtk::FileFilter::new();
        filter.set_name(Some("Photos and videos"));
        filter.add_mime_type("image/*");
        filter.add_mime_type("video/*");
        let filters = gio::ListStore::new::<gtk::FileFilter>();
        filters.append(&filter);
        dialog.set_filters(Some(&filters));
        dialog.set_default_filter(Some(&filter));
        if let Some(pictures) = glib::user_special_dir(glib::UserDirectory::Pictures) {
            dialog.set_initial_folder(Some(&gio::File::for_path(pictures)));
        }
    }
    let u = ui.clone();
    dialog.open_multiple(Some(&ui.window), gio::Cancellable::NONE, move |picked| {
        let Ok(files) = picked else { return };
        for f in (0..files.n_items()).filter_map(|i| files.item(i).and_downcast::<gio::File>()) {
            if let Some(path) = f.path() {
                add_file(&u, &path.to_string_lossy());
            }
        }
    });
}

/// Offers Take a photo only where this computer has a camera: asked each
/// time the choices open, since one can be plugged in or out.
fn look_for_camera(ui: &Rc<Ui>) {
    let u = ui.clone();
    glib::spawn_future_local(async move {
        let there = gio::spawn_blocking(camera::present).await.unwrap_or(false);
        u.chat.take_photo.set_visible(there);
    });
}

/// Takes a photo with this computer's camera, shown as it sees, to go with
/// the next message.
fn take_photo(ui: &Rc<Ui>) {
    let win = gtk::Window::builder()
        .title("Take a photo")
        .transient_for(&ui.window)
        .modal(true)
        .default_width(560)
        .default_height(420)
        .build();
    let col = column(12);
    margins(&col, 12, 12);
    let seen = gtk::Picture::new();
    seen.set_can_shrink(true);
    seen.set_content_fit(gtk::ContentFit::Contain);
    seen.set_size_request(480, 270);
    seen.set_vexpand(true);
    seen.update_property(&[Property::Label("What the camera sees")]);
    let said = label("Starting the camera…", &["dim-label"]);
    col.append(&seen);
    col.append(&said);
    let buttons = row(8);
    buttons.set_halign(gtk::Align::End);
    let cancel = gtk::Button::with_label("Cancel");
    let take = gtk::Button::with_label("Take photo");
    take.add_css_class("suggested-action");
    take.set_sensitive(false);
    buttons.append(&cancel);
    buttons.append(&take);
    col.append(&buttons);
    win.set_child(Some(&col));
    let w = win.clone();
    cancel.connect_clicked(move |_| w.close());
    // The newest frame, kept for when the button is pressed.
    let last: Rc<RefCell<Option<camera::Frame>>> = Rc::new(RefCell::new(None));
    let running: Rc<RefCell<Option<camera::Camera>>> = Rc::new(RefCell::new(None));
    let r = running.clone();
    win.connect_close_request(move |_| {
        r.borrow_mut().take();
        glib::Propagation::Proceed
    });
    let (u, w, l) = (ui.clone(), win.clone(), last.clone());
    take.connect_clicked(move |b| {
        let Some(f) = l.borrow_mut().take() else {
            return;
        };
        b.set_sensitive(false);
        let stamp = glib::DateTime::now_local()
            .and_then(|t| t.format("%Y-%m-%d %H.%M.%S"))
            .map(|t| t.to_string())
            .unwrap_or_else(|_| glib::real_time().to_string());
        let to = cache("camera").join(format!("Photo {stamp}.jpg"));
        let (u, w) = (u.clone(), w.clone());
        glib::spawn_future_local(async move {
            let at = to.clone();
            let saved = gio::spawn_blocking(move || {
                thumbs::save_jpeg(f.data, f.width, f.height, f.stride, &at)
            })
            .await;
            w.close();
            match saved {
                Ok(Ok(())) => {
                    copies::wrote(&to);
                    add_file(&u, &to.to_string_lossy());
                }
                Ok(Err(e)) => say(&u, &e, None),
                Err(_) => say(&u, "The photo could not be saved.", None),
            }
        });
    });
    win.present();
    let take = take.downgrade();
    watch_camera(&seen, &said, running, move |f| {
        if let Some(take) = take.upgrade() {
            take.set_sensitive(true);
        }
        *last.borrow_mut() = Some(f);
    });
}

/// Starts this computer's camera and shows in `seen` what it sees, handing
/// `got` each frame; `said` says that it starts, or why it cannot.
/// `running` holds it: taken out, or `seen` gone, it stops.
fn watch_camera(
    seen: &gtk::Picture,
    said: &gtk::Label,
    running: Rc<RefCell<Option<camera::Camera>>>,
    got: impl Fn(camera::Frame) + 'static,
) {
    let (seen, said) = (seen.downgrade(), said.downgrade());
    glib::spawn_future_local(async move {
        let started = gio::spawn_blocking(camera::Camera::start)
            .await
            .unwrap_or_else(|_| Err("The camera could not be started.".into()));
        let cam = match started {
            Ok(c) => c,
            Err(e) => {
                if let Some(l) = said.upgrade() {
                    l.set_text(&e);
                }
                return;
            }
        };
        if let Some(l) = said.upgrade() {
            l.set_visible(false);
        }
        *running.borrow_mut() = Some(cam);
        glib::timeout_add_local(std::time::Duration::from_millis(66), move || {
            let Some(pic) = seen.upgrade() else {
                return glib::ControlFlow::Break;
            };
            let frame = match running.borrow().as_ref() {
                Some(c) => c.frame(),
                None => return glib::ControlFlow::Break,
            };
            if let Some(f) = frame {
                let bytes = glib::Bytes::from(&f.data[..]);
                let shown = gdk::MemoryTexture::new(
                    f.width,
                    f.height,
                    gdk::MemoryFormat::R8g8b8,
                    &bytes,
                    f.stride,
                );
                pic.set_paintable(Some(&shown));
                got(f);
            }
            glib::ControlFlow::Continue
        });
    });
}

/// Reads a code off someone else's screen with this computer's camera, and
/// hands `then` its text; closed without one, nothing.
fn scan_code(ui: &Rc<Ui>, then: impl Fn(&str) + 'static) {
    let win = gtk::Window::builder()
        .title("Scan the code")
        .transient_for(&ui.window)
        .modal(true)
        .default_width(560)
        .default_height(420)
        .build();
    let col = column(12);
    margins(&col, 12, 12);
    col.append(&label("Hold their code up to the camera", &["heading"]));
    let seen = gtk::Picture::new();
    seen.set_can_shrink(true);
    seen.set_content_fit(gtk::ContentFit::Contain);
    seen.set_vexpand(true);
    seen.update_property(&[Property::Label("What the camera sees")]);
    let said = label("Starting the camera…", &["dim-label"]);
    col.append(&seen);
    col.append(&said);
    let cancel = gtk::Button::with_label("Cancel");
    cancel.set_halign(gtk::Align::End);
    col.append(&cancel);
    win.set_child(Some(&col));
    let w = win.clone();
    cancel.connect_clicked(move |_| w.close());
    let running: Rc<RefCell<Option<camera::Camera>>> = Rc::default();
    let r = running.clone();
    win.connect_close_request(move |_| {
        r.borrow_mut().take();
        glib::Propagation::Proceed
    });
    closes_on_escape(&win);
    win.present();
    // One frame at a time is read, off the window's own thread; those that
    // come meanwhile are only shown.
    let (reading, w, then) = (Rc::new(Cell::new(false)), win.downgrade(), Rc::new(then));
    watch_camera(&seen, &said, running, move |f| {
        if reading.replace(true) {
            return;
        }
        let (reading, w, then) = (reading.clone(), w.clone(), then.clone());
        glib::spawn_future_local(async move {
            let read = gio::spawn_blocking(move || {
                crate::qr::read(&f.data, f.width as usize, f.height as usize, f.stride)
            })
            .await;
            reading.set(false);
            let text = read.ok().flatten();
            // Closed meanwhile, or read already: nothing more.
            if let (Some(text), Some(w)) = (text, w.upgrade().filter(|w| w.is_visible())) {
                w.close();
                then(&text);
            }
        });
    });
}

fn add_file(ui: &Rc<Ui>, path: &str) {
    let chat = &ui.chat;
    chat.attaching.borrow_mut().push(path.to_owned());
    let names: Vec<String> = chat
        .attaching
        .borrow()
        .iter()
        .map(|p| p.rsplit('/').next().unwrap_or(p).to_owned())
        .collect();
    chat.attached_says
        .set_text(&format!("Sending with your message: {}", names.join(", ")));
    chat.attached.set_visible(true);
    chat.entry.grab_focus_without_selecting();
}

fn send_no_files(ui: &Ui) {
    ui.chat.attaching.borrow_mut().clear();
    ui.chat.attached.set_visible(false);
}

/// Saves a file that came with a message, where the person chooses.
/// `CARDINAL_UI_SAVE_DIR` names a folder instead, for tests.
fn save_file(ui: &Rc<Ui>, message: &[u8; 16], index: usize, name: &str) {
    let (u, message, name) = (ui.clone(), *message, name.to_owned());
    if let Some(dir) = std::env::var_os("CARDINAL_UI_SAVE_DIR") {
        let to = std::path::Path::new(&dir).join(&name);
        save_to(&u, &message, index, to);
        return;
    }
    let dialog = gtk::FileDialog::new();
    dialog.set_initial_name(Some(&name));
    dialog.save(Some(&ui.window), gio::Cancellable::NONE, move |chosen| {
        if let Some(to) = chosen.ok().and_then(|f| f.path()) {
            save_to(&u, &message, index, to);
        }
    });
}

fn save_to(ui: &Rc<Ui>, message: &[u8; 16], index: usize, to: std::path::PathBuf) {
    let Some(who) = who(ui) else { return };
    let req = save_attachment(whose(ui, &who), message, index, &to);
    let ui = ui.clone();
    glib::spawn_future_local(async move {
        match service::asked(req).await {
            Ok(_) => {
                let name = to.file_name().map(|n| n.to_string_lossy().into_owned());
                say(&ui, &format!("Saved {}", name.unwrap_or_default()), None);
            }
            Err(e) => say(&ui, &e, None),
        }
    });
}

/// Shows above the field that a message is being answered or changed.
fn start_doing(ui: &Rc<Ui>, reply: Option<[u8; 16]>, edit: Option<[u8; 16]>, text: &str) {
    let chat = &ui.chat;
    let short: String = text.chars().take(60).collect();
    let says = if edit.is_some() {
        chat.entry.set_text(text);
        "Editing your message".to_owned()
    } else {
        format!("Replying to: {short}")
    };
    *chat.replying.borrow_mut() = reply;
    *chat.editing.borrow_mut() = edit;
    chat.doing_says.set_text(&says);
    chat.doing.set_visible(true);
    chat.entry.grab_focus();
    chat.entry.to_end();
}

fn stop_doing(ui: &Ui) {
    let chat = &ui.chat;
    if chat.editing.borrow_mut().take().is_some() {
        chat.entry.set_text("");
    }
    *chat.replying.borrow_mut() = None;
    chat.doing.set_visible(false);
}

fn react(ui: &Rc<Ui>, id: &[u8; 16], text: &str) {
    let Some(who) = who(ui) else { return };
    // The button pressed goes when the message is drawn again: focus would
    // land on the message and select its text.
    ui.chat.entry.grab_focus_without_selecting();
    let req = react_to(whose(ui, &who), id, text);
    let ui = ui.clone();
    glib::spawn_future_local(async move {
        if let Err(e) = service::asked(req).await {
            say(&ui, &e, None);
        }
        refresh(&ui);
    });
}

/// A message's text, to select part of it and copy.
fn select_text(ui: &Rc<Ui>, text: &str) {
    let l = label(text, &[]);
    l.set_selectable(true);
    margins(&l, 12, 18);
    let view = adw::ToolbarView::new();
    view.add_top_bar(&adw::HeaderBar::new());
    view.set_content(Some(
        &gtk::ScrolledWindow::builder()
            .hscrollbar_policy(gtk::PolicyType::Never)
            .propagate_natural_height(true)
            .child(&l)
            .build(),
    ));
    let d = adw::Dialog::builder()
        .title("Select text")
        .content_width(420)
        .child(&view)
        .build();
    d.present(Some(&ui.window));
    l.grab_focus();
}

/// One's own message deleted for everyone, or, by a group's owner,
/// another's taken down.
fn take_back(ui: &Rc<Ui>, id: &[u8; 16]) {
    change_message(ui, |of| delete_message(of, id));
}

/// Sends what `req` makes of a message of the conversation on show.
fn change_message(
    ui: &Rc<Ui>,
    req: impl FnOnce((Option<Reference>, Option<Reference>)) -> iface::DeleteMessageArgs,
) {
    let Some(who) = who(ui) else { return };
    ui.chat.entry.grab_focus_without_selecting();
    let req = req(whose(ui, &who));
    let ui = ui.clone();
    glib::spawn_future_local(async move {
        if let Err(e) = service::asked(req).await {
            say(&ui, &e, None);
        }
        refresh(&ui);
    });
}

fn build_chat() -> (adw::OverlaySplitView, Chat) {
    // In the header bar (design language §3): face, name and presence on
    // one line each, ellipsized; Call, Video and Details at the end.
    let head = row(10);
    let face_slot = row(0);
    face_slot.set_valign(gtk::Align::Center);
    head.append(&face_slot);
    let words = column(0);
    words.set_valign(gtk::Align::Center);
    let title = one_line("", &["heading"]);
    let standing = one_line("", &["dim-label", "caption"]);
    words.append(&title);
    words.append(&standing);
    head.append(&words);
    let shared = icon_button("folder-symbolic", "Shared files");
    let video_call = icon_button("camera-video-symbolic", "Video call");
    video_call.set_visible(false);
    let call = icon_button("call-start-symbolic", "Call");
    let about = gtk::ToggleButton::new();
    about.set_icon_name("sidebar-show-right-symbolic");
    about.set_tooltip_text(Some("Details"));
    about.update_property(&[Property::Label("Details")]);
    about.add_css_class("flat");

    let messages = gtk::ListBox::new();
    messages.set_selection_mode(gtk::SelectionMode::None);
    messages.add_css_class("messages-list");
    messages.update_property(&[Property::Label("Messages")]);
    margins(&messages, 18, 12);
    // At the bottom, by the entry: a short conversation sits just above
    // where you write, as in other messengers.
    messages.set_valign(gtk::Align::End);
    let empty = label("No messages yet", &["dim-label"]);
    empty.set_halign(gtk::Align::Center);
    empty.set_valign(gtk::Align::Center);
    empty.set_vexpand(true);
    messages.set_vexpand(true);
    let inner = column(0);
    inner.append(&empty);
    inner.append(&messages);
    // A move whose new part has no message yet: its divider, last.
    let moved_end = column(0);
    margins(&moved_end, 0, 12);
    moved_end.set_visible(false);
    inner.append(&moved_end);
    // The conversation's column is 720 px at most (design language §4).
    let clamp = adw::Clamp::builder()
        .maximum_size(720)
        .tightening_threshold(560)
        .child(&inner)
        .vexpand(true)
        .build();
    let scroller = gtk::ScrolledWindow::builder()
        .hscrollbar_policy(gtk::PolicyType::Never)
        .vexpand(true)
        .child(&clamp)
        .build();

    let foot = row(6);
    margins(&foot, 8, 12);
    let entry = crate::writing::Writing::new("Your message");
    // Send is an arrow, disabled while there is nothing to send.
    let send = gtk::Button::from_icon_name("mail-send-symbolic");
    send.set_tooltip_text(Some("Send"));
    send.update_property(&[Property::Label("Send")]);
    send.add_css_class("suggested-action");
    send.add_css_class("circular");
    let attach = gtk::MenuButton::new();
    attach.set_icon_name("mail-attachment-symbolic");
    attach.add_css_class("flat");
    attach.add_css_class("circular");
    attach.set_tooltip_text(Some("Add a photo or file"));
    attach.update_property(&[Property::Label("Add a photo or file")]);
    let attach_pop = gtk::Popover::new();
    let offered = column(0);
    let take_photo = menu_item("Take a photo", "camera-photo-symbolic");
    let pick_photo = menu_item("Photo or video", "image-x-generic-symbolic");
    let pick_any = menu_item("File", "text-x-generic-symbolic");
    // Shown once a camera is found.
    take_photo.set_visible(false);
    offered.append(&take_photo);
    offered.append(&pick_photo);
    offered.append(&pick_any);
    attach_pop.set_child(Some(&offered));
    attach.set_popover(Some(&attach_pop));
    // Beside the box's last line as it grows.
    attach.set_valign(gtk::Align::End);
    send.set_valign(gtk::Align::End);
    foot.append(&attach);
    foot.append(&entry.widget);
    foot.append(&send);
    let attached = row(8);
    margins(&attached, 6, 14);
    let attached_says = one_line("", &["dim-label", "small"]);
    attached_says.set_hexpand(true);
    let attached_stop = icon_button("window-close-symbolic", "Send no files");
    attached.append(&attached_says);
    attached.append(&attached_stop);
    attached.set_visible(false);
    let doing = row(8);
    margins(&doing, 6, 14);
    let doing_says = one_line("", &["dim-label", "small"]);
    doing_says.set_hexpand(true);
    let doing_stop = icon_button("window-close-symbolic", "Stop");
    doing.append(&doing_says);
    doing.append(&doing_stop);
    doing.set_visible(false);
    // Quietly, above the field: whom nothing connects this person to in
    // a group (D89).
    let no_route = label("", &["dim-label", "small"]);
    margins(&no_route, 6, 14);
    no_route.set_xalign(0.0);
    no_route.set_visible(false);
    let compose_inner = column(0);
    compose_inner.append(&no_route);
    compose_inner.append(&doing);
    compose_inner.append(&attached);
    compose_inner.append(&foot);
    let compose = column(0);
    compose.append(
        &adw::Clamp::builder()
            .maximum_size(720)
            .tightening_threshold(560)
            .child(&compose_inner)
            .build(),
    );

    let recovered = label("", &["dim-label", "small"]);
    recovered.set_margin_start(12);
    recovered.set_margin_end(12);
    recovered.set_margin_bottom(8);
    recovered.set_visible(false);
    let unreadable = label("", &["warning", "small"]);
    unreadable.set_margin_start(12);
    unreadable.set_margin_end(12);
    unreadable.set_margin_bottom(8);
    unreadable.set_visible(false);
    let trust = label("", &["warning", "small"]);
    trust.set_margin_start(12);
    trust.set_margin_end(12);
    trust.set_margin_bottom(8);
    trust.set_visible(false);

    let body = column(0);
    body.append(&recovered);
    body.append(&unreadable);
    body.append(&trust);
    let moves = column(6);
    margins(&moves, 0, 12);
    moves.set_margin_bottom(8);
    moves.set_visible(false);
    body.append(&moves);
    // The text size, said for a moment over the conversation.
    let size_says = gtk::Label::new(None);
    let size_reset = gtk::Button::with_label("Reset");
    size_reset.add_css_class("flat");
    let pill = row(8);
    pill.add_css_class("text-size-pill");
    pill.append(&size_says);
    pill.append(&size_reset);
    let size_pill = gtk::Revealer::new();
    size_pill.set_child(Some(&pill));
    size_pill.set_transition_type(gtk::RevealerTransitionType::Crossfade);
    size_pill.set_halign(gtk::Align::Center);
    size_pill.set_valign(gtk::Align::Start);
    size_pill.set_margin_top(12);
    let over_messages = gtk::Overlay::new();
    over_messages.set_child(Some(&crate::fraction::unmeasured(&scroller)));
    over_messages.add_overlay(&size_pill);
    messages.add_css_class("conversation-text");
    entry.view().add_css_class("conversation-text");
    body.append(&over_messages);
    body.append(&compose);
    let reading = label("", &["dim-label"]);
    margins(&reading, 14, 14);
    reading.set_visible(false);
    body.append(&reading);

    let side = column(14);
    margins(&side, 12, 12);
    let panel_title = label("", &["title-3"]);
    panel_title.set_visible(false);
    side.append(&panel_title);
    // Details of a person (design language §3): the hero; name and
    // picture; keeping in touch; Connection one level down; Refuse last.
    let person = column(18);
    let hero = column(6);
    let picture = row(0);
    picture.set_halign(gtk::Align::Center);
    hero.append(&picture);
    let hero_name = label("", &["title-2"]);
    hero_name.set_xalign(0.5);
    hero_name.set_justify(gtk::Justification::Center);
    hero.append(&hero_name);
    let hero_presence = one_line("", &["dim-label"]);
    hero_presence.set_xalign(0.5);
    hero.append(&hero_presence);
    let hero_buttons = row(18);
    hero_buttons.set_halign(gtk::Align::Center);
    hero_buttons.set_margin_top(6);
    let hero_button = |icon: &str, words: &str| {
        let b = gtk::Button::from_icon_name(icon);
        b.add_css_class("circular");
        b.add_css_class("hero-button");
        b.set_tooltip_text(Some(words));
        b.update_property(&[Property::Label(words)]);
        let c = column(4);
        c.append(&b);
        let l = label(words, &["caption"]);
        l.set_xalign(0.5);
        c.append(&l);
        hero_buttons.append(&c);
        (c, b)
    };
    let (hero_call_box, hero_call) = hero_button("call-start-symbolic", "Call");
    let (hero_video_box, hero_video) = hero_button("camera-video-symbolic", "Video");
    let (hero_files_box, hero_files) = hero_button("folder-symbolic", "Files");
    hero.append(&hero_buttons);
    person.append(&hero);
    // Shared files, where it can be found by its words as well as the
    // hero's icon: the folder this conversation shares, in Files.
    let shared_row = shared_files_row();
    person.append(&boxed(&shared_row));

    // Name and picture.
    let naming = adw::PreferencesGroup::builder()
        .title("Name and picture")
        .description(
            "Only you see your name for them and the picture you choose. Introduce as is the \
             name you give them to others.",
        )
        .build();
    let name = adw::EntryRow::builder()
        .title("Your name for them")
        .show_apply_button(true)
        .build();
    naming.add(&name);
    // Same name as …: a warning beside the name, never a refusal (D141).
    let same_row = adw::ActionRow::builder().title("").build();
    same_row.add_css_class("warning");
    same_row.set_visible(false);
    naming.add(&same_row);
    let public = adw::EntryRow::builder()
        .title("Introduce as")
        .show_apply_button(true)
        .build();
    naming.add(&public);
    let their_row = adw::ActionRow::builder().title("Calls themselves").build();
    let clear_name = gtk::Button::with_label("Use their own name");
    clear_name.add_css_class("flat");
    clear_name.set_valign(gtk::Align::Center);
    their_row.add_suffix(&clear_name);
    their_row.set_visible(false);
    naming.add(&their_row);
    let picture_row = adw::PreferencesRow::builder()
        .title("Picture")
        .activatable(false)
        .focusable(false)
        .build();
    let whose_picture = label("Picture", &[]);
    let set_picture = own_picture_ui::flat("Choose…");
    set_picture.update_property(&[Property::Label("Choose a picture…")]);
    let clear_picture = own_picture_ui::flat("Remove");
    clear_picture.update_property(&[Property::Label("Remove the picture")]);
    let use_picture = own_picture_ui::flat(own_picture::USE_THIS);
    use_picture.set_visible(false);
    own_picture_ui::row_of(&picture_row).append(&own_picture_ui::over_buttons(
        &whose_picture,
        gtk::Orientation::Vertical,
        &[&use_picture, &clear_picture, &set_picture],
    ));
    naming.add(&picture_row);
    // Every name they are known by, as tapping their picture shows them.
    let names_row = adw::ActionRow::builder()
        .title("Names")
        .subtitle("What you, they and others call them")
        .activatable(true)
        .build();
    names_row.add_suffix(&gtk::Image::from_icon_name("go-next-symbolic"));
    naming.add(&names_row);
    person.append(&naming);

    // Keeping in touch: one line per direction of keeping messages, and
    // introducing them.
    let keeping = adw::PreferencesGroup::builder()
        .title("Keeping in touch")
        .build();
    let hosting_rows = gtk::ListBox::new();
    hosting_rows.add_css_class("boxed-list");
    hosting_rows.set_selection_mode(gtk::SelectionMode::None);
    let introduce = adw::ActionRow::builder()
        .title("Introduce to…")
        .activatable(true)
        .build();
    introduce.add_suffix(&gtk::Image::from_icon_name("go-next-symbolic"));
    let met = gtk::Label::new(None);
    hosting_rows.append(&introduce);
    keeping.add(&hosting_rows);
    person.append(&keeping);

    // Connection ›, for the technical 10%.
    let more = gtk::ListBox::new();
    more.add_css_class("boxed-list");
    more.set_selection_mode(gtk::SelectionMode::None);
    let connection_row = adw::ActionRow::builder()
        .title("Connection")
        .activatable(true)
        .build();
    connection_row.add_suffix(&gtk::Image::from_icon_name("go-next-symbolic"));
    more.append(&connection_row);
    let (suite_row, move_suite) = new_suite_row();
    more.append(&suite_row);
    person.append(&more);
    person.append(&move_suite);

    // Someone who lost every device comes back with a code shown here.
    let help_back = gtk::Button::with_label("Help them come back…");
    help_back.add_css_class("flat");
    person.append(&help_back);

    // Refuse, last, in red, confirmed.
    let refuse = gtk::Button::with_label("Refuse…");
    refuse.add_css_class("flat");
    refuse.add_css_class("destructive-text");
    person.append(&gtk::Separator::new(gtk::Orientation::Horizontal));
    person.append(&refuse);

    // Details › Connection: how they are reached, in words, and what can
    // be changed about it.
    let conn = column(18);
    margins(&conn, 12, 12);
    let now_group = adw::PreferencesGroup::builder().title("Right now").build();
    let now_box = column(6);
    let conn_state = label("", &[]);
    now_box.append(&conn_state);
    let reach_now = label("", &["dim-label"]);
    reach_now.set_visible(false);
    now_box.append(&reach_now);
    let neighbour = label("", &["dim-label", "caption"]);
    neighbour.set_visible(false);
    now_box.append(&neighbour);
    now_group.add(&now_box);
    conn.append(&now_group);
    let route_group = adw::PreferencesGroup::builder()
        .title("How your devices reach them")
        .build();
    let direct = gtk::CheckButton::new();
    let hosts_only = gtk::CheckButton::new();
    hosts_only.set_group(Some(&direct));
    let direct_row = adw::ActionRow::builder()
        .title("Directly")
        .subtitle("If they trust you too")
        .activatable_widget(&direct)
        .build();
    direct_row.add_prefix(&direct);
    let hosts_row = adw::ActionRow::builder()
        .title("Through always-on devices only")
        .subtitle("They don't learn where your devices are.")
        .activatable_widget(&hosts_only)
        .build();
    hosts_row.add_prefix(&hosts_only);
    route_group.add(&direct_row);
    route_group.add(&hosts_row);
    let reach_through = adw::SwitchRow::builder()
        .title("Let others reach you through them")
        .subtitle("Off, you still see what they write.")
        .build();
    route_group.add(&reach_through);
    conn.append(&route_group);
    let told_nothing = label("", &["dim-label", "caption"]);
    conn.append(&told_nothing);
    // Last, so that nothing above moves when it is shown: only where the
    // service says what they are told, and there is something to tell.
    let hosts = column(8);
    hosts.append(&label("Your always-on devices", &["heading"]));
    let tell_where = choice("");
    hosts.append(&tell_where);
    hosts.append(&label(model::TELL_WHERE_WHY, &["dim-label", "small"]));
    let named_list = column(4);
    hosts.append(&named_list);
    let said_no = label(model::SAID_NO, &["dim-label", "small"]);
    said_no.set_visible(false);
    hosts.append(&said_no);
    hosts.set_visible(false);
    conn.append(&hosts);
    // Hosting them, last of all for the same reason.
    let hosting = column(8);
    hosting.append(&label("Keeping messages", &["heading"]));
    let hosting_list = column(8);
    hosting.append(&hosting_list);
    hosting.set_visible(false);
    conn.append(&hosting);
    side.append(&person);
    let group = column(14);
    group.append(&label("In this group", &["heading"]));
    let members = column(6);
    group.append(&members);
    let handing = column(6);
    group.append(&handing);
    let add_people = gtk::Button::with_label("Add people");
    group.append(&add_people);
    let keep = gtk::Button::with_label(model::KEEP_GROUP);
    keep.set_visible(false);
    group.append(&keep);
    let group_shared_row = shared_files_row();
    group.append(&boxed(&group_shared_row));
    group.append(&gtk::Separator::new(gtk::Orientation::Horizontal));
    let share_here = choice(model::SHARE_HERE);
    let sharing = column(14);
    sharing.append(&share_here);
    let share_waits = label("", &["dim-label", "small"]);
    share_waits.set_visible(false);
    sharing.append(&share_waits);
    let share_names = label("", &["dim-label", "small"]);
    share_names.set_visible(false);
    sharing.append(&share_names);
    sharing.append(&gtk::Separator::new(gtk::Orientation::Horizontal));
    sharing.set_visible(false);
    group.append(&sharing);
    let introduce_unasked = adw::SwitchRow::builder()
        .title(model::INTRODUCE_UNASKED)
        .subtitle(model::INTRODUCE_UNASKED_OFF)
        .build();
    let unasked_list = boxed(&introduce_unasked);
    unasked_list.set_visible(false);
    group.append(&unasked_list);
    let (group_suite_row, group_move_suite) = new_suite_row();
    group.append(&boxed(&group_suite_row));
    group.append(&group_move_suite);
    let start_fresh = gtk::Button::with_label(model::START_FRESH);
    start_fresh.add_css_class("flat");
    start_fresh.set_halign(gtk::Align::Start);
    start_fresh.set_visible(false);
    group.append(&start_fresh);
    // Last, in red text; the fill is the confirmation's own (§3, §7).
    let leave = gtk::Button::with_label("Leave group…");
    leave.add_css_class("flat");
    leave.add_css_class("destructive-text");
    leave.set_halign(gtk::Align::Start);
    group.append(&leave);
    group.set_visible(false);
    side.append(&group);

    let side_scroll = gtk::ScrolledWindow::builder()
        .hscrollbar_policy(gtk::PolicyType::Never)
        .vexpand(true)
        .child(&adw::Clamp::builder().maximum_size(600).child(&side).build())
        .build();
    let details_head = adw::HeaderBar::new();
    details_head.set_show_end_title_buttons(false);
    details_head.set_show_start_title_buttons(false);
    let details_root = adw::ToolbarView::new();
    details_root.add_top_bar(&details_head);
    details_root.set_content(Some(&side_scroll));
    let conn_head = adw::HeaderBar::new();
    conn_head.set_show_end_title_buttons(false);
    conn_head.set_show_start_title_buttons(false);
    let conn_view = adw::ToolbarView::new();
    conn_view.add_top_bar(&conn_head);
    conn_view.set_content(Some(
        &gtk::ScrolledWindow::builder()
            .hscrollbar_policy(gtk::PolicyType::Never)
            .vexpand(true)
            .child(&adw::Clamp::builder().maximum_size(600).child(&conn).build())
            .build(),
    ));
    let details_nav = adw::NavigationView::new();
    details_nav.add(
        &adw::NavigationPage::builder()
            .title("Details")
            .tag("details")
            .child(&details_root)
            .build(),
    );
    details_nav.add(
        &adw::NavigationPage::builder()
            .title("Connection")
            .tag("connection")
            .child(&conn_view)
            .build(),
    );
    let details_view = details_nav.clone();

    // Beside the conversation when wide, so that what this person wrote
    // stays in sight; over it when narrow.
    body.set_hexpand(true);
    let panel = adw::OverlaySplitView::new();
    panel.set_sidebar_position(gtk::PackType::End);
    panel.set_content(Some(&body));
    panel.set_sidebar(Some(&details_view));
    panel.set_show_sidebar(false);
    panel.set_min_sidebar_width(300.0);
    panel.set_max_sidebar_width(360.0);
    let beside = panel.clone();

    let chat = Chat {
        face: face_slot,
        shared,
        call,
        video_call,
        title,
        standing,
        recovered,
        unreadable,
        trust,
        no_route,
        moves,
        compose,
        reading,
        my_role: RefCell::new((String::new(), String::new())),
        empty,
        scroller,
        messages,
        host_cards: RefCell::new(Vec::new()),
        host_cards_drawn: RefCell::new(None),
        entry,
        send,
        about,
        head,
        panel,
        size_pill,
        size_says,
        size_reset,
        size_gen: Cell::new(0),
        panel_title,
        name,
        their_row,
        public,
        public_named: RefCell::new((String::new(), String::new())),
        same_row,
        names_row,
        hero_name,
        hero_presence,
        hero_call,
        hero_call_box,
        hero_video,
        hero_video_box,
        hero_files,
        hero_files_box,
        shared_row,
        group_shared_row,
        hosting_rows,
        details_nav,
        details_scroll: side_scroll,
        connection_row,
        conn_state,
        suite_row,
        move_suite,
        group_suite_row,
        group_move_suite,
        dividers: RefCell::default(),
        cards: RefCell::default(),
        openers: RefCell::default(),
        copies_drawn: RefCell::default(),
        starts: RefCell::default(),
        moved_end,
        clear_name,
        picture,
        set_picture,
        clear_picture,
        whose_picture,
        use_picture,
        named: RefCell::new((String::new(), String::new())),
        direct,
        hosts_only,
        reach_through,
        told_nothing,
        hosts,
        tell_where,
        named_list,
        said_no,
        reach_now,
        neighbour,
        hosting,
        hosting_list,
        hosting_drawn: RefCell::new(None),
        refuse,
        person,
        group,
        members,
        add_people,
        keep,
        share_here,
        share_waits,
        share_names,
        sharing,
        introduce_unasked,
        leave,
        handing,
        start_fresh,
        met,
        introduce,
        help_back,
        pinned: Cell::new(true),
        shown: RefCell::new(None),
        wanted: RefCell::new((String::new(), MESSAGES_PAGE)),
        undrawn: Cell::new(0),
        filling: Cell::new(0),
        kept: RefCell::default(),
        asked: Cell::new(0),
        drawn: Cell::new(0),
        marked: RefCell::default(),
        members_drawn: RefCell::default(),
        members_now: RefCell::default(),
        writers: RefCell::default(),
        older: Cell::new(false),
        doing,
        doing_says,
        doing_stop,
        replying: RefCell::new(None),
        editing: RefCell::new(None),
        attach_pop,
        take_photo,
        pick_photo,
        pick_any,
        attached,
        attached_says,
        attached_stop,
        attaching: RefCell::new(Vec::new()),
    };
    (beside, chat)
}

fn build_call() -> (gtk::Overlay, CallPage) {
    let page = column(18);
    page.set_valign(gtk::Align::Center);
    page.set_halign(gtk::Align::Center);
    let picture = row(0);
    picture.set_halign(gtk::Align::Center);
    picture.append(&face("", None, 112));
    let name = gtk::Label::new(None);
    name.add_css_class("title-2");
    let standing = gtk::Label::new(None);
    standing.add_css_class("dim-label");
    let trouble = gtk::Label::new(None);
    trouble.add_css_class("warning");
    trouble.set_wrap(true);
    trouble.set_max_width_chars(48);
    trouble.set_justify(gtk::Justification::Center);
    // Its room is kept whether it says anything or not, so that nothing moves
    // under a person's pointer when it does.
    trouble.set_lines(2);
    trouble.set_size_request(-1, 44);
    trouble.set_valign(gtk::Align::Start);
    // Round buttons with their words under them (design language §5):
    // Answer green; then Mute · Camera · End call, End call red and set
    // apart; the state said by icon and words ("Unmute").
    let buttons = row(12);
    buttons.set_halign(gtk::Align::Center);
    buttons.add_css_class("call-controls");
    let answer = gtk::Button::new();
    call_button(answer.upcast_ref(), "call-start-symbolic", "Answer");
    answer.add_css_class("call-answer");
    let hide = gtk::Button::new();
    call_button(hide.upcast_ref(), "view-conceal-symbolic", "Hide video");
    hide.set_visible(false);
    let mute = gtk::ToggleButton::new();
    call_button(
        mute.upcast_ref(),
        "microphone-sensitivity-high-symbolic",
        "Mute",
    );
    let end = gtk::Button::new();
    call_button(end.upcast_ref(), "call-stop-symbolic", "End call");
    end.add_css_class("destructive-action");
    end.set_margin_start(12);
    let camera = gtk::ToggleButton::new();
    call_button(camera.upcast_ref(), "camera-video-symbolic", "Camera");
    camera.set_visible(false);
    // Over video the row says who and how long too, and has Shared files,
    // so that none of it is stacked below to take room from the picture
    // (as on Android).
    let row_name = one_line("", &["caption-heading"]);
    let row_line = one_line("", &["caption"]);
    row_name.set_max_width_chars(18);
    row_line.set_max_width_chars(18);
    let row_title = column(0);
    row_title.append(&row_name);
    row_title.append(&row_line);
    row_title.set_valign(gtk::Align::Center);
    row_title.set_margin_start(8);
    row_title.set_margin_end(6);
    row_title.set_visible(false);
    let row_shared = gtk::Button::new();
    call_button(row_shared.upcast_ref(), "folder-symbolic", "Files");
    row_shared.update_property(&[Property::Label("Shared files")]);
    row_shared.set_tooltip_text(Some("Shared files"));
    row_shared.set_visible(false);
    let row_add = gtk::Button::new();
    call_button(row_add.upcast_ref(), "list-add-symbolic", "Add");
    row_add.update_property(&[Property::Label(model::ADD_PEOPLE)]);
    row_add.set_tooltip_text(Some(model::ADD_PEOPLE));
    row_add.set_visible(false);
    buttons.append(&row_title);
    buttons.append(&answer);
    buttons.append(&mute);
    buttons.append(&camera);
    buttons.append(&hide);
    buttons.append(&row_shared);
    buttons.append(&row_add);
    buttons.append(&end);
    // Their picture fills the room it has, keeping its centre
    // (`basics/video.md#viewports`); clicked, it shows whole, with bars of
    // the window's own colour.
    let theirs = gtk::Picture::new();
    theirs.set_size_request(240, 135);
    theirs.set_can_shrink(true);
    theirs.set_content_fit(gtk::ContentFit::Cover);
    theirs.set_hexpand(true);
    theirs.set_vexpand(true);
    theirs.set_widget_name("their-video");
    theirs.set_tooltip_text(Some("Click to see the whole picture"));
    let whole = Rc::new(Cell::new(false));
    let click = gtk::GestureClick::new();
    {
        let (whole, theirs) = (whole.clone(), theirs.clone());
        click.connect_released(move |_, _, _, _| {
            whole.set(!whole.get());
            theirs.set_content_fit(if whole.get() {
                gtk::ContentFit::Contain
            } else {
                gtk::ContentFit::Cover
            });
            theirs.set_tooltip_text(Some(if whole.get() {
                "Click to fill the window"
            } else {
                "Click to see the whole picture"
            }));
        });
    }
    theirs.add_controller(click);
    let stage_face = row(0);
    stage_face.set_halign(gtk::Align::Center);
    stage_face.set_valign(gtk::Align::Center);
    let stage = gtk::Overlay::new();
    stage.set_child(Some(&theirs));
    stage.add_overlay(&stage_face);
    stage.set_visible(false);
    stage.set_overflow(gtk::Overflow::Hidden);
    stage.add_css_class("picture");
    // What this person sends, small in a corner of theirs and outside the
    // layout, so that turning the camera on moves nothing under the pointer.
    let mine = gtk::Picture::new();
    mine.set_can_shrink(true);
    mine.set_content_fit(gtk::ContentFit::Fill);
    mine.set_widget_name("my-video");
    let reticle = gtk::DrawingArea::new();
    reticle.set_can_target(false);
    let reticle_at: Rc<Cell<Option<crate::viewport::Crop>>> = Rc::default();
    {
        let at = reticle_at.clone();
        reticle.set_draw_func(move |_, cr, w, h| {
            if let Some(r) = at.get() {
                draw_reticle(cr, f64::from(w), f64::from(h), r);
            }
        });
    }
    // A group call's faces, laid out over the room; between two, none.
    let faces = gtk::Fixed::new();
    faces.set_halign(gtk::Align::Fill);
    faces.set_valign(gtk::Align::Fill);
    // Shown only on a group call, so that between two it takes no clicks
    // from their picture.
    faces.set_visible(false);
    stage.add_overlay(&faces);
    let mine_view = gtk::Overlay::new();
    mine_view.set_child(Some(&mine));
    mine_view.add_overlay(&reticle);
    mine_view.set_overflow(gtk::Overflow::Hidden);
    mine_view.add_css_class("self-view");
    mine_view.set_visible(false);
    // Placed on the picture's own corner as it is drawn (`place_self_view`).
    mine_view.set_halign(gtk::Align::Start);
    mine_view.set_valign(gtk::Align::Start);
    mine_view.set_can_target(false);
    stage.add_overlay(&mine_view);
    // Before anything of theirs is shown, a quiet line asks, over the top of
    // where it would be, so that nothing moves when it comes or goes.
    let ask_line = row(10);
    ask_line.add_css_class("video-ask");
    ask_line.set_halign(gtk::Align::Center);
    ask_line.set_valign(gtk::Align::Start);
    ask_line.set_margin_top(12);
    let ask_says = gtk::Label::new(None);
    ask_says.set_ellipsize(gtk::pango::EllipsizeMode::End);
    let ask_show = gtk::Button::with_label("Show video");
    ask_show.add_css_class("flat");
    ask_line.append(&ask_says);
    ask_line.append(&ask_show);
    ask_line.set_visible(false);
    stage.add_overlay(&ask_line);
    page.append(&stage);
    page.append(&picture);
    page.append(&name);
    page.append(&standing);
    // A ring in a group: that it is one, who is calling, who else is in it,
    // who looks after it, whether answering joins it; and where the
    // always-on device must be asked about, the question, answered here.
    let group_lines = column(4);
    group_lines.set_halign(gtk::Align::Center);
    group_lines.set_visible(false);
    page.append(&group_lines);
    let reach_answers = row(8);
    reach_answers.set_halign(gtk::Align::Center);
    let answer_share = gtk::Button::with_label(model::ANSWER_SHARING);
    answer_share.add_css_class("suggested-action");
    answer_share.add_css_class("pill");
    let answer_no_share = gtk::Button::with_label(model::ANSWER_NOT_SHARING);
    answer_no_share.add_css_class("pill");
    reach_answers.append(&answer_share);
    reach_answers.append(&answer_no_share);
    reach_answers.set_visible(false);
    page.append(&reach_answers);
    page.append(&buttons);
    let shared = gtk::Button::with_label("Shared files");
    shared.set_halign(gtk::Align::Center);
    page.append(&shared);
    // The button to the call's people: Add people between two, Who is in
    // it on a group call.
    let add = gtk::Button::with_label(model::ADD_PEOPLE);
    add.set_halign(gtk::Align::Center);
    add.add_css_class("pill");
    add.set_visible(false);
    page.append(&add);
    // On a group call, what it opens over the call, with or without video:
    // who is in the group, each on the call or with Ring, and Add people,
    // and under it who may where this person may not. Nothing of it is laid
    // out under the call.
    let people_box = column(10);
    margins(&people_box, 6, 6);
    people_box.set_width_request(300);
    let people_title = one_line("", &["heading"]);
    people_title.set_halign(gtk::Align::Start);
    people_box.append(&people_title);
    let people = column(4);
    people_box.append(&people);
    let people_add = gtk::Button::with_label(model::ADD_PEOPLE);
    people_add.add_css_class("pill");
    people_box.append(&people_add);
    let add_why = label("", &["dim-label", "caption"]);
    add_why.set_halign(gtk::Align::Start);
    add_why.set_visible(false);
    people_box.append(&add_why);
    let people_pop = gtk::Popover::new();
    people_pop.set_child(Some(&people_box));
    people_pop.set_parent(&add);
    page.append(&trouble);
    let call = CallPage {
        picture,
        name,
        standing,
        trouble,
        answer,
        mute,
        end,
        hide,
        buttons: buttons.clone(),
        compact: Cell::new(false),
        row_hover: {
            let hover = gtk::EventControllerMotion::new();
            buttons.add_controller(hover.clone());
            hover
        },
        stirred: Rc::new(Cell::new(std::time::Instant::now())),
        faded: Rc::default(),
        ask_line,
        ask_says,
        ask_show,
        call_id: RefCell::new(None),
        shows: Cell::new(false),
        cameras: RefCell::default(),
        hid: Cell::new(false),
        answering: Cell::new(false),
        camera_first: Cell::new(false),
        shared,
        row_title,
        row_name,
        row_line,
        row_shared,
        row_add,
        add_offered: Cell::new((false, false)),
        in_group: Cell::new(false),
        with: RefCell::new(None),
        sound: RefCell::new(None),
        theirs,
        stage,
        stage_face,
        page: page.clone(),
        mine_view,
        mine,
        reticle,
        reticle_at,
        whole,
        camera,
        faces,
        tiles: RefCell::default(),
        voices: RefCell::default(),
        group_lines,
        reach_answers,
        answer_share,
        answer_no_share,
        add,
        people_pop,
        people_title,
        people,
        people_drawn: RefCell::default(),
        people_add,
        add_why,
        joins: Cell::new(false),
    };
    let over = gtk::Overlay::new();
    over.set_child(Some(&page));
    // Moving over the call, or clicking it, brings the compact row back;
    // a click that does is taken by it, so that nothing under the faded
    // row is pressed unseen.
    let motion = gtk::EventControllerMotion::new();
    {
        let (stirred, faded, buttons) = (
            call.stirred.clone(),
            call.faded.clone(),
            call.buttons.clone(),
        );
        motion.connect_motion(move |_, _, _| {
            stirred.set(std::time::Instant::now());
            if faded.get() {
                fade_controls(&buttons, &faded, false);
            }
        });
    }
    over.add_controller(motion);
    let tap = gtk::GestureClick::new();
    tap.set_propagation_phase(gtk::PropagationPhase::Capture);
    {
        let (stirred, faded, buttons) = (
            call.stirred.clone(),
            call.faded.clone(),
            call.buttons.clone(),
        );
        tap.connect_pressed(move |g, _, _, _| {
            stirred.set(std::time::Instant::now());
            if faded.get() {
                fade_controls(&buttons, &faded, false);
                g.set_state(gtk::EventSequenceState::Claimed);
            }
        });
    }
    over.add_controller(tap);
    (over, call)
}

/// The compact row of a call's buttons fades, or comes back. Faded, it
/// takes no clicks.
fn fade_controls(buttons: &gtk::Box, faded: &Cell<bool>, fade: bool) {
    faded.set(fade);
    if fade {
        buttons.add_css_class("faded");
    } else {
        buttons.remove_css_class("faded");
    }
    buttons.set_can_target(!fade);
}

/// How long the compact row stays with nothing moving over the call.
const CONTROLS_STAY: std::time::Duration = std::time::Duration::from_secs(4);

/// The call's buttons as a row below it, or, while it shows video, a
/// compact one over the bottom of the picture: in a picture taller than
/// wide, slimmer still.
fn place_controls(c: &CallPage, compact: bool, portrait: bool) {
    if c.compact.get() != compact {
        c.compact.set(compact);
        if let Some(parent) = c.buttons.parent() {
            if let Some(b) = parent.downcast_ref::<gtk::Box>() {
                b.remove(&c.buttons);
            } else if let Some(o) = parent.downcast_ref::<gtk::Overlay>() {
                o.remove_overlay(&c.buttons);
            }
        }
        let (w, h) = if compact { (-1, -1) } else { (88, -1) };
        for b in [
            c.answer.upcast_ref::<gtk::Widget>(),
            c.mute.upcast_ref(),
            c.camera.upcast_ref(),
            c.hide.upcast_ref(),
            c.row_shared.upcast_ref(),
            c.row_add.upcast_ref(),
            c.end.upcast_ref(),
        ] {
            b.set_size_request(w, h);
        }
        // Over video, one row: who and how long, and Shared files, are in
        // it, and nothing is stacked below the picture.
        c.row_title.set_visible(compact);
        for w in [
            c.name.upcast_ref::<gtk::Widget>(),
            c.standing.upcast_ref(),
            c.shared.upcast_ref(),
        ] {
            w.set_visible(!compact);
        }
        if compact {
            c.buttons.add_css_class("compact");
            c.buttons.set_spacing(6);
            c.buttons.set_valign(gtk::Align::End);
            c.buttons.set_margin_bottom(12);
            c.stage.add_overlay(&c.buttons);
            c.stirred.set(std::time::Instant::now());
        } else {
            c.buttons.remove_css_class("compact");
            c.buttons.set_spacing(12);
            c.buttons.set_valign(gtk::Align::Fill);
            c.buttons.set_margin_bottom(0);
            // Back below the name, how the call stands, and what a group's
            // ring says.
            c.page
                .insert_child_after(&c.buttons, Some(&c.reach_answers));
            fade_controls(&c.buttons, &c.faded, false);
        }
    }
    if portrait {
        c.buttons.add_css_class("slim");
    } else {
        c.buttons.remove_css_class("slim");
    }
    let shared = compact && c.shared.is_sensitive();
    if c.row_shared.is_visible() != shared {
        c.row_shared.set_visible(shared);
    }
    show_add(c);
    // Below the picture only when it says something.
    let trouble = !compact || !c.trouble.text().is_empty();
    if c.trouble.is_visible() != trouble {
        c.trouble.set_visible(trouble);
    }
}

/// The button to the call's people where the call's buttons are: below
/// them, or over video in the compact row, which keeps everything else off
/// the picture. On a group call it is Who is in it, and opens the list of
/// who is in the group over the call; between two, Add people.
fn show_add(c: &CallPage) {
    let (offered, may) = c.add_offered.get();
    let group = c.in_group.get();
    let compact = c.compact.get();
    let (full, short, icon) = model::call_people_button(group);
    if c.add.label().as_deref() != Some(full) {
        c.add.set_label(full);
        c.row_add.update_property(&[Property::Label(full)]);
        set_call_words(&c.row_add, icon, short);
    }
    // In a group the list is always open to look at; Add people in it is
    // for whoever may.
    let usable = group || may;
    for (b, shown) in [
        (&c.add, offered && !compact),
        (&c.row_add, offered && compact),
    ] {
        if b.is_visible() != shown {
            b.set_visible(shown);
        }
        if b.is_sensitive() != usable {
            b.set_sensitive(usable);
        }
    }
    // In the row, its name is its tooltip.
    if c.row_add.tooltip_text().as_deref() != Some(full) {
        c.row_add.set_tooltip_text(Some(full));
    }
    if c.people_add.is_sensitive() != may {
        c.people_add.set_sensitive(may);
    }
    let why_shown = !may && !c.add_why.text().is_empty();
    if c.add_why.is_visible() != why_shown {
        c.add_why.set_visible(why_shown);
    }
    // Not offered, or no longer a group call: the list closes.
    if (!offered || !group) && c.people_pop.is_visible() {
        c.people_pop.popdown();
    }
}

/// The button to the call's people, clicked: on a group call the list of
/// who is in it opens over the call, from where the button is; between
/// two, Add people.
fn call_people(ui: &Rc<Ui>, from: &gtk::Button) {
    let c = &ui.calling;
    if !c.in_group.get() {
        add_to_call(ui);
        return;
    }
    let pop = &c.people_pop;
    if pop.parent().as_ref() != Some(from.upcast_ref()) {
        pop.popdown();
        pop.unparent();
        pop.set_parent(from);
    }
    // Over video the row stays while the list is open.
    c.stirred.set(std::time::Instant::now());
    pop.set_position(if from == &c.row_add {
        gtk::PositionType::Top
    } else {
        gtk::PositionType::Bottom
    });
    pop.popup();
}

/// A call's button: its icon, with its words under it, named by them.
fn call_button(b: &gtk::Button, icon: &str, words: &str) {
    let inside = column(2);
    // The icon in a 56 px circle, the words under it (design language §5);
    // over video, the compact row draws them as one pill instead.
    let circle = row(0);
    circle.add_css_class("call-circle");
    circle.set_halign(gtk::Align::Center);
    let image = gtk::Image::from_icon_name(icon);
    image.set_pixel_size(20);
    image.set_hexpand(true);
    image.set_halign(gtk::Align::Center);
    circle.append(&image);
    inside.append(&circle);
    inside.append(&gtk::Label::new(Some(words)));
    b.set_child(Some(&inside));
    b.add_css_class("call-button");
    b.set_size_request(88, -1);
    set_call_words(b, icon, words);
}

/// Changes what a call's button says, and its icon.
fn set_call_words(b: &gtk::Button, icon: &str, words: &str) {
    if let Some(inside) = b.child() {
        if let Some(i) = inside
            .first_child()
            .and_then(|c| c.first_child())
            .and_downcast::<gtk::Image>()
        {
            i.set_icon_name(Some(icon));
        }
        if let Some(l) = inside.last_child().and_downcast::<gtk::Label>() {
            l.set_text(words);
        }
    }
    b.update_property(&[Property::Label(words)]);
    note_words(b, words);
}

fn build_files() -> (gtk::ScrolledWindow, Files) {
    // As wide as the window: a folder's names and columns use the room.
    let inner = column(18);
    margins(&inner, 18, 24);
    let s = gtk::ScrolledWindow::builder()
        .hscrollbar_policy(gtk::PolicyType::Never)
        .vexpand(true)
        .hexpand(true)
        .child(&inner)
        .build();
    let head = row(8);
    let words = column(0);
    words.set_hexpand(true);
    let title = label("Files", &["title-2"]);
    let note = label(&model::folder_line(model::FOLDER), &["dim-label"]);
    words.append(&title);
    words.append(&note);
    head.append(&words);
    let add = gtk::Button::with_label("Add files");
    add.set_valign(gtk::Align::Center);
    let new_folder = gtk::Button::with_label("New folder");
    new_folder.set_valign(gtk::Align::Center);
    let open = gtk::Button::with_label("Open folder");
    open.set_valign(gtk::Align::Center);
    let deleted = gtk::Button::with_label("Recently deleted");
    deleted.set_valign(gtk::Align::Center);
    let talk = gtk::Button::with_label("Open conversation");
    talk.set_valign(gtk::Align::Center);
    talk.set_visible(false);
    // On the title's line, between it and the menu, at its end.
    let search = gtk::SearchEntry::new();
    search.set_placeholder_text(Some("Search this folder"));
    search.update_property(&[Property::Label("Search this folder")]);
    search.set_width_chars(10);
    search.set_max_width_chars(22);
    search.set_valign(gtk::Align::Center);
    head.append(&search);
    // Add files, New folder and Open folder in a menu of their own, so the
    // title is not crushed (draft 2, §3).
    let more = column(0);
    for b in [&add, &new_folder, &open, &deleted] {
        b.add_css_class("flat");
        if let Some(l) = b.child().and_downcast::<gtk::Label>() {
            l.set_xalign(0.0);
        }
        more.append(b);
    }
    let pop = gtk::Popover::new();
    pop.set_child(Some(&more));
    for b in [&add, &new_folder, &open, &deleted] {
        let p = pop.clone();
        b.connect_clicked(move |_| p.popdown());
    }
    let menu = gtk::MenuButton::new();
    menu.set_icon_name("view-more-symbolic");
    menu.set_tooltip_text(Some("More"));
    menu.update_property(&[Property::Label("More")]);
    menu.set_valign(gtk::Align::Center);
    menu.set_popover(Some(&pop));
    head.append(&menu);
    inner.append(&head);
    let two = label("", &["banner"]);
    two.set_visible(false);
    inner.append(&two);
    // Inside a folder, where it is (scrolled sideways if it is long, so that
    // it never makes the page wider than the window), and in one shared
    // with someone, the conversation with them; at the top, the title says.
    let crumbs = row(0);
    crumbs.set_valign(gtk::Align::Center);
    let crumbs_line = row(8);
    crumbs_line.append(
        &gtk::ScrolledWindow::builder()
            .hscrollbar_policy(gtk::PolicyType::External)
            .vscrollbar_policy(gtk::PolicyType::Never)
            .propagate_natural_width(true)
            .propagate_natural_height(true)
            .hexpand(true)
            .child(&crumbs)
            .build(),
    );
    crumbs_line.append(&talk);
    crumbs_line.set_visible(false);
    inner.append(&crumbs_line);
    let sorts = column(0);
    let heads = row(12);
    margins(&heads, 0, 12);
    let sort_button = |words: &str| {
        let b = gtk::Button::with_label(words);
        b.add_css_class("flat");
        b.add_css_class("small");
        if let Some(l) = b.child().and_downcast::<gtk::Label>() {
            l.set_xalign(0.0);
        }
        b.update_property(&[Property::Label(&format!(
            "Sort by {}",
            words.to_lowercase()
        ))]);
        b
    };
    let by_name = sort_button("Name");
    by_name.set_hexpand(true);
    // Beside the picture each row starts with.
    by_name.set_margin_start(ROW_PICTURE + 12 - 10);
    let by_time = sort_button("Modified");
    by_time.set_size_request(TIME_WIDTH, -1);
    let by_size = sort_button("Size");
    by_size.set_size_request(SIZE_WIDTH, -1);
    if let Some(l) = by_size.child().and_downcast::<gtk::Label>() {
        l.set_xalign(1.0);
    }
    let menu_room = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    menu_room.set_size_request(MENU_WIDTH, -1);
    heads.append(&by_name);
    heads.append(&by_time);
    heads.append(&by_size);
    heads.append(&menu_room);
    sorts.append(&heads);
    inner.append(&sorts);
    let list = gtk::ListBox::new();
    list.set_selection_mode(gtk::SelectionMode::None);
    list.add_css_class("boxed-list");
    inner.append(&list);
    let page = s.clone();
    (
        s,
        Files {
            title,
            note,
            add,
            new_folder,
            open,
            deleted,
            talk,
            crumbs,
            crumbs_line,
            crumbs_drawn: RefCell::default(),
            drawn: RefCell::default(),
            thumbs_wait: RefCell::default(),
            search,
            by_name,
            by_time,
            by_size,
            list,
            two,
            page,
        },
    )
}

/// How wide the columns beside a file's name are, and the room its menu
/// and its picture take.
const TIME_WIDTH: i32 = 150;
const SIZE_WIDTH: i32 = 90;
const MENU_WIDTH: i32 = 34;
const ROW_PICTURE: i32 = 40;
/// Files larger than this are not copied out to make a small picture of.
const THUMB_AT_MOST: u64 = 50_000_000;

/// Your devices, from the sidebar's foot (design language draft 2): the
/// devices and Add a device. The person's name and their guardians are
/// built here, for Preferences' Profile and Recovery (§3), and returned.
fn build_devices() -> (
    gtk::ScrolledWindow,
    Devices,
    adw::PreferencesGroup,
    gtk::Box,
) {
    let (s, inner) = page();
    let words = column(0);
    words.append(&label("Your devices", &["title-2"]));
    let copies = label("", &["dim-label"]);
    words.append(&copies);
    inner.append(&words);
    let list = column(0);
    inner.append(&list);
    let adding = column(8);
    adding.append(&label("Add a device", &["heading"]));
    adding.append(&label(
        "Type the code shown on the new device",
        &["dim-label"],
    ));
    let line = row(8);
    let code = gtk::Entry::new();
    code.set_hexpand(true);
    code.set_placeholder_text(Some("4-amber-harbor-quiet"));
    code.update_property(&[Property::Label("The code shown on the new device")]);
    let add = gtk::Button::with_label("Add");
    add.add_css_class("suggested-action");
    line.append(&code);
    line.append(&add);
    adding.append(&line);
    let add_admin = gtk::CheckButton::with_label(model::ADD_AS_ADMIN);
    adding.append(&add_admin);
    let (more, add_at) = pair_at_field();
    adding.append(&more);
    let said = label("", &["dim-label"]);
    adding.append(&said);
    inner.append(&adding);
    // Preferences › General › Profile.
    let profile = adw::PreferencesGroup::builder().title("Profile").build();
    let you = adw::ActionRow::builder()
        .title("Your name")
        .subtitle_selectable(true)
        .build();
    let change_you = gtk::Button::with_label("Change");
    change_you.add_css_class("flat");
    change_you.set_valign(gtk::Align::Center);
    change_you.update_property(&[Property::Label("Change your name")]);
    you.add_suffix(&change_you);
    profile.add(&you);
    let picture = own_picture_ui::build(&profile);
    // Preferences › Recovery: guardians, and the people this person guards.
    let recovery = column(18);
    let guard = column(4);
    guard.append(&label("Guardians", &["heading"]));
    let guardians = label("", &["dim-label"]);
    guardians.set_wrap(true);
    guardians.set_xalign(0.0);
    guard.append(&guardians);
    let ready = label("", &["dim-label"]);
    ready.set_visible(false);
    guard.append(&ready);
    let changing = column(6);
    guard.append(&changing);
    let buttons = column(8);
    buttons.set_halign(gtk::Align::Start);
    let ask_guardians = gtk::Button::with_label("Ask someone to be a guardian…");
    let choose_guardians = gtk::Button::with_label("Choose guardians…");
    buttons.append(&ask_guardians);
    buttons.append(&choose_guardians);
    // In large text one line of these is wider than a narrow window, and
    // cut every page of Preferences off at its edge.
    wrap_buttons(buttons.upcast_ref());
    guard.append(&buttons);
    let recovering = column(6);
    guard.append(&recovering);
    recovery.append(&guard);
    let guarding = column(6);
    recovery.append(&guarding);
    (
        s,
        Devices {
            you,
            change_you,
            picture,
            copies,
            list,
            code,
            add,
            add_admin,
            add_at,
            said,
            guardians,
            ask_guardians,
            choose_guardians,
            ready,
            changing,
            recovering,
            guarding,
            list_drawn: RefCell::default(),
            drawn: RefCell::default(),
        },
        profile,
        recovery,
    )
}

/// A setting that is on or off: its words, what it means, and the switch.
/// A row with a switch at its end: its title and a line of why.
fn switch_row(words: &str, why: &str) -> (adw::ActionRow, gtk::Switch) {
    let switch = gtk::Switch::new();
    switch.set_valign(gtk::Align::Center);
    switch.update_property(&[Property::Label(words)]);
    let line = adw::ActionRow::builder()
        .title(words)
        .subtitle(why)
        .activatable_widget(&switch)
        .build();
    line.add_suffix(&switch);
    (line, switch)
}

/// Shows a switch as the service says it is. A switch clicked slides first
/// and turns at the end of its slide, and being set meanwhile, even to what
/// it is still, ends the slide and loses the click: so one that already
/// shows it is left alone.
fn show_on(switch: &impl IsA<glib::Object>, on: bool) {
    if switch.property::<bool>("active") != on {
        switch.set_property("active", on);
    }
}

/// Preferences (design language §3, GNOME's word, Ctrl+,): one dialog that
/// never replaces the conversation, its groups in §3's order. General:
/// Profile, Conversations, On this computer and About; then
/// Recovery; Storage; Helping others; and Network, marked Advanced.
fn build_settings(
    profile: &adw::PreferencesGroup,
    recovery: &gtk::Box,
) -> (adw::PreferencesDialog, SettingsPage) {
    let dialog = adw::PreferencesDialog::new();
    dialog.set_title("Preferences");
    dialog.set_search_enabled(false);
    // Room for five tabs' words, "Helping others" whole.
    dialog.set_content_width(900);

    let general = adw::PreferencesPage::builder()
        .title("General")
        .icon_name("preferences-system-symbolic")
        .build();
    // Your devices are a page of the window, from the sidebar's foot, and
    // not here as well.
    general.add(profile);
    let conversations = adw::PreferencesGroup::builder()
        .title("Conversations")
        .build();
    // Text size in conversations, with a live preview.
    let size_row = adw::PreferencesRow::new();
    size_row.set_activatable(false);
    let size_box = column(6);
    margins(&size_box, 10, 12);
    size_box.append(&label("Text size in conversations", &[]));
    let text_size = gtk::Scale::with_range(
        gtk::Orientation::Horizontal,
        f64::from(model::TEXT_SIZES[0]),
        f64::from(model::TEXT_SIZES[5]),
        1.0,
    );
    for s in model::TEXT_SIZES {
        text_size.add_mark(
            f64::from(s),
            gtk::PositionType::Bottom,
            Some(&format!("{s}%")),
        );
    }
    text_size.set_value(f64::from(read_text_size()));
    text_size.update_property(&[Property::Label("Text size in conversations")]);
    size_box.append(&text_size);
    let preview = label(
        "Sunday at six? I'll bring bread.",
        &["bubble-box", "conversation-text"],
    );
    preview.set_halign(gtk::Align::Start);
    preview.set_margin_top(4);
    size_box.append(&preview);
    size_row.set_child(Some(&size_box));
    conversations.add(&size_row);
    let (read_markers_row, read_markers) = switch_row(model::READ_MARKERS, model::READ_MARKERS_OFF);
    // A service that cannot turn them off shows nothing to turn off.
    read_markers_row.set_visible(false);
    conversations.add(&read_markers_row);
    general.add(&conversations);
    let on_computer = adw::PreferencesGroup::builder()
        .title("On this computer")
        .build();
    for (words, why, action) in [
        (
            "Open at login",
            "Cardinal Contact starts with no window, and tells of messages and calls.",
            "app.autostart",
        ),
        (
            "Share from Files",
            "Files' right-click menu offers to share what is chosen.",
            "app.files-item",
        ),
    ] {
        let switch = gtk::Switch::new();
        switch.set_valign(gtk::Align::Center);
        switch.set_action_name(Some(action));
        switch.update_property(&[Property::Label(words)]);
        let r = adw::ActionRow::builder()
            .title(words)
            .subtitle(why)
            .activatable_widget(&switch)
            .build();
        r.add_suffix(&switch);
        on_computer.add(&r);
    }
    let (boot_row, boot) = switch_row(model::STARTS_AT_BOOT, model::STARTS_AT_BOOT_WHY);
    boot_row.set_visible(false);
    on_computer.add(&boot_row);
    let boot_said = label("", &["dim-label", "caption"]);
    boot_said.set_selectable(true);
    boot_said.set_margin_top(6);
    boot_said.set_visible(false);
    on_computer.add(&boot_said);
    general.add(&on_computer);
    let about_group = adw::PreferencesGroup::new();
    let about_row = adw::ActionRow::builder()
        .title("About Cardinal Contact")
        .activatable(true)
        .action_name("app.about")
        .build();
    about_row.add_suffix(&gtk::Image::from_icon_name("go-next-symbolic"));
    about_group.add(&about_row);
    general.add(&about_group);

    let recovery_page = adw::PreferencesPage::builder()
        .title("Recovery")
        .icon_name("security-high-symbolic")
        .build();
    let recovery_group = adw::PreferencesGroup::new();
    recovery_group.add(recovery);
    recovery_page.add(&recovery_group);

    // Helping others: whom this person keeps messages for, and who keeps
    // theirs.
    let helping = adw::PreferencesPage::builder()
        .title("Helping others")
        .icon_name("network-server-symbolic")
        .build();
    let hosting = adw::PreferencesGroup::builder()
        .title("Keeping messages")
        .description(model::HOSTING_WHY)
        .build();
    let hosting_list = column(10);
    hosting.add(&hosting_list);
    hosting.set_visible(false);
    helping.add(&hosting);

    // Network, for the technical 10%.
    let net_page = adw::PreferencesPage::builder()
        .title("Network")
        .description("Advanced")
        .icon_name("network-wired-symbolic")
        .build();
    let net = adw::PreferencesGroup::builder()
        .title("This network")
        .build();
    let net_box = column(4);
    margins(&net_box, 6, 0);
    let network = label("", &[]);
    net_box.append(&network);
    let router = label("", &["dim-label", "caption"]);
    router.set_selectable(true);
    net_box.append(&router);
    net.add(&net_box);
    let (mine_row, mine) = switch_row(model::MY_NETWORK, model::MY_NETWORK_WHY);
    net.add(&mine_row);
    net_page.add(&net);
    let asking = adw::PreferencesGroup::builder()
        .title("Routers") // technical: Preferences › Network
        .build();
    let (all_row, everywhere) = switch_row(model::ASK_ROUTERS, model::ASK_ROUTERS_WHY);
    asking.add(&all_row);
    let (here_row, this_device) = switch_row(model::THIS_DEVICE_ASKS, model::THIS_DEVICE_ASKS_WHY);
    asking.add(&here_row);
    net_page.add(&asking);
    let bluetooth = adw::PreferencesGroup::builder().title("Bluetooth").build();
    let (nearby_row, nearby) = switch_row(model::BLUETOOTH, model::BLUETOOTH_WHY);
    bluetooth.add(&nearby_row);
    let (closed_too_row, closed_too) =
        switch_row(model::BLUETOOTH_CLOSED, model::BLUETOOTH_CLOSED_WHY);
    bluetooth.add(&closed_too_row);
    let bluetooth_said = label("", &["dim-label", "caption"]);
    bluetooth_said.set_selectable(true);
    bluetooth_said.set_margin_top(6);
    bluetooth.add(&bluetooth_said);
    bluetooth.set_visible(false);
    net_page.add(&bluetooth);

    // Storage: plain totals; each space under Technical details.
    let storage_page = adw::PreferencesPage::builder()
        .title("Storage")
        .icon_name("drive-harddisk-symbolic")
        .build();
    let storing = storing_ui::build(&storage_page);
    let storage = adw::PreferencesGroup::builder()
        .title("Storage on this device")
        .build();
    let storage_box = column(10);
    let storage_total = label("", &[]);
    storage_total.set_selectable(true);
    storage_box.append(&storage_total);
    let retention = label("", &["dim-label", "caption"]);
    storage_box.append(&retention);
    let keeping = row(8);
    keeping.append(&label("Keep history for", &[]));
    let keep_days = gtk::SpinButton::with_range(0.0, 3650.0, 1.0);
    keep_days.set_value(model::SUGGESTED_HISTORY_DAYS as f64);
    keep_days.update_property(&[Property::Label("Days to keep history for")]);
    keeping.append(&keep_days);
    keeping.append(&label("days", &[]));
    let keep = gtk::Button::with_label("Keep");
    keeping.append(&keep);
    storage_box.append(&keeping);
    // Each window empties its own device's history: it cannot reach the
    // person's others, so it says "on this device".
    let empty_all = gtk::Button::with_label("Empty now on this device");
    empty_all.add_css_class("destructive-text");
    empty_all.set_halign(gtk::Align::Start);
    empty_all.update_property(&[Property::Label("Empty all history now on this device")]);
    storage_box.append(&empty_all);
    let storage_said = label("", &["dim-label", "caption"]);
    storage_said.set_selectable(true);
    storage_said.set_visible(false);
    storage_box.append(&storage_said);
    let storage_spaces = column(6);
    let technical = gtk::Expander::new(Some("Technical details"));
    technical.set_child(Some(&storage_spaces));
    storage_box.append(&technical);
    storage.add(&storage_box);
    storage.set_visible(false);
    storage_page.add(&storage);
    // Programs: what each the person allowed may see, by what it is.
    let programs_page = adw::PreferencesPage::builder()
        .title("Programs")
        .icon_name("application-x-executable-symbolic")
        .build();
    let programs_group = adw::PreferencesGroup::builder()
        .title("Programs you allowed")
        .description(programs::ALLOWED_WHY)
        .visible(false)
        .build();
    let programs_list = column(18);
    programs_group.add(&programs_list);
    programs_page.add(&programs_group);
    let yours = adw::PreferencesGroup::builder()
        .title(programs::YOURS_TITLE)
        .description(programs::YOURS_WHY)
        .visible(false)
        .build();
    let yours_list = column(8);
    yours.add(&yours_list);
    let approvals = adw::PreferencesGroup::builder()
        .title("Programs you allowed")
        .description(model::APPROVALS_WHY)
        .build();
    let approvals_list = column(8);
    approvals.add(&approvals_list);
    programs_page.add(&approvals);
    let taken = adw::PreferencesGroup::builder()
        .title(programs::TAKEN_TITLE)
        .description(programs::TAKEN_WHY)
        .build();
    let taken_list = column(8);
    taken.add(&taken_list);
    taken.set_visible(false);
    programs_page.add(&taken);
    programs_page.add(&yours);
    let deleted = deleted_ui::build();
    programs_page.add(&deleted.group);
    for page in [
        &general,
        &recovery_page,
        &storage_page,
        &helping,
        &programs_page,
        &net_page,
    ] {
        dialog.add(page);
    }
    (
        dialog,
        SettingsPage {
            recovery_page,
            boot_row,
            boot,
            boot_said,
            network,
            router,
            mine_row,
            mine,
            everywhere,
            this_device,
            read_markers_row,
            read_markers,
            bluetooth,
            nearby,
            closed_too_row,
            closed_too,
            bluetooth_said,
            storage,
            storage_page,
            storing,
            storage_total,
            storage_spaces,
            retention,
            keep_days,
            keep,
            empty_all,
            storage_said,
            hosting,
            hosting_list,
            hosting_drawn: RefCell::new(None),
            approvals,
            approvals_list,
            programs: programs_group,
            programs_list,
            programs_drawn: RefCell::default(),
            yours,
            yours_list,
            yours_drawn: RefCell::default(),
            approvals_drawn: RefCell::new(None),
            taken,
            taken_list,
            taken_drawn: RefCell::new(None),
            taken_standing: RefCell::default(),
            deleted,
            text_size: Some(text_size),
        },
    )
}

fn build_add() -> (gtk::ScrolledWindow, Add) {
    let (s, inner) = page();
    inner.append(&label(
        "There are no usernames here. You meet by passing an invitation.",
        &["dim-label"],
    ));

    let invite = column(10);
    invite.append(&label("Invite someone", &["heading"]));
    // Whom it is for: kept with the invitation, never sent, and the name
    // they are given when they use it (D110).
    let meant_for_box = column(4);
    meant_for_box.append(&label(model::MEANT_FOR, &["dim-label"]));
    let meant_for = gtk::Entry::new();
    meant_for.set_placeholder_text(Some("Their name, as you call them"));
    meant_for.update_property(&[Property::Label("Who the invitation is for")]);
    meant_for.set_activates_default(false);
    meant_for_box.append(&meant_for);
    invite.append(&meant_for_box);
    let make = gtk::Button::with_label("Invite someone");
    make.add_css_class("suggested-action");
    make.add_css_class("pill");
    make.set_halign(gtk::Align::Start);
    invite.append(&make);
    // The address, for the technical 10%, under Advanced (§10).
    let advanced = column(8);
    let hosts_only = choice("Reach them through always-on devices only");
    advanced.append(&hosts_only);
    advanced.append(&label("Where they can reach this device", &["dim-label"]));
    let address = gtk::Entry::new();
    address.set_placeholder_text(Some("203.0.113.9:7171"));
    address.update_property(&[Property::Label("Where they can reach this device")]);
    advanced.append(&address);
    advanced.append(&label(model::INVITE_AT_EMPTY, &["dim-label", "caption"]));
    let more = gtk::Expander::new(Some("Advanced"));
    more.set_child(Some(&advanced));
    invite.append(&more);
    let refused = label("", &["warning"]);
    refused.set_visible(false);
    invite.append(&refused);
    // The invitation is ready: Copy, or a QR code, with the raw code
    // itself behind Show code (design language §10, the same in all three).
    let made = column(8);
    let code = label("", &["mono"]);
    code.set_selectable(true);
    code.set_visible(false);
    let ready = label(&model::invitation_ready(None), &[]);
    made.append(&ready);
    made.append(&label(
        "It works once, and stops working after 30 days.",
        &["dim-label", "small"],
    ));
    let reach = column(8);
    made.append(&reach);
    let buttons = row(8);
    let copy = gtk::Button::with_label("Copy");
    let show_qr = gtk::Button::with_label("Show QR code");
    let show_code = gtk::Button::with_label("Show code");
    buttons.append(&copy);
    buttons.append(&show_qr);
    buttons.append(&show_code);
    made.append(&buttons);
    made.append(&code);
    let qr = gtk::DrawingArea::builder()
        .accessible_role(gtk::AccessibleRole::Img)
        .halign(gtk::Align::Start)
        .visible(false)
        .build();
    qr.update_property(&[Property::Label("The invitation as a QR code")]);
    made.append(&qr);
    made.set_visible(false);
    invite.append(&made);
    inner.append(&invite);

    let using = column(8);
    using.append(&label("Use an invitation", &["heading"]));
    using.append(&label("Paste what they sent you", &["dim-label"]));
    let line = row(8);
    let accept = gtk::Entry::new();
    accept.set_hexpand(true);
    accept.set_placeholder_text(Some("cardinal:"));
    accept.update_property(&[Property::Label("The invitation they sent you")]);
    let connect = gtk::Button::with_label("Connect");
    connect.add_css_class("suggested-action");
    line.append(&accept);
    line.append(&connect);
    using.append(&line);
    let said = label("", &[]);
    using.append(&said);
    let stop = gtk::Button::with_label(model::STOP_WAITING);
    stop.set_halign(gtk::Align::Start);
    stop.set_visible(false);
    using.append(&stop);
    inner.append(&using);
    (
        s.clone(),
        Add {
            meant_for,
            ready,
            hosts_only,
            address,
            advanced: more,
            refused,
            make,
            made,
            code,
            copy,
            show_qr,
            show_code,
            qr,
            reach,
            made_of: RefCell::default(),
            page: s,
            accept,
            connect,
            said,
            stop,
            using: Cell::new(0),
        },
    )
}

fn build_setup() -> (gtk::ScrolledWindow, Setup) {
    let steps = gtk::Stack::new();
    steps.set_hhomogeneous(false);
    steps.set_valign(gtk::Align::Center);
    steps.set_hhomogeneous(false);
    steps.set_vhomogeneous(false);

    let start = column(14);
    start.append(&label("Welcome to Cardinal Contact", &["title-2"]));
    start.append(&label(
        "There is no account. Your name and your files stay on your own devices.",
        &["dim-label"],
    ));
    start.append(&label("What should people call you?", &["heading"]));
    let name = gtk::Entry::new();
    name.set_placeholder_text(Some("Your name"));
    name.update_property(&[Property::Label("Your name")]);
    name.set_tooltip_text(Some(
        "The name your contacts see. They can call you something else.",
    ));
    start.append(&name);
    let begin = gtk::Button::with_label("This is my first device");
    begin.add_css_class("suggested-action");
    start.append(&begin);
    let add_device = gtk::Button::with_label("I already use Cardinal Contact on another device");
    start.append(&add_device);
    let lost = gtk::Button::with_label("I lost my devices");
    lost.add_css_class("flat");
    start.append(&lost);
    steps.add_named(&start, Some("start"));

    // Lost every device and the words: guardians give the person back.
    let asking = column(10);
    let recover_step = steps_ui::step_mark();
    asking.append(&recover_step);
    asking.append(&label(crate::steps::title(1), &["title-2"]));
    let how = label(
        "Ask one of your guardians for a recovery invitation. They make it in \
         Cardinal Contact, under People you guard, and send it to you or show it to you. \
         Paste or type it here.",
        &["dim-label"],
    );
    how.set_wrap(true);
    how.set_max_width_chars(WORDS_WIDE);
    asking.append(&how);
    let recover_invitation = gtk::Entry::new();
    recover_invitation.set_placeholder_text(Some("cardinal:…"));
    recover_invitation.update_property(&[Property::Label("A guardian's recovery invitation")]);
    recover_invitation.set_activates_default(true);
    asking.append(&recover_invitation);
    let recover_start = gtk::Button::with_label("Start");
    recover_start.add_css_class("suggested-action");
    asking.append(&recover_start);
    let here_first = gtk::Button::with_label("A guardian is here with me…");
    here_first.set_tooltip_text(Some("Invite a guardian who is beside you, on this device"));
    asking.append(&here_first);
    let recover_said = label("", &["dim-label"]);
    recover_said.set_wrap(true);
    recover_said.set_max_width_chars(WORDS_WIDE);
    asking.append(&recover_said);
    let recover_back = gtk::Button::with_label("Back");
    recover_back.add_css_class("flat");
    recover_back.set_halign(gtk::Align::Start);
    asking.append(&recover_back);
    steps.add_named(&asking, Some("recover"));

    let reading = column(10);
    let reading_step = steps_ui::step_mark();
    reading.append(&reading_step);
    let reading_title = label(crate::steps::title(2), &["title-2"]);
    reading.append(&reading_title);
    let wait_says = label(crate::steps::WAIT_SAYS, &[]);
    wait_says.set_max_width_chars(WORDS_WIDE);
    wait_says.set_visible(false);
    reading.append(&wait_says);
    let read_how = label(
        "Out loud, face to face or by voice, so they know it is you. Each of them types \
         these five words before agreeing, and again before confirming, after the wait \
         you chose.",
        &["dim-label"],
    );
    read_how.set_wrap(true);
    read_how.set_max_width_chars(WORDS_WIDE);
    reading.append(&read_how);
    let fingerprint = label("", &["title-1", "mono"]);
    fingerprint.set_selectable(true);
    // Not marked all over when the page opens.
    fingerprint.set_focusable(false);
    reading.append(&fingerprint);
    let progress = column(4);
    reading.append(&progress);
    let finishing = column(8);
    let recover_finish = gtk::Button::with_label("Finish");
    recover_finish.add_css_class("suggested-action");
    finishing.append(&recover_finish);
    finishing.set_visible(false);
    reading.append(&finishing);
    let finish_said = label("", &["dim-label"]);
    finish_said.set_wrap(true);
    finish_said.set_max_width_chars(WORDS_WIDE);
    reading.append(&finish_said);
    reading.append(&gtk::Separator::new(gtk::Orientation::Horizontal));
    reading.append(&label("Another guardian", &["heading"]));
    let another_how = label(
        "Paste another guardian's recovery invitation, or, if they are here with you, \
         make one for them to take up in Cardinal Contact.",
        &["dim-label"],
    );
    another_how.set_wrap(true);
    another_how.set_max_width_chars(WORDS_WIDE);
    reading.append(&another_how);
    let another_line = row(8);
    let another_code = gtk::Entry::new();
    another_code.set_hexpand(true);
    another_code.set_placeholder_text(Some("cardinal:…"));
    another_code.update_property(&[Property::Label("Another guardian's recovery invitation")]);
    let another = gtk::Button::with_label("Add");
    another_line.append(&another_code);
    another_line.append(&another);
    reading.append(&another_line);
    let invite_here = gtk::Button::with_label("Invite a guardian here…");
    invite_here.set_halign(gtk::Align::Start);
    reading.append(&invite_here);
    steps.add_named(&reading, Some("reading"));

    let back = column(14);
    back.append(&label(&crate::steps::step_of(4), &["dim-label", "caption"]));
    back.append(&label(crate::steps::title(4), &["title-2"]));
    back.append(&label(
        "A recovery keeps no old key, so your old 24 words no longer work. These are the \
         only way back in if you lose all your devices again. Write them down: two of them \
         are asked next, and nothing goes on until they are right.",
        &[],
    ));
    back.append(&label(crate::storing::WORDS_BRING, &["dim-label"]));
    let new_words = gtk::Grid::new();
    new_words.set_column_spacing(28);
    new_words.set_row_spacing(6);
    new_words.set_column_homogeneous(true);
    back.append(&new_words);
    let recovered = gtk::Button::with_label("I have written them down");
    recovered.add_css_class("suggested-action");
    back.append(&recovered);
    steps.add_named(&back, Some("recovered"));
    let more = steps_ui::build(&steps);

    let words_page = column(14);
    words_page.append(&label("Write these 24 words down", &["title-2"]));
    words_page.append(&label(
        "They are the only way back in if you lose all your devices, and anyone who has \
         them can become you. They will not be shown again.",
        &[],
    ));
    words_page.append(&label(crate::storing::WORDS_BRING, &["dim-label"]));
    let words = gtk::Grid::new();
    words.set_column_spacing(28);
    words.set_row_spacing(6);
    words.set_column_homogeneous(true);
    words_page.append(&words);
    let written = gtk::Button::with_label("I have written them down");
    written.add_css_class("suggested-action");
    words_page.append(&written);
    steps.add_named(&words_page, Some("words"));

    let check = column(10);
    check.append(&label("Check your words", &["title-2"]));
    let first_asks = label("", &[]);
    let first = gtk::Entry::new();
    first.set_placeholder_text(Some("Word"));
    let second_asks = label("", &[]);
    let second = gtk::Entry::new();
    second.set_placeholder_text(Some("Word"));
    let finish = gtk::Button::with_label("Finish");
    finish.add_css_class("suggested-action");
    let said = label("", &["dim-label"]);
    check.append(&first_asks);
    check.append(&first);
    check.append(&second_asks);
    check.append(&second);
    check.append(&finish);
    check.append(&said);
    steps.add_named(&check, Some("check"));

    let naming = column(14);
    naming.append(&label("Add this device", &["title-2"]));
    naming.append(&label(
        "What should your devices call this one?",
        &["heading"],
    ));
    let device = gtk::Entry::new();
    device.set_placeholder_text(Some("This device's name"));
    device.update_property(&[Property::Label("This device's name")]);
    naming.append(&device);
    let show_code = gtk::Button::with_label("Show the code");
    show_code.add_css_class("suggested-action");
    naming.append(&show_code);
    let device_back = gtk::Button::with_label("Back");
    device_back.add_css_class("flat");
    device_back.set_halign(gtk::Align::Start);
    naming.append(&device_back);
    steps.add_named(&naming, Some("device"));

    let pairing = column(14);
    pairing.append(&label("Add this device", &["title-2"]));
    let pair_how = label(
        "On a device you already use, go to Your devices and type this code.",
        &[],
    );
    pairing.append(&pair_how);
    let code = label("", &["title-3", "mono"]);
    code.set_selectable(true);
    pairing.append(&code);
    let joining = label("", &["dim-label"]);
    joining.set_max_width_chars(WORDS_WIDE);
    pairing.append(&joining);
    let (addrs_more, addrs) = pair_addrs_field();
    pairing.append(&addrs_more);
    let pair_buttons = row(8);
    let pair_back = gtk::Button::with_label("Back");
    pair_back.add_css_class("flat");
    pair_back.set_tooltip_text(Some("Stop showing this code"));
    let pair_new = gtk::Button::with_label(model::SHOW_NEW_CODE);
    pair_new.add_css_class("suggested-action");
    pair_new.set_visible(false);
    pair_buttons.append(&pair_back);
    pair_buttons.append(&pair_new);
    pairing.append(&pair_buttons);
    let pair_said = label("", &["dim-label"]);
    pair_said.set_wrap(true);
    pair_said.set_max_width_chars(WORDS_WIDE);
    pair_said.set_visible(false);
    pairing.append(&pair_said);
    steps.add_named(&pairing, Some("pairing"));

    let s = gtk::ScrolledWindow::builder()
        .hscrollbar_policy(gtk::PolicyType::Never)
        .child(
            &adw::Clamp::builder()
                .maximum_size(520)
                .margin_start(12)
                .margin_end(12)
                .child(&steps)
                .build(),
        )
        .build();
    let setup = Setup {
        steps,
        name,
        begin,
        add_device,
        device,
        show_code,
        device_back,
        words,
        written,
        first_asks,
        first,
        second_asks,
        second,
        finish,
        said,
        pair_how,
        code,
        addrs_more,
        addrs,
        joining,
        pair_back,
        pair_new,
        pair_said,
        follow: Cell::new(0),
        following: Cell::new(false),
        left: RefCell::new(None),
        lost,
        recover_step,
        reading_step,
        reading_title,
        wait_says,
        recover_invitation,
        recover_start,
        here_first,
        recover_said,
        recover_back,
        fingerprint,
        progress,
        finishing,
        recover_finish,
        finish_said,
        another_code,
        another,
        invite_here,
        new_words,
        recovered,
        more,
        held: RefCell::new(0),
        busy: Cell::new(false),
    };
    (s, setup)
}

fn load_css() {
    // A line that can be selected is never selected whole by taking the
    // keyboard (design language §9).
    if let Some(s) = gtk::Settings::default() {
        s.set_gtk_label_select_on_focus(false);
    }
    let css = gtk::CssProvider::new();
    // Each person's colour, from the one palette all clients share.
    let mut text = include_str!("style.css").to_owned();
    for (i, c) in model::AVATAR_COLOURS.iter().enumerate() {
        text.push_str(&format!(
            ".avatar.avatar-c{i} {{ background-color: {c}; color: #1e1e1e; }}\n"
        ));
    }
    css.load_from_string(&text);
    if let Some(display) = gdk::Display::default() {
        gtk::style_context_add_provider_for_display(
            &display,
            &css,
            gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
        );
    }
}

thread_local! {
    /// The one window: started again, the program shows it.
    static WINDOW: RefCell<Option<Rc<Ui>>> = const { RefCell::new(None) };
}

/// The program was started, or started again: shows the window, made the
/// first time. Started at login (`hidden`), it watches with no window.
pub fn activate(app: &gtk::Application, hidden: bool) {
    if let Some(ui) = WINDOW.with(|w| w.borrow().clone()) {
        ui.window.present();
        return;
    }
    let ui = open(app);
    WINDOW.with(|w| *w.borrow_mut() = Some(ui.clone()));
    if !hidden {
        ui.window.present();
    }
    // Otherwise the search box takes the keyboard, and looks asked for.
    gtk::prelude::GtkWindowExt::set_focus(&ui.window, None::<&gtk::Widget>);
    find_video(&ui);
    listen(ui);
    note_places();
    note_wide();
}

/// Makes the window, and what goes with it.
fn open(app: &gtk::Application) -> Rc<Ui> {
    gio::spawn_blocking(|| copies::clean(&cache(""), std::time::SystemTime::now()));
    load_css();
    follow_dark_preference();

    // Chats, in the sidebar (design language §3, §11): a header bar of its
    // own with New chat and the main menu; the search; a quiet row the
    // first time a network is seen; requests waiting for an answer; the
    // chats; and Files and Your devices at its foot.
    let side = column(0);
    let search = gtk::SearchEntry::new();
    search.set_placeholder_text(Some("Search chats"));
    search.update_property(&[Property::Label("Search chats")]);
    search.set_hexpand(true);
    let top = row(6);
    top.set_margin_start(12);
    top.set_margin_end(12);
    top.set_margin_top(6);
    top.set_margin_bottom(6);
    top.append(&search);
    side.append(&top);
    // Is this your network? Once, the first time a network is seen,
    // dismissible; always in Preferences › Network (draft 2, §3).
    let network_bar = column(6);
    network_bar.add_css_class("card");
    network_bar.add_css_class("network-row");
    network_bar.set_margin_start(12);
    network_bar.set_margin_end(12);
    network_bar.set_margin_bottom(6);
    let network_top = row(6);
    let network_q = one_line(model::NETWORK_QUESTION, &["heading"]);
    network_q.set_hexpand(true);
    network_top.append(&network_q);
    let network_close = icon_button("window-close-symbolic", "Not now");
    network_close.add_css_class("circular");
    network_top.append(&network_close);
    network_bar.append(&network_top);
    network_bar.append(&label(model::NETWORK_WHY, &["dim-label", "caption"]));
    let network_no = gtk::Button::with_label("No");
    let network_yes = gtk::Button::with_label("Yes, it's mine");
    network_yes.add_css_class("suggested-action");
    let network_answers = row(6);
    network_answers.set_halign(gtk::Align::End);
    network_answers.append(&network_no);
    network_answers.append(&network_yes);
    network_bar.append(&network_answers);
    network_bar.set_visible(false);
    side.append(&network_bar);
    // A group someone added this person to, or an introduction, waits
    // here as a request until answered; and what a window MUST tell. At
    // the top of the chats, scrolled with them: several at once, with the
    // chats beneath, never push the foot off the window.
    let waiting = column(8);
    waiting.set_margin_start(12);
    waiting.set_margin_end(12);
    let people = gtk::ListBox::new();
    people.set_selection_mode(gtk::SelectionMode::Single);
    people.add_css_class("navigation-sidebar");
    people.update_property(&[Property::Label("Chats")]);
    people.set_filter_func(glib::clone!(
        #[weak]
        search,
        #[upgrade_or]
        true,
        move |r| {
            let says = r
                .accessible_name_for_filter()
                .unwrap_or_default()
                .to_lowercase();
            says.contains(&search.text().to_lowercase())
        }
    ));
    // No chats yet: one button, Invite someone (design language §10).
    let no_chats = adw::StatusPage::builder()
        .icon_name("chat-message-new-symbolic")
        .title("No chats yet")
        .build();
    no_chats.add_css_class("compact");
    let invite_first = gtk::Button::with_label("Invite someone");
    invite_first.add_css_class("pill");
    invite_first.add_css_class("suggested-action");
    invite_first.set_halign(gtk::Align::Center);
    no_chats.set_child(Some(&invite_first));
    no_chats.set_visible(false);
    let listed = column(0);
    listed.append(&waiting);
    listed.append(&no_chats);
    listed.append(&people);
    // Groups made for a call are not among the chats: they are listed with
    // calls, the most recent call first (`clients.md`, the layout).
    let calls_box = column(4);
    calls_box.set_margin_top(12);
    let calls_head = label(model::CALLS, &["heading", "dim-label"]);
    calls_head.set_xalign(0.0);
    calls_head.set_margin_start(12);
    calls_box.append(&calls_head);
    let calls = gtk::ListBox::new();
    calls.set_selection_mode(gtk::SelectionMode::Single);
    calls.add_css_class("navigation-sidebar");
    calls.update_property(&[Property::Label(model::CALLS)]);
    calls_box.append(&calls);
    calls_box.set_visible(false);
    listed.append(&calls_box);
    let left_groups = column(4);
    left_groups.set_margin_start(12);
    left_groups.set_margin_end(12);
    left_groups.set_margin_top(12);
    left_groups.set_margin_bottom(6);
    left_groups.set_visible(false);
    listed.append(&left_groups);
    let list = gtk::ScrolledWindow::builder()
        .hscrollbar_policy(gtk::PolicyType::Never)
        .vexpand(true)
        .child(&listed)
        .build();
    side.append(&list);
    let places = gtk::ListBox::new();
    places.set_selection_mode(gtk::SelectionMode::Single);
    places.add_css_class("navigation-sidebar");
    places.append(&place_row("Files", "folder-symbolic", "files"));
    places.append(&place_row("Your devices", "computer-symbolic", "devices"));
    let foot = column(0);
    foot.append(&gtk::Separator::new(gtk::Orientation::Horizontal));
    foot.append(&places);
    let sync = one_line("", &["dim-label", "caption"]);
    margins(&sync, 4, 18);
    sync.set_margin_bottom(8);
    foot.append(&sync);
    let not_saved = label("", &["caption", "warning"]);
    margins(&not_saved, 0, 18);
    not_saved.set_margin_bottom(8);
    not_saved.set_visible(false);
    foot.append(&not_saved);
    let recovered_files = label("", &["caption"]);
    margins(&recovered_files, 0, 18);
    recovered_files.set_margin_bottom(8);
    recovered_files.set_visible(false);
    foot.append(&recovered_files);
    let review = gtk::Button::with_label("");
    review.add_css_class("flat");
    margins(&review, 0, 12);
    review.set_margin_bottom(8);
    review.set_visible(false);
    if let Some(l) = review.child().and_downcast::<gtk::Label>() {
        l.set_wrap(true);
        l.set_xalign(0.0);
        l.add_css_class("warning");
    }
    foot.append(&review);
    let getting_back = gtk::Button::with_label("");
    getting_back.add_css_class("flat");
    margins(&getting_back, 0, 12);
    getting_back.set_margin_bottom(8);
    getting_back.set_visible(false);
    foot.append(&getting_back);

    // New chat: Invite someone · Use an invitation · New group.
    let new_menu = gio::Menu::new();
    new_menu.append(Some("Invite someone"), Some("app.invite"));
    new_menu.append(Some("Use an invitation"), Some("app.use-invitation"));
    new_menu.append(Some("New group"), Some("app.new-group"));
    new_menu.append(Some(model::NEW_GROUP_CALL), Some("app.new-group-call"));
    let new_chat = gtk::MenuButton::new();
    new_chat.set_icon_name("list-add-symbolic");
    new_chat.set_tooltip_text(Some("New chat"));
    new_chat.update_property(&[Property::Label("New chat")]);
    new_chat.set_menu_model(Some(&new_menu));
    let side_head = adw::HeaderBar::new();
    side_head.pack_start(&new_chat);
    side_head.pack_end(&app_menu(app));
    side_head.set_title_widget(Some(&adw::WindowTitle::new("Chats", "")));
    let side_view = adw::ToolbarView::new();
    side_view.add_top_bar(&side_head);
    // Not as the view's bottom bar, which gives a line that wraps the height
    // of one that does not, and cuts it off at the window's edge.
    side.set_vexpand(true);
    let side_and_foot = column(0);
    side_and_foot.append(&side);
    side_and_foot.append(&foot);
    side_view.set_content(Some(&side_and_foot));
    let sidebar = adw::NavigationPage::builder()
        .title("Chats")
        .tag("chats")
        .child(&side_view)
        .build();

    let (chat_page, chat) = build_chat();
    let (files_page, files) = build_files();
    let (devices_page, devices, profile, recovery) = build_devices();
    let (prefs, settings) = build_settings(&profile, &recovery);
    let (add_page, add) = build_add();
    let (setup_page, setup) = build_setup();
    // Long answers wrap on a narrow window.
    wrap_buttons(setup_page.upcast_ref());
    wrap_buttons(devices_page.upcast_ref());
    let (call_page, calling) = build_call();

    // Nothing chosen yet.
    let nobody = adw::StatusPage::builder()
        .icon_name("chat-message-new-symbolic")
        .title(crate::NAME)
        .description("Pick a chat, or invite someone.")
        .build();
    // The service isn't running: what it says can be marked and copied, to
    // pass on to whoever helps.
    let away = label("", &[]);
    away.set_halign(gtk::Align::Center);
    away.set_justify(gtk::Justification::Center);
    away.set_max_width_chars(50);
    away.set_selectable(true);
    let away_page = adw::StatusPage::builder()
        .icon_name("network-offline-symbolic")
        .title(AWAY)
        .child(&away)
        .build();

    let stack = gtk::Stack::new();
    stack.set_hexpand(true);
    // As wide as the page on show, not the widest page.
    stack.set_hhomogeneous(false);
    stack.add_named(&nobody, Some("nobody"));
    stack.add_named(&chat_page, Some("chat"));
    stack.add_named(&files_page, Some("files"));
    stack.add_named(&devices_page, Some("devices"));
    stack.add_named(&add_page, Some("add"));
    stack.add_named(&call_page, Some("call"));

    let call_bar = row(12);
    call_bar.add_css_class("call-strip");
    let call_bar_says = one_line("", &["heading"]);
    call_bar_says.set_hexpand(true);
    let call_bar_back = gtk::Button::with_label("Back to call");
    call_bar_back.add_css_class("suggested-action");
    call_bar_back.add_css_class("pill");
    call_bar.append(&call_bar_says);
    call_bar.append(&call_bar_back);
    call_bar.set_visible(false);
    let kept_bar = column(6);
    kept_bar.add_css_class("quiet");
    kept_bar.set_visible(false);
    stack.set_vexpand(true);

    // The content's header bar: the conversation's face, name and
    // presence, or the page's title; Call, Video and Details in a chat.
    let page_title = adw::WindowTitle::new(crate::NAME, "");
    let header_title = gtk::Stack::new();
    header_title.add_named(&page_title, Some("page"));
    header_title.add_named(&chat.head, Some("chat"));
    header_title.set_hhomogeneous(false);
    let content_head = adw::HeaderBar::new();
    content_head.set_title_widget(Some(&header_title));
    // At one pane's width they go into a menu, so that the name keeps its
    // room (design language §3: one line, ellipsized, not crushed).
    let head_actions = row(0);
    head_actions.append(&chat.call);
    head_actions.append(&chat.video_call);
    head_actions.append(&chat.about);
    content_head.pack_end(&head_actions);
    let head_more = gtk::MenuButton::new();
    head_more.set_icon_name("view-more-symbolic");
    head_more.set_tooltip_text(Some("Call and details"));
    head_more.update_property(&[Property::Label("Call and details")]);
    head_more.set_visible(false);
    content_head.pack_end(&head_more);
    let content_view = adw::ToolbarView::new();
    content_view.add_top_bar(&content_head);
    content_view.add_top_bar(&call_bar);
    // Not a top bar of the view: see the chats' foot.
    stack.set_vexpand(true);
    let under_head = column(0);
    under_head.append(&kept_bar);
    under_head.append(&stack);
    content_view.set_content(Some(&under_head));
    let content = adw::NavigationPage::builder()
        .title(crate::NAME)
        .tag("content")
        .child(&content_view)
        .build();

    let split = adw::NavigationSplitView::new();
    split.set_sidebar(Some(&sidebar));
    split.set_content(Some(&content));
    split.set_min_sidebar_width(260.0);
    split.set_max_sidebar_width(320.0);

    // Setup and "isn't running" take the whole window.
    let setup_view = adw::ToolbarView::new();
    setup_view.add_top_bar(&adw::HeaderBar::new());
    setup_view.set_content(Some(&setup_page));
    let away_view = adw::ToolbarView::new();
    away_view.add_top_bar(&adw::HeaderBar::new());
    away_view.set_content(Some(&away_page));
    let whole = gtk::Stack::new();
    whole.set_hhomogeneous(false);
    whole.add_named(&split, Some("main"));
    whole.add_named(&setup_view, Some("setup"));
    whole.add_named(&away_view, Some("away"));
    whole.set_visible_child_name("main");

    // Beneath everything while the service is late with an answer, which is
    // still waited for.
    let late = label(service::NO_ANSWER_YET, &["caption", "warning"]);
    late.set_halign(gtk::Align::Center);
    margins(&late, 6, 12);
    late.set_visible(false);
    whole.set_vexpand(true);
    let over_late = column(0);
    over_late.append(&whole);
    over_late.append(&late);
    let toasts = adw::ToastOverlay::new();
    toasts.set_child(Some(&over_late));

    let window = adw::ApplicationWindow::builder()
        .application(app)
        .title(crate::NAME)
        .default_width(1120)
        .default_height(720)
        .width_request(360)
        .height_request(294)
        .content(&toasts)
        .build();
    times::frames(&window);
    // Down to a phone's width (design language §11): one pane below about
    // 600 px; Details over the conversation below about 900.
    // One breakpoint applies at a time, the last that matches: the
    // narrower one says everything.
    let over = adw::Breakpoint::new(adw::BreakpointCondition::new_length(
        adw::BreakpointConditionLengthType::MaxWidth,
        900.0,
        adw::LengthUnit::Sp,
    ));
    over.add_setter(&chat.panel, "collapsed", Some(&true.to_value()));
    window.add_breakpoint(over);
    // Beside Chats, Files has no room for its time column below about
    // 760 px: with it, the page would be wider than the window.
    let files_narrow = adw::Breakpoint::new(adw::BreakpointCondition::new_length(
        adw::BreakpointConditionLengthType::MaxWidth,
        760.0,
        adw::LengthUnit::Sp,
    ));
    files_narrow.add_setter(&chat.panel, "collapsed", Some(&true.to_value()));
    files_narrow.add_setter(&files.by_time, "visible", Some(&false.to_value()));
    window.add_breakpoint(files_narrow.clone());
    let one_pane = adw::Breakpoint::new(adw::BreakpointCondition::new_length(
        adw::BreakpointConditionLengthType::MaxWidth,
        600.0,
        adw::LengthUnit::Sp,
    ));
    one_pane.add_setter(&split, "collapsed", Some(&true.to_value()));
    one_pane.add_setter(&chat.panel, "collapsed", Some(&true.to_value()));
    // Its least width is in sp: in large text it would be wider than a
    // narrow window, and the page under it with it.
    one_pane.add_setter(&chat.panel, "min-sidebar-width", Some(&230f64.to_value()));
    one_pane.add_setter(&files.by_time, "visible", Some(&false.to_value()));
    one_pane.add_setter(&head_actions, "visible", Some(&false.to_value()));
    window.add_breakpoint(one_pane.clone());
    let one_pane = one_pane.clone();
    // For tests: `CARDINAL_UI_SIZE=360x640` starts the window at that size.
    if let Some((w, h)) = std::env::var("CARDINAL_UI_SIZE")
        .ok()
        .and_then(|v| {
            v.split_once('x')
                .map(|(w, h)| (w.parse().ok(), h.parse().ok()))
        })
        .and_then(|(w, h)| w.zip(h))
    {
        window.set_default_size(w, h);
    }
    // Closed, it goes on watching, as a messaging app does; Quit ends it.
    // A pairing that failed is left by closing: cleared (D317), so that it
    // does not come back when the window is opened again.
    window.connect_close_request(|w| {
        w.set_visible(false);
        if let Some(ui) = WINDOW.with(|x| x.borrow().clone()) {
            stop_waiting(&ui);
            steps_ui::window_closed(&ui);
            let helping = ui.state.borrow().helping.as_ref().map(|(w, _)| w.clone());
            if let Some(w) = helping {
                w.close();
            }
            if failure_on_show(&ui) {
                leave_pairing(&ui, false);
            }
        }
        glib::Propagation::Stop
    });
    std::mem::forget(app.hold());
    notices::ensure_desktop_entry(crate::APP_ID);

    let ui = Rc::new(Ui {
        app: app.clone(),
        notices: RefCell::new(Notices::new(app)),
        window,
        prefs,
        one_pane,
        files_narrow,
        toasts,
        toast: RefCell::new(None),
        split,
        whole,
        header_title,
        page_title,
        head_more,
        no_chats,
        left_groups,
        left_drawn: RefCell::default(),
        invite_first,
        network_close,
        call_bar,
        call_bar_says,
        call_bar_back,
        network_bar,
        network_yes,
        network_no,
        kept_bar,
        kept_shown: RefCell::default(),
        search,
        waiting,
        people,
        calls_box,
        calls,
        calls_drawn: RefCell::default(),
        places,
        sync,
        not_saved,
        recovered_files,
        review,
        getting_back,
        stack,
        away,
        away_page,
        late,
        look: Default::default(),
        chat,
        files,
        devices,
        settings,
        add,
        setup,
        calling,
        state: RefCell::new(State {
            view: View::Nobody,
            my_picture: None,
            conversations: Vec::new(),
            path: String::new(),
            place: model::Place::default(),
            listed: Vec::new(),
            fetching: Default::default(),
            sort: model::Sort::Name,
            mounted: false,
            retention: String::new(),
            thumbs_to_make: Default::default(),
            making_thumbs: false,
            call_aside: false,
            undo: None,
            refreshing: false,
            stale: false,
            drawing: false,
            invitation: None,
            opening: None,
            gone: 0,
            refused: None,
            new_devices: Vec::new(),
            always_on: Vec::new(),
            whose: String::new(),
            ended: None,
            ticked: Default::default(),
            app_space: Default::default(),
            proposing: Default::default(),
            allowing: Default::default(),
            allow_shown: Default::default(),
            asking: Default::default(),
            answering: Default::default(),
            keeping: Default::default(),
            hosting: None,
            storing: None,
            copies: None,
            this_device: None,
            full: None,
            full_seen: false,
            copies_wanted: None,
            host_cards: Vec::new(),
            host_cards_whose: None,
            network: None,
            text_size: read_text_size(),
            narrow: false,
            files_narrow: false,
            prefs_open: false,
            drafts: Default::default(),
            call_members: Default::default(),
            call_names: Default::default(),
            call_group: None,
            told: Vec::new(),
            invited: Default::default(),
            space_invitations: Vec::new(),
            invitations_open: None,
            app_members_open: None,
            locked_you: Vec::new(),
            trust_lines: Vec::new(),
            words_unreadable: None,
            helping: None,
            locked: None,
            locked_asked: None,
            locked_notices: None,
            after_loss: AfterLoss::default(),
            space_kinds: Vec::new(),
        }),
    });
    connect(&ui);
    app_actions(&ui);
    opening_view(&ui);
    ui
}

/// What a password manager marks its copies with, to be kept off other devices.
const SENSITIVE: [&str; 2] = [
    "x-kde-passwordManagerHint",
    "org.nspasteboard.ConcealedType",
];

/// Sends what is on this computer's clipboard to the person's other devices.
fn copy_to_devices(ui: &Rc<Ui>) {
    let clipboard = WidgetExt::display(&ui.window).clipboard();
    let formats = clipboard.formats();
    if SENSITIVE.iter().any(|m| formats.contain_mime_type(m)) {
        say(
            ui,
            "That was copied from a password manager: it stays on this computer.",
            None,
        );
        return;
    }
    let ui = ui.clone();
    glib::spawn_future_local(async move {
        let text = match clipboard.read_text_future().await {
            Ok(Some(t)) if !t.is_empty() => t.to_string(),
            _ => return say(&ui, "There is no text on the clipboard.", None),
        };
        match service::asked(clip_copy(&text)).await {
            Ok(v) => {
                let said = match v.devices {
                    0 => "None of your other devices is online.".to_owned(),
                    1 => "Copied to your other device.".to_owned(),
                    n => format!("Copied to your {n} other devices."),
                };
                say(&ui, &said, None);
            }
            Err(e) => say(&ui, &e, None),
        }
    });
}

/// Puts the copy from another device on this computer's clipboard. The
/// window comes forward first: a desktop gives the clipboard only to a
/// window in front.
fn copy_here(ui: &Rc<Ui>) {
    ui.window.present();
    let ui = ui.clone();
    glib::spawn_future_local(async move {
        match service::asked(iface::ClipArgs::new()).await {
            Ok(c) => match c.text.as_deref() {
                Some(text) => {
                    WidgetExt::display(&ui.window).clipboard().set_text(text);
                    ui.app.withdraw_notification(crate::notify::CLIP_ID);
                    let from = c.from.as_deref().unwrap_or("your other device");
                    say(&ui, &format!("Copied here, from {from}."), None);
                }
                None => say(
                    &ui,
                    "That copy is more than ten minutes old, and gone.",
                    None,
                ),
            },
            Err(e) => say(&ui, &e, None),
        }
    });
}

/// The menu at the end of the title bar: Open at login, Share from Files,
/// Send clipboard to your devices, and Quit.
fn app_menu(app: &gtk::Application) -> gtk::MenuButton {
    let menu = gio::Menu::new();
    let first = gio::Menu::new();
    first.append(Some("Preferences"), Some("app.settings"));
    first.append(
        Some("Send clipboard to your devices"),
        Some("app.clip-copy"),
    );
    first.append(Some(model::PEOPLE_SEEN), Some("app.people-seen"));
    first.append(Some(crate::invited::TITLE), Some("app.invitations"));
    menu.append_section(None, &first);
    let last = gio::Menu::new();
    last.append(Some("Keyboard shortcuts"), Some("app.shortcuts"));
    last.append(Some("About Cardinal Contact"), Some("app.about"));
    last.append(Some("Quit"), Some("app.quit"));
    menu.append_section(None, &last);
    let button = gtk::MenuButton::new();
    button.set_icon_name("open-menu-symbolic");
    button.set_tooltip_text(Some("Menu"));
    button.update_property(&[Property::Label("Menu")]);
    button.set_menu_model(Some(&menu));
    // What is there now, not when the window started: either can be
    // changed outside it.
    if let Some(popover) = button.popover() {
        let app = app.clone();
        popover.connect_show(move |_| {
            let now = [
                ("autostart", notices::opens_at_login(crate::APP_ID)),
                ("files-item", notices::files_item_path().exists()),
            ];
            for (name, on) in now {
                if let Some(a) = app
                    .lookup_action(name)
                    .and_then(|a| a.downcast::<gio::SimpleAction>().ok())
                {
                    a.set_state(&on.to_variant());
                }
            }
        });
    }
    button
}

/// What the menu and the notifications do. A notification's action names a
/// conversation, or a call, as its target.
fn app_actions(ui: &Rc<Ui>) {
    let app = &ui.app;
    let quit = gio::SimpleAction::new("quit", None);
    let (a, u) = (app.clone(), ui.clone());
    quit.connect_activate(move |_, _| {
        let helping = end_help(&u);
        let failed = failure_on_show(&u);
        if !failed && helping.is_none() {
            a.quit();
            return;
        }
        // A pairing that failed, left by quitting: cleared first (D317),
        // as by closing; and a code to come back with, ended. A service
        // that does not answer is not waited for.
        let a2 = a.clone();
        glib::timeout_add_local_once(std::time::Duration::from_secs(3), move || a2.quit());
        let a = a.clone();
        glib::spawn_future_local(async move {
            if let Some(end) = helping {
                let _ = end.await;
            }
            if failed {
                let _ = service::refused_typed(iface::PairStopArgs::new()).await;
            }
            a.quit();
        });
    });
    app.add_action(&quit);
    app.set_accels_for_action("app.quit", &["<Control>q"]);
    let settings = gio::SimpleAction::new("settings", None);
    let u = ui.clone();
    settings.connect_activate(move |_, _| {
        u.window.present();
        show(&u, View::Settings);
    });
    app.add_action(&settings);
    app.set_accels_for_action("app.settings", &["<Control>comma"]);
    let seen = gio::SimpleAction::new("people-seen", None);
    let u = ui.clone();
    seen.connect_activate(move |_, _| people_seen(&u));
    app.add_action(&seen);
    let invited = gio::SimpleAction::new("invitations", None);
    let u = ui.clone();
    invited.connect_activate(move |_, _| invitations(&u));
    app.add_action(&invited);
    // The conversation's text size (design language §6).
    for (name, step, keys) in [
        (
            "text-bigger",
            1,
            &["<Control>plus", "<Control>equal", "<Control>KP_Add"][..],
        ),
        (
            "text-smaller",
            -1,
            &["<Control>minus", "<Control>KP_Subtract"][..],
        ),
        ("text-reset", 0, &["<Control>0", "<Control>KP_0"][..]),
    ] {
        let a = gio::SimpleAction::new(name, None);
        let u = ui.clone();
        a.connect_activate(move |_, _| {
            let now = u.state.borrow().text_size;
            let to = if step == 0 {
                100
            } else {
                model::text_size_step(now, step)
            };
            set_text_size(&u, to);
        });
        app.add_action(&a);
        app.set_accels_for_action(&format!("app.{name}"), keys);
    }
    // New chat's menu.
    let invite = gio::SimpleAction::new("invite", None);
    let u = ui.clone();
    invite.connect_activate(move |_, _| {
        show(&u, View::Add);
        u.add.make.grab_focus();
    });
    app.add_action(&invite);
    app.set_accels_for_action("app.invite", &["<Control>n"]);
    let use_invitation = gio::SimpleAction::new("use-invitation", None);
    let u = ui.clone();
    use_invitation.connect_activate(move |_, _| {
        show(&u, View::Add);
        u.add.accept.grab_focus();
    });
    app.add_action(&use_invitation);
    let group = gio::SimpleAction::new("new-group", None);
    let u = ui.clone();
    group.connect_activate(move |_, _| new_group(&u));
    app.add_action(&group);
    let group_call = gio::SimpleAction::new("new-group-call", None);
    let u = ui.clone();
    group_call.connect_activate(move |_, _| new_group_call(&u));
    app.add_action(&group_call);
    // Find a chat.
    let find = gio::SimpleAction::new("find", None);
    let u = ui.clone();
    find.connect_activate(move |_, _| {
        u.split.set_show_content(false);
        u.search.grab_focus();
    });
    app.add_action(&find);
    app.set_accels_for_action("app.find", &["<Control>f", "<Control>k"]);
    // The previous and next chat in the list.
    for (name, step, keys) in [
        ("previous-chat", -1, "<Alt>Up"),
        ("next-chat", 1, "<Alt>Down"),
    ] {
        let a = gio::SimpleAction::new(name, None);
        let u = ui.clone();
        a.connect_activate(move |_, _| step_chat(&u, step));
        app.add_action(&a);
        app.set_accels_for_action(&format!("app.{name}"), &[keys]);
    }
    // In a call, anywhere in the window (draft 2, §5): Ctrl+Shift+M mutes,
    // Ctrl+Shift+O turns the camera on or off, Ctrl+Shift+H ends it.
    for (name, keys) in [
        ("call-mute", "<Control><Shift>m"),
        ("call-camera", "<Control><Shift>o"),
        ("call-end", "<Control><Shift>h"),
    ] {
        let a = gio::SimpleAction::new(name, None);
        let u = ui.clone();
        a.connect_activate(move |_, _| {
            let c = &u.calling;
            match name {
                "call-mute" if c.mute.is_visible() => c.mute.set_active(!c.mute.is_active()),
                "call-camera" if c.camera.is_visible() => {
                    c.camera.set_active(!c.camera.is_active())
                }
                "call-end" if c.end.is_visible() => c.end.emit_clicked(),
                _ => {}
            }
        });
        app.add_action(&a);
        app.set_accels_for_action(&format!("app.{name}"), &[keys]);
    }
    let shortcuts = gio::SimpleAction::new("shortcuts", None);
    let u = ui.clone();
    shortcuts.connect_activate(move |_, _| show_shortcuts(&u));
    app.add_action(&shortcuts);
    app.set_accels_for_action("app.shortcuts", &["<Control>question"]);
    let about_cardinal = gio::SimpleAction::new("about", None);
    let u = ui.clone();
    about_cardinal.connect_activate(move |_, _| {
        let d = adw::AboutDialog::builder()
            .application_name(crate::NAME)
            .application_icon(crate::APP_ID)
            .version(env!("CARGO_PKG_VERSION"))
            .license_type(gtk::License::MitX11)
            .comments("Your conversations, on your own devices.")
            .build();
        d.present(Some(&u.window));
    });
    app.add_action(&about_cardinal);

    let at_login = notices::opens_at_login(crate::APP_ID);
    let autostart = gio::SimpleAction::new_stateful("autostart", None, &at_login.to_variant());
    let u = ui.clone();
    autostart.connect_change_state(move |a, v| {
        let Some(on) = v.and_then(|v| v.get::<bool>()) else {
            return;
        };
        match notices::set_autostart(crate::APP_ID, on) {
            Ok(()) => a.set_state(&on.to_variant()),
            Err(e) => say(&u, &format!("Could not change opening at login: {e}"), None),
        }
    });
    app.add_action(&autostart);

    // Files' right-click menu, under Scripts, offers to share what is chosen.
    let _ = notices::rename_files_item();
    let offered = notices::files_item_path().exists();
    let files_item = gio::SimpleAction::new_stateful("files-item", None, &offered.to_variant());
    let u = ui.clone();
    files_item.connect_change_state(move |a, v| {
        let Some(on) = v.and_then(|v| v.get::<bool>()) else {
            return;
        };
        match notices::set_files_item(on) {
            Ok(()) => {
                a.set_state(&on.to_variant());
                if on {
                    let where_ = format!(
                        "In Files, right-click what to share: Scripts, {}",
                        notices::FILES_ITEM
                    );
                    say(&u, &where_, None);
                }
            }
            Err(e) => say(&u, &format!("Could not change Files' menu: {e}"), None),
        }
    });
    app.add_action(&files_item);

    // The clipboard shared by the person's devices: sent from the menu, put
    // here from a notification's Copy here.
    let clip_copy = gio::SimpleAction::new("clip-copy", None);
    let u = ui.clone();
    clip_copy.connect_activate(move |_, _| copy_to_devices(&u));
    app.add_action(&clip_copy);
    app.set_accels_for_action("app.clip-copy", &["<Control><Shift>c"]);
    let clip_here = gio::SimpleAction::new("clip-here", None);
    let u = ui.clone();
    clip_here.connect_activate(move |_, _| copy_here(&u));
    app.add_action(&clip_here);

    let s = glib::VariantTy::STRING;
    let show_window = gio::SimpleAction::new("show", None);
    let u = ui.clone();
    show_window.connect_activate(move |_, _| u.window.present());
    app.add_action(&show_window);

    let open_it = gio::SimpleAction::new("open", Some(s));
    let u = ui.clone();
    open_it.connect_activate(move |_, v| {
        let Some(id) = v.and_then(|v| v.get::<String>()) else {
            return;
        };
        u.window.present();
        open_conversation(&u, &id);
    });
    app.add_action(&open_it);

    let read = gio::SimpleAction::new("mark-read", Some(s));
    let u = ui.clone();
    read.connect_activate(move |_, v| {
        let Some(id) = v.and_then(|v| v.get::<String>()) else {
            return;
        };
        u.notices.borrow_mut().withdraw(&id);
        let u = u.clone();
        glib::spawn_future_local(async move {
            let _ = service::asked(mark_read(chat_of(&u, &id))).await;
            refresh(&u);
        });
    });
    app.add_action(&read);

    let call_back = gio::SimpleAction::new("call-back", Some(s));
    let u = ui.clone();
    call_back.connect_activate(move |_, v| {
        let Some(id) = v.and_then(|v| v.get::<String>()) else {
            return;
        };
        u.window.present();
        open_conversation(&u, &id);
        start_call(&u);
    });
    app.add_action(&call_back);

    // Answer and Decline name the call, so a notification left over from
    // one that has ended does nothing to the next. Answer takes voice
    // alone, as the call page's does.
    for (name, cmd) in [("answer", "call-answer"), ("decline", "call-end")] {
        let act = gio::SimpleAction::new(name, Some(s));
        let u = ui.clone();
        act.connect_activate(move |_, v| {
            let Some(call) = v.and_then(|v| v.get::<String>()) else {
                return;
            };
            if cmd == "call-answer" {
                u.notices.borrow_mut().declined = None;
                u.window.present();
            } else {
                u.notices.borrow_mut().declined = Some(call.clone());
            }
            let u = u.clone();
            glib::spawn_future_local(async move {
                let now = service::asked(iface::CallArgs::new()).await.ok();
                let now = now.and_then(|n| n.call);
                // Where answering joins a group, the window says so first,
                // and asks there about the always-on device where it must:
                // the notification only opens it, and answers nothing.
                let joins =
                    cmd == "call-answer" && now.as_ref().is_some_and(|c| c.joins == Some(true));
                // The notification names the call as its button's target.
                let this = now.as_ref().is_some_and(|c| hex(&c.id) == call);
                if this && !joins {
                    let done = match cmd {
                        "call-answer" => service::asked(call_answer()).await.map(drop),
                        _ => service::asked(iface::CallEndArgs::new()).await.map(drop),
                    };
                    if let Err(e) = done {
                        say(&u, &e, None);
                    }
                }
                refresh(&u);
            });
        });
        app.add_action(&act);
    }
}

/// Shows a conversation, by its id, once it is listed.
fn narrowed(ui: &Rc<Ui>, narrow: bool) {
    if ui.state.borrow().narrow == narrow {
        return;
    }
    ui.state.borrow_mut().narrow = narrow;
    let chat = ui.header_title.visible_child_name().as_deref() == Some("chat");
    ui.head_more.set_visible(chat && narrow);
}

/// Files with its time column or without, as the window's width allows.
fn files_narrowed(ui: &Rc<Ui>, narrow: bool) {
    if ui.state.borrow().files_narrow == narrow {
        return;
    }
    ui.state.borrow_mut().files_narrow = narrow;
    if ui.state.borrow().view == View::Files {
        ui.state.borrow_mut().listed.clear();
        refresh(ui);
    }
}

/// Lets the words of every button under `w` wrap.
fn wrap_buttons(w: &gtk::Widget) {
    if let Some(l) = w
        .downcast_ref::<gtk::Button>()
        .and_then(|b| b.child())
        .and_downcast::<gtk::Label>()
    {
        l.set_wrap(true);
        l.set_justify(gtk::Justification::Center);
    }
    let mut c = w.first_child();
    while let Some(x) = c {
        wrap_buttons(&x);
        c = x.next_sibling();
    }
}

/// Opens Preferences, asking the service for what it shows.
fn open_prefs(ui: &Rc<Ui>) {
    if ui.state.borrow().prefs_open {
        return;
    }
    refresh_app_toggles(&ui.app);
    ui.state.borrow_mut().prefs_open = true;
    ui.prefs.present(Some(&ui.window));
    refresh(ui);
}

/// Open at login and Share from Files as they are now, not when the
/// window started: either can be changed outside it.
fn refresh_app_toggles(app: &gtk::Application) {
    let now = [
        ("autostart", notices::opens_at_login(crate::APP_ID)),
        ("files-item", notices::files_item_path().exists()),
    ];
    for (name, on) in now {
        if let Some(a) = app
            .lookup_action(name)
            .and_then(|a| a.downcast::<gio::SimpleAction>().ok())
        {
            a.set_state(&on.to_variant());
        }
    }
}

/// Where this device keeps its conversation text size.
fn text_size_at() -> std::path::PathBuf {
    glib::user_data_dir().join(crate::DIR).join("text-size")
}

fn read_text_size() -> u32 {
    std::fs::read_to_string(text_size_at())
        .ok()
        .and_then(|t| t.trim().parse::<u32>().ok())
        .filter(|n| (50..=200).contains(n))
        .unwrap_or(100)
}

thread_local! {
    static TEXT_SIZE_CSS: gtk::CssProvider = gtk::CssProvider::new();
}

/// The conversation's text, at its size over the system's: messages,
/// quotes, names, times, reactions, files, cards and the composer.
fn apply_text_size(size: u32) {
    TEXT_SIZE_CSS.with(|css| {
        css.load_from_string(&format!(
            ".conversation-text {{ font-size: {:.2}em; }}",
            f64::from(size) / 100.0
        ));
        if let Some(display) = gdk::Display::default() {
            gtk::style_context_add_provider_for_display(
                &display,
                css,
                gtk::STYLE_PROVIDER_PRIORITY_APPLICATION + 1,
            );
        }
    });
}

/// Sets the conversation's text size, keeps it, and says so for a moment
/// over the conversation, with Reset.
fn set_text_size(ui: &Rc<Ui>, size: u32) {
    let size = size.clamp(model::TEXT_SIZES[0], model::TEXT_SIZES[5]);
    let was = std::mem::replace(&mut ui.state.borrow_mut().text_size, size);
    apply_text_size(size);
    let at = text_size_at();
    if let Some(dir) = at.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let _ = std::fs::write(at, size.to_string());
    if (was >= 150) != (size >= 150) {
        // Bubbles may take more of the column: drawn again.
        *ui.chat.shown.borrow_mut() = None;
        refresh(ui);
    }
    if let Some(s) = ui.settings.text_size.as_ref() {
        if s.value() as u32 != size {
            s.set_value(f64::from(size));
        }
    }
    let says = format!("Text size {size}%");
    ui.chat.size_says.set_text(&says);
    ui.chat.size_reset.set_visible(size != 100);
    ui.chat.size_pill.set_reveal_child(true);
    announce(ui, &says);
    let gen = ui.chat.size_gen.get() + 1;
    ui.chat.size_gen.set(gen);
    let u = ui.clone();
    glib::timeout_add_seconds_local_once(3, move || {
        if u.chat.size_gen.get() == gen {
            u.chat.size_pill.set_reveal_child(false);
        }
    });
}

/// The content's header bar for the page on show: a chat's face, name and
/// presence with Call, Video and Details; any other page's title.
fn head_for_page(ui: &Rc<Ui>) {
    let page = ui.stack.visible_child_name().unwrap_or_default();
    let chat = page == "chat";
    let title = match page.as_str() {
        "chat" => ui.chat.title.text().to_string(),
        "files" => "Files".to_owned(),
        "devices" => "Your devices".to_owned(),
        "add" => "New chat".to_owned(),
        "settings" => "Preferences".to_owned(),
        "call" => "Call".to_owned(),
        _ => crate::NAME.to_owned(),
    };
    ui.header_title
        .set_visible_child_name(if chat { "chat" } else { "page" });
    // Files and Your devices say their name at the top of the page, with
    // what goes with it: not in the header as well.
    let titled = matches!(page.as_str(), "files" | "devices");
    ui.page_title.set_title(if titled { "" } else { &title });
    if let Some(p) = ui.split.content() {
        p.set_title(&title);
    }
    ui.chat.about.set_visible(chat);
    ui.head_more.set_visible(chat && ui.state.borrow().narrow);
    if chat {
        // Back from a call or Files: the conversation's own buttons.
        let open = who(ui)
            .and_then(|id| person(ui, &id))
            .is_some_and(|c| c.open());
        ui.chat.call.set_visible(open);
        ui.chat.video_call.set_visible(open && video_known());
    } else {
        ui.chat.shared.set_visible(false);
        ui.chat.call.set_visible(false);
        ui.chat.video_call.set_visible(false);
    }
    if page != "nobody" {
        ui.split.set_show_content(true);
    }
}

/// Send is enabled while there is text, or a file, to send.
fn can_send(ui: &Rc<Ui>) {
    let some = !ui.chat.entry.text().trim().is_empty() || !ui.chat.attaching.borrow().is_empty();
    ui.chat.send.set_sensitive(some);
}

/// Alt+Up and Alt+Down: the chat above or below the one open.
fn step_chat(ui: &Rc<Ui>, step: i32) {
    let at = ui.people.selected_row().map_or(-1, |r| r.index());
    let next = if at < 0 { 0 } else { at + step };
    if let Some(r) = ui.people.row_at_index(next) {
        show(ui, View::Chat(r.widget_name().to_string()));
        ui.people.select_row(Some(&r));
    }
}

/// The keyboard shortcuts, in GTK's own window (Ctrl+?).
fn show_shortcuts(ui: &Rc<Ui>) {
    let group = |title: &str, keys: &[(&str, &str)]| {
        let g = gtk::ShortcutsGroup::builder().title(title).build();
        for (accel, what) in keys {
            g.add_shortcut(
                &gtk::ShortcutsShortcut::builder()
                    .accelerator(*accel)
                    .title(*what)
                    .build(),
            );
        }
        g
    };
    let section = gtk::ShortcutsSection::builder()
        .section_name("main")
        .build();
    section.add_group(&group(
        "Chats",
        &[
            ("<Control>f <Control>k", "Find a chat"),
            ("<Control>n", "Invite someone"),
            ("<Alt>Up", "Previous chat"),
            ("<Alt>Down", "Next chat"),
            ("Escape", "Close Details"),
        ],
    ));
    section.add_group(&group(
        "Conversation",
        &[
            ("Return", "Send"),
            ("<Shift>Return", "New line"),
            ("<Shift>F10 Menu", "A message's actions"),
            ("<Control>plus <Control>minus", "Text size"),
            ("<Control>0", "Text size as the system says"),
        ],
    ));
    section.add_group(&group(
        "Calls",
        &[
            ("<Control><Shift>m", "Mute or unmute"),
            ("<Control><Shift>o", "Camera on or off"),
            ("<Control><Shift>h", "End call"),
        ],
    ));
    section.add_group(&group(
        "General",
        &[
            ("<Control>comma", "Preferences"),
            ("<Control><Shift>c", "Send clipboard to your devices"),
            ("<Control>question", "Keyboard shortcuts"),
            ("<Control>q", "Quit"),
        ],
    ));
    let w = gtk::ShortcutsWindow::builder()
        .transient_for(&ui.window)
        .modal(true)
        .build();
    w.add_section(&section);
    w.present();
}

fn open_conversation(ui: &Rc<Ui>, id: &str) {
    ui.state.borrow_mut().call_aside = true;
    if person(ui, id).is_some() {
        show(ui, View::Chat(id.to_owned()));
        ui.people.unselect_all();
        let mut i = 0;
        while let Some(r) = ui.people.row_at_index(i) {
            if r.widget_name() == id {
                ui.people.select_row(Some(&r));
            }
            i += 1;
        }
    } else {
        ui_open_when_listed(ui, id.to_owned());
    }
}

/// The conversation the person is looking at: on the screen, in front.
fn focused(ui: &Ui) -> Option<String> {
    let looking = ui.window.is_visible()
        && (ui.window.is_active() || std::env::var_os("CARDINAL_UI_ALWAYS_ACTIVE").is_some());
    let chat = ui.stack.visible_child_name().as_deref() == Some("chat");
    looking.then(|| who(ui)).flatten().filter(|_| chat)
}

/// A test, or a link, may ask to start on a page.
fn opening_view(ui: &Rc<Ui>) {
    let open = std::env::var("CARDINAL_UI_OPEN").unwrap_or_default();
    match open.as_str() {
        "files" => show(ui, View::Files),
        "devices" => show(ui, View::Devices),
        "settings" => show(ui, View::Settings),
        "recovery" => {
            show(ui, View::Settings);
            ui.prefs.set_visible_page(&ui.settings.recovery_page);
        }
        "storage" => storing_ui::open_page(ui),
        "add" => show(ui, View::Add),
        _ => {
            let about = open.strip_prefix("about:").map(|n| (n, true));
            let person = open.strip_prefix("person:").map(|n| (n, false));
            let found = about.or(person).map(|(n, a)| (n.to_owned(), a));
            ui.state.borrow_mut().opening = found;
        }
    }
}

/// Light or dark as the desktop says: libadwaita's style manager follows
/// the desktop's portal by itself. `CARDINAL_UI_DARK=1` forces dark, and
/// `=0` light, for tests.
fn follow_dark_preference() {
    let manager = adw::StyleManager::default();
    match std::env::var("CARDINAL_UI_DARK").as_deref() {
        Ok("1") => manager.set_color_scheme(adw::ColorScheme::ForceDark),
        Ok("0") => manager.set_color_scheme(adw::ColorScheme::ForceLight),
        _ => manager.set_color_scheme(adw::ColorScheme::Default),
    }
    // For tests: a desktop's Large Text, as `CARDINAL_UI_TEXT=150` (per
    // cent), which GTK otherwise takes from the desktop's settings.
    let scale = std::env::var("CARDINAL_UI_TEXT").ok();
    if let (Some(n), Some(s)) = (
        scale.and_then(|n| n.parse::<i32>().ok()),
        gtk::Settings::default(),
    ) {
        s.set_gtk_xft_dpi(96 * 1024 * n / 100);
    }
}

/// How often Your devices is asked again while it is shown. The service
/// sends no news when a check of a copy comes back, so what it says of
/// the copies would otherwise stand until something else changed. So too
/// Preferences, and the page of someone one keeps a copy for, or who keeps
/// one: how much is there grows with no news of it.
const DEVICES_AGAIN: u32 = 5;

fn listen(ui: Rc<Ui>) {
    listen_late(&ui);
    let u = ui.clone();
    glib::timeout_add_seconds_local(DEVICES_AGAIN, move || {
        let shown = u.state.borrow().view == View::Devices
            && u.stack.visible_child_name().as_deref() == Some("devices");
        let shown = shown || u.state.borrow().prefs_open || storing_ui::on_show(&u);
        if shown {
            refresh(&u);
        }
        glib::ControlFlow::Continue
    });
    // "On while Cardinal is open" is on while this window is shown.
    let (news, watching) = service::listen(ui.window.is_visible());
    // Whether the network is metered, from GNetworkMonitor, said to the
    // service while the window is open (D291); power is the service's own
    // reading. `CARDINAL_UI_METERED` (1 or 0) stands in for the network,
    // for tests, and `none` says nothing, for a test that says the
    // device's conditions itself: a window's word replaces it.
    let stand_in = std::env::var("CARDINAL_UI_METERED").ok();
    match stand_in.as_deref() {
        Some("none") => {}
        Some(m) => watching.set_metered(m == "1"),
        None => {
            let monitor = gio::NetworkMonitor::default();
            watching.set_metered(monitor.is_network_metered());
            let w = watching.clone();
            monitor.connect_network_metered_notify(move |m| w.set_metered(m.is_network_metered()));
        }
    }
    ui.window
        .connect_visible_notify(move |w| watching.set_shown(w.is_visible()));
    glib::spawn_future_local(async move {
        while let Ok(n) = news.recv().await {
            match n {
                News::Changed => {
                    ui.state.borrow_mut().gone = 0;
                    refresh(&ui);
                }
                News::Gone => {
                    ui.notices.borrow_mut().forget();
                    ui.sync.set_text("");
                    gone(&ui).await;
                }
                // What an invitation did, told once as it happens; the
                // list says the rest as it changes.
                // Each names the contact by the start of their identity,
                // as the list does: Open goes to the conversation with them.
                // Each with the same-name warning, where one stands
                // (events 2 to 4, interface.md "Same names").
                News::Reached {
                    identity,
                    name,
                    same,
                } => say_open(
                    &ui,
                    &model::with_same(model::reached_again(&name), &same),
                    &identity,
                ),
                News::NewContact {
                    identity,
                    suggested,
                    meant_for,
                    same,
                    ..
                } => {
                    let line = model::new_contact_line(meant_for.as_deref(), suggested.as_deref());
                    if let Some(line) = line.or_else(|| model::same_name_said(Some(&same))) {
                        say_open(&ui, &model::with_same(line, &same), &identity);
                    }
                }
                // A contact renamed by their folder: Saved as, with Open.
                News::Renamed {
                    identity,
                    name,
                    same,
                } => say_open(
                    &ui,
                    &model::with_same(model::renamed_line(&name), &same),
                    &identity,
                ),
                // What a window MUST tell stays until the person says OK.
                News::InvitationRefused { text, .. } => {
                    if let Some(says) = model::invitation_refused_line(&text) {
                        tell(&ui, &says);
                    }
                }
                News::SpaceKeyRefused { name, .. } => {
                    tell(&ui, &model::space_key_refused_line(&name))
                }
                News::MovedAtOnce { name, .. } => tell(&ui, &model::moved_at_once_line(&name)),
                // An invitation from a shared space (D324): one notice for
                // each inviter, with Accept and No thanks, once the list
                // has it; told again of the same inviter, nothing.
                News::Invited(t) => {
                    let line = crate::invited::notice_line(&t.name, &t.space_name);
                    if ui.state.borrow_mut().invited.invited(t) {
                        log_said(&line);
                        announce(&ui, &line);
                        refresh(&ui);
                    }
                }
            }
        }
    });
}

/// How often the service's program is asked again what data is there,
/// counted in looks for the service, two seconds apart. It counts what is
/// there to answer, so not often.
const ASK_WHY_EVERY: u32 = 15;

/// Nothing answers: says that Cardinal is not running, or, where the
/// service's program says another version wrote the data it found, that
/// this version cannot read it. The program is asked at once and then now
/// and then, since a person may put it right while this window is open.
async fn gone(ui: &Rc<Ui>) {
    let looked = {
        let mut s = ui.state.borrow_mut();
        s.gone += 1;
        s.gone
    };
    if looked % ASK_WHY_EVERY == 1 {
        let why = gio::spawn_blocking(|| (service::why_gone(), service::why_not_answering()));
        let (store, status) = why.await.unwrap_or_default();
        ui.away
            .set_text(&model::away_words(store.as_ref(), status.as_deref()));
    }
    ui.away_page.set_title(AWAY);
    ui.whole.set_visible_child_name("away");
}

/// The title of the page in place of everything where nothing answers.
const AWAY: &str = "Cardinal Contact isn't running";
/// And where one is there and says nothing.
const SILENT: &str = "Cardinal Contact isn't answering";
/// And where a service answers that this window cannot speak with.
const ANOTHER_VERSION: &str = "Cardinal Contact speaks something else";

/// Where this window notes the always-on devices it has seen for one
/// person's data, so that it asks about a new one once.
fn seen_devices_at(whose: &str) -> std::path::PathBuf {
    let name: String = whose.chars().filter(char::is_ascii_alphanumeric).collect();
    glib::user_data_dir()
        .join(crate::DIR)
        .join(format!("always-on-{name}"))
}

fn note_devices_seen(whose: &str, keys: &[String]) {
    let at = seen_devices_at(whose);
    if let Some(dir) = at.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let _ = std::fs::write(at, keys.join("\n"));
}

/// Finds the always-on devices that are new since this window last
/// looked. The service says nothing of one being new, and names it unasked
/// only in a relationship (D166): the window asks once, when it is set up,
/// which groups to share it with. A window
/// that has never looked notes what is there and asks about none of it.
async fn look_for_new_devices(ui: &Rc<Ui>, status: &iface::StatusReply) {
    let whose = status.identity.map(|i| hex(&i)).unwrap_or_default();
    let Ok(sheet) = service::asked(iface::RecoverySheetArgs::new()).await else {
        return;
    };
    let now: Vec<model::AlwaysOn> = records::own_hosts(&sheet).map(Into::into).collect();
    let seen = std::fs::read_to_string(seen_devices_at(&whose)).ok();
    let seen: Option<Vec<String>> = seen.as_deref().map(model::seen_keys);
    let new = model::new_always_on(seen.as_deref(), &now);
    if seen.is_none() {
        let keys: Vec<String> = now.iter().map(|d| d.key.clone()).collect();
        note_devices_seen(&whose, &keys);
    }
    let mut s = ui.state.borrow_mut();
    s.whose = whose;
    s.new_devices = new;
    s.always_on = now;
}

/// The person has answered about an always-on device that was new, or
/// there was nothing to ask: it is new no longer.
fn device_asked_about(ui: &Ui, key: &str) {
    let whose = {
        let mut s = ui.state.borrow_mut();
        s.new_devices.retain(|d| d.key != key);
        s.ticked.retain(|(d, _), _| d != key);
        s.whose.clone()
    };
    let at = seen_devices_at(&whose);
    let mut keys: Vec<String> = std::fs::read_to_string(&at)
        .map(|s| model::seen_keys(&s))
        .unwrap_or_default();
    if !keys.iter().any(|k| k == key) {
        keys.push(key.to_owned());
    }
    note_devices_seen(&whose, &keys);
}

/// A request about the conversation `id`, a person's or a group's, as the
/// way by name built one: kept for the proofs (src/same_bytes.rs), which
/// hold [`whose`] to it.
#[cfg(test)]
pub(crate) fn about(cmd: &str, id: &str, mut fields: Value) -> Value {
    let (key, value) = match id.strip_prefix(model::GROUP_ID) {
        Some(g) => ("group", g.to_owned()),
        None => ("who", id.to_owned()),
    };
    fields["cmd"] = named!(cmd);
    fields[key] = api::id(&value);
    fields
}

fn who(ui: &Ui) -> Option<String> {
    match &ui.state.borrow().view {
        View::Chat(id) => Some(id.clone()),
        _ => None,
    }
}

fn person(ui: &Ui, id: &str) -> Option<Conversation> {
    let s = ui.state.borrow();
    s.conversations.iter().find(|c| c.id == id).cloned()
}

/// Shows a page.
fn show(ui: &Rc<Ui>, view: View) {
    times::now(|| "show".to_owned());
    // Preferences is a dialog over the window, not a page in it.
    if view == View::Settings {
        open_prefs(ui);
        return;
    }
    leave_look(ui);
    if view != View::Add {
        stop_waiting(ui);
    }
    // What was written and not sent stays with its conversation.
    let leaving = who(ui);
    let coming = match &view {
        View::Chat(id) => Some(id.clone()),
        _ => None,
    };
    if leaving != coming {
        let text = ui.chat.entry.text();
        let mut s = ui.state.borrow_mut();
        if let Some(id) = leaving {
            if text.is_empty() {
                s.drafts.remove(&id);
            } else {
                s.drafts.insert(id, text);
            }
        }
        let draft = coming.and_then(|id| s.drafts.get(&id).cloned());
        drop(s);
        ui.chat.entry.set_text(draft.as_deref().unwrap_or(""));
        ui.chat.entry.to_end();
        ui.chat.details_nav.pop_to_tag("details");
        ui.chat.details_scroll.vadjustment().set_value(0.0);
        // Nothing of the conversation left behind stays on show while the
        // next one is asked for, nor after, where it has no messages.
        while let Some(w) = ui.chat.messages.first_child() {
            ui.chat.messages.remove(&w);
        }
        ui.chat.host_cards.borrow_mut().clear();
        *ui.chat.host_cards_drawn.borrow_mut() = None;
        ui.chat.empty.set_visible(false);
        stop_filling(ui);
    }
    {
        let mut s = ui.state.borrow_mut();
        if let (View::Chat(_), View::Chat(_)) = (&s.view, &view) {
        } else if view == View::Files {
            s.path.clear();
        }
        s.view = view.clone();
    }
    let name = match view {
        View::Nobody => "nobody",
        View::Chat(_) => "chat",
        View::Files => "files",
        View::Devices => "devices",
        View::Add => "add",
        View::Settings => "settings",
    };
    ui.stack.set_visible_child_name(name);
    if name == "chat" {
        ui.chat.entry.grab_focus();
    }
    select_place(ui, &view);
    ui.chat.about.set_active(false);
    ui.chat.pinned.set(true);
    *ui.chat.shown.borrow_mut() = None;
    // An answer, a change or files were for the person left behind.
    stop_doing(ui);
    send_no_files(ui);
    match &view {
        View::Chat(id) => open_messages(ui, id),
        _ => {
            ui.people.unselect_all();
            ui.calls.unselect_all();
        }
    }
    refresh(ui);
}

/// The messages of the conversation just opened, at once: those it last
/// showed, where it showed any, and those it has now, asked for beside
/// whatever else is being asked.
fn open_messages(ui: &Rc<Ui>, id: &str) {
    let Some(c) = person(ui, id) else {
        return;
    };
    let kept = ui.chat.kept.borrow().get(id).cloned();
    if let Some((said, older)) = kept {
        ui.chat.older.set(older);
        let (drawing, n) = (times::start(), said.len());
        draw_chat(ui, &c, said);
        drawing.done(|| format!("draw-chat {n}"));
    }
    let (u, id) = (ui.clone(), id.to_owned());
    glib::spawn_future_local(async move {
        load_messages(&u, &id).await;
    });
}

/// Marks the place on show in the list, whichever way it was reached.
fn select_place(ui: &Ui, view: &View) {
    let at = match view {
        View::Files => 0,
        View::Devices => 1,
        View::Add => 2,
        _ => {
            ui.places.unselect_all();
            return;
        }
    };
    ui.places.select_row(ui.places.row_at_index(at).as_ref());
}

/// Shows a note for a moment, with a way back if there is one.
fn say(ui: &Rc<Ui>, text: &str, undo: Option<String>) {
    let button = undo.is_some().then(|| {
        let u = ui.clone();
        ("Undo", Box::new(move || undo_refusal(&u)) as Box<dyn Fn()>)
    });
    note(ui, text, undo, button);
}

/// Says something in a passing note with Open, which opens the
/// conversation with the contact the service named by `identity`, the
/// start of it that `conversations` lists them by.
fn say_open(ui: &Rc<Ui>, text: &str, identity: &[u8; 8]) {
    let (u, id) = (ui.clone(), ChatId::Person(*identity).key());
    note(
        ui,
        text,
        None,
        Some(("Open", Box::new(move || open_conversation(&u, &id)))),
    );
}

/// A note's one button: its words, and what it does.
type NoteButton<'a> = (&'a str, Box<dyn Fn()>);

/// `CARDINAL_UI_SAID` names a file each note, and each thing told that
/// stays until OK, is added to, for tests.
fn log_said(text: &str) {
    if let Some(log) = std::env::var_os("CARDINAL_UI_SAID") {
        use std::io::Write;
        if let Ok(mut f) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(log)
        {
            let _ = writeln!(f, "{text}");
        }
    }
}

/// Something `watch` told that a window MUST tell its person (events 5 to
/// 7): a card above the chats that stays until they say OK, not a note
/// that passes. Told once, as the service tells it.
fn tell(ui: &Rc<Ui>, text: &str) {
    log_said(text);
    {
        let mut s = ui.state.borrow_mut();
        if !s.told.iter().any(|t| t == text) {
            s.told.push(text.to_owned());
        }
    }
    announce(ui, text);
    refresh(ui);
}

/// A passing note, with at most one button.
fn note(ui: &Rc<Ui>, text: &str, undo: Option<String>, button: Option<NoteButton>) {
    log_said(text);
    ui.state.borrow_mut().undo = undo;
    let toast = adw::Toast::builder()
        .title(text)
        .timeout(NOTE_FOR as u32)
        .build();
    // Whole, on as many lines as it takes: libadwaita's own title is one
    // line, cut short, and what the service says is often longer ("this
    // space needs a new key, and this device does not yet know …"). Bounded
    // across, so that a long note never widens the window.
    let title = gtk::Label::new(Some(text));
    title.add_css_class("heading");
    title.set_xalign(0.0);
    title.set_wrap(true);
    title.set_wrap_mode(gtk::pango::WrapMode::WordChar);
    title.set_max_width_chars(NOTE_WIDTH);
    toast.set_custom_title(Some(&title));
    if let Some((words, then)) = button {
        toast.set_button_label(Some(words));
        toast.connect_button_clicked(move |_| then());
    }
    if let Some(old) = ui.toast.replace(Some(toast.clone())) {
        old.dismiss();
    }
    // Over Preferences where it is open: beneath, it would not be seen.
    if ui.state.borrow().prefs_open {
        ui.prefs.add_toast(toast.clone());
    } else {
        ui.toasts.add_toast(toast.clone());
    }
    // libadwaita holds a note while its window is in the background; a
    // test's window, never in front, lets it go on time.
    if std::env::var_os("CARDINAL_UI_ALWAYS_ACTIVE").is_some() {
        glib::timeout_add_seconds_local_once(NOTE_FOR as u32, move || toast.dismiss());
    }
    announce(ui, text);
}

/// Says something to a screen reader, politely (design language §9).
fn announce(ui: &Ui, text: &str) {
    ui.window
        .upcast_ref::<gtk::Window>()
        .announce(text, gtk::AccessibleAnnouncementPriority::Medium);
}

/// For tests: `CARDINAL_UI_PLACES` names a file where, twice a second, the
/// window writes where each button, tick and box to type in is shown, by
/// its words, so that a test clicks on words, not on places that move; and
/// each line that can be selected, marked `"label": true`, so that a test
/// reads what it says.
/// For finding what keeps a window wide: `CARDINAL_UI_WIDE=N` prints, a
/// few seconds after it opens, each widget whose least width is over N.
fn note_wide() {
    let Some(most) = std::env::var("CARDINAL_UI_WIDE")
        .ok()
        .and_then(|v| v.parse::<i32>().ok())
    else {
        return;
    };
    glib::timeout_add_seconds_local_once(5, move || {
        fn walk(w: &gtk::Widget, depth: usize, most: i32) {
            if !w.is_visible() {
                return;
            }
            let (min, _, _, _) = w.measure(gtk::Orientation::Horizontal, -1);
            if min > most {
                eprintln!(
                    "wide {}{} {} {:?}",
                    " ".repeat(depth),
                    w.type_().name(),
                    min,
                    w.css_classes()
                );
            }
            let mut c = w.first_child();
            while let Some(x) = c {
                walk(&x, depth + 1, most);
                c = x.next_sibling();
            }
        }
        for w in gtk::Window::list_toplevels() {
            walk(&w, 0, most);
        }
    });
}

fn note_places() {
    let Some(path) = std::env::var_os("CARDINAL_UI_PLACES") else {
        return;
    };
    glib::timeout_add_local(std::time::Duration::from_millis(400), move || {
        let mut out = Vec::new();
        for w in gtk::Window::list_toplevels() {
            let Ok(win) = w.downcast::<gtk::Window>() else {
                continue;
            };
            if !win.is_visible() {
                continue;
            }
            let (dx, dy) = win.surface_transform();
            let title = win.title().map(|t| t.to_string()).unwrap_or_default();
            note_places_in(
                win.upcast_ref(),
                win.upcast_ref(),
                (dx, dy),
                &title,
                &mut out,
            );
        }
        let _ = std::fs::write(&path, serde_json::Value::Array(out).to_string());
        glib::ControlFlow::Continue
    });
}

fn note_places_in(
    w: &gtk::Widget,
    win: &gtk::Widget,
    at: (f64, f64),
    title: &str,
    out: &mut Vec<serde_json::Value>,
) {
    if !w.is_mapped() {
        return;
    }
    // A popover is a surface of its own, placed on its window's: what is in
    // it is placed from there.
    if let Some(p) = w
        .downcast_ref::<gtk::Popover>()
        .filter(|p| p.upcast_ref::<gtk::Widget>() != win)
    {
        let popup = p.surface().and_downcast::<gdk::Popup>();
        if let Some(popup) = popup {
            let (sx, sy) = p.surface_transform();
            let here = (
                at.0 - win.native().map_or(0.0, |n| n.surface_transform().0)
                    + f64::from(popup.position_x())
                    + sx,
                at.1 - win.native().map_or(0.0, |n| n.surface_transform().1)
                    + f64::from(popup.position_y())
                    + sy,
            );
            let mut child = p.first_child();
            while let Some(c) = child {
                note_places_in(&c, p.upcast_ref(), here, title, out);
                child = c.next_sibling();
            }
        }
        return;
    }
    // Every line of words shown, selectable or not: a test reads them.
    let selectable = w
        .downcast_ref::<gtk::Label>()
        .filter(|l| !l.text().is_empty() && l.parent().is_none_or(|p| !p.is::<gtk::Button>()));
    let words = if let Some(w) = words_of(w) {
        Some(w)
    } else if let Some(l) = selectable {
        Some(l.text().to_string())
    } else if w.type_().name() == "AdwViewSwitcherButton" {
        // A tab of Preferences.
        w.property::<Option<String>>("label")
    } else if let Some(r) = w.downcast_ref::<adw::PreferencesRow>() {
        // A row is clicked, or typed in, by its title.
        Some(r.title().to_string()).filter(|t| !t.is_empty())
    } else if let Some(b) = w.downcast_ref::<gtk::Button>() {
        // An icon button by what it is called.
        b.label()
            .map(|l| l.to_string())
            .filter(|l| !l.is_empty())
            .or_else(|| b.tooltip_text().map(|t| t.to_string()))
            // A header bar's own close button, a window's or a dialog's.
            .or_else(|| b.has_css_class("close").then(|| "Close".to_owned()))
    } else if let Some(e) = w.downcast_ref::<gtk::Expander>() {
        e.label().map(|l| l.to_string())
    } else if w.type_().name() == "GtkModelButton" {
        // A menu's item.
        Some(w.property::<Option<String>>("text").unwrap_or_default()).filter(|t| !t.is_empty())
    } else if let Some(b) = w.downcast_ref::<gtk::MenuButton>() {
        b.label()
            .map(|l| l.to_string())
            .filter(|l| !l.is_empty())
            .or_else(|| b.tooltip_text().map(|t| t.to_string()))
    } else if let Some(c) = w.downcast_ref::<gtk::CheckButton>() {
        c.label().map(|l| l.to_string())
    } else if w.is::<gtk::Entry>() || w.is::<gtk::PasswordEntry>() || w.is::<gtk::SearchEntry>() {
        w.property::<Option<String>>("placeholder-text")
    } else if let Some(d) = w.downcast_ref::<gtk::DropDown>() {
        // what is chosen
        d.selected_item()
            .and_downcast::<gtk::StringObject>()
            .map(|o| o.string().to_string())
    } else {
        None
    };
    if let Some(words) = words {
        let middle = gtk::graphene::Point::new(w.width() as f32 / 2.0, w.height() as f32 / 2.0);
        // Only what is on the window: a sidebar slid away stays mapped.
        let inside = |p: &gtk::graphene::Point| {
            p.x() >= 0.0
                && p.y() >= 0.0
                && p.x() < win.width() as f32
                && p.y() < win.height() as f32
        };
        // Nor what a scrolled list has scrolled out of its view.
        let in_view = || {
            let mut a = w.parent();
            while let Some(s) = a {
                // Only within its own surface: a popover's own, or the window's.
                if &s == win {
                    break;
                }
                if s.is::<gtk::ScrolledWindow>() {
                    let seen = w.compute_point(&s, &middle).is_some_and(|q| {
                        q.x() >= 0.0
                            && q.y() >= 0.0
                            && q.x() < s.width() as f32
                            && q.y() < s.height() as f32
                    });
                    if !seen {
                        return false;
                    }
                }
                a = s.parent();
            }
            true
        };
        // Below the window, a list's row is still reported, to be scrolled to.
        let across = |p: &gtk::graphene::Point| p.x() >= 0.0 && p.x() < win.width() as f32;
        let in_view = in_view();
        if let Some(p) = w
            .compute_point(win, &middle)
            .filter(|p| inside(p) || (!in_view && across(p)))
        {
            let mut place = serde_json::json!({
                "words": words,
                "window": title,
                "x": (p.x() as f64 + at.0).round(),
                "y": (p.y() as f64 + at.1).round(),
                "sensitive": w.is_sensitive(),
                // Scrolled out of its list's view: to be scrolled to first.
                "in_view": in_view,
            });
            if let Some(l) = selectable {
                place["label"] = serde_json::json!(true);
                // Whether it is shown cut short, with an ellipsis: not as
                // it is.
                place["cut"] = serde_json::json!(l.layout().is_ellipsized());
            }
            // A note at the bottom covers what is under it for a while.
            let mut a = w.parent();
            while let Some(x) = a {
                if x.type_().name() == "AdwToastWidget" {
                    place["toast"] = serde_json::json!(true);
                    break;
                }
                a = x.parent();
            }
            out.push(place);
        }
    }
    let mut child = w.first_child();
    while let Some(c) = child {
        note_places_in(&c, win, at, title, out);
        child = c.next_sibling();
    }
}

/// Asks again for everything on show.
fn refresh(ui: &Rc<Ui>) {
    {
        let mut s = ui.state.borrow_mut();
        if s.refreshing {
            s.stale = true;
            return;
        }
        s.refreshing = true;
    }
    let u = ui.clone();
    let looking = glib::spawn_future_local(async move {
        loop {
            load(&u).await;
            if let Some((_, began)) = u.look.borrow_mut().as_mut() {
                *began = std::time::Instant::now();
            }
            let mut s = u.state.borrow_mut();
            if s.stale {
                s.stale = false;
            } else {
                s.refreshing = false;
                return;
            }
        }
    });
    *ui.look.borrow_mut() = Some((looking, std::time::Instant::now()));
}

/// The person left what a look asks about: one the service is late with is
/// let go of, with its connection, so that the next asks about what is shown
/// now.
fn leave_look(ui: &Rc<Ui>) {
    if !ui.state.borrow().refreshing || service::late() == 0 {
        return;
    }
    let late =
        |l: &(glib::JoinHandle<()>, std::time::Instant)| l.1.elapsed() >= service::ANSWER_WITHIN;
    if let Some((look, _)) = ui.look.borrow_mut().take_if(|l| late(l)) {
        look.abort();
        let mut s = ui.state.borrow_mut();
        s.refreshing = false;
        s.stale = false;
    }
}

/// Says while the service is late with an answer, and no longer.
fn listen_late(ui: &Rc<Ui>) {
    let (u, lates) = (ui.clone(), service::lates());
    glib::spawn_future_local(async move {
        while let Ok(now) = lates.recv().await {
            u.late.set_visible(now > 0);
            if now > 0 && u.whole.visible_child_name().as_deref() == Some("away") {
                u.away.set_text(service::NO_ANSWER_YET);
                u.away_page.set_title(SILENT);
            }
        }
    });
}

/// Where the person is: a file that comes late opens nothing in a place they
/// have left.
fn where_at(ui: &Ui) -> (Option<String>, Option<glib::GString>, String) {
    let path = ui.state.borrow().path.clone();
    (who(ui), ui.stack.visible_child_name(), path)
}

async fn load(ui: &Rc<Ui>) {
    times::now(|| "load".to_owned());
    let hello = service::asked(iface::HelloArgs::new()).await;
    let api_said = hello.as_ref().ok().map(|h| h.api);
    let fits = service::fits(api_said);
    // A service of the 2 line's interface, but before the line's first
    // version: what it says cannot be read, so nothing is asked of it.
    if let Some(h) = hello
        .as_ref()
        .ok()
        .filter(|h| fits && !service::new_enough(&h.version))
    {
        let [a, b, c] = service::FIRST;
        eprintln!(
            "cardinal2-gtk: the service is {}, before {a}.{b}.{c}",
            h.version
        );
        ui.away.set_text(service::NOT_READ);
        ui.away_page.set_title(ANOTHER_VERSION);
        ui.whole.set_visible_child_name("away");
        service::readable(false);
        return;
    }
    service::readable(fits);
    if !fits {
        // A service that answers `hello` with another interface, or does
        // not answer it at all, is not the same as nothing being there.
        let running = service::running();
        ui.away_page
            .set_title(if running { ANOTHER_VERSION } else { AWAY });
        ui.away.set_text(if running {
            service::NOT_READ
        } else {
            "Cardinal Contact is not running on this computer."
        });
        ui.whole.set_visible_child_name("away");
        return;
    }
    let Ok(status) = service::asked(iface::StatusArgs::new()).await else {
        return;
    };
    // The start of the person's identity, as the window keys what is theirs.
    let me = status.identity.map(|i| hex(&i));
    // A recovery lands on the step it has got to, as the service says,
    // before anything else, though the device may be the person's already
    // (clients.md, "Recovery, step by step").
    if steps_ui::land(ui, &status).await {
        return;
    }
    if status.identity.is_none() {
        ui.whole.set_visible_child_name("setup");
        // A code on show as the window opens again: shown and followed
        // (D315), unless the window follows one already.
        if !ui.setup.following.get() {
            let left = ui.setup.left.borrow().clone();
            if let Some((code, addrs)) =
                model::pairing_on_show(status.pairing.as_ref(), left.as_deref())
            {
                // A new code asked for from here keeps the name it has.
                if ui.setup.device.text().is_empty() {
                    ui.setup.device.set_text(&status.name);
                }
                show_code_page(ui, &code, &addrs);
                let u = ui.clone();
                glib::spawn_future_local(async move { follow_pairing(&u).await });
            }
        }
        return;
    }
    ui.sync.set_text(&model::sync_line(
        status.progress.files_pending,
        status.pending_changes,
    ));
    let folder = model::folder_name(status.mounted.as_deref());
    let not_saved = model::not_saved_line(status.not_saved, status.not_saved_undone, &folder);
    ui.not_saved.set_text(not_saved.as_deref().unwrap_or(""));
    ui.not_saved.set_visible(not_saved.is_some());
    let recovered = model::recovered_files_line(status.recovered_files.unwrap_or(0), &folder);
    ui.recovered_files
        .set_text(recovered.as_deref().unwrap_or(""));
    ui.recovered_files.set_visible(recovered.is_some());
    draw_trust(ui, &status);
    storing_ui::note_status(ui, &status);
    draw_after_loss(ui, &status).await;
    look_for_new_devices(ui, &status).await;
    let view = ui.state.borrow().view.clone();
    draw_network(ui, &status, &view);
    // After a loss, what the lost devices did that stands (a service that
    // does not list it shows nothing).
    let kept = match service::asked(iface::RecoverArgs::new()).await {
        Ok(r) => {
            let kept = (model::kept_changes(&r), model::kept_members(&r));
            ui.state.borrow_mut().words_unreadable = r.words_unreadable;
            Some(kept)
        }
        Err(_) => None,
    };
    let shown = ui.whole.visible_child_name();
    if matches!(shown.as_deref(), Some("away" | "setup")) {
        ui.whole.set_visible_child_name("main");
        show_current(ui, &view);
    }
    // A copy on another of the person's devices (a service before 0.1.18 has none).
    if let Ok(c) = service::asked(iface::ClipArgs::new()).await {
        ui.notices.borrow_mut().clip(&c);
    }
    own_picture_ui::load(ui).await;
    // Both, or what was drawn stays: a service that goes between the two
    // would otherwise take every group off the list, and close the one open.
    let people = service::asked(iface::ConversationsArgs::new()).await;
    let groups = service::asked(iface::GroupsArgs::new()).await;
    if let (Ok(v), Ok(groups)) = (people, groups) {
        let mut list: Vec<Conversation> = v.conversations.iter().map(Into::into).collect();
        // `contacts` says what `conversations` does not: what the person
        // introduces each as, and whose names match theirs (D141, D143).
        // Which of those the service cannot trust are contested, and which
        // can no longer be trusted, both say (D276).
        if !list.is_empty() {
            if let Ok(all) = service::asked(iface::ContactsArgs::new()).await {
                for c in &mut list {
                    if let Some(x) = all
                        .contacts
                        .iter()
                        .find(|x| c.chat == ChatId::Person(x.identity))
                    {
                        c.contested |= x.contested == Some(true);
                        c.is_frozen |= x.frozen == Some(true);
                        c.met_device_removed = x.met_device_removed == Some(true);
                        c.public_name = x.public_name.clone();
                        c.own_picture = x.own_picture;
                        c.their_picture = x.their_picture == Some(true);
                        c.same_name = x.same_name.clone().unwrap_or_default();
                        c.suite = x.suite;
                        c.move_to = x.move_to;
                    }
                }
            }
        }
        let mut theirs: Vec<Conversation> = groups.groups.iter().map(Into::into).collect();
        let mut offers: Vec<model::Offer> = groups.offers.iter().map(Into::into).collect();
        name_call_groups(ui, &mut theirs, &mut offers).await;
        list.extend(theirs);
        // Groups and people together, the most recent first.
        model::newest_first(&mut list, notices::now_ms());
        // An offered group made for a call is listed with calls.
        let (call_offers, offers): (Vec<model::Offer>, Vec<model::Offer>) =
            offers.into_iter().partition(|o| o.for_call);
        let intro_reply = service::asked(iface::IntroductionsArgs::new()).await.ok();
        // Members asking this person to introduce them (D244, D256).
        let requests = intro_reply
            .as_ref()
            .and_then(|r| r.requests.clone())
            .unwrap_or_default();
        let intros = intro_reply.map(|r| r.introductions).unwrap_or_default();
        // Programs' spaces offered to the person, and what a yes would show
        // of their always-on device (D166, D182).
        let app_offers = service::asked(iface::AppOffersArgs::new())
            .await
            .map(|r| r.offers)
            .unwrap_or_default();
        let what = if app_offers.is_empty() {
            Vec::new()
        } else {
            always_on_addresses().await
        };
        // Invitations to be a contact from a shared space (D324), the
        // person's own and those for them; a service that does not answer
        // has none.
        let invitations = service::asked(iface::SpaceInvitationsArgs::new())
            .await
            .map(|r| r.invitations)
            .unwrap_or_default();
        let list_changed = ui.state.borrow().space_invitations != invitations;
        ui.state.borrow_mut().space_invitations = invitations;
        if list_changed {
            draw_invitations_open(ui);
        }
        accept_newer_invitations(ui);
        // The spaces taken for programs whose owner asks the person to
        // take one on (round 1220c).
        let take_on: Vec<iface::AppTaken> = service::asked(iface::AppTakenArgs::new())
            .await
            .map(|r| r.taken)
            .unwrap_or_default()
            .into_iter()
            .filter(|t| programs::take_on_says(t).is_some())
            .collect();
        // What programs ask, waiting for the person.
        let questions = service::asked(iface::AppQuestionsArgs::new())
            .await
            .map(|r| r.questions)
            .unwrap_or_default();
        // A service that cannot host anyone says nothing of it.
        let hosting = service::asked(iface::HostingArgs::new())
            .await
            .ok()
            .map(|v| model::HostingList::from(&v));
        // Nor one that cannot store for anyone.
        let storing = service::asked(iface::StoringArgs::new()).await.ok();
        if let (Some(h), Some(me)) = (&hosting, me.as_deref()) {
            fold_host_cards(ui, me, h, storing.as_ref(), &list);
        }
        {
            let mut s = ui.state.borrow_mut();
            s.hosting = hosting;
            s.storing = storing;
        }
        let rejoin: Vec<model::Rejoin> = groups
            .rejoin
            .as_ref()
            .map_or_else(Vec::new, |r| r.iter().map(Into::into).collect());
        look_locked_out(ui).await;
        // A recovery of this person's under way, or a change of their
        // guardians another device of theirs made, on every device of
        // theirs (D292, D305); a service that answers nothing of guardians
        // shows none. Only an admin device may object (identity.md).
        let may_object = status
            .devices
            .iter()
            .find(|d| d.this)
            .is_none_or(|d| d.power != "device");
        let alerts = service::asked(iface::GuardiansArgs::new())
            .await
            .map(|g| model::recovery_alerts(&g, glib::real_time() as u64 / 1000, may_object))
            .unwrap_or_default();
        draw_waiting(ui, &list, offers, intros, alerts);
        draw_invited(ui);
        draw_take_on_apps(ui, &take_on);
        draw_app_questions(ui, &list, questions);
        draw_requests(ui, &requests);
        draw_app_offers(ui, &app_offers, &what);
        draw_calls(ui, &list, &call_offers);
        let drawing = times::start();
        draw_people(ui, list.clone());
        drawing.done(|| "draw-people".to_owned());
        draw_left_groups(ui, rejoin);
        if let Some(me) = me.as_deref() {
            let open = focused(ui);
            notices::look(&ui.notices, me, &list, open.as_deref()).await;
        }
    }
    // Once the groups are known: whom to take out of which is among it.
    if let Some(kept) = kept {
        draw_kept(ui, kept);
    }
    if let Ok(mut v) = service::asked(iface::CallArgs::new()).await {
        // A group made for a call is shown by its people, here as anywhere.
        let group = v.call.as_ref().and_then(|c| c.group);
        if let Some(g) = &group {
            let shown = ui.state.borrow().call_names.get(g).cloned();
            if let (Some(n), Some(call)) = (shown, v.call.as_mut()) {
                call.name = n;
            }
            call_group_members(ui, g).await;
        } else {
            ui.state.borrow_mut().call_group = None;
        }
        draw_call(ui, v.call.as_ref(), &view);
        // On a metered link a group call asks for small pictures at most.
        let video = ui
            .calling
            .sound
            .borrow()
            .as_ref()
            .and_then(|s| s.video.clone());
        if let Some(video) = video {
            video.metered.store(
                status.conditions.metered,
                std::sync::atomic::Ordering::Relaxed,
            );
        }
        // A call this person made that met someone busy says so; any other
        // ending is plain to see.
        let ended = v.ended.as_ref().map(|e| e.id);
        let before = ui.state.borrow_mut().ended.replace(ended);
        if let (true, Some(e)) = (before.is_some_and(|b| b != ended), &v.ended) {
            if e.how == "busy" {
                say(ui, &format!("{} is on another call.", e.name), None);
            }
        }
        let open = focused(ui);
        ui.notices
            .borrow_mut()
            .call(v.call.as_ref(), v.ended.as_ref(), open.as_deref());
    }
    match view {
        View::Nobody => {}
        View::Chat(id) => load_chat(ui, &id).await,
        View::Files => load_files(ui, &status).await,
        View::Devices => draw_devices(ui, &status),
        View::Add => {}
        View::Settings => {}
    }
    if ui.state.borrow().prefs_open {
        {
            let me = service::asked(iface::MeArgs::new()).await.map(|m| m.name);
            let name = me.as_deref().unwrap_or_default();
            ui.devices.you.set_subtitle(name);
            ui.devices.you.set_widget_name(name);
            own_picture_ui::draw(ui, name);
            draw_guardians(ui);
            let markers = service::asked(iface::ReadMarkersArgs::new()).await.ok();
            // Asked of the radio, so that why it cannot be used is said
            // before it is turned on; a service without it, as status says.
            let bluetooth = match service::asked(iface::BluetoothArgs::new()).await {
                Ok(b) => model::Bluetooth::from(&b),
                Err(_) => model::Bluetooth::from(&status.bluetooth),
            };
            draw_settings(ui, &status, markers.as_ref(), Some(&bluetooth));
            let boot = service::asked(iface::StartsAtBootArgs::new()).await.ok();
            draw_starts_at_boot(ui, boot.as_ref());
            ui.state.borrow_mut().space_kinds = status
                .spaces
                .iter()
                .map(|s| (s.id, s.kind.to_string()))
                .collect();
            let usage = service::asked(iface::SpaceUsageArgs::new()).await.ok();
            draw_storage(ui, usage.as_ref());
            storing_ui::draw_page(ui).await;
            draw_hosting_list(ui);
            let approvals = service::asked(iface::ApprovalsArgs::new()).await.ok();
            // Only a service that asks once for a program (D366) says what
            // it was refused, even where that is nothing.
            let refused = approvals.as_ref().and_then(|a| a.refused.clone());
            let approvals = approvals.map(|a| a.approvals);
            let taken = service::asked(iface::AppTakenArgs::new()).await.ok();
            let taken = taken.map(|t| t.taken);
            // Leave… stands over what a program started or was given here,
            // where the person is in it still, and once: what they joined
            // has its own.
            let mut mine: Vec<Mine> = Vec::new();
            for space in approvals.iter().flatten().filter_map(|a| a.space) {
                let joined = |t: &iface::AppTaken| t.space == space && t.left != Some(true);
                if !mine.iter().any(|m| m.space == space) && !taken.iter().flatten().any(joined) {
                    if let Ok(r) = service::asked(app_members(&space)).await {
                        mine.push(Mine {
                            space,
                            name: r.name,
                            standing: Standing::of(&r.leaving),
                        });
                    }
                }
            }
            // By program, with a service that asks once for each.
            let once = refused.is_some();
            let listed = approvals.as_deref().unwrap_or_default();
            let shown = programs::programs_shown(listed, refused.as_deref().unwrap_or_default());
            let mut yours: Vec<Mine> = Vec::new();
            if once {
                let spaces = shown.iter().flat_map(|p| &p.apps).flat_map(|a| &a.spaces);
                for s in spaces {
                    let joined = |t: &iface::AppTaken| t.space == s.space && t.left != Some(true);
                    if !yours.iter().any(|m| m.space == s.space)
                        && !taken.iter().flatten().any(joined)
                    {
                        yours.push(Mine {
                            space: s.space,
                            name: s.name.clone(),
                            standing: standing(&s.space).await,
                        });
                    }
                }
            }
            let any = !shown.is_empty();
            draw_programs(ui, shown);
            // Each has one Leave….
            mine.retain(|m| !yours.iter().any(|y| y.space == m.space));
            draw_yours(ui, yours);
            let ids: Vec<[u8; 32]> = mine.iter().map(|m| m.space).collect();
            let older = approvals.map(|a| programs::one_at_a_time(&a, &ids));
            // "You have not allowed any" is not said over those from before.
            let none = older.as_ref().is_none_or(|o| o.is_empty());
            ui.settings.programs.set_visible(once && (any || none));
            draw_approvals(ui, older, mine, once);
            let mut standings = Vec::new();
            for t in taken.iter().flatten().filter(|t| t.left != Some(true)) {
                standings.push(standing(&t.space).await);
            }
            draw_taken(ui, taken, standings);
            deleted_ui::draw(ui, status.reviews_waiting.unwrap_or(0)).await;
            load_app_members(ui).await;
        }
    }
}

/// From `status`, for the cards above the chats: that what the person
/// writes and offers waits while their own identity is contested or
/// frozen, in the service's words (D146); each space they own with
/// someone in it who can no longer be trusted, but for a group, which says
/// so itself with Take them out; and the spaces this device cannot read
/// what is new in.
fn draw_trust(ui: &Rc<Ui>, status: &iface::StatusReply) {
    let groups: Vec<[u8; 32]> = ui
        .state
        .borrow()
        .conversations
        .iter()
        .filter(|c| !c.frozen.is_empty())
        .filter_map(|c| c.group)
        .collect();
    let mut lines: Vec<String> = model::writes_wait_line(status.writes_wait.as_deref())
        .into_iter()
        .collect();
    for sp in &status.spaces {
        let a_group = groups.iter().any(|g| g.starts_with(&sp.id));
        let who = sp.succeed_without.as_deref().unwrap_or_default();
        let name = sp.name.as_deref().unwrap_or("a space");
        if let Some(line) = model::succeed_without_line(name, who).filter(|_| !a_group) {
            lines.push(line);
        }
    }
    let mut s = ui.state.borrow_mut();
    s.trust_lines = lines;
    s.locked_notices = status.locked_out_notices;
    s.locked_you = status
        .spaces
        .iter()
        .filter(|s| s.locked_out.is_some())
        .cloned()
        .collect();
}

/// How long the members who say they cannot read a space are not asked
/// again, where nothing here says it changed.
const LOCKED_OUT_AGAIN: std::time::Duration = std::time::Duration::from_secs(20);

/// Asks who says they cannot read a space (`locked-out`), at most every
/// [`LOCKED_OUT_AGAIN`], and at once after the person answered one or this
/// device found itself unable to read one; never where `status` says no
/// member's notice is listed and this device can read every space (D276).
async fn look_locked_out(ui: &Rc<Ui>) {
    let none = {
        let s = ui.state.borrow();
        model::no_locked_out(s.locked_notices, s.locked_you.len())
    };
    if none {
        let mut s = ui.state.borrow_mut();
        s.locked = None;
        s.locked_asked = None;
        return;
    }
    let due = {
        let s = ui.state.borrow();
        let mut mine: Vec<&[u8]> = s.locked_you.iter().map(|x| &x.id[..]).collect();
        let mut was: Vec<&[u8]> = s
            .locked
            .iter()
            .flat_map(|l| l.you.iter().map(|y| &y.space[..8]))
            .collect();
        mine.sort();
        was.sort();
        mine != was
            || s.locked_asked
                .is_none_or(|t| t.elapsed() >= LOCKED_OUT_AGAIN)
    };
    if !due {
        return;
    }
    let asked = service::asked(iface::LockedOutArgs::new()).await.ok();
    let mut s = ui.state.borrow_mut();
    s.locked_asked = Some(std::time::Instant::now());
    s.locked = asked;
}

/// "Is this your network?", above the page, where the service says to
/// ask; not on the settings page, which asks it too.
fn draw_network(ui: &Rc<Ui>, status: &iface::StatusReply, view: &View) {
    let n = model::Network::from(&status.network);
    // Dismissed, it never comes back for that network.
    let key = n.router.clone().or_else(|| n.name.clone());
    let dismissed = key
        .as_deref()
        .is_some_and(|k| network_dismissed_at(k).exists());
    ui.state.borrow_mut().network = key;
    ui.network_bar
        .set_visible(n.ask && !dismissed && *view != View::Settings);
}

/// Where this window notes that the person closed "Is this your
/// network?" for a network.
fn network_dismissed_at(network: &str) -> std::path::PathBuf {
    let name: String = network
        .chars()
        .filter(char::is_ascii_alphanumeric)
        .collect();
    glib::user_data_dir()
        .join(crate::DIR)
        .join(format!("network-not-now-{name}"))
}

/// What lost devices did in the person's groups that stands, above the
/// page: each change with what undo does and, where it can, Undo; each
/// person they added, with Take them out where that is this person's to do;
/// and OK, which says the person saw those shown (`recover-kept-seen`).
/// Drawn again only when the list changes.
fn draw_kept(ui: &Rc<Ui>, kept: Kept) {
    if *ui.kept_shown.borrow() == kept {
        return;
    }
    *ui.kept_shown.borrow_mut() = kept.clone();
    let (changes, members) = &kept;
    let bar = &ui.kept_bar;
    clear(bar);
    let none = changes.is_empty() && members.is_empty();
    bar.set_visible(!none);
    if none {
        return;
    }
    let heading = label(model::KEPT_HEADING, &["heading"]);
    heading.set_selectable(true);
    bar.append(&heading);
    let list = column(6);
    for k in changes {
        let says = model::kept_change_line(k);
        let undo = match &k.undone {
            Some(_) => "Undone.".to_owned(),
            None => k.undo.clone(),
        };
        let button = model::kept_undoable(k).then_some("Undo");
        let (line, b) = kept_line(&says, Some(&undo), button);
        if let Some(b) = b {
            let (u, to) = (ui.clone(), k.to);
            b.connect_clicked(move |b| {
                b.set_sensitive(false);
                let u = u.clone();
                glib::spawn_future_local(async move {
                    match service::asked(recover_undo(&to)).await {
                        Ok(r) => {
                            let members = u.kept_shown.borrow().1.clone();
                            draw_kept(&u, (r.kept_changes, members));
                        }
                        Err(e) => say(&u, &e, None),
                    }
                    refresh(&u);
                });
            });
        }
        list.append(&line);
    }
    for k in members {
        // Taken out here where it is a group; an application's space is
        // its application's to change.
        let group = {
            let s = ui.state.borrow();
            s.conversations.iter().any(|c| c.group == Some(k.space))
        };
        let button = (k.mine && group).then_some(model::TAKE_THEM_OUT);
        let (line, b) = kept_line(&model::kept_member_line(k, group), None, button);
        if let Some(b) = b {
            let (u, k) = (ui.clone(), k.clone());
            b.connect_clicked(move |_| {
                let Some(id) = k.who.first_chunk::<8>() else {
                    return;
                };
                take_out_of_group(&u, &k.space, &k.name, (&k.member, id));
            });
        }
        list.append(&line);
    }
    // Many of them scroll, and leave the page its room; a few are shown
    // whole, however their lines wrap.
    if changes.len() + members.len() > KEPT_WHOLE {
        let scroll = gtk::ScrolledWindow::builder()
            .hscrollbar_policy(gtk::PolicyType::Never)
            .height_request(KEPT_TALL)
            .child(&list)
            .build();
        bar.append(&scroll);
    } else {
        bar.append(&list);
    }
    let seen = gtk::Button::with_label(model::KEPT_SEEN);
    seen.set_halign(gtk::Align::End);
    let u = ui.clone();
    // exactly those shown: one listed after the bar was drawn stays
    let req = kept_seen(
        &changes.iter().map(|k| k.to).collect::<Vec<_>>(),
        &members
            .iter()
            .map(model::kept_member_seen)
            .collect::<Vec<_>>(),
    );
    seen.connect_clicked(move |b| {
        b.set_sensitive(false);
        let (u, b, req) = (u.clone(), b.clone(), req.clone());
        glib::spawn_future_local(async move {
            match service::asked(req).await {
                Ok(r) => draw_kept(&u, (r.kept_changes, r.kept_members.unwrap_or_default())),
                Err(e) => {
                    say(&u, &e, None);
                    b.set_sensitive(true);
                }
            }
        });
    });
    bar.append(&seen);
}

/// How many things lost devices did are listed whole, and how tall the list
/// is where there are more, which scroll.
const KEPT_WHOLE: usize = 3;
const KEPT_TALL: i32 = 180;

/// One line of [`draw_kept`]: what was done, what is said under it, and
/// its button, if it has one.
fn kept_line(
    says: &str,
    under: Option<&str>,
    button: Option<&str>,
) -> (gtk::Box, Option<gtk::Button>) {
    let line = row(12);
    let words = column(2);
    words.set_hexpand(true);
    words.set_valign(gtk::Align::Center);
    let said = label(says, &[]);
    said.set_selectable(true);
    said.set_focusable(false);
    words.append(&said);
    if let Some(under) = under {
        let l = label(under, &["dim-label", "small"]);
        l.set_selectable(true);
        l.set_focusable(false);
        words.append(&l);
    }
    line.append(&words);
    let b = button.map(|b| {
        let b2 = gtk::Button::with_label(b);
        b2.set_valign(gtk::Align::Center);
        b2.update_property(&[Property::Label(&format!("{b}: {says}"))]);
        line.append(&b2);
        b2
    });
    (line, b)
}

/// Network settings, as the service says them, and whether others see what
/// this person has read, where the service can say (`read-markers`).
fn draw_settings(
    ui: &Rc<Ui>,
    status: &iface::StatusReply,
    markers: Option<&iface::ReadMarkersReply>,
    bluetooth: Option<&model::Bluetooth>,
) {
    let p = &ui.settings;
    let n = model::Network::from(&status.network);
    let r = model::Routers::from(&status.router);
    p.network.set_text(&n.line());
    let router = n.router.as_deref().map(|r| format!("Its router: {r}")); // technical: Network
    p.router.set_text(router.as_deref().unwrap_or(""));
    p.router.set_visible(router.is_some());
    p.mine_row.set_visible(n.known);
    ui.state.borrow_mut().drawing = true;
    show_on(&p.mine, n.mine);
    show_on(&p.everywhere, r.everywhere);
    show_on(&p.this_device, r.this_device);
    let on = markers.map(|m| m.on);
    p.read_markers_row.set_visible(on.is_some());
    show_on(&p.read_markers, on.unwrap_or(true));
    let b = bluetooth.cloned().unwrap_or_default();
    p.bluetooth.set_visible(!b.mode.is_empty());
    show_on(&p.nearby, b.nearby());
    p.nearby.set_sensitive(!b.too_old);
    show_on(&p.closed_too, b.closed_too());
    p.closed_too_row.set_visible(b.nearby());
    let said = b.line();
    p.bluetooth_said.set_text(said.as_deref().unwrap_or(""));
    p.bluetooth_said.set_visible(said.is_some());
    ui.state.borrow_mut().drawing = false;
}

/// What this device holds of each space, with Empty now for each and for
/// all, and how long history is kept (`space-usage`); hidden where the
/// service does not say.
fn draw_storage(ui: &Rc<Ui>, usage: Option<&iface::SpaceUsageReply>) {
    let p = &ui.settings;
    p.storage.set_visible(usage.is_some());
    let Some(usage) = usage else { return };
    let all = model::usage(usage);
    p.storage_total.set_text(&model::usage_total(&all).line());
    clear(&p.storage_spaces);
    if let Some(first) = all.first() {
        p.retention.set_text(&model::retention_line(first));
        // the service's days where it counts them; otherwise this window's
        // suggestion stays
        if let Some(n) = first.history_days {
            p.keep_days.set_value(n as f64);
        }
    }
    let kinds = ui.state.borrow().space_kinds.clone();
    for u in &all {
        let line = row(12);
        line.add_css_class("rule");
        let says = column(2);
        says.set_hexpand(true);
        let kind = kinds.iter().find(|(id, _)| u.space.starts_with(id));
        let kind = model::usage_kind(u, kind.map(|(_, k)| k.as_str()));
        let name = model::storage_name(u, kind);
        says.append(&one_line(&name, &[]));
        let journal = kind == Some("journal");
        if journal {
            says.append(&label(model::JOURNAL_WHY, &["dim-label", "small"]));
        }
        let used = label(&u.line(), &["dim-label", "small"]);
        used.set_selectable(true);
        says.append(&used);
        line.append(&says);
        // Started afresh on the person's word (`journal-replace`, D249).
        if journal {
            let b = gtk::Button::with_label(model::JOURNAL_AFRESH);
            b.add_css_class("flat");
            b.set_valign(gtk::Align::Center);
            b.set_tooltip_text(Some(model::JOURNAL_AFRESH_WHY));
            b.update_property(&[Property::Label(model::JOURNAL_AFRESH_WHY)]);
            let ui = ui.clone();
            b.connect_clicked(move |b| {
                b.set_sensitive(false);
                let ui = ui.clone();
                glib::spawn_future_local(async move {
                    let said = match service::asked(iface::JournalReplaceArgs::new()).await {
                        Ok(_) => model::JOURNAL_AFRESH_DONE.to_owned(),
                        Err(e) => e,
                    };
                    ui.settings.storage_said.set_text(&said);
                    ui.settings.storage_said.set_visible(true);
                    refresh(&ui);
                });
            });
            line.append(&b);
        }
        if u.history_bytes > 0 {
            let b = gtk::Button::with_label("Empty now");
            b.add_css_class("flat");
            b.set_valign(gtk::Align::Center);
            b.update_property(&[Property::Label(&format!(
                "Empty {name}'s history now on this device"
            ))]);
            let (ui, space) = (ui.clone(), u.space);
            b.connect_clicked(move |b| {
                b.set_sensitive(false);
                empty_history(&ui, Some(space));
            });
            line.append(&b);
        }
        p.storage_spaces.append(&line);
    }
}

/// Whether this device starts before anyone signs in, and how its secrets
/// are kept, from `starts-at-boot` (D147); hidden where the service does
/// not answer it.
fn draw_starts_at_boot(ui: &Rc<Ui>, boot: Option<&iface::StartsAtBootReply>) {
    let p = &ui.settings;
    p.boot_row.set_visible(boot.is_some());
    let Some(boot) = boot else {
        p.boot_said.set_visible(false);
        return;
    };
    ui.state.borrow_mut().drawing = true;
    show_on(&p.boot, boot.on);
    ui.state.borrow_mut().drawing = false;
    let said = model::secrets_line(boot.secrets.as_ref());
    p.boot_said
        .set_text(said.as_ref().map_or("", |s| s.0.as_str()));
    p.boot_said.set_visible(said.is_some());
}

/// "Empty now", for one space or (`None`) all, on this device alone.
fn empty_history(ui: &Rc<Ui>, space: Option<[u8; 32]>) {
    let ui = ui.clone();
    glib::spawn_future_local(async move {
        let p = &ui.settings;
        let said = match service::asked(history_empty(space.as_ref())).await {
            Ok(v) => model::emptied_line(&v),
            Err(e) => e,
        };
        p.storage_said.set_text(&said);
        p.storage_said.set_visible(true);
        let usage = service::asked(iface::SpaceUsageArgs::new()).await.ok();
        draw_storage(&ui, usage.as_ref());
    });
}

/// The person's answer to "Is this your network?", for every device of
/// theirs.
fn answer_network(ui: &Rc<Ui>, mine: bool) {
    if ui.state.borrow().drawing {
        return;
    }
    let ui = ui.clone();
    glib::spawn_future_local(async move {
        ui.network_bar.set_visible(false);
        if let Err(e) = service::asked(network_mine(mine)).await {
            say(&ui, &e, None);
        }
        refresh(&ui);
    });
}

/// One of the switches of settings: routers, on every device or this one
/// (`router`), read markers (`read-markers`), or Bluetooth (`bluetooth`).
fn set_switch<A: iface::typed::Ask + 'static>(ui: &Rc<Ui>, req: A)
where
    A::Reply: 'static,
{
    if ui.state.borrow().drawing {
        return;
    }
    let ui = ui.clone();
    glib::spawn_future_local(async move {
        if let Err(e) = service::asked(req).await {
            say(&ui, &e, None);
        }
        refresh(&ui);
    });
}

/// Shows the call under way, or takes the page away when there is none.
fn draw_call(ui: &Rc<Ui>, call: Option<&iface::Call>, view: &View) {
    let c = &ui.calling;
    let Some(call) = call else {
        ui.call_bar.set_visible(false);
        ui.state.borrow_mut().call_aside = false;
        c.with.borrow_mut().take();
        c.sound.borrow_mut().take();
        c.mute.set_active(false);
        c.camera.set_active(false);
        c.camera.set_visible(false);
        c.theirs.set_paintable(None::<&gtk::gdk::Paintable>);
        c.stage.set_visible(false);
        c.stage_face.set_visible(true);
        c.mine_view.set_visible(false);
        c.mine.set_paintable(None::<&gtk::gdk::Paintable>);
        c.reticle_at.set(None);
        c.whole.set(false);
        c.theirs.set_content_fit(gtk::ContentFit::Cover);
        for (_, t) in c.tiles.borrow_mut().drain() {
            c.faces.remove(&t.root);
        }
        c.voices.borrow_mut().clear();
        c.theirs.set_can_target(true);
        c.faces.set_visible(false);
        c.call_id.borrow_mut().take();
        c.shows.set(false);
        c.cameras.borrow_mut().take();
        c.hid.set(false);
        c.ask_line.set_visible(false);
        c.hide.set_visible(false);
        c.joins.set(false);
        c.group_lines.set_visible(false);
        c.reach_answers.set_visible(false);
        c.add_offered.set((false, false));
        c.in_group.set(false);
        c.add.set_visible(false);
        c.people_pop.popdown();
        place_controls(c, false, false);
        fill_with_video(c, false);
        c.picture.set_visible(true);
        c.trouble.set_text("");
        if ui.stack.visible_child_name().as_deref() == Some("call") {
            show_current(ui, view);
        }
        return;
    };
    let name = call.name.as_str();
    // Their colour, as in Chats: a group's by the group (design language §7).
    let face_id = match call.group {
        Some(g) => hex(&g),
        None => hex(&call.who),
    };
    let in_group = call.group.is_some();
    // A group's ring is headed by who is calling, where the service says,
    // with their picture; otherwise by the group (one layout everywhere).
    let ringing_group = in_group && call.state == "ringing";
    let caller = model::ring_caller(call).filter(|_| ringing_group);
    let (title, face_id, picture, group_face) = match (&caller, &call.caller) {
        (Some(who), Some(by)) => (who.as_str(), hex(&by.id), by.picture.as_deref(), false),
        _ => (name, face_id, call.picture.as_deref(), in_group),
    };
    for slot in [&c.picture, &c.stage_face] {
        clear(slot);
        slot.append(&face_of(
            &face_id,
            &initial_of(title),
            picture,
            112,
            group_face,
        ));
    }
    c.name.set_text(title);
    c.row_name.set_text(title);
    // Its own lines say it is a group call: "Is calling you" is not said too.
    c.standing.set_visible(!ringing_group && !c.compact.get());
    let state = &*call.state;
    let seconds = call.seconds.unwrap_or(0);
    // Each call asks again before showing anyone's video, a video call
    // started here too: its camera comes on, but what the other sends is
    // taken only on Show video, since answering again unasked would end a
    // call with older software.
    let id = Some(call.id);
    if *c.call_id.borrow() != id {
        *c.call_id.borrow_mut() = id;
        // A ring is theirs: what was clicked here is for a call of one's own.
        if state == "ringing" {
            c.camera_first.set(false);
        }
        c.shows.set(false);
        c.hid.set(false);
    }
    // A ring between two that can do video always offers it, so that either
    // side can turn a camera on later; it is not asked for, so the line is
    // the same as any ring's.
    let mut line = model::call_line(state, seconds);
    if let (Some(people), "live") = (call.people, state) {
        line = format!("{line} · {people} on the call");
    }
    c.standing.set_text(&line);
    c.row_line.set_text(&line);
    let group = call.group.is_some();
    // Who each face is; the service says again when someone new is heard.
    let mut voices = model::call_voices(call);
    for v in voices.values_mut().filter(|v| v.you) {
        v.picture = picture_here(ui, true, None);
    }
    *c.voices.borrow_mut() = voices;
    set_call_words(
        &c.end,
        "call-stop-symbolic",
        match (state, group) {
            ("ringing", _) => "Decline",
            (_, true) => "Leave call",
            _ => "End call",
        },
    );
    c.mute.set_visible(state == "live");
    // In a group: who is calling and who looks after it, and Who is in it;
    // between two, Add people. Answer is shown there too.
    draw_group_call(ui, call, state);
    // Whose folder its files are: the person's, or the group's.
    *c.with.borrow_mut() = Some(match call.group {
        Some(g) => ChatId::Group(g),
        None => ChatId::Person(call.who),
    });
    // Its room is kept while it cannot be used, so that the buttons above
    // do not move when the call goes live.
    let shared = state == "live" && c.with.borrow().is_some();
    c.shared.set_opacity(if shared { 1.0 } else { 0.0 });
    c.shared.set_sensitive(shared);
    c.shared.set_can_target(shared);
    let aside = ui.state.borrow().call_aside;
    ui.call_bar_says
        .set_text(&format!("On a call with {name} · {line}"));
    ui.call_bar.set_visible(aside);
    if aside {
        if ui.stack.visible_child_name().as_deref() == Some("call") {
            show_current(ui, view);
        }
    } else {
        ui.stack.set_visible_child_name("call");
    }
    if state == "live" {
        if c.sound.borrow().is_none() {
            let video_format = crate::call::draft_format_bytes(crate::call::VIDEO_FORMAT);
            // Between two, video is there to take whenever the ring offered
            // it, though the answer took voice alone; in a group, every
            // window that can show it does (`basics/video.md#groups`).
            let video = video_here()
                && (group
                    || call
                        .offered
                        .as_ref()
                        .is_some_and(|t| t.iter().any(|f| f[..] == video_format[..])));
            let sound = CallAudio::start(group, video);
            // Their video is shown only once the person says so; the
            // camera is off unless they started a video call.
            let camera = c.camera_first.take();
            if let Some(v) = &sound.video {
                v.show
                    .store(c.shows.get(), std::sync::atomic::Ordering::Relaxed);
            }
            *c.sound.borrow_mut() = Some(sound);
            c.camera.set_active(camera);
            // In a group the faces take clicks, each its own.
            c.theirs.set_can_target(!group);
            c.faces.set_visible(group);
            if video {
                c.stage.set_visible(true);
                c.picture.set_visible(false);
                fill_with_video(c, true);
                // The row goes over the picture once one shows (`show_video`).
                show_video(ui);
            }
        }
        let video = c.sound.borrow().as_ref().and_then(|s| s.video.clone());
        // Between two, this person's camera is sent only while the other
        // side takes video.
        if let Some(v) = video.as_ref().filter(|v| !v.group) {
            v.they_take.store(
                model::they_take_video(call),
                std::sync::atomic::Ordering::Relaxed,
            );
        }
        // Whose cameras are on (`basics/video.md#cameras`): with this
        // person's own on, the others' video shows without asking; a camera
        // that goes off takes its picture with it.
        let cameras = model::call_cameras(call, name);
        let own = video
            .as_ref()
            .is_some_and(|v| v.camera.load(std::sync::atomic::Ordering::Relaxed));
        *c.cameras.borrow_mut() = cameras.clone();
        if video.is_some()
            && !c.shows.get()
            && model::shows_unasked(own, c.hid.get(), cameras.as_deref())
        {
            shown_or_hidden(ui, true);
        }
        let has_video = video.is_some();
        c.camera.set_visible(has_video);
        c.hide.set_visible(has_video && c.shows.get());
        let trouble = c.sound.borrow().as_ref().and_then(CallAudio::trouble);
        c.trouble.set_text(trouble.unwrap_or_default());
        // The clock on the page has no news to wake it.
        let ui = ui.clone();
        glib::timeout_add_seconds_local_once(1, move || refresh(&ui));
    }
}

/// The call page fills the room while it shows video, and is centred
/// otherwise.
fn fill_with_video(c: &CallPage, video: bool) {
    let (align, margin) = if video {
        (gtk::Align::Fill, 16)
    } else {
        (gtk::Align::Center, 0)
    };
    c.page.set_valign(align);
    c.page.set_halign(align);
    margins(&c.page, margin, margin);
    c.page.set_margin_bottom(if video { 12 } else { 0 });
}

/// The self-view's size for a picture of this shape, in a view of their
/// picture `vw` by `vh`: small beside theirs, at most a third of it each way.
fn self_view_size(w: i32, h: i32, vw: i32, vh: i32) -> (i32, i32) {
    let aspect = f64::from(w.max(1)) / f64::from(h.max(1));
    let most_w = (f64::from(vw) / 3.0).clamp(48.0, 224.0);
    let most_h = (f64::from(vh) / 3.0).clamp(48.0, 150.0);
    let (w, h) = if most_h * aspect > most_w {
        (most_w, most_w / aspect)
    } else {
        (most_h * aspect, most_h)
    };
    (w.round() as i32, h.round() as i32)
}

/// Where a picture `w` by `h` is drawn whole in a room `vw` by `vh`: as large
/// as fits, centred, with bars of the window's colour beside it.
fn contained(w: i32, h: i32, vw: i32, vh: i32) -> (i32, i32, i32, i32) {
    let s = (f64::from(vw) / f64::from(w.max(1))).min(f64::from(vh) / f64::from(h.max(1)));
    let (dw, dh) = (
        (f64::from(w) * s).round() as i32,
        (f64::from(h) * s).round() as i32,
    );
    ((vw - dw) / 2, (vh - dh) / 2, dw, dh)
}

/// The self-view, `size`, on the lower right corner of the picture drawn at
/// `at` (left, top, width, height in the room), a little in from its edges.
fn place_self_view(
    c: &CallPage,
    at: (i32, i32, i32, i32),
    size: (i32, i32),
    row_band: Option<(i32, i32, i32, i32)>,
) {
    const IN: i32 = 14;
    let (x, y, w, h) = at;
    let left = (x + w - size.0 - IN).max(0);
    let mut top = (y + h - size.1 - IN).max(0);
    // Above the compact row, where the two would meet.
    if let Some(r) = row_band {
        if let Some(t) = lifted_above(r, (left, top, size.0, size.1)) {
            top = t.max(0);
        }
    }
    if c.mine_view.margin_start() != left {
        c.mine_view.set_margin_start(left);
    }
    if c.mine_view.margin_top() != top {
        c.mine_view.set_margin_top(top);
    }
}

/// How many faces this window shows at once: a desktop's six, or for tests
/// `CARDINAL_UI_FACES`.
fn faces_most() -> usize {
    std::env::var("CARDINAL_UI_FACES")
        .ok()
        .and_then(|n| n.parse().ok())
        .unwrap_or(crate::faces::DESKTOP_FACES)
}

/// A face of a group call, waiting for its first picture. Clicked, it is
/// pinned, always large, or let go.
fn face_tile(ui: &Rc<Ui>, voice: &[u8]) -> FaceTile {
    let picture = gtk::Picture::new();
    picture.set_can_shrink(true);
    picture.set_content_fit(gtk::ContentFit::Fill);
    let waiting = gtk::Box::new(gtk::Orientation::Vertical, 0);
    waiting.set_halign(gtk::Align::Center);
    waiting.set_valign(gtk::Align::Center);
    waiting.set_can_target(false);
    let name = gtk::Label::new(None);
    name.add_css_class("face-name");
    name.set_halign(gtk::Align::Start);
    name.set_valign(gtk::Align::End);
    name.set_margin_start(8);
    name.set_margin_bottom(8);
    name.set_ellipsize(gtk::pango::EllipsizeMode::End);
    name.set_max_width_chars(24);
    name.set_visible(false);
    name.set_can_target(false);
    let pin = gtk::Label::new(Some("Pinned"));
    pin.add_css_class("pin-badge");
    pin.set_halign(gtk::Align::Start);
    pin.set_valign(gtk::Align::Start);
    pin.set_margin_start(8);
    pin.set_margin_top(8);
    pin.set_visible(false);
    pin.set_can_target(false);
    let root = gtk::Overlay::new();
    root.set_child(Some(&picture));
    root.add_overlay(&waiting);
    root.add_overlay(&name);
    root.add_overlay(&pin);
    root.set_overflow(gtk::Overflow::Hidden);
    root.add_css_class("face-tile");
    root.set_tooltip_text(Some("Click to keep them large"));
    let click = gtk::GestureClick::new();
    {
        let (ui, voice) = (ui.clone(), voice.to_vec());
        click.connect_released(move |_, _, _, _| {
            let video = ui
                .calling
                .sound
                .borrow()
                .as_ref()
                .and_then(|s| s.video.clone());
            if let Some(video) = video {
                video
                    .faces
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .pin(&voice);
            }
        });
    }
    root.add_controller(click);
    FaceTile {
        root,
        picture,
        waiting,
        name,
        named: RefCell::new(None),
        pin,
        rect: Cell::new(None),
        frame: RefCell::new(None),
    }
}

/// Lays out a group call's faces in the room `vw` by `vh`, shows the
/// newest picture of each, cut to fill its face, and sets the level asked
/// of everyone and the viewport said. Gives where the self-view sits: the
/// face on whose corner it goes.
fn draw_faces(
    ui: &Rc<Ui>,
    video: &std::sync::Arc<crate::call::CallVideo>,
    vw: i32,
    vh: i32,
    row_band: Option<(i32, i32, i32, i32)>,
) -> Option<(i32, i32, i32, i32)> {
    use crate::faces::{LARGE, SMALL};
    let c = &ui.calling;
    if vw <= 1 || vh <= 1 {
        return None;
    }
    let ceiling = if video.metered.load(std::sync::atomic::Ordering::Relaxed) {
        SMALL
    } else {
        LARGE
    };
    let layout = video
        .faces
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .layout(
            f64::from(vw),
            f64::from(vh),
            faces_most(),
            ceiling,
            std::time::Instant::now(),
        );
    *video.levels.lock().unwrap_or_else(|e| e.into_inner()) = layout.levels();
    let px = |r: &crate::faces::Rect| {
        (
            r.x.round() as i32,
            r.y.round() as i32,
            (r.w.round() as i32).max(1),
            (r.h.round() as i32).max(1),
        )
    };
    // The shape the largest face is drawn at is the viewport said.
    if let Some(t) = layout.largest() {
        let (_, _, w, h) = px(&t.rect);
        if let Some(shape) = crate::viewport::shape(w, h) {
            *video.view.lock().unwrap_or_else(|e| e.into_inner()) = Some(shape);
        }
    }
    let mut fresh = std::mem::take(&mut *video.pictures.lock().unwrap_or_else(|e| e.into_inner()));
    let shows = video.show.load(std::sync::atomic::Ordering::Relaxed);
    let mut tiles = c.tiles.borrow_mut();
    tiles.retain(|voice, t| {
        let keep = layout.tiles.iter().any(|x| &x.voice == voice);
        if !keep {
            c.faces.remove(&t.root);
        }
        keep
    });
    let voices = c.voices.borrow();
    let mut report = Vec::new();
    for tile in &layout.tiles {
        let t = tiles.entry(tile.voice.clone()).or_insert_with(|| {
            let t = face_tile(ui, &tile.voice);
            c.faces.put(&t.root, 0.0, 0.0);
            t
        });
        let rect = px(&tile.rect);
        let (x, y, w, h) = rect;
        let moved = t.rect.get() != Some(rect);
        if moved {
            t.root.set_size_request(w, h);
            c.faces.move_(&t.root, f64::from(x), f64::from(y));
            t.rect.set(Some(rect));
        }
        // A sender whose camera has gone off: their picture goes, and
        // their face waits in its place.
        let off = c
            .cameras
            .borrow()
            .as_ref()
            .and_then(|l| l.iter().find(|x| x.0 == tile.voice).map(|x| !x.2))
            .unwrap_or(false);
        let visible = shows && !off;
        let came = match fresh.remove(&tile.voice) {
            Some(f) if visible => {
                *t.frame.borrow_mut() = Some(f);
                true
            }
            _ => false,
        };
        // Hidden: their picture goes, and their face waits in its place.
        if !visible && t.frame.borrow_mut().take().is_some() {
            t.picture.set_paintable(None::<&gdk::Paintable>);
            t.waiting.set_visible(true);
        }
        if came || moved {
            if let Some(f) = t.frame.borrow().as_ref() {
                // Their picture fills the face, keeping its centre.
                let crop = crate::viewport::Crop::of(
                    f64::from(f.width) / f64::from(f.height.max(1)),
                    f64::from(w) / f64::from(h),
                );
                let cut = crate::viewport::cut(f, crop, w, h);
                t.picture.set_paintable(Some(&gdk::MemoryTexture::new(
                    cut.width,
                    cut.height,
                    gdk::MemoryFormat::R8g8b8,
                    &glib::Bytes::from(&cut.data),
                    cut.stride,
                )));
                t.waiting.set_visible(false);
            }
        }
        // Named as the service names them, with their picture, or their
        // initial, until their video comes.
        let who = voices.get(&tile.voice).cloned();
        let size = (f64::from(w.min(h)) * 0.4).clamp(32.0, 160.0) as i32;
        if t.named.borrow().as_ref() != Some(&(who.clone(), size)) {
            match &who {
                Some(v) => {
                    show_face(&t.waiting, &initial_of(&v.name), v.picture.as_deref(), size);
                    t.name.set_text(&v.name);
                    t.root.update_property(&[Property::Label(&v.name)]);
                }
                None => {
                    clear(&t.waiting);
                    let i = gtk::Image::from_icon_name("avatar-default-symbolic");
                    i.set_pixel_size(48);
                    i.add_css_class("dim-label");
                    t.waiting.append(&i);
                }
            }
            t.name.set_visible(who.is_some());
            *t.named.borrow_mut() = Some((who.clone(), size));
        }
        // A name the compact row would cover sits just above it.
        let name_h = t.name.height().max(20);
        let name_at = (x + 8, y + h - 8 - name_h, t.name.width().max(1), name_h);
        let lift = row_band
            .and_then(|r| lifted_above(r, name_at))
            .map_or(0, |top| name_at.1 - top);
        if t.name.margin_bottom() != 8 + lift {
            t.name.set_margin_bottom(8 + lift);
        }
        if t.pin.is_visible() != tile.pinned {
            t.pin.set_visible(tile.pinned);
            t.root.set_tooltip_text(Some(if tile.pinned {
                "Click to let them go"
            } else {
                "Click to keep them large"
            }));
        }
        report.push(serde_json::json!({
            "voice": hex::encode(&tile.voice),
            "rect": [x, y, w, h],
            "level": tile.level,
            "pinned": tile.pinned,
            "camera": !off,
            "picture": t.frame.borrow().as_ref().map(|f| [f.width, f.height]),
            "name": who.as_ref().map(|v| v.name.clone()),
            "name_at": t.name.compute_bounds(&c.theirs).map(|b| {
                [b.x().round() as i32, b.y().round() as i32, b.width().round() as i32, b.height().round() as i32]
            }),
            "placeholder": who.as_ref().and_then(|v| v.picture.clone()),
        }));
    }
    c.stage_face.set_visible(layout.tiles.is_empty());
    if std::env::var_os("CARDINAL_UI_AUDIO").is_some() {
        let mut drawn = video.drawn.lock().unwrap_or_else(|e| e.into_inner());
        drawn["faces"] = serde_json::json!(report);
        drawn["mode"] = serde_json::json!(format!("{:?}", layout.mode));
        drawn["levels_said"] =
            serde_json::json!(*video.levels_said.lock().unwrap_or_else(|e| e.into_inner()));
        drawn["hidden"] =
            serde_json::json!(layout.hidden.iter().map(hex::encode).collect::<Vec<_>>());
    }
    layout.corner().map(|t| px(&t.rect))
}

/// Where the top of `thing` (x, y, w, h) goes to sit just above `row`, the
/// compact row of a call's buttons, if the two would overlap; in the same
/// room.
fn lifted_above(row: (i32, i32, i32, i32), thing: (i32, i32, i32, i32)) -> Option<i32> {
    const GAP: i32 = 6;
    let (rx, ry, rw, rh) = row;
    let (x, y, w, h) = thing;
    let across = x < rx + rw && rx < x + w;
    let down = y < ry + rh && ry < y + h + GAP;
    (across && down).then_some(ry - GAP - h)
}

/// A reticle around the centred part `r` of a self-view `w` by `h`: what
/// everyone on a group call sees. Faint yellow corners, so that it guides
/// without hiding the face.
fn draw_reticle(cr: &gtk::cairo::Context, w: f64, h: f64, r: crate::viewport::Crop) {
    let (rw, rh) = (w * r.width, h * r.height);
    let (x, y) = ((w - rw) / 2.0, (h - rh) / 2.0);
    let arm = (rw.min(rh) * 0.25).max(6.0);
    cr.set_source_rgba(1.0, 0.84, 0.1, 0.8);
    cr.set_line_width(2.0);
    for (cx, cy, dx, dy) in [
        (x, y, 1.0, 1.0),
        (x + rw, y, -1.0, 1.0),
        (x, y + rh, 1.0, -1.0),
        (x + rw, y + rh, -1.0, -1.0),
    ] {
        cr.move_to(cx + dx * arm, cy);
        cr.line_to(cx, cy);
        cr.line_to(cx, cy + dy * arm);
    }
    let _ = cr.stroke();
    cr.set_source_rgba(1.0, 0.84, 0.1, 0.25);
    cr.set_line_width(1.0);
    cr.rectangle(x, y, rw, rh);
    let _ = cr.stroke();
}

/// The call's pictures, about fifteen times a second while it has video.
fn show_video(ui: &Rc<Ui>) {
    let ui = ui.clone();
    // This call's video: a timer left from another call stops.
    let mine = ui
        .calling
        .sound
        .borrow()
        .as_ref()
        .and_then(|s| s.video.clone());
    let mut written = std::time::Instant::now();
    glib::timeout_add_local(std::time::Duration::from_millis(66), move || {
        let c = &ui.calling;
        let sound = c.sound.borrow();
        let Some(video) = sound.as_ref().and_then(|s| s.video.clone()) else {
            return glib::ControlFlow::Break;
        };
        drop(sound);
        if !mine
            .as_ref()
            .is_some_and(|m| std::sync::Arc::ptr_eq(m, &video))
        {
            return glib::ControlFlow::Break;
        }
        // The shape their picture is shown in goes to them, so that they
        // see what this person sees: the room it fills, or, shown whole,
        // the picture's own shape.
        let (vw, vh) = (c.theirs.width(), c.theirs.height());
        let shows = video.show.load(std::sync::atomic::Ordering::Relaxed);
        // Only while a picture shows (design language §5): theirs, this
        // person's own camera, or in a group, faces shown with a camera on.
        // Otherwise the round buttons stay below the name, and never fade.
        let pictured = c.theirs.paintable().is_some()
            || video.camera.load(std::sync::atomic::Ordering::Relaxed)
            || (video.group
                && shows
                && c.cameras
                    .borrow()
                    .as_ref()
                    .is_none_or(|l| l.iter().any(|x| x.2)));
        // The compact row: slimmer in a picture taller than wide, and gone
        // after a while with nothing moving, unless the pointer is on it.
        place_controls(c, pictured, vh > vw);
        let on_row = c.row_hover.contains_pointer();
        // Not while the list of who is in the call is open from it.
        let open = c.people_pop.is_visible();
        if pictured
            && !c.faded.get()
            && !on_row
            && !open
            && c.stirred.get().elapsed() >= CONTROLS_STAY
        {
            fade_controls(&c.buttons, &c.faded, true);
        }
        // What the row covers of the bottom of the picture, while it shows.
        let row_band = (!c.faded.get())
            .then(|| c.buttons.compute_bounds(&c.theirs))
            .flatten()
            .map(|b| {
                (
                    b.x().round() as i32,
                    b.y().round() as i32,
                    b.width().round() as i32,
                    b.height().round() as i32,
                )
            });
        // Before the person says to show it, a quiet line asks: between two
        // once their video comes, in a group from the start, since nothing
        // is asked of anyone until then.
        // With a service that says whose cameras are on, only once someone's
        // comes on, and never while this person's own is on.
        let ask = model::video_ask(
            shows,
            video.camera.load(std::sync::atomic::Ordering::Relaxed),
            c.cameras.borrow().as_deref(),
            video.group,
            &c.name.text(),
        );
        let asks = ask.is_some();
        if let Some((says, button)) = &ask {
            if c.ask_says.text() != *says {
                c.ask_says.set_text(says);
            }
            if c.ask_show.label().as_deref() != Some(*button) {
                c.ask_show.set_label(button);
            }
        }
        c.ask_line.set_visible(asks);
        // Between two, their camera gone off: their picture goes with it,
        // and their face waits in its place.
        let their_off = !video.group
            && c.cameras
                .borrow()
                .as_ref()
                .and_then(|l| l.first())
                .is_some_and(|x| !x.2);
        if their_off {
            video
                .theirs
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .take();
            if c.theirs.paintable().is_some() {
                c.theirs.set_paintable(None::<&gtk::gdk::Paintable>);
                c.stage_face.set_visible(true);
            }
        }
        // In a group, the faces, and the one the self-view sits on.
        let on = if video.group {
            draw_faces(&ui, &video, vw, vh, row_band)
        } else {
            None
        };
        let shown = c
            .theirs
            .paintable()
            .map(|p| (p.intrinsic_width(), p.intrinsic_height()))
            .filter(|(w, h)| *w > 0 && *h > 0);
        let view = match (c.whole.get(), shown) {
            (true, Some((w, h))) => crate::viewport::shape(w, h),
            _ => crate::viewport::shape(vw, vh),
        };
        if view.is_some() && c.stage.is_visible() && !video.group {
            *video.view.lock().unwrap_or_else(|e| e.into_inner()) = view;
        }
        // The picture as drawn, whose corner the self-view sits on: the room
        // it fills, or shown whole, the part of it the picture takes.
        let picture_at = match (on, c.whole.get(), shown) {
            (Some(r), _, _) => r,
            (None, true, Some((w, h))) => contained(w, h, vw, vh),
            _ => (0, 0, vw, vh),
        };
        let texture = |f: &crate::camera::Frame| {
            gtk::gdk::MemoryTexture::new(
                f.width,
                f.height,
                gtk::gdk::MemoryFormat::R8g8b8,
                &glib::Bytes::from(&f.data),
                f.stride,
            )
        };
        if let Some(f) = video
            .theirs
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .take()
        {
            c.theirs.set_paintable(Some(&texture(&f)));
            c.stage_face.set_visible(false);
        }
        let mine = video.mine.lock().unwrap_or_else(|e| e.into_inner()).take();
        let mut self_view = None;
        match mine {
            Some(f) => {
                // What those who see it keep of it, and what all of them do.
                let crops = video
                    .viewports
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .crops(f.width, f.height, std::time::Instant::now());
                let union = crate::viewport::union(&crops);
                let (_, _, cw, ch) = union.pixels(f.width, f.height);
                let (w, h) = self_view_size(cw, ch, picture_at.2, picture_at.3);
                c.mine
                    .set_paintable(Some(&texture(&crate::viewport::cut(&f, union, w, h))));
                place_self_view(c, picture_at, (w, h), row_band);
                let at = crate::viewport::reticle(&crops);
                if at != c.reticle_at.get() {
                    c.reticle_at.set(at);
                    c.reticle.queue_draw();
                }
                c.mine_view.set_visible(true);
                self_view = Some((union, (w, h)));
            }
            None if !video.camera.load(std::sync::atomic::Ordering::Relaxed) => {
                c.mine_view.set_visible(false);
            }
            None => {}
        }
        // For a test's report: where and how the call was drawn.
        if std::env::var_os("CARDINAL_UI_AUDIO").is_some() {
            let mut drawn = video.drawn.lock().unwrap_or_else(|e| e.into_inner());
            let origin = c.theirs.compute_bounds(&ui.window).map(|b| (b.x(), b.y()));
            let (sx, sy) = ui.window.surface_transform();
            drawn["view"] = serde_json::json!([vw, vh]);
            if let Some((x, y)) = origin {
                drawn["at"] = serde_json::json!([x as f64 + sx, y as f64 + sy]);
            }
            drawn["fill"] = serde_json::json!(!c.whole.get());
            drawn["show"] = serde_json::json!(shows);
            drawn["asks"] = serde_json::json!(asks.then(|| c.ask_says.text().to_string()));
            drawn["their_picture"] = serde_json::json!(c.theirs.paintable().is_some());
            drawn["their_camera"] = serde_json::json!(c.cameras.borrow().as_ref().map(|l| l
                .iter()
                .map(|x| (hex::encode(&x.0), x.2))
                .collect::<Vec<_>>()));
            drawn["video_shown"] =
                serde_json::json!(video.shown.load(std::sync::atomic::Ordering::Relaxed));
            drawn["video_hidden"] =
                serde_json::json!(video.hidden.load(std::sync::atomic::Ordering::Relaxed));
            drawn["video_sent"] =
                serde_json::json!(video.sent.load(std::sync::atomic::Ordering::Relaxed));
            drawn["viewports_sent"] =
                serde_json::json!(video.views_sent.load(std::sync::atomic::Ordering::Relaxed));
            drawn["camera"] =
                serde_json::json!(video.camera.load(std::sync::atomic::Ordering::Relaxed));
            drawn["they_take"] =
                serde_json::json!(video.they_take.load(std::sync::atomic::Ordering::Relaxed));
            drawn["controls"] = serde_json::json!({
                "compact": c.compact.get(),
                "faded": c.faded.get(),
                "slim": c.buttons.has_css_class("slim"),
                "band": row_band.map(|(x, y, w, h)| [x, y, w, h]),
                // Who and how long in the row, or in lines below the picture.
                "titled": c.row_title.is_drawable(),
                "stacked": c.name.is_drawable()
                    || c.shared.is_drawable()
                    || c.add.is_drawable(),
                // The call's button to its people, and the list it opens.
                "people_button": c.add.label().map(|l| l.to_string()),
                "people_open": c.people_pop.is_visible(),
            });
            if let Some((w, h)) = shown {
                drawn["theirs"] = serde_json::json!([w, h]);
            }
            if let Some((union, (w, h))) = self_view {
                drawn["union"] = serde_json::json!([union.width, union.height]);
                drawn["self_view"] = serde_json::json!([w, h]);
                drawn["reticle"] = serde_json::json!(c.reticle_at.get().is_some());
                drawn["reticle_at"] =
                    serde_json::json!(c.reticle_at.get().map(|r| [r.width, r.height]));
                drawn["self_view_at"] =
                    serde_json::json!([c.mine_view.margin_start(), c.mine_view.margin_top()]);
                drawn["on"] = serde_json::json!(picture_at);
            }
            // While the call goes on, a test reads it beside its report, so
            // that it can click a face where it is drawn.
            if written.elapsed() >= std::time::Duration::from_secs(1) {
                written = std::time::Instant::now();
                let report = std::env::var("CARDINAL_UI_AUDIO").unwrap_or_default();
                if let Some(file) = report.splitn(3, ':').nth(2) {
                    let _ = std::fs::write(format!("{file}.drawn"), drawn.to_string());
                }
            }
        }
        if let Some(t) = video
            .trouble
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .take()
        {
            c.camera.set_active(false);
            c.trouble.set_text(&t);
        }
        glib::ControlFlow::Continue
    });
}

fn start_call(ui: &Rc<Ui>) {
    let Some(id) = who(ui) else { return };
    let Some(c) = person(ui, &id) else { return };
    if !c.trusted {
        let says = format!(
            "You reach {0} through always-on devices only, so calls are off. You can change \
             that in About {0}.",
            c.name
        );
        say(ui, &says, None);
        return;
    }
    let ui = ui.clone();
    glib::spawn_future_local(async move {
        if let Err(e) = service::asked(call_start(c.chat, None)).await {
            ui.calling.camera_first.set(false);
            say(&ui, &e, None);
        }
        refresh(&ui);
    });
}

/// What a call starts with: voice, and video where this computer can do it,
/// offered, named always, so that a window with no video says so; a group's
/// call names none, and may ring some of its people (D94).
fn call_start(chat: ChatId, ring: Option<Vec<iface::typed::Reference>>) -> iface::CallStartArgs {
    call_start_with(chat, ring, video_here())
}

/// The same, where this computer can do video or cannot.
pub(crate) fn call_start_with(
    chat: ChatId,
    ring: Option<Vec<iface::typed::Reference>>,
    video: bool,
) -> iface::CallStartArgs {
    let names = |n: &[&str]| n.iter().map(|&n| n.to_owned()).collect();
    let format_names = match chat {
        ChatId::Group(_) => None,
        _ if video => Some(names(&[
            crate::call::VOICE_FORMAT,
            crate::call::VIDEO_FORMAT,
        ])),
        _ => Some(names(&[crate::call::VOICE_FORMAT])),
    };
    iface::CallStartArgs {
        who: chat.who(),
        group: chat.group(),
        format_names,
        ring,
        ..iface::CallStartArgs::new()
    }
}

/// What a call is answered with: voice alone, since seeing anyone's video
/// waits for the person's Show video (`basics/video.md`, Turning it off).
pub(crate) fn call_answer() -> iface::CallAnswerArgs {
    iface::CallAnswerArgs {
        format_names: Some(
            model::taking(false)
                .into_iter()
                .map(str::to_owned)
                .collect(),
        ),
        ..iface::CallAnswerArgs::new()
    }
}

/// The window's old way of asking for a call, by name, kept to show that
/// the typed one says the same (`same_bytes`); whether this computer can do
/// video is given, where the old way asked.
#[cfg(test)]
pub(crate) fn with_formats(mut v: Value, video_here: bool) -> Value {
    if v.get("group").is_some() || v.get("format_names").is_some() {
        return v;
    }
    // Named always, so a window with no video says so: voice only.
    match v["cmd"].as_str() {
        Some("call-start") if video_here => {
            v["format_names"] = named!([crate::call::VOICE_FORMAT, crate::call::VIDEO_FORMAT]);
        }
        Some("call-start" | "call-answer") => {
            v["format_names"] = named!([crate::call::VOICE_FORMAT]);
        }
        _ => {}
    }
    v
}

/// Whether this computer can do video calls; asked once. Finding out
/// starts GStreamer, which may take most of a second.
fn video_here() -> bool {
    *VIDEO_HERE.get_or_init(crate::camera::video_present)
}

static VIDEO_HERE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();

/// [`video_here`], for what is drawn: no until it is known, which
/// [`find_video`] sees to.
fn video_known() -> bool {
    VIDEO_HERE.get().copied().unwrap_or(false)
}

/// Finds out whether this computer takes part in video calls without
/// holding up the window, and draws what depends on it.
fn find_video(ui: &Rc<Ui>) {
    let u = ui.clone();
    glib::spawn_future_local(async move {
        if !gio::spawn_blocking(video_here).await.unwrap_or(false) {
            return;
        }
        // Only what offers it: what else is on show has not changed.
        let open = who(&u)
            .and_then(|id| person(&u, &id))
            .is_some_and(|c| c.open());
        let on_chat = u.stack.visible_child_name().as_deref() == Some("chat");
        u.chat.hero_video_box.set_visible(open);
        u.chat.video_call.set_visible(open && on_chat);
    });
}

/// The person's yes to seeing others' video on this call, for everyone on
/// it, or their Hide video, which takes it back. Between two it is a new
/// answer, taking video or voice alone, so that nothing of theirs is sent
/// here until yes (`basics/video.md`, Turning it off); it is said only
/// when the person changes it, since older software ends a call on an
/// answer it was not waiting for. Shown once the service takes the yes;
/// hidden at once.
fn show_their_video(ui: &Rc<Ui>, show: bool) {
    let c = &ui.calling;
    let pair = c
        .sound
        .borrow()
        .as_ref()
        .and_then(|s| s.video.as_ref().map(|v| !v.group))
        .unwrap_or(false);
    if !pair {
        shown_or_hidden(ui, show);
        return;
    }
    if c.answering.get() || c.shows.get() == show {
        return;
    }
    c.answering.set(true);
    if !show {
        shown_or_hidden(ui, false);
    }
    let ui = ui.clone();
    glib::spawn_future_local(async move {
        let req = iface::CallAnswerArgs {
            format_names: Some(model::taking(show).into_iter().map(str::to_owned).collect()),
            ..iface::CallAnswerArgs::new()
        };
        match service::asked(req).await {
            Ok(_) if show => shown_or_hidden(&ui, true),
            Ok(_) => {}
            Err(e) => say(&ui, &e, None),
        }
        ui.calling.answering.set(false);
        refresh(&ui);
    });
}

/// Shows others' video here, or stops.
fn shown_or_hidden(ui: &Rc<Ui>, show: bool) {
    let c = &ui.calling;
    c.shows.set(show);
    let video = c.sound.borrow().as_ref().and_then(|s| s.video.clone());
    if let Some(v) = &video {
        v.show.store(show, std::sync::atomic::Ordering::Relaxed);
        if !show {
            v.theirs.lock().unwrap_or_else(|e| e.into_inner()).take();
            v.pictures.lock().unwrap_or_else(|e| e.into_inner()).clear();
        }
    }
    if !show {
        c.theirs.set_paintable(None::<&gtk::gdk::Paintable>);
        c.stage_face
            .set_visible(!video.as_ref().is_some_and(|v| v.group));
    }
    c.hide.set_visible(show && video.is_some());
    c.ask_line.set_visible(false);
}

/// For tests: where each of the call's buttons is on the screen while it is
/// shown, and whether the compact row has faded, written to `file` a few
/// times a second, so that a test clicks what the window shows wherever it
/// is drawn.
fn report_buttons(ui: &Rc<Ui>, file: std::path::PathBuf) {
    let ui = ui.clone();
    let mut last = String::new();
    glib::timeout_add_local(std::time::Duration::from_millis(250), move || {
        let c = &ui.calling;
        let (sx, sy) = ui.window.surface_transform();
        let mut out = serde_json::Map::new();
        // The button to the call's people by what it is now.
        let people = if c.in_group.get() {
            "who_is_in_it"
        } else {
            "add_people"
        };
        let named: [(&str, &gtk::Widget); 14] = [
            (people, c.add.upcast_ref()),
            (people, c.row_add.upcast_ref()),
            ("answer_share", c.answer_share.upcast_ref()),
            ("answer_no_share", c.answer_no_share.upcast_ref()),
            ("answer", c.answer.upcast_ref()),
            ("mute", c.mute.upcast_ref()),
            ("camera", c.camera.upcast_ref()),
            ("hide", c.hide.upcast_ref()),
            ("end", c.end.upcast_ref()),
            ("show", c.ask_show.upcast_ref()),
            ("shared", c.shared.upcast_ref()),
            ("shared", c.row_shared.upcast_ref()),
            ("call", ui.chat.call.upcast_ref()),
            ("video_call", ui.chat.video_call.upcast_ref()),
        ];
        for (name, w) in named {
            // A faded row is still where it was: moving there brings it back.
            let usable = w.is_drawable() && w.is_sensitive() && w.opacity() > 0.0;
            if !usable {
                continue;
            }
            if let Some(b) = w.compute_bounds(&ui.window) {
                out.insert(
                    name.to_owned(),
                    serde_json::json!([
                        (f64::from(b.x()) + sx).round(),
                        (f64::from(b.y()) + sy).round(),
                        f64::from(b.width()).round(),
                        f64::from(b.height()).round()
                    ]),
                );
            }
        }
        out.insert("faded".to_owned(), serde_json::json!(c.faded.get()));
        let now = serde_json::Value::Object(out).to_string();
        if now != last {
            let _ = std::fs::write(&file, &now);
            last = now;
        }
        glib::ControlFlow::Continue
    });
}

fn call_command(ui: &Rc<Ui>, cmd: &'static str) {
    let joins = ui.calling.joins.get();
    let ui = ui.clone();
    glib::spawn_future_local(async move {
        let done = match cmd {
            "call-answer" => {
                let join = joins.then_some(true);
                service::asked(iface::CallAnswerArgs {
                    join,
                    ..call_answer()
                })
                .await
                .map(drop)
            }
            _ => service::asked(iface::CallEndArgs::new()).await.map(drop),
        };
        if let Err(e) = done {
            say(&ui, &e, None);
        }
        refresh(&ui);
    });
}

fn show_current(ui: &Ui, view: &View) {
    ui.stack.set_visible_child_name(match view {
        View::Nobody => "nobody",
        View::Chat(_) => "chat",
        View::Files => "files",
        View::Devices => "devices",
        View::Add => "add",
        View::Settings => "settings",
    });
}

/// What a list of people shows for one of them: for the person themselves,
/// whom the service gives no picture of, their own (D371).
fn picture_here(ui: &Ui, you: bool, picture: Option<&str>) -> Option<String> {
    match you {
        true => ui.state.borrow().my_picture.clone(),
        false => picture.map(str::to_owned),
    }
}

/// Who is in a group, as `group-members` says; none where it cannot say,
/// as for an offer that has not opened yet.
async fn members_of(group: &[u8; 32]) -> Option<Vec<iface::Member>> {
    let v = service::asked(group_members(group)).await.ok()?;
    Some(v.members)
}

/// Each member of a group as the group shows them (clients.md, "Names").
fn named_members(ui: &Ui, group: &str, members: &[iface::Member]) -> Vec<model::MemberNamed> {
    let st = ui.state.borrow();
    let by = model::same_by(&st.conversations);
    members
        .iter()
        .map(|m| model::in_group(m, group, &by))
        .collect()
}

/// How a message's writer is named in the group shown, where the window
/// knows them: by its `author` (D283), or else by the one member of the
/// name it gives.
fn writer_of(ui: &Ui, m: &Message) -> Option<model::MemberNamed> {
    let from = m.from.as_deref().filter(|_| !m.mine)?;
    let writers = ui.chat.writers.borrow();
    let members: Vec<iface::Member> = writers.iter().map(|(m, _)| m.clone()).collect();
    let one = model::writer(m.author.as_ref(), from, &members)?;
    writers
        .iter()
        .find(|(w, _)| w.id == one.id)
        .map(|(_, n)| n.clone())
}

/// Who is in a group: every page of them.
pub(crate) fn group_members(group: &[u8; 32]) -> iface::GroupMembersArgs {
    iface::GroupMembersArgs {
        group: Some(records::id(group)),
        ..iface::GroupMembersArgs::new()
    }
}

/// Each group made for a call, and each offered, is shown by its people as
/// this person names them, not by the name it was made with, which stays
/// in `stored` (D92; `clients.md`). Who is in each is kept, to find the one
/// that holds just the people wanted. An offer that has not opened yet
/// keeps the name it came with.
async fn name_call_groups(ui: &Rc<Ui>, groups: &mut [Conversation], offers: &mut [model::Offer]) {
    let mut members = std::collections::HashMap::new();
    let mut names = std::collections::HashMap::new();
    for g in groups.iter_mut().filter(|g| g.for_call) {
        let Some(id) = g.group else { continue };
        g.stored = Some(g.name.clone());
        if let Some(ms) = members_of(&id).await {
            if let Some(shown) = model::call_group_shown(&model::others_in(&ms)) {
                g.name = shown;
            }
            members.insert(id, ms);
        }
        names.insert(id, g.name.clone());
    }
    for o in offers.iter_mut().filter(|o| o.for_call) {
        if let Some(ms) = members_of(&o.group).await {
            if let Some(shown) = model::call_group_shown(&model::others_in(&ms)) {
                o.name = shown;
            }
            members.insert(o.group, ms);
        }
        names.insert(o.group, o.name.clone());
    }
    let mut st = ui.state.borrow_mut();
    st.call_members = members;
    st.call_names = names;
}

/// Who is in the group whose call is under way: as listed with calls, or
/// asked.
async fn call_group_members(ui: &Rc<Ui>, group: &[u8; 32]) {
    let known = ui.state.borrow().call_members.get(group).cloned();
    let members = match known {
        Some(m) => Some(m),
        None => members_of(group).await,
    };
    ui.state.borrow_mut().call_group = members.map(|m| (*group, m));
}

/// Under Calls: each group made for a call, by its people, with how its
/// last call here ended and Call; each one offered with Join and No
/// thanks; the most recent call first. Drawn again only when it changes.
fn draw_calls(ui: &Rc<Ui>, list: &[Conversation], offers: &[model::Offer]) {
    let items = model::calls_listed(list, offers);
    let now = glib::DateTime::now_local().unwrap_or_else(|_| glib::DateTime::now_utc().unwrap());
    let key = format!("{items:?}{}", now.format("%F").unwrap_or_default());
    let active = who(ui);
    if *ui.calls_drawn.borrow() != key {
        clear_list(&ui.calls);
        for item in &items {
            let r = match item {
                model::CallItem::Group(c) => call_row(ui, c, &now),
                model::CallItem::Offer(o) => offered_call_row(ui, o),
            };
            ui.calls.append(&r);
        }
        ui.calls_box.set_visible(!items.is_empty());
        *ui.calls_drawn.borrow_mut() = key;
    }
    let mut i = 0;
    while let Some(r) = ui.calls.row_at_index(i) {
        if active.as_deref() == Some(r.widget_name().as_str()) && !r.is_selected() {
            ui.calls.select_row(Some(&r));
        }
        i += 1;
    }
}

/// A group made for a call, under Calls: who, how its last call ended
/// and when; Call, which calls it again; and Remove from calls.
fn call_row(ui: &Rc<Ui>, c: &Conversation, now: &glib::DateTime) -> gtk::ListBoxRow {
    let r = gtk::ListBoxRow::new();
    let line = row(12);
    margins(&line, 6, 6);
    line.append(&face_of(&c.id, &c.initial(), None, 40, true));
    let words = column(2);
    words.set_hexpand(true);
    words.set_valign(gtk::Align::Center);
    words.append(&one_line(&c.name, &["heading"]));
    let says = model::call_row_line(c.last_call.as_ref(), now);
    let missed = c.last_call.as_ref().is_some_and(|l| l.how == "missed");
    words.append(&one_line(
        &says,
        if missed {
            &["error", "caption"]
        } else {
            &["dim-label", "caption"]
        },
    ));
    line.append(&words);
    let call = icon_button("call-start-symbolic", &format!("Call {}", c.name));
    call.add_css_class("flat");
    call.set_valign(gtk::Align::Center);
    let (u, group) = (ui.clone(), c.group);
    call.connect_clicked(move |_| {
        if let Some(g) = &group {
            call_group_again(&u, g);
        }
    });
    call.set_sensitive(c.open());
    line.append(&call);
    let menu = gtk::MenuButton::new();
    menu.set_icon_name("view-more-symbolic");
    menu.add_css_class("flat");
    menu.set_valign(gtk::Align::Center);
    let more = format!("More about {}", c.name);
    menu.set_tooltip_text(Some(&more));
    menu.update_property(&[Property::Label(&more)]);
    let pop = gtk::Popover::new();
    let items = column(0);
    let remove = menu_item(
        &format!("{}…", model::REMOVE_FROM_CALLS),
        "list-remove-symbolic",
    );
    let (u, p, id) = (ui.clone(), pop.clone(), c.id.clone());
    remove.connect_clicked(move |_| {
        p.popdown();
        ask_leave(&u, id.clone(), false);
    });
    items.append(&remove);
    pop.set_child(Some(&items));
    menu.set_popover(Some(&pop));
    line.append(&menu);
    r.set_widget_name(&c.id);
    r.set_child(Some(&line));
    note_words(&r, &c.name);
    r.update_property(&[Property::Label(&c.name), Property::Description(&says)]);
    r
}

/// A group made for a call that someone added this person to, under
/// Calls: a call missed from them, or that they were added; Join and No
/// thanks, as any group offered has, asking first about the always-on
/// device where the service says to.
fn offered_call_row(ui: &Rc<Ui>, o: &model::Offer) -> gtk::ListBoxRow {
    let r = gtk::ListBoxRow::new();
    r.set_activatable(false);
    r.set_selectable(false);
    let col = column(6);
    margins(&col, 6, 6);
    let top = row(12);
    top.append(&face_of(
        &hex(&o.group),
        &initial_of(&o.name),
        None,
        40,
        true,
    ));
    let words = column(2);
    words.set_hexpand(true);
    words.set_valign(gtk::Align::Center);
    words.append(&one_line(&o.name, &["heading"]));
    let line = model::offered_call_line(o, &o.name);
    let says = label(&line, &["caption"]);
    says.set_xalign(0.0);
    words.append(&says);
    top.append(&words);
    col.append(&top);
    let join = |reach| Answer::Join(group_join(&o.group, reach));
    let no = ("No thanks", Answer::Decline(group_decline(&o.group)));
    let answers = if o.reach.ask {
        let mut q = o.reach.question(&o.name);
        if let Some(f) = friends_named(ui, &o.name) {
            q = format!("{q} {f}");
        }
        let q = label(&q, &["dim-label", "caption"]);
        q.set_xalign(0.0);
        col.append(&q);
        vec![
            (model::JOIN_SHARING, join(Some(true))),
            (model::JOIN_NOT_SHARING, join(Some(false))),
            no,
        ]
    } else {
        vec![("Join", join(None)), no]
    };
    let buttons = if answers.len() > 2 { column(6) } else { row(8) };
    for (i, (words, answer)) in answers.into_iter().enumerate() {
        let b = gtk::Button::with_label(words);
        if i == 0 {
            b.add_css_class("suggested-action");
        }
        let u = ui.clone();
        b.connect_clicked(move |_| {
            let (u, answer) = (u.clone(), answer.clone());
            glib::spawn_future_local(async move {
                answer.send(&u).await;
                refresh(&u);
            });
        });
        buttons.append(&b);
    }
    col.append(&buttons);
    r.set_widget_name(&ChatId::Group(o.group).key());
    r.set_child(Some(&col));
    r.update_property(&[Property::Label(&o.name), Property::Description(&line)]);
    r
}

/// Calls a group made for a call again, from its row under Calls.
fn call_group_again(ui: &Rc<Ui>, group: &[u8; 32]) {
    let req = iface::CallStartArgs {
        group: Some(records::id(group)),
        ..iface::CallStartArgs::new()
    };
    let u = ui.clone();
    glib::spawn_future_local(async move {
        u.state.borrow_mut().call_aside = false;
        if let Err(e) = service::asked(req).await {
            say(&u, &e, None);
        }
        refresh(&u);
    });
}

/// The groups made for a call this person is in, with who is in each, as
/// last listed.
fn call_groups_known(ui: &Ui) -> Vec<(Conversation, Vec<iface::Member>)> {
    let st = ui.state.borrow();
    st.conversations
        .iter()
        .filter(|c| c.for_call)
        .filter_map(|c| {
            let ms = st.call_members.get(c.group.as_ref()?)?;
            Some((c.clone(), ms.clone()))
        })
        .collect()
}

/// New group call: two or more of this person's contacts, called in the
/// group made for a call that holds just them and this person, or in one
/// made for it.
fn new_group_call(ui: &Rc<Ui>) {
    let people = trusted_people(ui, &[]);
    pick_people(
        ui,
        model::NEW_GROUP_CALL,
        "Call",
        false,
        false,
        2,
        people,
        |u, _, chosen| start_group_call(u, chosen, false),
    );
}

/// Calls `people` and this person together (D92): in the group made for a
/// call whose people are exactly they, or in a new one, named by the names
/// they suggest for themselves, this person's own first, never by what
/// this person calls them. With `end_first`, the call under way ends
/// before the group is rung.
fn start_group_call(ui: &Rc<Ui>, people: Vec<Conversation>, end_first: bool) {
    let wanted: Vec<[u8; 8]> = people.iter().filter_map(|c| c.chat.person()).collect();
    let found = model::find_call_group(&call_groups_known(ui), &wanted);
    let u = ui.clone();
    glib::spawn_future_local(async move {
        let group = match found {
            Some(id) => id,
            None => {
                let me = service::asked(iface::MeArgs::new()).await.map(|m| m.name);
                let mut names = vec![me.unwrap_or_else(|_| "Someone".to_owned())];
                names.extend(people.iter().map(model::suggested_name));
                let req = call_group_create(&model::call_group_name(&names), &wanted);
                match service::asked(req).await {
                    Ok(v) => v.group,
                    Err(e) => {
                        say(&u, &e, None);
                        return;
                    }
                }
            }
        };
        if end_first {
            if let Err(e) = service::asked(iface::CallEndArgs::new()).await {
                say(&u, &e, None);
                refresh(&u);
                return;
            }
        }
        u.state.borrow_mut().call_aside = false;
        let ring = iface::CallStartArgs {
            group: Some(records::id(&group)),
            ..iface::CallStartArgs::new()
        };
        if let Err(e) = service::asked(ring).await {
            say(&u, &e, None);
        }
        refresh(&u);
    });
}

/// Add people, on a call's page: between two, the call becomes a group
/// call; in a group, they are added to it and rung into its call.
fn add_to_call(ui: &Rc<Ui>) {
    let with = *ui.calling.with.borrow();
    match with {
        Some(ChatId::Group(g)) => add_to_group_call(ui, g),
        Some(person @ ChatId::Person(_)) => widen_call(ui, person.key()),
        Some(ChatId::None) | None => {}
    }
}

/// Between two: pick who else, then say in one sheet what happens, and on
/// yes ring everyone in the group made for the call (`profiles.md`, "A call
/// between two people is not widened").
fn widen_call(ui: &Rc<Ui>, who: String) {
    let Some(other) = person(ui, &who) else {
        return;
    };
    let people: Vec<Conversation> = trusted_people(ui, &[])
        .into_iter()
        .filter(|c| c.id != who)
        .collect();
    pick_people(
        ui,
        "Add people to this call",
        model::ADD_PEOPLE,
        false,
        false,
        1,
        people,
        move |u, _, chosen| {
            let names: Vec<String> = chosen.iter().map(|c| c.name.clone()).collect();
            let mut everyone = vec![other.clone()];
            everyone.extend(chosen);
            let u2 = u.clone();
            asking(
                u,
                model::widen_title(),
                &model::widen_says(&other.name, &names),
                None,
                model::WIDEN,
                false,
                move || start_group_call(&u2, everyone.clone(), true),
            );
        },
    );
}

/// In a group call: pick contacts who are not in the group, say that they
/// can read what it holds, then add them and ring them alone into the
/// call (D94).
fn add_to_group_call(ui: &Rc<Ui>, group: [u8; 32]) {
    let (members, name) = {
        let st = ui.state.borrow();
        let members = st
            .call_group
            .as_ref()
            .filter(|(g, _)| *g == group)
            .map(|(_, m)| m.clone())
            .unwrap_or_default();
        (members, ui.calling.name.text().to_string())
    };
    let inside: std::collections::HashSet<[u8; 8]> = members
        .iter()
        .filter(|m| model::still_in(m))
        .map(|m| m.id)
        .collect();
    let people: Vec<Conversation> = trusted_people(ui, &[])
        .into_iter()
        .filter(|c| !c.chat.person().is_some_and(|p| inside.contains(&p)))
        .collect();
    let title = format!("Add people to {name}");
    let group_name = name.clone();
    let adding = Adding {
        note: Some(Box::new(move |names: &[String]| {
            model::history_note(names, &group_name, false)
        })),
        more: None,
    };
    pick_people_with(
        ui,
        &title,
        model::ADD_PEOPLE,
        false,
        false,
        1,
        people,
        adding,
        move |u, _, chosen| {
            let names: Vec<String> = chosen.iter().map(|c| c.name.clone()).collect();
            let ids: Vec<[u8; 8]> = chosen.iter().filter_map(|c| c.chat.person()).collect();
            let u2 = u.clone();
            asking(
                u,
                &model::add_to_call_title(&name),
                &model::add_to_call_says(&names, &name),
                None,
                model::ADD_AND_RING,
                false,
                move || {
                    let (u, ids) = (u2.clone(), ids.clone());
                    glib::spawn_future_local(async move {
                        if let Err(e) = service::asked(add_to_group(&group, &ids)).await {
                            say(&u, &e, None);
                            refresh(&u);
                            return;
                        }
                        let ring = iface::CallStartArgs {
                            group: Some(records::id(&group)),
                            ring: Some(ids.iter().map(|p| records::id(p)).collect()),
                            ..iface::CallStartArgs::new()
                        };
                        if let Err(e) = service::asked(ring).await {
                            say(&u, &e, None);
                        }
                        refresh(&u);
                    });
                },
            );
        },
    );
}

/// Ring, beside someone in the group who is not on its call: rings them
/// alone into it (D94).
fn ring_into_call(ui: &Rc<Ui>, group: &[u8; 32], who: &[u8; 8]) {
    let req = iface::CallStartArgs {
        group: Some(records::id(group)),
        ring: Some(vec![records::id(who)]),
        ..iface::CallStartArgs::new()
    };
    let u = ui.clone();
    glib::spawn_future_local(async move {
        if let Err(e) = service::asked(req).await {
            say(&u, &e, None);
        }
        refresh(&u);
    });
}

/// Answers a ring that joins a group whose people would see the always-on
/// device, with the person's answer about it.
fn answer_with_reach(ui: &Rc<Ui>, share: bool) {
    let req = iface::CallAnswerArgs {
        reach: Some(share),
        // Answering is joining the group, and says so (`join`).
        join: ui.calling.joins.get().then_some(true),
        ..call_answer()
    };
    let u = ui.clone();
    glib::spawn_future_local(async move {
        if let Err(e) = service::asked(req).await {
            say(&u, &e, None);
        }
        refresh(&u);
    });
}

/// On a group call's page: that it is one and who is calling, who else is
/// in it, who looks after it and whether answering joins it, while it
/// rings; while it is live, Who is in it, whose list has who is in the
/// group, each on the call or with Ring, and Add people, for whoever may;
/// between two, Add people.
fn draw_group_call(ui: &Rc<Ui>, call: &iface::Call, state: &str) {
    let c = &ui.calling;
    let group = call.group;
    let members: Vec<iface::Member> = {
        let st = ui.state.borrow();
        st.call_group
            .as_ref()
            .filter(|(g, _)| Some(g) == group.as_ref())
            .map(|(_, m)| m.clone())
            .unwrap_or_default()
    };
    // While it rings.
    let ringing = group.is_some() && state == "ringing";
    let lines = if ringing {
        model::group_ring(call, &members).lines()
    } else {
        Vec::new()
    };
    let key = lines.join("\n");
    if widget_key(c.group_lines.upcast_ref()) != key {
        clear(&c.group_lines);
        for (i, l) in lines.iter().enumerate() {
            let w = label(l, if i == 0 { &[] } else { &["dim-label"] });
            w.set_justify(gtk::Justification::Center);
            w.set_halign(gtk::Align::Center);
            w.set_max_width_chars(56);
            c.group_lines.append(&w);
        }
        set_widget_key(c.group_lines.upcast_ref(), key);
    }
    c.group_lines.set_visible(ringing);
    c.joins.set(ringing && call.joins == Some(true));
    let asks = ringing && model::ring_asks(call);
    c.reach_answers.set_visible(asks);
    c.answer.set_visible(state == "ringing" && !asks);
    // Add people, while it is live, for whoever may add to the group.
    let live = state == "live";
    let mine = members.iter().find(|m| m.you).map_or("", |m| &*m.role);
    let may = group.is_none() || model::may_add_people(mine);
    c.add_offered.set((live, may));
    c.in_group.set(group.is_some());
    let admins: Vec<String> = call
        .admins
        .iter()
        .flatten()
        .map(|m| m.name.clone())
        .collect();
    let why = (live && !may).then(|| model::who_adds_line(&admins));
    c.add_why.set_text(why.as_deref().unwrap_or(""));
    // The list Who is in it opens: the group as it is shown, then each
    // member with their role mark, on the call, or Ring for a contact who
    // is not.
    c.people_title.set_text(&c.name.text());
    // By the members' ids, as the voices name them.
    let on_call: std::collections::HashSet<[u8; 8]> =
        call.voices.iter().flatten().map(|v| v.identity).collect();
    type Shown = ([u8; 8], String, String, Option<String>, bool, bool);
    let shown: Vec<Shown> = if live && group.is_some() {
        members
            .iter()
            .filter(|m| !m.you && model::still_in(m))
            .map(|m| {
                (
                    m.id,
                    m.name.clone(),
                    m.role.to_string(),
                    m.picture.clone(),
                    on_call.contains(&m.id),
                    m.contact,
                )
            })
            .collect()
    } else {
        Vec::new()
    };
    let key = format!("{shown:?}");
    if *c.people_drawn.borrow() != key {
        clear(&c.people);
        for (id, who, role, picture, on, contact) in &shown {
            let line = row(10);
            line.append(&face(&initial_of(who), picture.as_deref(), 28));
            let n = one_line(&model::member_line(who, role), &[]);
            n.set_hexpand(true);
            line.append(&n);
            match model::on_call(*on, *contact) {
                model::OnCall::On => {
                    line.append(&one_line(model::ON_THE_CALL, &["dim-label", "caption"]));
                }
                model::OnCall::Ring => {
                    let ring = gtk::Button::with_label(model::RING);
                    ring.add_css_class("flat");
                    let says = format!("Ring {who}");
                    ring.update_property(&[Property::Label(&says)]);
                    note_words(&ring, &says);
                    let (u, g, id) = (ui.clone(), group.unwrap_or_default(), *id);
                    ring.connect_clicked(move |_| ring_into_call(&u, &g, &id));
                    line.append(&ring);
                }
                model::OnCall::Nothing => {}
            }
            c.people.append(&line);
        }
        *c.people_drawn.borrow_mut() = key;
    }
    show_add(c);
}

/// Keep this group, in Details of a group made for a call: asks for its
/// name, the one it was made with to start with, and says it cannot be
/// undone; then it is an ordinary group, for everyone (D92).
fn keep_group(ui: &Rc<Ui>) {
    let Some(id) = who(ui) else { return };
    let Some(c) = person(ui, &id) else { return };
    let entry = gtk::Entry::new();
    entry.set_placeholder_text(Some("Name"));
    entry.update_property(&[Property::Label("Name")]);
    entry.set_text(c.stored.as_deref().unwrap_or(&c.name));
    let u = ui.clone();
    let e = entry.clone();
    let stored = c.stored.clone().unwrap_or_else(|| c.name.clone());
    asking(
        ui,
        model::KEEP_TITLE,
        model::KEEP_SAYS,
        Some(entry.upcast_ref()),
        model::KEEP,
        false,
        move || {
            let typed = e.text().trim().to_owned();
            let name = if typed.is_empty() {
                stored.clone()
            } else {
                typed
            };
            let req = keep_call_group(c.chat, &name);
            send_change(&u, req, model::kept_line(&name));
        },
    );
}

/// Make admin, beside a member: says what an admin can do, and that it is
/// not taken back but by replacing the group, then gives the role.
fn make_admin(ui: &Rc<Ui>, group: &[u8; 32], name: &str, m: &iface::Member) {
    let req = make_admin_of(group, &m.id);
    let done = model::role_changed_line(&m.name, "admin", name);
    let u = ui.clone();
    asking(
        ui,
        &model::make_admin_title(&m.name),
        &model::make_admin_says(&m.name, name),
        None,
        model::MAKE_ADMIN,
        false,
        move || send_change(&u, req.clone(), done.clone()),
    );
}

fn draw_people(ui: &Rc<Ui>, list: Vec<Conversation>) {
    // A group open here that moved on is open under its new id.
    let mut active = who(ui);
    // It is the same group: About it stays as it was.
    if let Some(now) = active.as_deref().and_then(|id| model::moved_to(&list, id)) {
        let about = ui.chat.about.is_active();
        show(ui, View::Chat(now.clone()));
        ui.chat.about.set_active(about);
        active = Some(now);
    }
    // Rows are changed in place, not torn down: the keyboard and a screen
    // reader stay where they were.
    // A group made for a call is listed with calls, not here.
    let rows: Vec<&Conversation> = list.iter().filter(|c| !c.for_call).collect();
    let offers: Vec<Option<(&str, u64)>> = {
        let st = ui.state.borrow();
        let of = |c: &&Conversation| model::live_offer(&st.host_cards, &c.id);
        rows.iter()
            .map(|c| (!c.is_group()).then(|| of(c)).flatten())
            .collect()
    };
    // Whose each matching name is, where the window knows them.
    let sames: Vec<Option<String>> = {
        let by = model::same_by(&list);
        rows.iter()
            .map(|c| model::same_name_line(&c.same_name, &by))
            .collect()
    };
    for (i, ((c, offer), warn)) in rows.iter().zip(&offers).zip(&sames).enumerate() {
        let key = format!("{c:?}{offer:?}{warn:?}");
        let at = ui.people.row_at_index(i as i32);
        let same = at.as_ref().is_some_and(|r| r.widget_name() == c.id);
        let r = match at {
            Some(r) if same && row_key(&r) == key => r,
            Some(r) if same => {
                fill_person_row(&r, c, *offer, warn.as_deref());
                r
            }
            _ => {
                let r = gtk::ListBoxRow::new();
                fill_person_row(&r, c, *offer, warn.as_deref());
                ui.people.insert(&r, i as i32);
                r
            }
        };
        set_row_key(&r, key);
        if active.as_deref() == Some(c.id.as_str()) && !r.is_selected() {
            ui.people.select_row(Some(&r));
        }
    }
    while let Some(r) = ui.people.row_at_index(rows.len() as i32) {
        ui.people.remove(&r);
    }
    ui.no_chats.set_visible(list.is_empty());
    ui.chat
        .kept
        .borrow_mut()
        .retain(|id, _| list.iter().any(|c| c.id == *id));
    ui.state.borrow_mut().conversations = list;
    // A person may have gone, or come back.
    if let Some(id) = active {
        if person(ui, &id).is_none() {
            show(ui, View::Nobody);
        }
    }
    let opening = ui.state.borrow_mut().opening.take();
    if let Some((name, about)) = opening {
        let found = ui
            .state
            .borrow()
            .conversations
            .iter()
            .find(|c| c.name == name)
            .cloned();
        if let Some(c) = found {
            show(ui, View::Chat(c.id.clone()));
            // Once the conversation has been laid out: Details sliding in
            // beside a page not yet given its width would be given less
            // than none.
            let u = ui.clone();
            ui.chat.panel.add_tick_callback(move |panel, _| {
                if panel.width() == 0 {
                    return glib::ControlFlow::Continue;
                }
                u.chat.about.set_active(about);
                glib::ControlFlow::Break
            });
        }
    }
}

/// Asks for the page of messages before those shown, where there is one.
fn ask_older(ui: &Rc<Ui>) {
    let Some(id) = who(ui).filter(|_| ui.chat.older.replace(false)) else {
        return;
    };
    ui.chat.wanted.borrow_mut().1 += MESSAGES_PAGE;
    let u = ui.clone();
    glib::spawn_future_local(async move {
        load_messages(&u, &id).await;
    });
}

/// How many messages a conversation shows at first, and how many more
/// each time the person scrolls back to the top of it.
const MESSAGES_PAGE: usize = 100;

/// Asks for the messages of the conversation on show, and draws them:
/// false where there was no answer, or it is no longer on show.
async fn load_messages(ui: &Rc<Ui>, id: &str) -> bool {
    let Some(c) = person(ui, id) else {
        return false;
    };
    // The newest messages, a page more for each time the person scrolled
    // to the top; another conversation starts again at one page.
    let wanted = {
        let mut w = ui.chat.wanted.borrow_mut();
        if w.0 != id {
            *w = (id.to_owned(), MESSAGES_PAGE);
        }
        w.1
    };
    let req = iface::MessagesArgs {
        who: c.chat.who(),
        group: c.chat.group(),
        ..iface::MessagesArgs::new()
    };
    let asking = ui.chat.asked.get() + 1;
    ui.chat.asked.set(asking);
    let Ok((v, older)) =
        service::newest_typed(req, wanted as u64, move |m| m.len() >= wanted).await
    else {
        return false;
    };
    let parts = v.parts.unwrap_or_default();
    let said: Vec<Message> = v.messages;
    let cards = cards_of(&c, &said).await;
    let openers = asking_ui::openers(ui, id, &said).await;
    // In a group, who wrote each message is said by the name the group
    // shows them by, so its members are asked first (clients.md).
    if let Some(group) = c.group {
        if let Some(members) = members_of(&group).await {
            let named = named_members(ui, &c.name, &members);
            *ui.chat.writers.borrow_mut() = members.iter().cloned().zip(named).collect();
            *ui.chat.members_now.borrow_mut() = Some((group, members));
        }
    }
    // Whether they were recovered, known before a message of a removed
    // device of theirs is first marked, so that it is marked one way.
    let marked = said.iter().any(|m| m.unconfirmed == Some(true));
    // The person's own awaiting review, noted by conversation, so that the
    // review leads here (D281).
    {
        let mut s = ui.state.borrow_mut();
        for m in said.iter().filter(|m| model::awaits_review(m)) {
            s.after_loss.awaiting.insert(m.id, id.to_owned());
        }
    }
    let known = ui.state.borrow().after_loss.recovered.contains_key(id);
    if marked && !known && !c.is_group() {
        if let Ok(all) = service::asked(iface::ContactsArgs::new()).await {
            let mut s = ui.state.borrow_mut();
            for x in &all.contacts {
                let key = ChatId::Person(x.identity).key();
                s.after_loss.recovered.insert(key, x.recovered.is_some());
            }
        }
    }
    if who(ui).as_deref() != Some(id) {
        return false;
    }
    if asking < ui.chat.drawn.replace(asking.max(ui.chat.drawn.get())) {
        return true;
    }
    ui.chat.older.set(older);
    let newest = said.len().saturating_sub(MESSAGES_PAGE);
    let page = (said[newest..].to_vec(), older || newest > 0);
    let was = ui.chat.kept.borrow_mut().insert(id.to_owned(), page);
    // As far back as the person went in it, or its newest page.
    let was = ui.chat.shown.borrow().clone().or(was.map(|w| w.0));
    let_go_of_gone(id, &was.unwrap_or_default(), &said, !older);
    let now = glib::DateTime::now_local().expect("the time");
    *ui.chat.dividers.borrow_mut() = (id.to_owned(), model::part_dividers(&parts, &now));
    *ui.chat.cards.borrow_mut() = (id.to_owned(), cards);
    *ui.chat.openers.borrow_mut() = openers;
    let (drawing, n) = (times::start(), said.len());
    draw_chat(ui, &c, said);
    drawing.done(|| format!("draw-chat {n}"));
    true
}

async fn load_chat(ui: &Rc<Ui>, id: &str) {
    if !load_messages(ui, id).await {
        return;
    }
    let Some(c) = person(ui, id) else {
        return;
    };
    if let Some(group) = &c.group {
        let asked = ui
            .chat
            .members_now
            .borrow_mut()
            .take()
            .filter(|(g, _)| g == group)
            .map(|(_, m)| m);
        let members = match asked {
            Some(m) => Some(m),
            None => members_of(group).await,
        };
        if let Some(members) = members {
            if who(ui).as_deref() == Some(id) {
                let line = model::no_route_line(&c.name, &members).filter(|_| c.open());
                ui.chat.no_route.set_text(line.as_deref().unwrap_or(""));
                ui.chat.no_route.set_visible(line.is_some());
                draw_members(ui, &c, &members);
            }
        }
    } else if let Ok(v) = service::asked(iface::ContactsArgs::new()).await {
        if who(ui).as_deref() != Some(id) {
            return;
        }
        let theirs = v
            .contacts
            .iter()
            .find(|x| c.chat == ChatId::Person(x.identity));
        let met: Option<model::Met> = theirs.and_then(|x| x.met.as_ref()).map(Into::into);
        ui.chat
            .met
            .set_text(&met.map(|m| m.line()).unwrap_or_default());
        // Their guardians gave them back who they are: said once, quietly,
        // under their name, the wait and the day (local) from the fields.
        let recovered = theirs.and_then(|x| {
            model::recovered_line(
                &c.name,
                x.recovered.as_deref(),
                x.recovered_seen,
                x.recovered_delay,
            )
        });
        ui.chat
            .recovered
            .set_text(recovered.as_deref().unwrap_or(""));
        ui.chat.recovered.set_visible(recovered.is_some());
        // How their messages of a removed device are marked (D212).
        let was = theirs.is_some_and(|x| x.recovered.is_some());
        ui.state
            .borrow_mut()
            .after_loss
            .recovered
            .insert(id.to_owned(), was);
        // Guardians this device had not seen before the recovery came: no
        // longer quiet, so that the person checks with them another way.
        let new_guardians = theirs.is_some_and(|x| x.recovered_new_guardians == Some(true));
        if new_guardians {
            ui.chat.recovered.remove_css_class("dim-label");
            ui.chat.recovered.add_css_class("warning");
        } else {
            ui.chat.recovered.add_css_class("dim-label");
            ui.chat.recovered.remove_css_class("warning");
        }
        // Their device speaks a Cardinal this one cannot read: the
        // service's sentence, plainly, until they sync.
        let unreadable = theirs.and_then(|x| model::said_text(x.unreadable.as_deref()));
        ui.chat
            .unreadable
            .set_text(unreadable.as_deref().unwrap_or(""));
        ui.chat.unreadable.set_visible(unreadable.is_some());
        // Someone this device knows to be contested or frozen, in the
        // service's words; and one the device this person met them
        // through was removed from, in D199's.
        let mut known = c.clone();
        if let Some(x) = theirs {
            known.untrusted = x.untrusted.clone().or(known.untrusted);
            known.met_device_removed = x.met_device_removed == Some(true);
        }
        let trust: Vec<String> = known
            .untrusted_line()
            .into_iter()
            .chain(known.met_device_removed_line())
            .collect();
        ui.chat.trust.set_text(&trust.join("\n"));
        ui.chat.trust.set_visible(!trust.is_empty());
        // Whether they can be reached now, plainly (D86).
        let status = service::asked(contact_status(c.chat, id)).await.ok();
        if who(ui).as_deref() == Some(id) {
            draw_reach_now(ui, &c, status.as_ref());
        }
    }
    let at = model::MarkedAt::of(&c);
    let again = model::mark_again(ui.chat.marked.borrow().get(id), &at);
    if again && focused(ui).as_deref() == Some(id) {
        ui.chat.marked.borrow_mut().insert(id.to_owned(), at);
        let _ = service::asked(mark_read(c.chat)).await;
    }
}

fn draw_chat(ui: &Rc<Ui>, c: &Conversation, said: Vec<Message>) {
    let chat = &ui.chat;
    // Another conversation's dividers are not this one's.
    if chat.dividers.borrow().0 != c.id {
        *chat.dividers.borrow_mut() = (c.id.clone(), Vec::new());
    }
    // Which name leads, as the list shows it: the name they give
    // themselves in quotation marks where the person has given none.
    let lead = model::list_lead(c);
    chat.title.set_text(&lead.text());
    clear(&chat.face);
    chat.face.append(&face_of(
        &c.id,
        &c.initial(),
        c.picture.as_deref(),
        32,
        c.is_group(),
    ));
    if !c.is_group() {
        // Calls themselves “Bo”, where the person calls them something
        // else, with Use their own name.
        let theirs = model::list_beneath(c).map(|_| {
            model::Named::theirs(c.suggested.as_deref().unwrap_or_default().trim()).markup()
        });
        chat.their_row.set_subtitle(theirs.as_deref().unwrap_or(""));
        chat.their_row.set_visible(theirs.is_some());
        chat.clear_name.set_visible(c.is_own());
        let same = {
            let st = ui.state.borrow();
            let by = model::same_by(&st.conversations);
            model::same_name_line(&c.same_name, &by)
        };
        let same = same.map(|s| glib::markup_escape_text(&s).to_string());
        chat.same_row.set_title(same.as_deref().unwrap_or(""));
        chat.same_row.set_visible(same.is_some());
        let public = c.public_name.clone().unwrap_or_default();
        let (pid, was) = chat.public_named.borrow().clone();
        if pid != c.id || chat.public.text() == was {
            chat.public.set_text(&public);
        }
        *chat.public_named.borrow_mut() = (c.id.clone(), public);
        clear(&chat.picture);
        chat.picture.append(&face_of(
            &c.id,
            &c.initial(),
            c.picture.as_deref(),
            96,
            false,
        ));
        let any = c.picture.is_some();
        let whose = own_picture::whose(&c.name, any, c.own_picture);
        chat.whose_picture.set_text(&whose);
        chat.use_picture
            .set_visible(any && c.own_picture == Some(false));
        // Taken away, theirs shows again, where they give one.
        let (words, says) = match c.their_picture {
            true => (own_picture::THEIRS_AGAIN, own_picture::THEIRS_AGAIN),
            false => ("Remove", "Remove the picture"),
        };
        chat.clear_picture.set_label(words);
        chat.clear_picture.update_property(&[Property::Label(says)]);
        chat.clear_picture
            .set_visible(any && c.own_picture != Some(false));
        chat.hero_name.set_markup(&lead.markup());
        chat.hero_presence.set_text(&c.standing());
        chat.hero_call_box.set_visible(c.open());
        chat.hero_video_box.set_visible(c.open() && video_known());
        chat.hero_files_box.set_visible(true);
        chat.connection_row.set_subtitle(c.connection());
        chat.conn_state.set_text(&format!("{}.", c.connection()));
        chat.reach_through
            .set_title(&format!("Let others reach you through {}", c.name));
        chat.refuse.set_label(&format!("Refuse {}…", c.name));
        chat.help_back
            .set_label(&format!("{}…", model::help_back_title(&c.name)));
        chat.introduce
            .set_title(&format!("Introduce {} to…", c.name));
    }
    chat.standing.set_text(&c.standing());
    chat.person.set_visible(!c.is_group());
    chat.group.set_visible(c.is_group());
    if c.is_group() {
        chat.recovered.set_visible(false);
        chat.unreadable.set_visible(false);
        chat.trust.set_visible(false);
    } else {
        chat.no_route.set_visible(false);
    }
    chat.add_people.set_visible(c.admin && c.open());
    chat.keep.set_visible(c.for_call && c.admin && c.open());
    draw_moves(ui, c);
    draw_suite(&chat.suite_row, &chat.move_suite, c);
    draw_suite(&chat.group_suite_row, &chat.group_move_suite, c);
    // A group that ended here is kept to read, and nothing more.
    draw_writing(ui, c);
    // In the header only while the conversation is the page on show.
    let on_chat = ui.stack.visible_child_name().as_deref() == Some("chat");
    chat.call.set_visible(c.open() && on_chat);
    chat.video_call
        .set_visible(c.open() && video_known() && on_chat);
    chat.leave.set_visible(c.open());
    chat.start_fresh
        .set_visible(c.is_group() && c.open() && c.role.as_deref() == Some("owner"));
    draw_handing(ui, c);
    let about_what = if c.is_group() {
        "Group details"
    } else {
        "Details"
    };
    chat.about.set_tooltip_text(Some("Details"));
    chat.about.update_property(&[Property::Label(about_what)]);
    chat.shared.set_visible(true);
    let row = if c.is_group() {
        &chat.group_shared_row
    } else {
        &chat.shared_row
    };
    row.set_subtitle(&model::shared_files_line(c));
    let shared_says = format!("Files shared with {}", c.name);
    chat.shared.set_tooltip_text(Some(&shared_says));
    chat.shared
        .update_property(&[Property::Label(&shared_says)]);
    chat.call.set_tooltip_text(Some(if c.is_group() {
        "Call everyone"
    } else {
        "Call"
    }));
    let video_says = if c.is_group() {
        "Video call with everyone"
    } else {
        "Video call"
    };
    chat.video_call.set_tooltip_text(Some(video_says));
    chat.video_call
        .update_property(&[Property::Label(video_says)]);
    chat.entry
        .set_placeholder_text(Some(&format!("Message {}", c.name)));
    chat.panel_title.set_text(&format!("About {}", c.name));
    let (id, was) = chat.named.borrow().clone();
    if id != c.id || chat.name.text() == was {
        chat.name.set_text(&c.name);
    }
    *chat.named.borrow_mut() = (c.id.clone(), c.name.clone());
    chat.told_nothing.set_text(&format!(
        "These choices stay on your own devices. {} is told nothing.",
        c.name
    ));
    ui.state.borrow_mut().drawing = true;
    chat.direct.set_active(c.trusted);
    chat.hosts_only.set_active(!c.trusted);
    if !c.is_group() {
        draw_hosts(ui, c);
        draw_hosting_of(ui, c);
    }
    show_on(&chat.reach_through, c.introductions);
    // A yes that waits is still the person's yes.
    chat.share_here
        .set_active(c.reach.shared || c.reach.waiting);
    let waits = c.reach.waits(&c.name);
    chat.share_waits.set_text(waits.as_deref().unwrap_or(""));
    chat.share_waits.set_visible(waits.is_some());
    let names = friends_named(ui, &c.name);
    chat.share_names.set_text(names.as_deref().unwrap_or(""));
    chat.share_names.set_visible(names.is_some());
    // Shown only where there is one to share; and where it is shared or
    // waits, so that it can be stopped.
    chat.sharing
        .set_visible(c.reach.can_share() || c.reach.shared || c.reach.waiting);
    // Only to its owner and admins, as the service says it.
    if let Some(list) = chat.introduce_unasked.parent() {
        list.set_visible(c.is_group() && c.introduce_unasked.is_some());
    }
    show_on(&chat.introduce_unasked, c.introduce_unasked.unwrap_or(true));
    ui.state.borrow_mut().drawing = false;

    let said = with_those_read(chat, said);
    chat.empty.set_visible(said.is_empty());
    let (mut came, mut older_came) = (false, false);
    // A copy's card changes with its message the same: as it is fetched.
    let copies: Vec<_> = said
        .iter()
        .filter_map(|m| asking_ui::drawn_from(ui, m))
        .collect();
    let copies_same = chat.copies_drawn.replace(copies.clone()) == copies;
    if !copies_same || chat.shown.borrow().as_ref() != Some(&said) {
        // Changed in place, message by message, so that the keyboard and a
        // screen reader stay where they were. The cards go back in after.
        for w in chat.host_cards.borrow_mut().drain(..) {
            if w.parent().as_ref() == Some(chat.messages.upcast_ref()) {
                chat.messages.remove(&w);
            }
        }
        let now = glib::DateTime::now_local().expect("the time");
        let size = ui.state.borrow().text_size;
        let from = drawn_from(ui, &said);
        // Those no longer here go first: the oldest, as the newest page moves
        // on, would otherwise have every row after it made again.
        let here: std::collections::HashSet<String> =
            said[from..].iter().map(|m| hex(&m.id)).collect();
        let mut child = chat.messages.first_child();
        while let Some(w) = child {
            child = w.next_sibling();
            if !here.contains(w.widget_name().as_str()) {
                chat.messages.remove(&w);
            }
        }
        let mut rows = 0;
        let mut child = chat.messages.first_child();
        for (i, m) in said.iter().enumerate().skip(from) {
            let key = message_row_key(ui, &said, i, &c.name, size);
            let same = child
                .as_ref()
                .is_some_and(|w| w.widget_name() == hex(&m.id));
            if same && child.as_ref().is_some_and(|w| widget_key(w) == key) {
                child = child.and_then(|w| w.next_sibling());
                continue;
            }
            rows += 1;
            let w = message_widget(ui, m, &said, &c.name, &now);
            set_widget_key(w.upcast_ref(), key);
            let at = child.as_ref().map_or(-1, row_index);
            chat.messages.insert(&w, at);
            if same {
                let old = child.take().unwrap();
                child = old.next_sibling();
                let focus = gtk::prelude::GtkWindowExt::focus(&ui.window)
                    .is_some_and(|f| f == old || f.is_ancestor(&old));
                chat.messages.remove(&old);
                if focus {
                    w.grab_focus();
                }
            }
        }
        while let Some(w) = child {
            child = w.next_sibling();
            chat.messages.remove(&w);
        }
        times::now(|| format!("rows {rows}"));
        *chat.shown.borrow_mut() = Some(said);
        *chat.host_cards_drawn.borrow_mut() = None;
        // What stands above the rest may have changed as it got older
        // messages before it: what is read stays in view.
        older_came = from > chat.undrawn.replace(from);
        came = true;
    }
    // A later part with no message shown yet: its divider after the last.
    clear(&chat.moved_end);
    let after: Vec<model::PartDivider> = chat
        .dividers
        .borrow()
        .1
        .iter()
        .filter(|d| d.before.is_none())
        .cloned()
        .collect();
    for d in &after {
        chat.moved_end.append(&divider_widget(d));
    }
    chat.moved_end.set_visible(!after.is_empty());
    if !c.is_group() {
        draw_host_cards(ui, c);
    }
    if came && (chat.pinned.get() || older_came) {
        keep_below(ui);
    }
    fill(ui, &c.id);
}

/// The newest messages, `said`, after those still shown that came before
/// them, where the person reads further up: what they read does not go as
/// more arrives.
fn with_those_read(chat: &Chat, said: Vec<Message>) -> Vec<Message> {
    let shown = chat.shown.borrow();
    let Some(shown) = shown.as_ref().filter(|_| !chat.pinned.get()) else {
        return said;
    };
    let before = said
        .first()
        .and_then(|m| shown.iter().position(|o| o.id == m.id))
        .unwrap_or(0);
    if before == 0 {
        return said;
    }
    shown[..before].iter().cloned().chain(said).collect()
}

/// The first of `said` to have a row: the oldest that has one, or, where
/// none has, as with a conversation just opened, the first of the newest
/// that fill the view.
fn drawn_from(ui: &Ui, said: &[Message]) -> usize {
    let chat = &ui.chat;
    let at = |id: &str| said.iter().position(|m| hex(&m.id) == id);
    let mut has = (None, None);
    let mut child = chat.messages.first_child();
    while let Some(w) = child {
        child = w.next_sibling();
        if let Some(i) = at(&w.widget_name()) {
            has = (Some(has.0.map_or(i, |h: usize| h.min(i))), Some(i));
        }
    }
    match has {
        // So many came since that drawing them all would be felt: as if
        // just opened, but for someone reading further up.
        (Some(_), Some(last)) if chat.pinned.get() && said.len() - last > MANY_NEW => {}
        (Some(first), _) => return first,
        _ => {}
    }
    let view = match chat.scroller.height() {
        0 => ui.window.height().max(720),
        h => h,
    };
    let large = f64::from(ui.state.borrow().text_size) / 100.0;
    let mut left = f64::from(view) * 1.25;
    let mut from = said.len();
    while from > 0 && (left > 0.0 || said.len() - from < 4) {
        from -= 1;
        left -= height_about(&said[from]) as f64 * large;
    }
    from
}

/// More new messages than this are drawn as a conversation opened afresh.
const MANY_NEW: usize = 24;

/// About how tall a message is at the least, in pixels at the usual text
/// size: to draw enough of them to fill the view, not to place any.
fn height_about(m: &Message) -> usize {
    let lines: usize = m.text.lines().map(|l| 1 + l.chars().count() / 90).sum();
    24 + 17 * lines + 40 * m.attachments.len()
}

/// No more of the messages without rows are drawn: what they were of has
/// been left.
fn stop_filling(ui: &Ui) {
    ui.chat.filling.set(ui.chat.filling.get() + 1);
    ui.chat.undrawn.set(0);
}

/// Draws the rows of the messages that have none, the newest of them
/// first, a few at a time while the window has nothing else to do, above
/// those there are, which do not move in the view.
fn fill(ui: &Rc<Ui>, id: &str) {
    let chat = &ui.chat;
    let gen = chat.filling.get() + 1;
    chat.filling.set(gen);
    if chat.undrawn.get() == 0 {
        return;
    }
    // Once what is drawn already has been shown.
    let (u, id) = (ui.clone(), id.to_owned());
    let frames = Cell::new(0);
    chat.scroller.add_tick_callback(move |_, _| {
        if u.chat.filling.get() != gen {
            return glib::ControlFlow::Break;
        }
        frames.set(frames.get() + 1);
        if frames.get() < 2 {
            return glib::ControlFlow::Continue;
        }
        let (u, id) = (u.clone(), id.clone());
        glib::idle_add_local(move || {
            if u.chat.filling.get() != gen || !fill_some(&u, &id) {
                return glib::ControlFlow::Break;
            }
            glib::ControlFlow::Continue
        });
        glib::ControlFlow::Break
    });
}

/// How long one turn of [`fill`] builds rows for before it lets the window
/// draw and answer the person.
const FILL_FOR: std::time::Duration = std::time::Duration::from_millis(1);

/// Draws some more rows at the top: whether any are left to draw.
fn fill_some(ui: &Rc<Ui>, id: &str) -> bool {
    let chat = &ui.chat;
    let Some(c) = person(ui, id).filter(|_| who(ui).as_deref() == Some(id)) else {
        return false;
    };
    let began = std::time::Instant::now();
    let said = chat.shown.borrow().clone().unwrap_or_default();
    let now = glib::DateTime::now_local().expect("the time");
    let size = ui.state.borrow().text_size;
    let mut from = chat.undrawn.get().min(said.len());
    while from > 0 && began.elapsed() < FILL_FOR {
        from -= 1;
        let w = message_widget(ui, &said[from], &said, &c.name, &now);
        let key = message_row_key(ui, &said, from, &c.name, size);
        set_widget_key(w.upcast_ref(), key);
        chat.messages.insert(&w, 0);
    }
    chat.undrawn.set(from);
    if !c.is_group() {
        draw_host_cards(ui, &c);
    }
    keep_below(ui);
    if from > 0 {
        return true;
    }
    // All of it shown and the view still not full, or the person at its
    // top already: the page before it.
    let a = chat.scroller.vadjustment();
    let full = a.upper() > a.page_size() + 24.0;
    if !full || (!chat.pinned.get() && a.value() < 1.0) {
        ask_older(ui);
    }
    false
}

/// Rows have gone in above those in view: how tall they all are now is
/// worked out, and the view is put where what was at its bottom still is,
/// before anything is drawn. Told only as it is laid out, it would be
/// drawn once in the wrong place.
fn keep_below(ui: &Ui) {
    let scroller = &ui.chat.scroller;
    let Some(view) = scroller.child().and_downcast::<gtk::Viewport>() else {
        return;
    };
    let a = scroller.vadjustment();
    let page = a.page_size();
    let Some(all) = view.child().filter(|_| view.width() > 0 && page >= 1.0) else {
        return;
    };
    let below = if ui.chat.pinned.get() {
        0.0
    } else {
        (a.upper() - page - a.value()).max(0.0)
    };
    let measuring = times::start();
    let (tall, ..) = all.measure(gtk::Orientation::Vertical, view.width());
    measuring.done(|| "measured".to_owned());
    let upper = f64::from(tall).max(page);
    a.configure(
        upper - page - below,
        a.lower(),
        upper,
        a.step_increment(),
        a.page_increment(),
        page,
    );
}

/// The field to write in, or in its place, for a reader, that they cannot
/// write; nothing in a group that ended here.
fn draw_writing(ui: &Rc<Ui>, c: &Conversation) {
    let chat = &ui.chat;
    let reader = c.reader() || {
        let (id, role) = &*chat.my_role.borrow();
        c.role.is_none() && *id == c.id && role == "reader"
    };
    chat.compose.set_visible(c.open() && !reader);
    chat.reading.set_text(&model::reader_line(&c.name));
    chat.reading.set_visible(c.open() && reader);
}

/// Under a group's name, in the service's terms: that it moved on and
/// carries on here, or ended here and why; what this person wrote before
/// it moved on that waits, with Post again, or was not posted; and changes
/// of theirs that did not take.
fn draw_moves(ui: &Rc<Ui>, c: &Conversation) {
    let moves = &ui.chat.moves;
    // Its owner moved it on, and needs no note that says only that.
    let owner = {
        let (id, role) = &*ui.chat.my_role.borrow();
        c.role.as_deref() == Some("owner") || (*id == c.id && role == "owner")
    };
    // Drawn again only when it changes: a button made again as it is
    // pressed would not be pressed.
    let key = format!(
        "{}{owner}{:?}{:?}{}{}{:?}{:?}{:?}{:?}{:?}{:?}{:?}{:?}{:?}",
        c.id,
        c.ended_line(),
        c.moved_line(),
        c.moved_note(),
        c.confirm_move(),
        c.moves_to_confirm(),
        c.moves_confirmed_to(),
        c.did_not_stand_lines(&gone_device(ui)),
        c.not_posted_line(),
        c.held_back_line(),
        c.frozen,
        c.refused_standing(),
        c.moved_by_frozen_line(),
        c.carried_by_line(),
    );
    if widget_key(moves.upcast_ref()) == key {
        return;
    }
    set_widget_key(moves.upcast_ref(), key);
    clear(moves);
    let mut any = false;
    if let Some(line) = c.ended_line() {
        moves.append(&label(&line, &["dim-label", "small"]));
        any = true;
    }
    // Whom the people here can trust, as the service says: members who can
    // no longer be trusted, with Take them out for the owner (clients.md);
    // a move by an owner who can no longer be trusted; what was put here
    // that this person's devices could not check; and how many people they
    // refused are in it.
    if let Some(group) = c.group.filter(|_| c.open()) {
        let mine = if owner {
            Some("owner")
        } else {
            c.role.as_deref()
        };
        for f in &c.frozen {
            let lines = model::frozen_lines(f);
            let note = row(8);
            let says = label(&lines.join(" "), &["warning", "small"]);
            says.set_hexpand(true);
            note.append(&says);
            if model::offers_take_them_out(mine, f) {
                let out = gtk::Button::with_label(model::TAKE_THEM_OUT);
                out.set_valign(gtk::Align::Center);
                out.update_property(&[Property::Label(&format!(
                    "{}: {}",
                    model::TAKE_THEM_OUT,
                    f.name
                ))]);
                let (u, f, name) = (ui.clone(), f.clone(), c.name.clone());
                out.connect_clicked(move |_| take_frozen_out(&u, &group, &name, &f));
                note.append(&out);
            }
            moves.append(&note);
            any = true;
        }
    }
    let trust = c
        .moved_by_frozen_line()
        .into_iter()
        .chain(c.carried_by_line())
        .chain(c.refused_standing());
    for line in trust {
        moves.append(&label(&line, &["warning", "small"]));
        any = true;
    }
    // Who moved it and what that changed, with OK, which the service
    // keeps for every device of the person's.
    match (c.moved_line(), c.group) {
        (Some(line), Some(group)) if c.moved_note() => {
            let confirm = c.confirm_move();
            // A question's two answers stand under it: beside it they leave
            // it no room on a narrow window.
            let note = if confirm { column(2) } else { row(8) };
            let says = label(&line, &["dim-label", "small"]);
            says.set_hexpand(true);
            note.append(&says);
            let answers = row(8);
            note.append(&answers);
            // A group handed on by another of the person's devices is asked
            // about: Yes keeps it, and No says what undoes it (D334).
            let words = if confirm {
                model::WAS_ME
            } else {
                model::MOVED_SEEN
            };
            let ok = gtk::Button::with_label(words);
            ok.add_css_class("flat");
            ok.set_valign(gtk::Align::Center);
            let what = if confirm { model::WAS_ME } else { "Seen" };
            ok.update_property(&[Property::Label(&format!("{what}: {line}"))]);
            let u = ui.clone();
            // exactly the moves this note shows: one that comes after it
            // was drawn is not confirmed by this OK
            let shown = c.moves_to_confirm();
            // and where each went, as the service names a move by both
            let went = c.moves_confirmed_to();
            ok.connect_clicked(move |b| {
                b.set_sensitive(false);
                let (u, group, shown, went) = (u.clone(), group, shown.clone(), went.clone());
                glib::spawn_future_local(async move {
                    // The OK to a move another of their devices made keeps
                    // it, whatever becomes of that device.
                    let done = if confirm {
                        service::asked(confirm_moves(&group, &shown, &went))
                            .await
                            .map(drop)
                    } else {
                        service::asked(moved_seen(&group)).await.map(drop)
                    };
                    if let Err(e) = done {
                        say(&u, &e, None);
                    }
                    set_widget_key(u.chat.moves.upcast_ref(), String::new());
                    refresh(&u);
                });
            });
            answers.append(&ok);
            if confirm {
                let no = gtk::Button::with_label(model::WAS_NOT_ME);
                no.add_css_class("flat");
                no.set_valign(gtk::Align::Center);
                no.update_property(&[Property::Label(&format!("{}: {line}", model::WAS_NOT_ME))]);
                let device = c.to_confirm.iter().find_map(|m| m.device.clone());
                let u = ui.clone();
                no.connect_clicked(move |_| {
                    let u2 = u.clone();
                    asking(
                        &u,
                        "That wasn't you?",
                        &model::not_me_handed_says(device.as_deref()),
                        None,
                        "Your devices",
                        false,
                        move || show(&u2, View::Devices),
                    );
                });
                answers.append(&no);
            }
            moves.append(&note);
            any = true;
        }
        (Some(line), _) if !owner => {
            moves.append(&label(&line, &["dim-label", "small"]));
            any = true;
        }
        _ => {}
    }
    let lines = c
        .did_not_stand_lines(&gone_device(ui))
        .into_iter()
        .chain(c.not_posted_line());
    for line in lines {
        moves.append(&label(&line, &["dim-label", "small"]));
        any = true;
    }
    // One of them waits for the review, which keeps it or leaves it out.
    if c.change_waits() {
        let b = gtk::Button::with_label(model::REVIEW_IT);
        b.set_halign(gtk::Align::Start);
        let u = ui.clone();
        b.connect_clicked(move |_| open_review(&u));
        moves.append(&b);
        any = true;
    }
    // A hand-on undone with the lost device that made it: theirs still, if
    // the person says so (D334).
    for f in c.hand_ons_fell() {
        let Some(group) = c.group else { continue };
        let note = row(8);
        let says = label(&f.line, &["dim-label", "small"]);
        says.set_hexpand(true);
        note.append(&says);
        let yes = gtk::Button::with_label(model::WAS_ME);
        yes.add_css_class("flat");
        yes.set_valign(gtk::Align::Center);
        yes.update_property(&[Property::Label(&format!("{}: {}", model::WAS_ME, f.line))]);
        let u = ui.clone();
        yes.connect_clicked(move |b| {
            b.set_sensitive(false);
            let u = u.clone();
            glib::spawn_future_local(async move {
                let req = confirm_moves(&group, &[group], &[f.to]);
                if let Err(e) = service::asked(req).await {
                    say(&u, &e, None);
                }
                set_widget_key(u.chat.moves.upcast_ref(), String::new());
                refresh(&u);
            });
        });
        note.append(&yes);
        moves.append(&note);
        any = true;
    }
    if let (Some(line), Some(group)) = (c.held_back_line(), c.group) {
        let waits = row(8);
        let says = label(&line, &["small"]);
        says.set_hexpand(true);
        waits.append(&says);
        let again = gtk::Button::with_label(model::SEND_AGAIN);
        again.set_valign(gtk::Align::Center);
        let u = ui.clone();
        again.connect_clicked(move |b| {
            b.set_sensitive(false);
            let u = u.clone();
            glib::spawn_future_local(async move {
                if let Err(e) = service::asked(post_again(&group)).await {
                    say(&u, &e, None);
                }
                set_widget_key(u.chat.moves.upcast_ref(), String::new());
                refresh(&u);
            });
        });
        waits.append(&again);
        moves.append(&waits);
        any = true;
    }
    moves.set_visible(any);
}

/// Whether a person is told where this person's always-on devices are,
/// and each one named to them, with a way to take it out. Drawn while
/// `drawing` is set.
fn draw_hosts(ui: &Rc<Ui>, c: &Conversation) {
    let chat = &ui.chat;
    let have = !ui.state.borrow().always_on.is_empty();
    let r = &c.reach;
    let something = have || r.shared || r.waiting || r.said_no || !r.named.is_empty();
    chat.hosts.set_visible(c.reach_said && something);
    if let Some(l) = chat.tell_where.child().and_downcast::<gtk::Label>() {
        l.set_text(&model::tell_where(&c.name));
    }
    chat.tell_where
        .set_active((r.shared || r.waiting || !r.named.is_empty()) && !r.said_no);
    chat.said_no.set_visible(r.said_no);
    clear(&chat.named_list);
    for device in &r.named {
        let line = row(8);
        let name = one_line(device, &[]);
        name.set_hexpand(true);
        line.append(&name);
        let out = gtk::Button::with_label("Take out");
        out.add_css_class("flat");
        out.update_property(&[Property::Label(&format!("Take {device} out"))]);
        let (u, device) = (ui.clone(), device.clone());
        out.connect_clicked(move |_| take_out(&u, &device));
        line.append(&out);
        chat.named_list.append(&line);
    }
}

/// The person says yes or no, for the one shown, to telling them where
/// their always-on devices are (D75).
fn tell_where(ui: &Rc<Ui>, yes: bool) {
    if ui.state.borrow().drawing {
        return;
    }
    let Some(id) = who(ui) else { return };
    let setting = if yes { "name-hosts" } else { "no-hosts" };
    let req = contact_setting(who_ref(ui, &id), setting);
    hosts_request(ui, req, None);
}

/// Takes one always-on device out, for the one shown.
fn take_out(ui: &Rc<Ui>, device: &str) {
    let Some(id) = who(ui) else { return };
    let req = no_host(who_ref(ui, &id), device);
    hosts_request(ui, req, Some(device.to_owned()));
}

fn hosts_request(ui: &Rc<Ui>, req: iface::ContactArgs, device: Option<String>) {
    let Some(id) = who(ui) else { return };
    let name = person(ui, &id).map(|c| c.name).unwrap_or_default();
    let ui = ui.clone();
    glib::spawn_future_local(async move {
        match service::asked(req).await {
            Ok(v) => {
                let named = v.named.as_deref().unwrap_or_default();
                if let Some(line) = model::named_line(named, &name, device.as_deref()) {
                    say(&ui, &line, None);
                }
            }
            Err(e) => say(&ui, &e, None),
        }
        refresh(&ui);
    });
}

/// Empties a box whose buttons may have the keyboard, the one just clicked
/// or the one a dialog gave it back to: the window is let go of it first,
/// so that it does not hold on to a button that is gone.
fn clear_unfocused(ui: &Rc<Ui>, b: &gtk::Box) {
    if let Some(f) = gtk::prelude::GtkWindowExt::focus(&ui.window) {
        if f.is_ancestor(b) {
            gtk::prelude::GtkWindowExt::set_focus(&ui.window, None::<&gtk::Widget>);
        }
    }
    clear(b);
}

/// Under "How your devices reach them": whether they can be reached now,
/// and whether this device keeps in touch with them as a neighbour, as
/// `contact-status` says (D86); nothing from a service that cannot say.
fn draw_reach_now(ui: &Rc<Ui>, c: &Conversation, status: Option<&iface::ContactStatusReply>) {
    let chat = &ui.chat;
    let line = status.map(|s| model::reach_now_line(&s.devices, s.looking));
    chat.reach_now.set_text(line.as_deref().unwrap_or(""));
    chat.reach_now.set_visible(line.is_some());
    let neighbour = status.and_then(|s| model::neighbour_line(&s.devices, &c.name));
    chat.neighbour.set_text(neighbour.as_deref().unwrap_or(""));
    chat.neighbour.set_visible(neighbour.is_some());
}

/// On a trusted contact's page: hosting them, or being hosted by them
/// (D87), with what can be done; Host them… otherwise, greyed with why
/// where none of this person's devices can host anyone now.
fn draw_hosting_of(ui: &Rc<Ui>, c: &Conversation) {
    let chat = &ui.chat;
    let list = ui.state.borrow().hosting.clone();
    // Drawn again only when it changes: a button clicked, or one a dialog
    // goes back to, stays where it is.
    let key = (
        c.id.clone(),
        c.name.clone(),
        c.trusted,
        c.open(),
        list.clone(),
        ui.state.borrow().storing.clone(),
    );
    if chat.hosting_drawn.borrow().as_ref() == Some(&key) {
        return;
    }
    *chat.hosting_drawn.borrow_mut() = Some(key);
    clear_unfocused(ui, &chat.hosting_list);
    let Some(list) = list else {
        chat.hosting.set_visible(false);
        return;
    };
    let mine = list.hosts(&c.id).cloned();
    let theirs = list.hosted_by(&c.id).cloned();
    // Only a trusted contact can be hosted; what stands is shown whatever.
    let any = mine.is_some() || theirs.is_some();
    chat.hosting.set_visible(c.open() && (c.trusted || any));
    for h in theirs.iter().chain(mine.iter()) {
        chat.hosting_list.append(&hosting_card(ui, h, &list));
    }
    // Keeping in touch, one level up: a line per direction, each leading
    // to Connection, where the details and End are; and the offer.
    while let Some(r) = chat.hosting_rows.row_at_index(0) {
        if r == *chat.introduce.upcast_ref::<gtk::ListBoxRow>() {
            break;
        }
        chat.hosting_rows.remove(&r);
    }
    let mut at = 0;
    for h in theirs.iter().chain(mine.iter()) {
        let r = adw::ActionRow::builder()
            .title(h.line())
            .activatable(true)
            .build();
        r.set_title_lines(3);
        r.add_prefix(&gtk::Image::from_icon_name("network-server-symbolic"));
        r.add_suffix(&gtk::Image::from_icon_name("go-next-symbolic"));
        let u = ui.clone();
        r.connect_activated(move |_| u.chat.details_nav.push_by_tag("connection"));
        chat.hosting_rows.insert(&r, at);
        at += 1;
    }
    if mine.is_none() && c.trusted && c.open() {
        let why = list.cannot();
        let r = adw::ActionRow::builder()
            .title(model::host_button(&c.name))
            .subtitle(why.clone().unwrap_or_else(|| model::host_tells(&c.name)))
            .activatable(why.is_none())
            .build();
        r.set_subtitle_lines(5);
        r.set_sensitive(why.is_none());
        let (u, c) = (ui.clone(), c.clone());
        r.connect_activated(move |_| host_dialog(&u, &c.id, &c.name, None));
        chat.hosting_rows.insert(&r, at);
        at += 1;
    }
    // Then copies of each other's things (D331).
    for r in storing_ui::person_rows(ui, c) {
        chat.hosting_rows.insert(&r, at);
        at += 1;
    }
}

/// What a hosting is, its quota and what waits, and each device that
/// hosts them with what it gives.
fn hosting_detail(h: &model::Hosting) -> gtk::Box {
    let card = column(6);
    let line = label(&h.line(), &[]);
    line.set_selectable(true);
    card.append(&line);
    if let Some(q) = h.quota_line() {
        let l = label(&q, &["dim-label", "small"]);
        l.set_selectable(true);
        card.append(&l);
    }
    if let Some(w) = h.waiting_line() {
        let l = label(&w, &["dim-label", "small"]);
        l.set_selectable(true);
        card.append(&l);
    }
    // Each device that hosts them, with what it gives (D87).
    for dv in &h.serving {
        let l = label(&dv.line(), &["dim-label", "small"]);
        l.set_selectable(true);
        card.append(&l);
    }
    card
}

/// One hosting, as the page of the person and the list in Settings show
/// it: what it is, its quota and what waits; for an offer to this person,
/// what the host sees, with Accept and Decline; for this person's own,
/// Change… and End; and End for one accepted from them.
fn hosting_card(ui: &Rc<Ui>, h: &model::Hosting, list: &model::HostingList) -> gtk::Box {
    let card = hosting_detail(h);
    let buttons = row(8);
    if !h.mine && !h.accepted {
        let sees = label(&h.sees, &["small"]);
        sees.set_selectable(true);
        card.append(&sees);
        let yes = gtk::Button::with_label(model::HOST_ACCEPT);
        yes.add_css_class("suggested-action");
        yes.update_property(&[Property::Label(&format!("Accept {}'s offer", h.name))]);
        let (u, who, name) = (ui.clone(), h.who.clone(), h.name.clone());
        yes.connect_clicked(move |b| {
            b.set_sensitive(false);
            host_accept(&u, &who, &name, None);
        });
        buttons.append(&yes);
        let no = gtk::Button::with_label(model::HOST_DECLINE);
        let (u, who, name) = (ui.clone(), h.who.clone(), h.name.clone());
        no.connect_clicked(move |b| {
            b.set_sensitive(false);
            host_end(&u, &who, model::host_declined(&name), None);
        });
        buttons.append(&no);
    } else {
        if h.mine {
            let change = gtk::Button::with_label(model::HOST_CHANGE);
            change.update_property(&[Property::Label(&format!(
                "Change what you keep for {}",
                h.name
            ))]);
            let (u, h2) = (ui.clone(), h.clone());
            change.connect_clicked(move |_| host_dialog(&u, &h2.who, &h2.name, Some(h2.clone())));
            // Only while one of this person's devices can still host.
            change.set_sensitive(!list.devices.is_empty());
            buttons.append(&change);
        }
        let end = gtk::Button::with_label(model::HOST_END);
        end.add_css_class("destructive-action");
        end.update_property(&[Property::Label(&format!("End hosting with {}", h.name))]); // technical: Connection
        let (u, h2) = (ui.clone(), h.clone());
        end.connect_clicked(move |_| {
            let (u2, who, name) = (u.clone(), h2.who.clone(), h2.name.clone());
            asking(
                &u,
                &model::host_end_title(&h2),
                &model::host_end_says(&h2),
                None,
                model::HOST_END,
                true,
                move || host_end(&u2, &who, model::host_ended(&name, h2.mine), None),
            );
        });
        buttons.append(&end);
    }
    card.append(&buttons);
    card
}

/// Where this window keeps the hosting cards of one person's data.
fn host_cards_at(whose: &str) -> std::path::PathBuf {
    let name: String = whose.chars().filter(char::is_ascii_alphanumeric).collect();
    glib::user_data_dir()
        .join(crate::DIR)
        .join(format!("host-cards-{name}.json"))
}

fn keep_host_cards(whose: &str, cards: &[model::HostCard]) {
    let at = host_cards_at(whose);
    if let Some(dir) = at.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let _ = std::fs::write(at, model::write_host_cards(cards));
}

/// Folds what `hosting` lists into the cards, kept; an offer to this person
/// new here is told of, as a message is.
/// The same for what `storing` lists.
fn fold_host_cards(
    ui: &Rc<Ui>,
    me: &str,
    list: &model::HostingList,
    storing: Option<&iface::StoringReply>,
    people: &[Conversation],
) {
    let known = {
        let mut st = ui.state.borrow_mut();
        if st.host_cards_whose.as_deref() != Some(me) {
            st.host_cards = std::fs::read_to_string(host_cards_at(me))
                .map(|t| model::read_host_cards(&t))
                .unwrap_or_default();
            st.host_cards_whose = Some(me.to_owned());
        }
        st.host_cards.clone()
    };
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0);
    // From the service where it gives each hosting's times and place, the
    // same on every device; else as this device saw them.
    let (things, mail): (Vec<_>, Vec<_>) = known.iter().cloned().partition(|c| c.things.is_some());
    let (mut cards, mut new) = match model::cards_from_service(list, me) {
        Some(cards) => {
            let new = model::new_offers(&mail, &cards);
            (cards, new)
        }
        None => model::fold_host_cards(&mail, list, now),
    };
    let stored = storing.map_or(things, |l| model::cards_from_storing(l, me));
    new.extend(model::new_offers(&known, &stored));
    cards.extend(stored);
    if cards != known {
        keep_host_cards(me, &cards);
        ui.state.borrow_mut().host_cards = cards;
    }
    for offer in new {
        let conversation = people
            .iter()
            .find(|c| !c.is_group() && offer.is(&c.id))
            .map(|c| c.id.clone());
        if let Some(conversation) = conversation {
            ui.notices
                .borrow_mut()
                .host_offer(&conversation, &offer.told());
        }
    }
}

/// The hosting cards of the conversation with a person, each among the
/// messages where it came; drawn again only when it or the messages change.
fn draw_host_cards(ui: &Rc<Ui>, c: &Conversation) {
    let chat = &ui.chat;
    let cards: Vec<model::HostCard> = model::host_cards_of(&ui.state.borrow().host_cards, &c.id)
        .into_iter()
        .cloned()
        .collect();
    if cards.is_empty() && chat.host_cards.borrow().is_empty() {
        *chat.host_cards_drawn.borrow_mut() = None;
        return;
    }
    let said = chat.shown.borrow().clone().unwrap_or_default();
    // A card among messages that have no rows yet comes with them.
    let undrawn = chat.undrawn.get();
    let cards: Vec<model::HostCard> = cards
        .into_iter()
        .filter(|card| undrawn == 0 || model::card_place_of(&said, card) >= undrawn)
        .collect();
    let key = (
        c.id.clone(),
        cards.clone(),
        said.iter().map(|m| hex(&m.id)).collect::<Vec<_>>(),
    );
    if chat.host_cards_drawn.borrow().as_ref() == Some(&key) {
        return;
    }
    *chat.host_cards_drawn.borrow_mut() = Some(key);
    if let Some(f) = gtk::prelude::GtkWindowExt::focus(&ui.window) {
        if chat
            .host_cards
            .borrow()
            .iter()
            .any(|w| f.is_ancestor(w) || &f == w)
        {
            gtk::prelude::GtkWindowExt::set_focus(&ui.window, None::<&gtk::Widget>);
        }
    }
    for w in chat.host_cards.borrow_mut().drain(..) {
        if w.parent().as_ref() == Some(chat.messages.upcast_ref()) {
            chat.messages.remove(&w);
        }
    }
    // The messages' own widgets, in order, before any card goes in.
    let mut shown = Vec::new();
    let mut child = chat.messages.first_child();
    while let Some(w) = child {
        child = w.next_sibling();
        shown.push(w);
    }
    let mut last: Option<(usize, gtk::Widget)> = None;
    let of: Vec<&model::HostCard> = cards.iter().collect();
    for (i, card) in cards.iter().enumerate() {
        let place = (model::card_place_of(&said, card) - undrawn).min(shown.len());
        let after = match &last {
            Some((p, w)) if *p == place => Some(w.clone()),
            _ => place.checked_sub(1).map(|i| shown[i].clone()),
        };
        let w = card_row(&host_card_widget(ui, card, model::card_live(&of, i)));
        let at = after.as_ref().map_or(0, |a| row_index(a) + 1);
        chat.messages.insert(&w, at);
        let w = w.upcast::<gtk::Widget>();
        last = Some((place, w.clone()));
        chat.host_cards.borrow_mut().push(w);
    }
    if !cards.is_empty() {
        chat.empty.set_visible(false);
    }
}

/// One hosting card (design language §2). Only the newest of its
/// relationship, while it waits for an answer, is live: for the person
/// offered, an icon, the offer, and Accept, Decline and More info. Every
/// other is a one-line system entry, centred, with its time ("You offered
/// to keep Maria's messages · Waiting" on the host's side), which opens
/// More info while what it tells of stands.
fn host_card_widget(ui: &Rc<Ui>, card: &model::HostCard, live: bool) -> gtk::Widget {
    let now = glib::DateTime::now_local().unwrap_or_else(|_| glib::DateTime::now_utc().unwrap());
    if !(live && card.asks()) {
        let says = card.line_at(&now);
        let line = label(&says, &["system-line"]);
        line.set_justify(gtk::Justification::Center);
        line.set_xalign(0.5);
        if card.stands() {
            let b = gtk::Button::new();
            b.set_child(Some(&line));
            b.add_css_class("flat");
            b.add_css_class("system-line-button");
            b.set_halign(gtk::Align::Center);
            b.set_tooltip_text(Some("Details"));
            b.update_property(&[Property::Label(&says)]);
            let (u, card2) = (ui.clone(), card.clone());
            b.connect_clicked(move |_| more_info(&u, &card2));
            note_words(&b, &says);
            return b.upcast();
        }
        line.set_halign(gtk::Align::Center);
        margins(&line, 4, 12);
        return line.upcast();
    }
    let b = column(10);
    b.add_css_class("card");
    b.add_css_class("host-card");
    b.set_halign(gtk::Align::Center);
    margins(&b, 6, 12);
    let top = row(12);
    let icon = gtk::Image::from_icon_name("network-server-symbolic");
    icon.set_pixel_size(24);
    icon.set_valign(gtk::Align::Start);
    icon.set_accessible_role(gtk::AccessibleRole::Presentation);
    top.append(&icon);
    let line = label(&card.line(), &["host-card-text"]);
    line.set_max_width_chars(46);
    line.set_hexpand(true);
    top.append(&line);
    b.append(&top);
    // What their devices see of the person's things, before the yes.
    if let Some(t) = &card.things {
        icon.set_icon_name(Some("drive-multidisk-symbolic"));
        let sees = label(&t.sees, &["dim-label", "small"]);
        sees.set_max_width_chars(52);
        sees.set_selectable(true);
        sees.set_focusable(false);
        b.append(&sees);
    }
    let failed = label("", &["error", "small"]);
    failed.set_visible(false);
    // Small enough to sit in one row on a phone-sized window.
    let buttons = row(6);
    buttons.set_halign(gtk::Align::End);
    let things = card.things.is_some();
    let (yes_says, no_says) = match things {
        true => (crate::storing::YES, crate::storing::NO),
        false => (model::HOST_ACCEPT, model::HOST_DECLINE),
    };
    let yes = gtk::Button::with_label(yes_says);
    yes.add_css_class("suggested-action");
    yes.update_property(&[Property::Label(&format!("Accept {}'s offer", card.name))]);
    let no = gtk::Button::with_label(no_says);
    no.update_property(&[Property::Label(&format!("Decline {}'s offer", card.name))]);
    let more = gtk::Button::with_label(model::HOST_MORE);
    more.add_css_class("flat");
    // An offer to keep a copy says all of it already.
    more.set_visible(!things);
    more.update_property(&[Property::Label(&format!(
        "More info about {}'s offer",
        card.name
    ))]);
    let all = [yes.clone(), no.clone(), more.clone()];
    let fail = {
        let (all, failed) = (all.clone(), failed.clone());
        move |why: String| {
            for b in &all {
                not_busy(b);
            }
            failed.set_text(&why);
            failed.set_visible(true);
        }
    };
    let (u, who, name, a, f) = (
        ui.clone(),
        card.who.clone(),
        card.name.clone(),
        all.clone(),
        fail.clone(),
    );
    yes.connect_clicked(move |b| {
        busy(b, &a);
        let failed: Failed = Some(Box::new(f.clone()));
        match things {
            true => storing_ui::accept(&u, &who, &name, failed),
            false => host_accept(&u, &who, &name, failed),
        }
    });
    let (u, who, name, a, f) = (
        ui.clone(),
        card.who.clone(),
        card.name.clone(),
        all.clone(),
        fail,
    );
    no.connect_clicked(move |b| {
        busy(b, &a);
        let failed: Failed = Some(Box::new(f.clone()));
        match things {
            true => storing_ui::decline(&u, &who, &name, failed),
            false => host_end(&u, &who, model::host_declined(&name), failed),
        }
    });
    let (u, card2) = (ui.clone(), card.clone());
    more.connect_clicked(move |_| more_info(&u, &card2));
    for w in [&more, &no, &yes] {
        buttons.append(w);
    }
    b.append(&buttons);
    b.append(&failed);
    b.upcast()
}

/// The in-flight rule (design language §2, draft 2): the pressed button
/// shows a spinner, and it and the others with it are disabled until the
/// service answers.
fn busy(pressed: &gtk::Button, with: &[gtk::Button]) {
    for b in with {
        b.set_sensitive(false);
    }
    pressed.set_sensitive(false);
    let words = pressed.label().map(|l| l.to_string()).unwrap_or_default();
    // SAFETY: the same type is stolen back under the same key.
    unsafe { pressed.set_data("cardinal-label", words.clone()) };
    let inside = row(6);
    let spinner = gtk::Spinner::new();
    spinner.start();
    inside.append(&spinner);
    inside.append(&gtk::Label::new(Some(&words)));
    pressed.set_child(Some(&inside));
}

/// Gives a button back its words and its use, after [`busy`].
fn not_busy(b: &gtk::Button) {
    // SAFETY: set by `busy` as a String.
    let words: Option<String> = unsafe { b.steal_data("cardinal-label") };
    if let Some(w) = words {
        b.set_label(&w);
    }
    b.set_sensitive(true);
}

/// Words a test clicks a widget by, where it shows none of its own as a
/// button's label (`CARDINAL_UI_PLACES`).
fn note_words(w: &impl IsA<gtk::Widget>, words: &str) {
    // SAFETY: read back as a String by `words_of`.
    unsafe { w.as_ref().set_data("cardinal-words", words.to_owned()) };
}

fn words_of(w: &gtk::Widget) -> Option<String> {
    // SAFETY: set by `note_words` as a String.
    unsafe {
        w.data::<String>("cardinal-words")
            .map(|p| p.as_ref().clone())
    }
}

/// What a card tells of, in a dialog of its own.
fn more_info(ui: &Rc<Ui>, card: &model::HostCard) {
    match card.things {
        Some(_) => storing_ui::agreement(ui, &card.who, card.mine),
        None => host_more_info(ui, card),
    }
}

/// More info on a hosting card (design language §2): a dialog with its own
/// header bar, in plain words: what it gives, the quota and the devices by
/// name, then "What <name> can see" and, folded away, Technical details
/// with the service's own words. Close is all it does: the card answers.
fn host_more_info(ui: &Rc<Ui>, card: &model::HostCard) {
    let list = ui.state.borrow().hosting.clone().unwrap_or_default();
    let Some(h) = list
        .hosting
        .iter()
        .find(|h| !h.ended && h.mine == card.mine && h.is(&card.who))
        .cloned()
    else {
        return;
    };
    let title = format!("Keeping messages with {}", h.name);
    let col = column(12);
    margins(&col, 18, 18);
    let words = |text: &str, classes: &[&str]| {
        let l = label(text, classes);
        l.set_selectable(true);
        // Its lines can be selected, but not given the keyboard, which
        // would select the first of them whole.
        l.set_focusable(false);
        l
    };
    col.append(&words(&h.line(), &[]));
    col.append(&words(&model::host_gives(&h), &[]));
    if let Some(q) = h.quota_line() {
        col.append(&words(&q, &["dim-label"]));
    }
    if let Some(w) = h.waiting_line() {
        col.append(&words(&w, &["dim-label"]));
    }
    if let Some(on) = model::host_devices_line(&h) {
        col.append(&words(&on, &["dim-label"]));
    }
    let sees = gtk::Expander::new(Some(&model::host_sees_title(&h)));
    sees.set_child(Some(&words(&model::host_sees(&h), &[])));
    col.append(&sees);
    // The service's own words, and each device as it says it.
    let tech = column(6);
    for dv in &h.serving {
        tech.append(&words(&dv.line(), &["dim-label", "small"]));
    }
    if !h.sees.is_empty() {
        tech.append(&words(&h.sees, &["dim-label", "small"]));
    }
    if tech.first_child().is_some() {
        let technical = gtk::Expander::new(Some("Technical details"));
        technical.set_child(Some(&tech));
        col.append(&technical);
    }
    let view = adw::ToolbarView::new();
    view.add_top_bar(&adw::HeaderBar::new());
    view.set_content(Some(
        &gtk::ScrolledWindow::builder()
            .hscrollbar_policy(gtk::PolicyType::Never)
            .propagate_natural_height(true)
            .child(&col)
            .build(),
    ));
    let d = adw::Dialog::builder()
        .title(&title)
        .content_width(440)
        .child(&view)
        .build();
    d.present(Some(&ui.window));
}

/// Everyone this device remembers having seen (`contacts` with `seen`,
/// D148), for telling who is who: the person's contacts with the check
/// mark, then everyone else, each with where they were seen, and marked
/// where only the old devices noted them (D258). Tapping one opens their
/// names. Nothing here reaches anyone.
fn people_seen(ui: &Rc<Ui>) {
    let u = ui.clone();
    glib::spawn_future_local(async move {
        let req = iface::ContactsArgs {
            seen: Some(true),
            ..iface::ContactsArgs::new()
        };
        let all = match service::asked(req).await {
            Ok(v) => v.contacts,
            Err(e) => {
                say(&u, &e, None);
                return;
            }
        };
        let col = column(12);
        margins(&col, 18, 18);
        col.append(&label(model::PEOPLE_SEEN_SAYS, &["dim-label"]));
        let list = gtk::ListBox::new();
        list.add_css_class("boxed-list");
        list.set_selection_mode(gtk::SelectionMode::None);
        for c in &all {
            let p = model::seen_shown(c);
            let line = row(10);
            margins(&line, 8, 10);
            let words = column(2);
            words.set_hexpand(true);
            let top = row(6);
            let lead = one_line(&p.lead.text(), &["heading"]);
            lead.set_markup(&p.lead.markup());
            top.append(&lead);
            if p.contact {
                top.append(&contact_mark());
            }
            words.append(&top);
            for l in &p.lines {
                words.append(&label(l, &["dim-label", "caption"]));
            }
            if let Some(same) = &p.same {
                words.append(&label(same, &["warning", "caption"]));
            }
            if p.old_devices {
                words.append(&label(model::OLD_DEVICES_MARK, &["warning", "caption"]));
            }
            line.append(&words);
            let names = gtk::Button::with_label(model::NAMES_TITLE);
            names.add_css_class("flat");
            names.set_valign(gtk::Align::Center);
            let says = model::names_of(&p.lead);
            names.update_property(&[Property::Label(&says)]);
            note_words(&names, &says);
            let (uu, id) = (u.clone(), p.identity);
            names.connect_clicked(move |_| show_names(&uu, records::id(&id), None));
            line.append(&names);
            list.append(&line);
        }
        col.append(&list);
        let view = adw::ToolbarView::new();
        view.add_top_bar(&adw::HeaderBar::new());
        view.set_content(Some(
            &gtk::ScrolledWindow::builder()
                .hscrollbar_policy(gtk::PolicyType::Never)
                .propagate_natural_height(true)
                .child(&col)
                .build(),
        ));
        let d = adw::Dialog::builder()
            .title(model::PEOPLE_SEEN)
            .content_width(480)
            .content_height(560)
            .child(&view)
            .build();
        let done = done_button(&d);
        col.append(&done);
        d.set_focus(Some(&done));
        d.present(Some(&u.window));
    });
}

/// Done, at the foot of a dialog that only shows: it closes it, and has
/// the keyboard, so that Escape does too.
fn done_button(d: &adw::Dialog) -> gtk::Button {
    let done = gtk::Button::with_label("Done");
    done.set_halign(gtk::Align::End);
    let w = d.clone();
    done.connect_clicked(move |_| {
        w.close();
    });
    done
}

/// The names of the person whose conversation is open, as tapping their
/// picture shows them.
fn names_of_shown(ui: &Rc<Ui>) {
    let Some(c) = who(ui).and_then(|id| person(ui, &id)) else {
        return;
    };
    if let ChatId::Person(id) = c.chat {
        show_names(ui, records::id(&id), None);
    }
}

/// Someone's names (`names`, clients.md): Saved as, Introduce as, Calls
/// themselves, each name others give with whose it is, the names they gave
/// themselves before, the groups they have been seen in and how the two
/// met; whether they are the person's contact, with the check mark. `who`
/// by their id: a contact, anyone seen, or with `group` a member of it.
fn show_names(ui: &Rc<Ui>, who: Reference, group: Option<[u8; 32]>) {
    let u = ui.clone();
    glib::spawn_future_local(async move {
        let req = iface::NamesArgs {
            who: Some(who),
            group: group.map(|g| records::id(&g)),
            ..iface::NamesArgs::new()
        };
        let n = match service::asked(req).await {
            Ok(n) => n,
            Err(e) => {
                say(&u, &e, None);
                return;
            }
        };
        let col = column(12);
        margins(&col, 18, 18);
        let selectable = |l: gtk::Label| {
            l.set_selectable(true);
            l.set_focusable(false);
            l
        };
        let lead = model::names_lead(&n);
        let head = label("", &["title-2"]);
        head.set_markup(&lead.markup());
        col.append(&selectable(head));
        let whose = row(6);
        if n.contact {
            whose.append(&contact_mark());
        }
        whose.append(&label(model::contact_line(n.contact), &["dim-label"]));
        col.append(&whose);
        for line in model::names_lines(&n) {
            let item = column(2);
            item.append(&label(&line.what, &["dim-label", "caption"]));
            let l = label("", &[]);
            l.set_markup(&line.markup);
            item.append(&selectable(l));
            if line.old_devices {
                item.append(&label(model::OLD_DEVICES_MARK, &["warning", "caption"]));
            }
            col.append(&item);
        }
        let view = adw::ToolbarView::new();
        view.add_top_bar(&adw::HeaderBar::new());
        view.set_content(Some(
            &gtk::ScrolledWindow::builder()
                .hscrollbar_policy(gtk::PolicyType::Never)
                .propagate_natural_height(true)
                .child(&col)
                .build(),
        ));
        let d = adw::Dialog::builder()
            .title(model::NAMES_TITLE)
            .content_width(420)
            .child(&view)
            .build();
        let done = done_button(&d);
        col.append(&done);
        d.set_focus(Some(&done));
        d.present(Some(&u.window));
    });
}

/// Settings: whom this person hosts and who hosts them, each with what it
/// is, its quota and what waits, and Change… and End.
fn draw_hosting_list(ui: &Rc<Ui>) {
    let p = &ui.settings;
    let list = ui.state.borrow().hosting.clone();
    // Drawn again only when it changes, as on a person's page.
    if p.hosting_drawn.borrow().as_ref() == Some(&list) {
        return;
    }
    *p.hosting_drawn.borrow_mut() = Some(list.clone());
    clear_unfocused(ui, &p.hosting_list);
    let Some(list) = list else {
        p.hosting.set_visible(false);
        return;
    };
    p.hosting.set_visible(true);
    let standing: Vec<&model::Hosting> = list.hosting.iter().filter(|h| !h.ended).collect();
    if standing.is_empty() {
        let none = label(model::HOSTING_NONE, &["dim-label"]);
        none.set_selectable(true);
        p.hosting_list.append(&none);
    }
    for h in standing {
        p.hosting_list.append(&hosting_card(ui, h, &list));
        p.hosting_list
            .append(&gtk::Separator::new(gtk::Orientation::Horizontal));
    }
    let can = if list.devices.is_empty() {
        list.cannot().unwrap_or_default()
    } else {
        let names: Vec<String> = list.devices.iter().map(|d| d.name.clone()).collect();
        model::can_host_line(&names)
    };
    let l = label(&can, &["dim-label", "small"]);
    l.set_selectable(true);
    p.hosting_list.append(&l);
}

/// Offers to host someone, or changes what stands: which of this person's
/// devices that can host do so (all of them, at first), each with whether it
/// can be reached from outside, what it gives and sees, the envelopes that
/// may wait for them and what is relayed for them a day; and, before it is
/// offered, that their network will learn where these devices are: their
/// trusted contacts, and the people in spaces where they say yes (D328).
fn host_dialog(ui: &Rc<Ui>, who: &str, name: &str, standing: Option<model::Hosting>) {
    let list = ui.state.borrow().hosting.clone().unwrap_or_default();
    let title = model::host_button(name).trim_end_matches('…').to_owned();
    let win = gtk::Window::builder()
        .title(&title)
        .transient_for(&ui.window)
        .modal(true)
        .default_width(420)
        .build();
    closes_on_escape(&win);
    let col = column(12);
    margins(&col, 16, 16);
    col.append(&label(&title, &["heading"]));
    col.append(&label(&model::host_on(name), &[]));
    let mut picks: Vec<(gtk::CheckButton, String)> = Vec::new();
    for dv in &list.devices {
        let device = &dv.name;
        let b = gtk::CheckButton::with_label(device);
        // Those already hosting them stay: adding is all a change does.
        let serving = standing
            .as_ref()
            .is_some_and(|h| h.devices.contains(device));
        b.set_active(standing.is_none() || serving);
        b.set_sensitive(!serving);
        col.append(&b);
        // Whether it can be reached from outside, what it gives and sees.
        let about = column(2);
        about.set_margin_start(28);
        let mut says = dv.reach_line().to_owned();
        if let Some(gives) = dv.services_line() {
            says = format!("{says}. {gives}");
        }
        for line in [says.as_str(), dv.sees.as_str()] {
            if line.is_empty() {
                continue;
            }
            let l = label(line, &["dim-label", "small"]);
            l.set_selectable(true);
            about.append(&l);
        }
        col.append(&about);
        picks.push((b, device.clone()));
    }
    let (envelopes_now, relay_now) = standing
        .as_ref()
        .map_or((model::HOST_ENVELOPES, model::HOST_RELAY_MB), |h| {
            h.quota_or_default()
        });
    let quota = gtk::Grid::new();
    quota.set_row_spacing(8);
    quota.set_column_spacing(8);
    let envelopes = gtk::Entry::new();
    envelopes.set_placeholder_text(Some(model::HOST_ENVELOPES_FIELD));
    envelopes.update_property(&[Property::Label(model::HOST_ENVELOPES_FIELD)]);
    envelopes.set_input_purpose(gtk::InputPurpose::Digits);
    envelopes.set_text(&envelopes_now.to_string());
    envelopes.set_hexpand(true);
    let relay = gtk::Entry::new();
    relay.set_placeholder_text(Some(model::HOST_RELAY_FIELD));
    relay.update_property(&[Property::Label(model::HOST_RELAY_FIELD)]);
    relay.set_input_purpose(gtk::InputPurpose::Digits);
    relay.set_text(&relay_now.to_string());
    relay.set_hexpand(true);
    quota.attach(&label(model::HOST_ENVELOPES_FIELD, &[]), 0, 0, 1, 1);
    quota.attach(&envelopes, 1, 0, 1, 1);
    quota.attach(&label(model::HOST_RELAY_FIELD, &[]), 0, 1, 1, 1);
    quota.attach(&relay, 1, 1, 1, 1);
    col.append(&quota);
    let tells = label(&model::host_tells(name), &[]);
    tells.set_selectable(true);
    col.append(&tells);
    let wrong = label("", &["error", "small"]);
    wrong.set_visible(false);
    col.append(&wrong);
    let buttons = row(8);
    buttons.set_halign(gtk::Align::End);
    let cancel = gtk::Button::with_label("Cancel");
    let go = gtk::Button::with_label(if standing.is_some() {
        model::HOST_SAVE
    } else {
        model::HOST_OFFER
    });
    go.add_css_class("suggested-action");
    buttons.append(&cancel);
    buttons.append(&go);
    col.append(&buttons);
    win.set_child(Some(&col));
    let w = win.clone();
    cancel.connect_clicked(move |_| w.close());
    let (u, w, who, name) = (ui.clone(), win.clone(), who.to_owned(), name.to_owned());
    let changing = standing.is_some();
    go.connect_clicked(move |_| {
        let chosen: Vec<String> = picks
            .iter()
            .filter(|(b, _)| b.is_active())
            .map(|(_, d)| d.clone())
            .collect();
        let (Some(n), Some(mb)) = (
            model::quota_typed(&envelopes.text()),
            model::quota_typed(&relay.text()),
        ) else {
            wrong.set_text(model::HOST_NUMBERS);
            wrong.set_visible(true);
            return;
        };
        if chosen.is_empty() {
            wrong.set_text(model::HOST_PICK_ONE);
            wrong.set_visible(true);
            return;
        }
        let req = host_offer(&who, &chosen, n, mb);
        w.close();
        let (u, name) = (u.clone(), name.clone());
        glib::spawn_future_local(async move {
            match service::asked(req).await {
                Ok(v) => {
                    let mut said = model::host_offered(&name, &v.devices, changing);
                    // What the person offered is told the devices see.
                    if let Some(sees) = Some(&*v.sees).filter(|s| !s.is_empty()) {
                        said = format!("{said} {}", model::host_offered_sees(&name, sees));
                    }
                    say(&u, &said, None);
                }
                Err(e) => say(&u, &e, None),
            }
            refresh(&u);
        });
    });
    win.present();
}

/// This person says yes to a contact's offer to host them.
/// What a card does when the service says no: says why beside it, and
/// gives its buttons back.
type Failed = Option<Box<dyn Fn(String)>>;

fn host_accept(ui: &Rc<Ui>, who: &str, name: &str, failed: Failed) {
    let req = iface::HostAcceptArgs {
        who: Some(records::held(who)),
    };
    let (u, name) = (ui.clone(), name.to_owned());
    glib::spawn_future_local(async move {
        match service::asked(req).await {
            Ok(_) => say(&u, &model::host_accepted(&name), None),
            Err(e) => match failed {
                Some(f) => f(e),
                None => say(&u, &e, None),
            },
        }
        refresh(&u);
    });
}

/// Ends a hosting either way, or declines an offer; nothing undoes it.
fn host_end(ui: &Rc<Ui>, who: &str, done: String, failed: Failed) {
    let req = iface::HostEndArgs {
        who: Some(records::held(who)),
    };
    // So that its card says who ended it.
    {
        let mut st = ui.state.borrow_mut();
        let theirs = |c: &&mut model::HostCard| c.stands() && c.is(who) && c.things.is_none();
        for c in st.host_cards.iter_mut().filter(theirs) {
            c.ended_here = true;
        }
        if let Some(whose) = st.host_cards_whose.clone() {
            keep_host_cards(&whose, &st.host_cards);
        }
    }
    let u = ui.clone();
    glib::spawn_future_local(async move {
        match service::asked(req).await {
            Ok(_) => say(&u, &done, None),
            Err(e) => match failed {
                Some(f) => f(e),
                None => say(&u, &e, None),
            },
        }
        refresh(&u);
    });
}

/// What waits for this person above the list of people until answered:
/// groups someone added them to, people new to a group who can see where
/// their always-on device is, and introductions, each with its answers.
/// Before a line of a card above the chats that is Pango markup.
const MARKUP: &str = "\u{1}markup\u{1}";

fn draw_waiting(
    ui: &Rc<Ui>,
    groups: &[Conversation],
    offers: Vec<model::Offer>,
    intros: Vec<iface::Introduction>,
    alerts: Vec<model::RecoveryAlert>,
) {
    clear(&ui.waiting);
    // The first answer is the one suggested. Long answers go one to a line.
    // An answer may take several requests, and what is `done` once it is
    // sent. Whatever the service says against one is shown.
    type Done = Option<Rc<dyn Fn(&Rc<Ui>)>>;
    let ask_all = |says: &[String], answers: Vec<(&str, Vec<Answer>, Done)>| {
        let card = column(6);
        card.add_css_class("card");
        card.add_css_class("roomy");
        margins(&card, 8, 10);
        for s in says {
            // A line given as markup says so first.
            let l = label(s, &[]);
            if let Some(m) = s.strip_prefix(MARKUP) {
                l.set_markup(m);
            }
            card.append(&l);
        }
        let buttons = if answers.len() > 2 { column(6) } else { row(8) };
        for (i, (words, reqs, done)) in answers.into_iter().enumerate() {
            let b = gtk::Button::with_label(words);
            if i == 0 {
                b.add_css_class("suggested-action");
            }
            let u = ui.clone();
            b.connect_clicked(move |_| {
                let (u, reqs, done) = (u.clone(), reqs.clone(), done.clone());
                glib::spawn_future_local(async move {
                    for answer in reqs {
                        answer.send(&u).await;
                    }
                    if let Some(done) = done {
                        done(&u);
                    }
                    refresh(&u);
                });
            });
            buttons.append(&b);
        }
        card.append(&buttons);
        ui.waiting.append(&card);
    };
    let ask_one = |says: &[String], answers: Vec<(&str, Answer)>| {
        let each = answers.into_iter().map(|(w, req)| (w, vec![req], None));
        ask_all(says, each.collect());
    };
    // A recovery of this person's that their guardians endorsed, on every
    // device of theirs, until it is in effect or something else of the
    // same policy is (D292, D298): first of all, with Object until they
    // have.
    for a in &alerts {
        let card = column(6);
        card.add_css_class("card");
        card.add_css_class("roomy");
        margins(&card, 8, 10);
        for (i, line) in a.lines.iter().enumerate() {
            let l = label(line, &[if i == 0 { "warning" } else { "dim-label" }]);
            l.set_selectable(true);
            card.append(&l);
        }
        if let Some(print) = &a.object {
            let b = gtk::Button::with_label(model::OBJECT);
            b.add_css_class("destructive-action");
            b.set_halign(gtk::Align::Start);
            let (u, req) = (ui.clone(), guardians_object(print));
            b.connect_clicked(move |b| {
                b.set_sensitive(false);
                let (u, req) = (u.clone(), req.clone());
                glib::spawn_future_local(async move {
                    Answer::Object(req).send(&u).await;
                    refresh(&u);
                });
            });
            card.append(&b);
        }
        ui.waiting.append(&card);
    }
    // What a window MUST tell comes first: what `status` says while it is
    // so, and what `watch` told, until OK.
    let standing = ui.state.borrow().trust_lines.clone();
    for line in &standing {
        let card = column(6);
        card.add_css_class("card");
        card.add_css_class("roomy");
        margins(&card, 8, 10);
        card.append(&label(line, &["warning"]));
        ui.waiting.append(&card);
    }
    // This device is full and holds the only copy of something (D353): said
    // once here, and as long as it is so in Preferences › Storage.
    let full = {
        let s = ui.state.borrow();
        s.full.clone().filter(|_| !s.full_seen)
    };
    if let Some(f) = full {
        let seen = |then: fn(&Rc<Ui>)| -> Done {
            Some(Rc::new(move |u: &Rc<Ui>| {
                u.state.borrow_mut().full_seen = true;
                then(u);
            }))
        };
        ask_all(
            &[f.says],
            vec![
                (
                    crate::storing::OPEN_STORAGE,
                    Vec::new(),
                    seen(storing_ui::open_page),
                ),
                (model::TOLD_SEEN, Vec::new(), seen(|_| {})),
            ],
        );
    }
    // New recovery words this device can no longer read: what the service
    // says of them, until the person says they have them on paper.
    let unreadable = ui.state.borrow().words_unreadable.clone();
    if let Some(why) = unreadable {
        let says = [model::sentence(why.trim())];
        ask_one(&says, vec![(model::WORDS_WRITTEN, Answer::WordsWritten)]);
    }
    let told = ui.state.borrow().told.clone();
    for t in told {
        let says = [t.clone()];
        let done: Done = Some(Rc::new(move |u: &Rc<Ui>| {
            u.state.borrow_mut().told.retain(|x| *x != t)
        }));
        ask_all(&says, vec![(model::TOLD_SEEN, Vec::new(), done)]);
    }
    // Whom the person guards whose keys a lost device held, on the device
    // that removed it (D247, D259), until OK; Your devices keeps saying it.
    let lost = {
        let a = &ui.state.borrow().after_loss;
        a.lost_held
            .clone()
            .filter(|l| a.lost_held_seen.as_ref() != Some(l))
    };
    if let Some(l) = lost {
        let says = [l.clone()];
        let done: Done = Some(Rc::new(move |u: &Rc<Ui>| {
            u.state.borrow_mut().after_loss.lost_held_seen = Some(l.clone())
        }));
        ask_all(&says, vec![(model::TOLD_SEEN, Vec::new(), done)]);
    }
    // Spaces this device cannot read what is new in (D144), with since
    // when, and, on the person's word only, letting everyone in again
    // from what this device can read (D145).
    let now = glib::DateTime::now_local().unwrap_or_else(|_| glib::DateTime::now_utc().unwrap());
    let (you, notices) = {
        let s = ui.state.borrow();
        let notices = s
            .locked
            .as_ref()
            .map(|l| l.notices.clone())
            .unwrap_or_default();
        (s.locked_you.clone(), notices)
    };
    for sp in &you {
        let name = sp.name.clone().unwrap_or_else(|| "a space".to_owned());
        let says = [
            model::locked_out_line(&name, sp.locked_out_since, &now),
            model::LOCKED_OUT_YOURSELF.to_owned(),
        ];
        let args = iface::RefreshArgs {
            space: Some(records::id(&sp.id)),
        };
        ask_one(
            &says,
            vec![(model::LET_IN_AGAIN, Answer::Refresh(args, name))],
        );
    }
    // Every member who says they cannot read a space, to readers too; the
    // answer only where the service says this person may give it.
    for n in &notices {
        let says = model::locked_out_notice_lines(n, &now);
        if n.may_rotate {
            let args = iface::RefreshArgs {
                space: Some(records::id(&n.space)),
            };
            ask_one(
                &says,
                vec![(
                    model::LET_IN_AGAIN,
                    Answer::Refresh(args, n.space_name.clone()),
                )],
            );
        } else {
            let card = column(6);
            card.add_css_class("card");
            card.add_css_class("roomy");
            margins(&card, 8, 10);
            for s in &says {
                card.append(&label(s, &[]));
            }
            ui.waiting.append(&card);
        }
    }
    // Someone this person refused was added to a group (D179), named by
    // nobody, until they say they have seen it.
    for g in groups.iter().filter(|g| g.open()) {
        let (Some(line), Some(group)) = (g.refused_added_line(), g.group) else {
            continue;
        };
        let seen = iface::GroupRefusedSeenArgs {
            group: Some(records::id(&group)),
        };
        ask_one(
            &[line],
            vec![(model::REFUSED_SEEN, Answer::RefusedSeen(seen))],
        );
    }
    // Someone just refused who is in groups that can see the address: part
    // of refusing them, asked here once, and not brought up again.
    let refused = ui.state.borrow().refused.clone();
    if let Some((who, groups)) = refused {
        if let Some(says) = model::still_sees(&who, &groups) {
            let stop = groups
                .iter()
                .map(|g| Answer::Reach(share_with(&g.group, false)));
            let done: Done = Some(Rc::new(|u: &Rc<Ui>| u.state.borrow_mut().refused = None));
            ask_all(
                &[says],
                vec![
                    (model::STOP_SHARING_THERE, stop.collect(), done.clone()),
                    (model::KEEP_SHARING, Vec::new(), done),
                ],
            );
        }
    }
    draw_new_devices(ui, groups);
    for o in &offers {
        let mut says = vec![o.line()];
        let join = |reach| Answer::Join(group_join(&o.group, reach));
        let no = ("No thanks", Answer::Decline(group_decline(&o.group)));
        // The service says when the person has to be asked, and of what.
        if o.reach.ask {
            says.push(o.reach.question(&o.name));
            says.extend(friends_named(ui, &o.name));
            let yes = (model::JOIN_SHARING, join(Some(true)));
            let without = (model::JOIN_NOT_SHARING, join(Some(false)));
            ask_one(&says, vec![yes, without, no]);
        } else {
            // A group handed on is stayed in (clients.md); any other joined.
            ask_one(&says, vec![(o.yes(), join(None)), no]);
        }
    }
    // The owner of a group asks this person to take it on (D293), shown
    // what it means; No thanks is kept on their devices, untold.
    for g in groups.iter().filter(|g| g.open()) {
        let (Some(owner), Some(group)) = (g.take_on.as_deref(), g.group) else {
            continue;
        };
        let answer = |yes| Answer::TakeOn(take_on(&group, yes), g.name.clone());
        ask_one(
            &[model::take_on_says(owner, &g.name)],
            vec![
                (model::TAKE_IT_ON, answer(true)),
                ("No thanks", answer(false)),
            ],
        );
    }
    // Someone added who can see the address: the person is told, and
    // nothing waits for them. Either answer is their having been told.
    for g in groups.iter().filter(|g| !g.reach.added.is_empty()) {
        let Some(group) = g.group else {
            continue;
        };
        let answer = |share| Answer::Reach(share_with(&group, share));
        ask_one(
            &g.reach.told(&g.name),
            vec![
                (model::KEEP_SHARING, answer(true)),
                (model::STOP_SHARING, answer(false)),
            ],
        );
    }
    for i in &intros {
        // One of a contact already, asking to reach this person again (D257).
        // Any other by the introducer's claim, in italics, and the name
        // they give themselves, in quotation marks (D143); then the
        // same-name warning, where one stands.
        let mut says = model::reintroduction_line(i)
            .map(|l| glib::markup_escape_text(&l).to_string())
            .unwrap_or_else(|| model::introduction_says(i, true));
        if let Some(note) = i.note.as_deref().filter(|n| !n.is_empty()) {
            says = format!("{says} “{}”", glib::markup_escape_text(note));
        }
        let mut says = vec![format!("{MARKUP}{says}")];
        says.extend(model::same_name_said(i.same_name.as_deref()));
        ask_one(
            &says,
            vec![
                (
                    model::introduction_yes(i),
                    Answer::Meet(meet_through(&i.id)),
                ),
                ("No thanks", Answer::NotMeet(not_meet_through(&i.id))),
            ],
        );
    }
}

/// Groups you left, beneath the chats: each that this person owned or
/// looked after and may come back to (D89), with Rejoin. Drawn again only
/// when it changes.
fn draw_left_groups(ui: &Rc<Ui>, rejoin: Vec<model::Rejoin>) {
    if *ui.left_drawn.borrow() == rejoin {
        return;
    }
    let b = &ui.left_groups;
    clear_unfocused(ui, b);
    b.set_visible(!rejoin.is_empty());
    if !rejoin.is_empty() {
        let head = label("Groups you left", &["heading", "dim-label"]);
        head.set_xalign(0.0);
        b.append(&head);
    }
    for r in &rejoin {
        let line = row(8);
        let words = column(0);
        words.set_hexpand(true);
        words.append(&one_line(&r.name, &[]));
        words.append(&one_line(&r.line(), &["dim-label", "caption"]));
        line.append(&words);
        let again = gtk::Button::with_label("Rejoin");
        again.set_valign(gtk::Align::Center);
        again.update_property(&[Property::Label(&format!("Rejoin {}", r.name))]);
        let (u, r) = (ui.clone(), r.clone());
        again.connect_clicked(move |_| rejoin_group(&u, &r));
        line.append(&again);
        b.append(&line);
    }
    *ui.left_drawn.borrow_mut() = rejoin;
}

/// Says, where the service answered that a yes waits for the always-on
/// device, that it does.
fn say_if_waiting(ui: &Rc<Ui>, waiting: Option<bool>, named: Option<String>, group: &[u8; 32]) {
    if waiting != Some(true) {
        return;
    }
    let named = named.or_else(|| person(ui, &ChatId::Group(*group).key()).map(|c| c.name));
    let name = named.unwrap_or_else(|| "this group".to_owned());
    say(ui, &model::waiting_line(&name), None);
}

/// One request an answer to what waits sends: to join a group, or not; to
/// share the always-on device with one, or stop; to take up an
/// introduction, or not. A yes that waits for the always-on device says so.
#[derive(Clone)]
enum Answer {
    Join(iface::GroupJoinArgs),
    Decline(iface::GroupDeclineArgs),
    Reach(iface::GroupReachArgs),
    Meet(iface::IntroductionAcceptArgs),
    NotMeet(iface::IntroductionDeclineArgs),
    /// The person's yes to letting everyone in a space read it again, by
    /// the space's name for what is said after.
    Refresh(iface::RefreshArgs, String),
    /// The person has seen that someone they refused was added.
    RefusedSeen(iface::GroupRefusedSeenArgs),
    /// The member's answer to the owner's ask to take a group on (D293),
    /// with the group's name for what is said after.
    TakeOn(iface::GroupTakeOnArgs, String),
    /// A recovery of this person's under way is not them (D292).
    Object(iface::GuardiansObjectArgs),
    /// The new recovery words are on paper, though this device can no
    /// longer read them.
    WordsWritten,
}

impl Answer {
    /// Sends it, and says what the service said against it.
    async fn send(self, ui: &Rc<Ui>) {
        let group = |r: &Option<iface::typed::Reference>| match r {
            Some(iface::typed::Reference::Id(g)) => g.as_slice().try_into().ok(),
            _ => None,
        };
        let done = match self {
            Answer::Join(args) => {
                let g = group(&args.group);
                service::asked(args).await.map(|r| (r.waiting, r.name, g))
            }
            Answer::Decline(args) => service::asked(args).await.map(|_| (None, None, None)),
            Answer::WordsWritten => service::asked(iface::RecoverWordsWrittenArgs::new())
                .await
                .map(|_| (None, None, None)),
            Answer::Reach(args) => {
                let g = group(&args.group);
                service::asked(args).await.map(|r| (r.waiting, None, g))
            }
            // Said yes on both sides: connected, by the name they are
            // shown by, and the same-name warning (D141).
            Answer::Meet(args) => match service::asked(args).await {
                Ok(r) => {
                    if let Some(name) = r.name.as_deref() {
                        let said = model::named_after(
                            name,
                            r.own.unwrap_or(true),
                            r.suggested.as_deref(),
                            r.same_name.as_deref(),
                        );
                        if !said.is_empty() {
                            say(ui, &said.join(" "), None);
                        }
                    }
                    Ok((None, None, None))
                }
                Err(e) => Err(e),
            },
            Answer::NotMeet(args) => service::asked(args).await.map(|_| (None, None, None)),
            Answer::Refresh(args, name) => match service::asked(args).await {
                Ok(r) => {
                    say(ui, &model::let_in_line(&name, &r.left_out), None);
                    // what the notices say has changed: asked again at once
                    ui.state.borrow_mut().locked_asked = None;
                    Ok((None, None, None))
                }
                Err(e) => Err(e),
            },
            Answer::RefusedSeen(args) => service::asked(args).await.map(|_| (None, None, None)),
            Answer::TakeOn(args, name) => {
                let yes = args.yes == Some(true);
                service::asked(args).await.map(|_| {
                    say(ui, &model::took_on_line(&name, yes), None);
                    (None, None, None)
                })
            }
            Answer::Object(args) => service::asked(args).await.map(|_| {
                say(ui, model::OBJECTED_SAID, None);
                (None, None, None)
            }),
        };
        match done {
            Ok((waiting, named, Some(g))) => say_if_waiting(ui, waiting, named, &g),
            Ok(_) => {}
            Err(e) => say(ui, &e, None),
        }
    }
}

/// What programs ask of the person (`app-questions`), each a card after
/// the rest waiting: the service's sentence and which program asks; for
/// a space, the ones to pick from, one at most (D105). The program waits
/// for the answer. What was picked is kept while its question waits, so
/// that news keeps it. What a program may have, a share, a copy and a
/// leaving come in small windows of their own instead.
fn draw_app_questions(ui: &Rc<Ui>, list: &[Conversation], questions: Vec<iface::AppQuestion>) {
    {
        let ids: std::collections::HashSet<u64> = questions.iter().map(|q| q.id).collect();
        let mut s = ui.state.borrow_mut();
        s.app_space.retain(|q, _| ids.contains(q));
        s.allow_shown.retain(|q| ids.contains(q));
    }
    close_answered(ui, &questions);
    asking_ui::close_answered(ui, &questions);
    for q in questions {
        let id = q.id;
        if programs::asks_for_applications(&q) {
            allow_or_card(ui, q);
            continue;
        }
        if crate::asking::in_its_own_window(&q) {
            asking_ui::draw(ui, &q, list);
            continue;
        }
        let card = column(6);
        card.add_css_class("card");
        card.add_css_class("roomy");
        margins(&card, 8, 10);
        let (what, by) = model::app_question_lines(&q);
        card.append(&label(&what, &[]));
        let by = label(&by, &["dim-label", "small"]);
        by.set_selectable(true);
        card.append(&by);
        if let Some(d) = program_details(&q) {
            card.append(&d);
        }
        // What taking someone out or lowering them does beyond the
        // service's sentence (D321).
        if let Some(n) = programs::change_note(&q) {
            let note = label(&n, &["dim-label", "small"]);
            note.set_xalign(0.0);
            card.append(&note);
        }
        let allow = gtk::Button::with_label(&programs::yes_words(&q));
        allow.add_css_class("suggested-action");
        // Yes only once what it needs is picked.
        let ready: Rc<dyn Fn()> = {
            let (u, q, allow) = (ui.clone(), q.clone(), allow.clone());
            Rc::new(move || {
                let s = u.state.borrow();
                let space = model::app_space_picked(&q, s.app_space.get(&id).copied());
                allow.set_sensitive(model::app_yes_ready(&q, space.as_ref()));
            })
        };
        if &*q.asks == "space" {
            card.append(&label(model::APP_WHICH, &["heading"]));
            let picked = model::app_space_picked(&q, ui.state.borrow().app_space.get(&id).copied());
            let mut first: Option<gtk::CheckButton> = None;
            for sp in q.spaces.iter().flatten() {
                let pick = gtk::CheckButton::with_label(&sp.name);
                match &first {
                    Some(f) => pick.set_group(Some(f)),
                    None => first = Some(pick.clone()),
                }
                pick.set_active(picked == Some(sp.space));
                let (u, space, ready) = (ui.clone(), sp.space, ready.clone());
                pick.connect_toggled(move |b| {
                    if b.is_active() {
                        u.state.borrow_mut().app_space.insert(id, space);
                        ready();
                    }
                });
                card.append(&pick);
            }
        }
        ready();
        let buttons = row(8);
        let u = ui.clone();
        let asked = q.clone();
        let proposed = &*q.asks == "propose";
        // A message proposed is sent from its own dialog: where it goes
        // first, then what goes (D318).
        if proposed {
            allow.set_sensitive(true);
        }
        allow.connect_clicked(move |b| {
            if proposed {
                propose_dialog(&u, &asked);
                return;
            }
            b.set_sensitive(false);
            let args = {
                let s = u.state.borrow();
                let space = model::app_space_picked(&asked, s.app_space.get(&id).copied());
                app_answer(id, true, space.as_ref(), &[], None)
            };
            answer_app(&u, args);
        });
        let no = gtk::Button::with_label(programs::no_words(&q));
        let u = ui.clone();
        no.connect_clicked(move |b| {
            b.set_sensitive(false);
            answer_app(&u, app_answer(id, false, None, &[], None));
        });
        buttons.append(&allow);
        buttons.append(&no);
        card.append(&buttons);
        ui.waiting.append(&card);
    }
}

/// A program's one question for its applications (D366): its small window
/// comes up by itself, once. Closed unanswered, the question waits, and a
/// card says so, with Answer….
fn allow_or_card(ui: &Rc<Ui>, q: iface::AppQuestion) {
    let (open, first) = {
        let mut s = ui.state.borrow_mut();
        (s.allowing.contains_key(&q.id), s.allow_shown.insert(q.id))
    };
    if open {
        return;
    }
    if first {
        allow_dialog(ui, q);
        return;
    }
    let (what, _) = model::app_question_lines(&q);
    let u = ui.clone();
    let answer: CardAct = Rc::new(move |_| allow_dialog(&u, q.clone()));
    waiting_card(ui, &[what], vec![(programs::ANSWER, answer)]);
}

/// Closes the small window of a question that waits no more: answered on
/// the command line, or its program gone.
fn close_answered(ui: &Rc<Ui>, questions: &[iface::AppQuestion]) {
    let gone: Vec<adw::AlertDialog> = {
        let mut s = ui.state.borrow_mut();
        let waits = |id: &u64| questions.iter().any(|q| q.id == *id);
        let ids: Vec<u64> = s.allowing.keys().filter(|q| !waits(q)).copied().collect();
        ids.iter().filter_map(|id| s.allowing.remove(id)).collect()
    };
    for d in gone {
        d.force_close();
    }
}

/// How long the yes of a window that came up by itself waits, so that a key
/// meant for the program in front is not taken for it.
const NOT_YET: std::time::Duration = std::time::Duration::from_millis(500);

/// The one question for a program, in a small window of its own, since the
/// person is at the program that asks: the service's sentence as it is, each
/// application with its own, and how much of theirs is there already. Allow
/// gives all of it, now and later.
fn allow_dialog(ui: &Rc<Ui>, q: iface::AppQuestion) {
    let (what, _) = model::app_question_lines(&q);
    let title = programs::allow_title(&q);
    let d = adw::AlertDialog::new(Some(&title), Some(&what));
    d.set_title(&title);
    let col = column(10);
    let only = q.applications.as_ref().is_some_and(|a| a.len() == 1);
    for a in q.applications.iter().flatten() {
        let one = column(0);
        one.append(&label(&a.title, &["heading"]));
        if !a.sentence.trim().is_empty() {
            one.append(&label(a.sentence.trim(), &["dim-label"]));
        }
        if let Some(n) = programs::have_already(a.spaces.len(), only, &what) {
            one.append(&label(&n, &["small"]));
        }
        col.append(&one);
    }
    if let Some(more) = program_details(&q) {
        col.append(&more);
    }
    d.set_extra_child(Some(&col));
    d.add_response("no", model::APP_NO);
    if programs::may_choose(&q) {
        d.add_response("choose", programs::CHOOSE_WHICH);
    }
    d.add_response("yes", model::APP_ALLOW);
    d.set_response_appearance("yes", adw::ResponseAppearance::Suggested);
    d.set_default_response(Some("yes"));
    d.set_close_response("later");
    d.set_response_enabled("yes", false);
    let yes = d.downgrade();
    glib::timeout_add_local_once(NOT_YET, move || {
        if let Some(d) = yes.upgrade() {
            d.set_response_enabled("yes", true);
        }
    });
    let id = q.id;
    let u = ui.clone();
    d.connect_response(None, move |_, r| {
        u.state.borrow_mut().allowing.remove(&id);
        match r {
            "yes" => answer_app(&u, app_answer_spaces(id, None)),
            "no" => answer_app(&u, app_answer(id, false, None, &[], None)),
            "choose" => {
                let (u2, q2) = (u.clone(), q.clone());
                let back = move || allow_dialog(&u2, q2.clone());
                let u2 = u.clone();
                let chosen = move |spaces: Vec<[u8; 32]>| {
                    answer_app(&u2, app_answer_spaces(id, Some(&spaces)));
                };
                let words = (programs::CHOOSE_BACK, model::APP_ALLOW);
                let d = choose_dialog(&programs::choices_asked(&q), words, back, chosen);
                show_allowing(&u, id, &d);
            }
            _ => {}
        }
    });
    show_allowing(ui, id, &d);
}

/// Shows a window of question `id`'s, and has the question's card come once
/// it is gone unanswered. A dialog in a window of its own that is closed
/// with Escape or by its window's button says neither `response` nor
/// `closed` (libadwaita 1.5), so what is looked at is that it is no more
/// shown.
fn show_allowing(ui: &Rc<Ui>, id: u64, d: &adw::AlertDialog) {
    let u = ui.clone();
    d.connect_unmap(move |d| {
        let (u, d) = (u.clone(), d.clone());
        // After its answer, where it had one: Back has opened the first
        // window again by then.
        glib::idle_add_local_once(move || {
            let mut s = u.state.borrow_mut();
            if s.allowing.get(&id) == Some(&d) {
                s.allowing.remove(&id);
            }
            drop(s);
            refresh(&u);
        });
    });
    ui.state.borrow_mut().allowing.insert(id, d.clone());
    d.present(None::<&gtk::Widget>);
}

/// Which of the person's things a program gets: a tick for each, under its
/// application. The first of `words` is the way out, which does `back`; the
/// second gives what is ticked, which may be nothing.
fn choose_dialog(
    c: &programs::Choices,
    words: (&str, &str),
    back: impl Fn() + 'static,
    chosen: impl Fn(Vec<[u8; 32]>) + 'static,
) -> adw::AlertDialog {
    let d = adw::AlertDialog::new(Some(&c.title), Some(&c.says));
    d.set_title(&c.title);
    let col = column(4);
    let mut ticks: Vec<([u8; 32], gtk::CheckButton)> = Vec::new();
    for (title, spaces) in &c.of {
        let head = label(title, &["heading"]);
        head.set_margin_top(6);
        col.append(&head);
        for s in spaces {
            let words = label(&s.name, &[]);
            let tick = gtk::CheckButton::builder()
                .child(&words)
                .active(s.on)
                .build();
            note_words(&tick, &s.name);
            col.append(&tick);
            ticks.push((s.space, tick));
        }
    }
    if !ticks.is_empty() {
        d.set_extra_child(Some(&col));
    }
    d.add_response("back", words.0);
    d.add_response("give", words.1);
    d.set_response_appearance("give", adw::ResponseAppearance::Suggested);
    d.set_default_response(Some("give"));
    d.set_close_response("close");
    d.connect_response(Some("back"), move |_, _| back());
    d.connect_response(Some("give"), move |_, _| {
        let on = ticks.iter().filter(|(_, t)| t.is_active());
        chosen(on.map(|(s, _)| *s).collect());
    });
    d
}

/// Under who asks, closed: the program's file, for whoever wants it
/// (G34); nothing where the program gave no other name.
fn program_details(q: &iface::AppQuestion) -> Option<gtk::Expander> {
    let path = programs::program_details(q)?;
    let l = label(&path, &["dim-label", "caption"]);
    l.set_selectable(true);
    l.set_focusable(false);
    let d = gtk::Expander::new(Some(programs::DETAILS));
    d.add_css_class("caption");
    d.set_child(Some(&l));
    // Told apart from a conversation's Details, to a screen reader and a
    // test, by whose they are.
    let says = programs::details_of(q);
    d.update_property(&[Property::Label(&says)]);
    note_words(&d, &says);
    Some(d)
}

/// A message a program proposes (D318), in a window of its own: first
/// where it goes, of the conversations and groups the service lists (a
/// group says so), then what goes there, its text, the files it attaches
/// by name and the card its node will be drawn as, with Send. Don't send
/// is the person's no; closing the window leaves the question waiting.
/// Nothing is sent but on Send, to the one picked.
fn propose_dialog(ui: &Rc<Ui>, q: &iface::AppQuestion) {
    let id = q.id;
    let open = ui.state.borrow().proposing.get(&id).cloned();
    if let Some(w) = open {
        w.present();
        return;
    }
    let win = gtk::Window::builder()
        .title(programs::PROPOSE_TITLE)
        .transient_for(&ui.window)
        .modal(true)
        .default_width(460)
        .build();
    ui.state.borrow_mut().proposing.insert(id, win.clone());
    let u = ui.clone();
    win.connect_destroy(move |_| {
        u.state.borrow_mut().proposing.remove(&id);
    });
    let col = column(10);
    margins(&col, 16, 16);
    let (what, by) = model::app_question_lines(q);
    let asked = label(&what, &[]);
    asked.set_selectable(true);
    asked.set_focusable(false);
    col.append(&asked);
    let by = label(&by, &["dim-label", "small"]);
    by.set_selectable(true);
    by.set_focusable(false);
    col.append(&by);
    if let Some(d) = program_details(q) {
        col.append(&d);
    }
    // As tall as the taller of its two steps, from the start: a window
    // keeps the height it opened with, so what is sent, shown second,
    // would otherwise open scrolled, its buttons out of sight. Each step's
    // buttons stay at the foot.
    let pages = gtk::Stack::new();
    pages.set_vhomogeneous(true);
    col.append(&pages);

    // Where it goes.
    let picking = column(6);
    picking.append(&label(programs::PROPOSE_WHERE, &["heading"]));
    let listed = q.spaces.clone().unwrap_or_default();
    let picked: Rc<Cell<Option<usize>>> = Rc::default();
    let next = gtk::Button::with_label(programs::PROPOSE_NEXT);
    next.add_css_class("suggested-action");
    next.set_sensitive(false);
    let mut first: Option<gtk::CheckButton> = None;
    let choices = column(2);
    for (i, sp) in listed.iter().enumerate() {
        let pick = gtk::CheckButton::with_label(&programs::target_words(sp));
        match &first {
            Some(f) => pick.set_group(Some(f)),
            None => first = Some(pick.clone()),
        }
        let (picked, next) = (picked.clone(), next.clone());
        pick.connect_toggled(move |b| {
            if b.is_active() {
                picked.set(Some(i));
                next.set_sensitive(true);
            }
        });
        choices.append(&pick);
    }
    let scroll = gtk::ScrolledWindow::builder()
        .child(&choices)
        .hscrollbar_policy(gtk::PolicyType::Never)
        .propagate_natural_height(true)
        .max_content_height(320)
        .build();
    picking.append(&scroll);
    let no = gtk::Button::with_label(programs::PROPOSE_NO);
    let buttons = row(8);
    buttons.set_halign(gtk::Align::End);
    buttons.append(&no);
    buttons.append(&next);
    buttons.set_vexpand(true);
    buttons.set_valign(gtk::Align::End);
    picking.append(&buttons);
    pages.add_named(&picking, Some("where"));

    // What goes, once where is picked.
    let showing = column(8);
    let to = label("", &["heading"]);
    showing.append(&to);
    let framed = column(0);
    framed.add_css_class("card");
    let message = column(6);
    margins(&message, 8, 10);
    framed.append(&message);
    let cards = programs::proposed(q);
    let link = cards.as_ref().and_then(|c| c.link.clone());
    if let Some(subject) = cards.as_ref().and_then(|c| c.subject.as_deref()) {
        let s = label(subject, &["heading"]);
        s.set_selectable(true);
        s.set_focusable(false);
        message.append(&s);
    }
    let text = label(q.text.as_deref().unwrap_or_default(), &[]);
    text.set_selectable(true);
    text.set_focusable(false);
    message.append(&text);
    for f in q.files.iter().flatten() {
        let tile = row(8);
        tile.add_css_class("file-tile");
        tile.append(&gtk::Image::from_icon_name(model::file_icon("")));
        let name = one_line(f, &[]);
        name.set_selectable(true);
        name.set_focusable(false);
        tile.append(&name);
        message.append(&tile);
    }
    if let Some(l) = &link {
        let by = link_handler(&l.uri).map(|a| a.display_name().to_string());
        message.append(&link_card(ui, l, by.as_deref(), false));
    } else if q.kind.is_some() && cards.is_none() {
        let n = label(programs::PROPOSE_UNKNOWN, &["dim-label", "small"]);
        n.set_selectable(true);
        n.set_focusable(false);
        message.append(&n);
    }
    showing.append(&framed);
    let back = gtk::Button::with_label(programs::PROPOSE_BACK);
    let no2 = gtk::Button::with_label(programs::PROPOSE_NO);
    let send = gtk::Button::with_label(programs::PROPOSE_SEND);
    send.add_css_class("suggested-action");
    let buttons = row(8);
    back.set_hexpand(true);
    back.set_halign(gtk::Align::Start);
    buttons.append(&back);
    buttons.append(&no2);
    buttons.append(&send);
    buttons.set_vexpand(true);
    buttons.set_valign(gtk::Align::End);
    showing.append(&buttons);
    pages.add_named(&showing, Some("what"));
    pages.set_visible_child_name("where");

    let (p, l, picked2, to2) = (pages.clone(), listed.clone(), picked.clone(), to.clone());
    next.connect_clicked(move |_| {
        if let Some(sp) = picked2.get().and_then(|i| l.get(i)) {
            to2.set_text(&programs::propose_to(sp));
            p.set_visible_child_name("what");
        }
    });
    let p = pages.clone();
    back.connect_clicked(move |_| p.set_visible_child_name("where"));
    for b in [&no, &no2] {
        let (u, w) = (ui.clone(), win.clone());
        b.connect_clicked(move |b| {
            b.set_sensitive(false);
            answer_app(&u, app_answer(id, false, None, &[], None));
            w.close();
        });
    }
    let (u, w) = (ui.clone(), win.clone());
    send.connect_clicked(move |b| {
        let Some(sp) = picked.get().and_then(|i| listed.get(i)) else {
            return;
        };
        b.set_sensitive(false);
        answer_app(&u, app_answer(id, true, Some(&sp.space), &[], None));
        w.close();
    });
    // Bounded, whatever it carries: a long link wraps where it must, and
    // what is taller than the screen scrolls, rather than the window
    // growing past it (apps6: 1517 pixels for one link).
    win.set_child(Some(&bounded(&col, PROPOSE_MOST_HEIGHT)));
    closes_on_escape(&win);
    win.present();
}

/// How tall the Send window grows before what it shows scrolls.
const PROPOSE_MOST_HEIGHT: i32 = 560;

/// `inner` in a view that scrolls up and down, never across, and asks the
/// window for no more width than `inner` needs at its narrowest, so that
/// a window holding it keeps the width it was given and wraps its lines:
/// a label's natural width is all its text on one line.
fn bounded(inner: &impl IsA<gtk::Widget>, most_height: i32) -> gtk::ScrolledWindow {
    gtk::ScrolledWindow::builder()
        .child(inner)
        .hscrollbar_policy(gtk::PolicyType::Never)
        .propagate_natural_width(false)
        .propagate_natural_height(true)
        .max_content_height(most_height)
        .build()
}

/// What an answer on a card does when its button is pressed.
type CardAct = Rc<dyn Fn(&gtk::Button)>;

/// A card above the chats: its lines, and its answers, each a button that
/// does what it says when pressed; the first is the one suggested.
fn waiting_card(ui: &Rc<Ui>, says: &[String], answers: Vec<(&str, CardAct)>) {
    let card = column(6);
    card.add_css_class("card");
    card.add_css_class("roomy");
    margins(&card, 8, 10);
    for s in says {
        card.append(&label(s, &[]));
    }
    let buttons = if answers.len() > 2 { column(6) } else { row(8) };
    for (i, (words, act)) in answers.into_iter().enumerate() {
        let b = gtk::Button::with_label(words);
        if i == 0 {
            b.add_css_class("suggested-action");
        }
        b.connect_clicked(move |b| act(b));
        buttons.append(&b);
    }
    card.append(&buttons);
    ui.waiting.append(&card);
}

/// Requests waiting for this person to introduce someone (`introductions`'
/// `requests`): from a group they look after, where their devices were
/// told not to answer unasked (D167) or it did not qualify, and from a
/// contact asking to be put back in touch (D244, D256). Each says whom
/// the asker means beside whom it names. Introduce them is the request's
/// own yes (`introduction-accept`, D284), offered only where that one is
/// a contact; No thanks declines it. One introduced already says so, and
/// waits for the other's answer (`introduced`); one the other said no to
/// says so, and is not offered again (`refused`, D286).
fn draw_requests(ui: &Rc<Ui>, requests: &[iface::IntroductionRequest]) {
    for r in requests {
        let mut says = model::request_lines(r);
        let stands = model::request_stands(r);
        if stands == model::RequestStands::Introduced {
            says.push(model::request_introduced_line(r));
            waiting_card(ui, &says, Vec::new());
            continue;
        }
        let mut answers: Vec<(&str, CardAct)> = Vec::new();
        if stands == model::RequestStands::Refused {
            says.push(model::request_refused_line(r));
        } else if r.contact {
            let (u, req) = (ui.clone(), meet_through(&r.id));
            answers.push((
                model::INTRODUCE_THEM,
                Rc::new(move |b: &gtk::Button| {
                    b.set_sensitive(false);
                    let (u, req) = (u.clone(), req.clone());
                    glib::spawn_future_local(async move {
                        if let Err(e) = service::asked(req).await {
                            say(&u, &e, None);
                        }
                        refresh(&u);
                    });
                }),
            ));
        }
        let (u, id) = (ui.clone(), r.id);
        answers.push((
            "No thanks",
            Rc::new(move |b: &gtk::Button| {
                b.set_sensitive(false);
                let u = u.clone();
                glib::spawn_future_local(async move {
                    if let Err(e) = service::asked(not_meet_through(&id)).await {
                        say(&u, &e, None);
                    }
                    refresh(&u);
                });
            }),
        ));
        waiting_card(ui, &says, answers);
    }
}

/// Programs' spaces offered to the person and not yet taken (`app-offers`),
/// each a card: who shared what, in which program, and Join. Where the
/// person has an always-on device it asks, as a group offered does,
/// whether the space may see it (D166: "an application's space is asked
/// in the window that accepts it"), and sends the answer (`app-join`'s
/// `reach`).
fn draw_app_offers(ui: &Rc<Ui>, offers: &[iface::AppOffer], what: &[String]) {
    for o in offers {
        let mut says = model::app_offer_lines(o);
        let join = |reach: Option<bool>| -> CardAct {
            let (u, req) = (ui.clone(), app_join(&o.space, reach));
            let from = o.from.clone();
            Rc::new(move |b: &gtk::Button| {
                b.set_sensitive(false);
                let (u, req, from) = (u.clone(), req.clone(), from.clone());
                glib::spawn_future_local(async move {
                    match service::asked(req).await {
                        Ok(v) => {
                            let waits = model::shared_after(&v.name, v.waiting);
                            say_joined(&u, &v, &from, waits).await;
                        }
                        Err(e) => say(&u, &e, None),
                    }
                    refresh(&u);
                });
            })
        };
        // No thanks: the account's no, after which it is listed no longer,
        // on every device of the person's, offered again or not (D282).
        let (u, req) = (ui.clone(), app_decline(&o.space));
        let no: CardAct = Rc::new(move |b: &gtk::Button| {
            b.set_sensitive(false);
            let (u, req) = (u.clone(), req.clone());
            glib::spawn_future_local(async move {
                if let Err(e) = service::asked(req).await {
                    say(&u, &e, None);
                }
                refresh(&u);
            });
        });
        if what.is_empty() {
            waiting_card(
                ui,
                &says,
                vec![(model::APP_JOIN, join(None)), (model::APP_DECLINE, no)],
            );
        } else {
            says.push(model::share_question(&o.name, what));
            says.extend(friends_named(ui, &o.name));
            waiting_card(
                ui,
                &says,
                vec![
                    (model::JOIN_SHARING, join(Some(true))),
                    (model::JOIN_NOT_SHARING, join(Some(false))),
                    (model::APP_DECLINE, no),
                ],
            );
        }
    }
}

/// What a program's space just joined is said to be: in which program here
/// it is now, in a passing note with what `waits` for the always-on device,
/// or, where none has it, what to do next, until the person says OK.
async fn say_joined(ui: &Rc<Ui>, v: &iface::AppJoinReply, from: &str, waits: Option<String>) {
    let taken = service::asked(iface::AppTakenArgs::new()).await;
    let here: Vec<String> = taken
        .map(|r| r.taken)
        .unwrap_or_default()
        .into_iter()
        .filter(|t| t.space == v.space && !t.revoked && t.left != Some(true))
        .flat_map(|t| t.programs)
        .collect();
    if here.is_empty() {
        tell(ui, &model::joined_no_program(&v.name, from));
    }
    let now = (!here.is_empty()).then(|| model::joined_in_line(&v.name, &here));
    let line: Vec<String> = now.into_iter().chain(waits).collect();
    if !line.is_empty() {
        say(ui, &line.join(" "), None);
    }
}

/// The notice of an invitation from a shared space (D324), one for each
/// inviter, with Accept and No thanks. Accept uses it as any invitation
/// is used; No thanks tells the inviter nothing, and leaves it in the
/// Invitations list.
fn draw_invited(ui: &Rc<Ui>) {
    let standing = {
        let mut s = ui.state.borrow_mut();
        let listed = s.space_invitations.clone();
        s.invited.standing(&listed)
    };
    for n in standing {
        let (u, id, who) = (ui.clone(), n.id, n.identity);
        let accept: CardAct = Rc::new(move |b: &gtk::Button| {
            b.set_sensitive(false);
            accept_space_invitation(&u, id, who);
        });
        let (u, id, who) = (ui.clone(), n.id, n.identity);
        let no: CardAct = Rc::new(move |b: &gtk::Button| {
            b.set_sensitive(false);
            let u = u.clone();
            glib::spawn_future_local(async move {
                match service::asked(space_invitation_decline(&id)).await {
                    Ok(_) => {
                        u.state.borrow_mut().invited.answered(&who);
                        say(&u, crate::invited::DECLINED_SAID, None)
                    }
                    Err(e) => say(&u, &e, None),
                }
                refresh(&u);
            });
        });
        waiting_card(
            ui,
            &n.says,
            vec![
                (crate::invited::ACCEPT, accept),
                (crate::invited::NO_THANKS, no),
            ],
        );
    }
}

/// Uses an invitation from a shared space, by its node's id, with no
/// petname: they are shown by the name they give themselves until the
/// person gives them one. Its inviter's notice goes once it is used. One
/// their device no longer takes (a newer one took its place, node round
/// 1220d) is hidden, and a newer one listed within a while is accepted,
/// with no second notice (D324); if none comes, the service's words are
/// said and the Accept holds no longer: one that comes later waits in
/// Invitations. Any other failure is said, and the notice stays.
fn accept_space_invitation(ui: &Rc<Ui>, id: [u8; 16], who: [u8; 8]) {
    let u = ui.clone();
    glib::spawn_future_local(async move {
        match service::asked(space_invitation_accept(&id)).await {
            Ok(r) => {
                u.state.borrow_mut().invited.answered(&who);
                say(&u, &crate::invited::accepted_line(&r), None)
            }
            Err(e) if crate::invited::no_longer_taken(&e) => {
                log_said(&e);
                u.state.borrow_mut().invited.no_longer_taken(who, id);
                draw_invitations_open(&u);
                let w = u.clone();
                glib::timeout_add_local_once(
                    std::time::Duration::from_millis(crate::invited::NEWER_WITHIN_MS),
                    move || {
                        if w.state.borrow_mut().invited.lapsed(&who) {
                            say(&w, &e, None);
                            refresh(&w);
                        }
                    },
                );
            }
            Err(e) => say(&u, &e, None),
        }
        refresh(&u);
    });
}

/// The newer invitations to accept, of inviters whose older one the
/// person accepted here and they no longer took: answered as they are
/// listed, with no notice of their own, until that Accept lapses
/// ([`crate::invited::NEWER_WITHIN_MS`]).
fn accept_newer_invitations(ui: &Rc<Ui>) {
    let todo = {
        let mut s = ui.state.borrow_mut();
        let listed = s.space_invitations.clone();
        s.invited.newer_to_accept(&listed)
    };
    for (who, id) in todo {
        accept_space_invitation(ui, id, who);
    }
}

pub(crate) fn space_invitation_accept(id: &[u8; 16]) -> iface::SpaceInvitationAcceptArgs {
    iface::SpaceInvitationAcceptArgs {
        id: Some(records::id(id)),
        name: None,
    }
}

pub(crate) fn space_invitation_decline(id: &[u8; 16]) -> iface::SpaceInvitationDeclineArgs {
    iface::SpaceInvitationDeclineArgs {
        id: Some(records::id(id)),
    }
}

pub(crate) fn space_invitation_withdraw(id: &[u8; 16]) -> iface::SpaceInvitationWithdrawArgs {
    iface::SpaceInvitationWithdrawArgs {
        id: Some(records::id(id)),
    }
}

/// An invitation for a member of a group who is not a contact (D324),
/// written there sealed to them: the group by its id, the member by the
/// start of theirs, as `group-members` gives it.
pub(crate) fn space_invite(space: &[u8; 32], who: &[u8; 8]) -> iface::SpaceInviteArgs {
    iface::SpaceInviteArgs {
        space: Some(records::id(space)),
        who: Some(records::id(who)),
    }
}

/// Withdraws one of the person's own invitations, and says so.
fn withdraw_space_invitation(ui: &Rc<Ui>, id: [u8; 16], name: String) {
    let u = ui.clone();
    glib::spawn_future_local(async move {
        match service::asked(space_invitation_withdraw(&id)).await {
            Ok(_) => say(&u, &crate::invited::withdrawn_line(&name), None),
            Err(e) => say(&u, &e, None),
        }
        refresh(&u);
    });
}

/// The menu's Invitations (D324): those for the person, declined ones
/// included, each with Accept; then their own, each with Withdraw. Drawn
/// again while open as what is listed changes.
fn invitations(ui: &Rc<Ui>) {
    if let Some((d, _)) = ui.state.borrow().invitations_open.clone() {
        d.present(Some(&ui.window));
        return;
    }
    let col = column(12);
    margins(&col, 18, 18);
    col.append(&label(crate::invited::SAYS, &["dim-label"]));
    let listed = column(12);
    col.append(&listed);
    let view = adw::ToolbarView::new();
    view.add_top_bar(&adw::HeaderBar::new());
    view.set_content(Some(
        &gtk::ScrolledWindow::builder()
            .hscrollbar_policy(gtk::PolicyType::Never)
            .propagate_natural_height(true)
            .child(&col)
            .build(),
    ));
    let d = adw::Dialog::builder()
        .title(crate::invited::TITLE)
        .content_width(480)
        .content_height(560)
        .child(&view)
        .build();
    let done = done_button(&d);
    col.append(&done);
    d.set_focus(Some(&done));
    let u = ui.clone();
    d.connect_closed(move |_| u.state.borrow_mut().invitations_open = None);
    ui.state.borrow_mut().invitations_open = Some((d.clone(), listed));
    draw_invitations_open(ui);
    d.present(Some(&ui.window));
    refresh(ui);
}

/// The Invitations dialog's list, where it is open, as last listed.
fn draw_invitations_open(ui: &Rc<Ui>) {
    let Some((_, listed)) = ui.state.borrow().invitations_open.clone() else {
        return;
    };
    clear_unfocused(ui, &listed);
    // Not one its inviter no longer takes, while the service still lists it.
    let all: Vec<iface::SpaceInvitation> = {
        let s = ui.state.borrow();
        s.space_invitations
            .iter()
            .filter(|i| i.mine || !s.invited.is_gone(&i.id))
            .cloned()
            .collect()
    };
    let (for_you, yours) = crate::invited::split(&all);
    if all.is_empty() {
        let none = label(crate::invited::NONE, &[]);
        none.set_selectable(true);
        listed.append(&none);
    }
    let part = |title: &str| {
        let head = label(title, &["heading"]);
        listed.append(&head);
        let list = gtk::ListBox::new();
        list.add_css_class("boxed-list");
        list.set_selection_mode(gtk::SelectionMode::None);
        listed.append(&list);
        list
    };
    let line_of = |lead: &str, markup: &str, lines: &[String], button: gtk::Button| {
        let line = row(10);
        margins(&line, 8, 10);
        let words = column(2);
        words.set_hexpand(true);
        let l = one_line(lead, &["heading"]);
        l.set_markup(markup);
        l.set_selectable(true);
        words.append(&l);
        for t in lines {
            let w = label(t, &["dim-label", "caption"]);
            w.set_selectable(true);
            words.append(&w);
        }
        line.append(&words);
        button.set_valign(gtk::Align::Center);
        line.append(&button);
        line
    };
    if !for_you.is_empty() {
        let list = part(crate::invited::FOR_YOU);
        for i in for_you {
            // Their own name, in quotation marks, as such a name is (D141).
            let theirs = model::Named::theirs(&i.name);
            let accept = gtk::Button::with_label(crate::invited::ACCEPT);
            accept.add_css_class("suggested-action");
            let says = format!("{} {}", crate::invited::ACCEPT, i.name);
            accept.update_property(&[Property::Label(&says)]);
            note_words(&accept, &says);
            let (u, id, who) = (ui.clone(), i.id, i.identity);
            accept.connect_clicked(move |b| {
                b.set_sensitive(false);
                let mut short = [0u8; 8];
                short.copy_from_slice(&who[..8]);
                accept_space_invitation(&u, id, short);
            });
            let lines = crate::invited::for_you_lines(i);
            list.append(&line_of(&theirs.text(), &theirs.markup(), &lines, accept));
        }
    }
    if !yours.is_empty() {
        let list = part(crate::invited::YOURS);
        for i in yours {
            let withdraw = gtk::Button::with_label(crate::invited::WITHDRAW);
            withdraw.add_css_class("flat");
            let says = format!("{} the invitation for {}", crate::invited::WITHDRAW, i.name);
            withdraw.update_property(&[Property::Label(&says)]);
            note_words(&withdraw, &says);
            let (u, id, name) = (ui.clone(), i.id, i.name.clone());
            withdraw.connect_clicked(move |b| {
                b.set_sensitive(false);
                withdraw_space_invitation(&u, id, name.clone());
            });
            let markup = glib::markup_escape_text(&i.name).to_string();
            let lines = [crate::invited::yours_line(i)];
            list.append(&line_of(&i.name, &markup, &lines, withdraw));
        }
    }
}

/// An application's space the person took, whose owner asks them to take
/// it on (`app-taken` 8, 9; round 1220c), in spaces.md's words, as a
/// group's ask is put: Take it on, or No thanks, which the owner is not
/// told.
fn draw_take_on_apps(ui: &Rc<Ui>, asked: &[iface::AppTaken]) {
    for t in asked {
        let Some(says) = programs::take_on_says(t) else {
            continue;
        };
        let name = programs::taken_name(t);
        let answer = |yes: bool| -> CardAct {
            let (u, space, name) = (ui.clone(), t.space, name.clone());
            Rc::new(move |b: &gtk::Button| {
                b.set_sensitive(false);
                let (u, name) = (u.clone(), name.clone());
                glib::spawn_future_local(async move {
                    match service::asked(app_take_on(&space, yes)).await {
                        Ok(_) => say(&u, &programs::took_on_line(&name, yes), None),
                        Err(e) => say(&u, &e, None),
                    }
                    refresh(&u);
                });
            })
        };
        waiting_card(
            ui,
            &[says],
            vec![
                (model::TAKE_IT_ON, answer(true)),
                (model::APP_DECLINE, answer(false)),
            ],
        );
    }
}

/// The person's answer to an owner's ask to take an application's space
/// on (`app-take-on`).
pub(crate) fn app_take_on(space: &[u8; 32], yes: bool) -> iface::AppTakeOnArgs {
    iface::AppTakeOnArgs {
        space: Some(records::id(space)),
        yes: Some(yes),
    }
}

/// Saying no to a program's space offered (`app-decline`, D282).
pub(crate) fn app_decline(space: &[u8; 32]) -> iface::AppDeclineArgs {
    iface::AppDeclineArgs {
        space: Some(records::id(space)),
    }
}

/// Taking up a program's space offered, with the answer about the
/// always-on device where it was asked.
pub(crate) fn app_join(space: &[u8; 32], reach: Option<bool>) -> iface::AppJoinArgs {
    iface::AppJoinArgs {
        space: Some(records::id(space)),
        reach,
    }
}

/// Sends the person's answer to a program's question, and says what the
/// service said against it.
fn answer_app(ui: &Rc<Ui>, args: iface::AppAnswerArgs) {
    let u = ui.clone();
    glib::spawn_future_local(async move {
        if let Err(e) = service::asked(args).await {
            say(&u, &e, None);
        }
        refresh(&u);
    });
}

/// Preferences › Programs: each program the person was asked about, on
/// every device of theirs, and how much of each application it has (D366),
/// changed from the button beside it. Drawn again only when it changes.
fn draw_programs(ui: &Rc<Ui>, all: Vec<programs::ProgramShown>) {
    let p = &ui.settings;
    if p.programs_drawn.borrow().as_ref() == Some(&all) {
        return;
    }
    *p.programs_drawn.borrow_mut() = Some(all.clone());
    // The button just used keeps the keyboard, drawn anew.
    let used = gtk::prelude::GtkWindowExt::focus(&ui.window)
        .and_then(|f| f.ancestor(gtk::MenuButton::static_type()))
        .filter(|b| b.is_ancestor(&p.programs_list))
        .map(|b| b.widget_name());
    clear_unfocused(ui, &p.programs_list);
    if all.is_empty() {
        let none = label(model::APPROVALS_NONE, &["dim-label"]);
        none.set_selectable(true);
        p.programs_list.append(&none);
    }
    let mut again = None;
    for shown in all {
        let one = column(2);
        one.append(&label(&shown.name, &["heading"]));
        let on = format!("{}, {}", shown.on, shown.program);
        one.append(&label(&on, &["dim-label", "caption"]));
        for a in &shown.apps {
            let line = row(8);
            line.set_margin_top(6);
            let words = column(2);
            words.set_hexpand(true);
            words.append(&label(&a.title, &[]));
            words.append(&label(&programs::allowed_line(a), &["dim-label", "small"]));
            line.append(&words);
            let b = allowed_button(ui, &shown, a);
            let name = format!("{} {} {}", shown.on, shown.program, a.title);
            b.set_widget_name(&name);
            line.append(&b);
            one.append(&line);
            if used.as_deref() == Some(&*name) {
                again = Some(b);
            }
        }
        p.programs_list.append(&one);
    }
    if let Some(b) = again {
        b.grab_focus();
    }
}

/// How much of one application a program has, and a menu to change it.
fn allowed_button(
    ui: &Rc<Ui>,
    p: &programs::ProgramShown,
    a: &programs::AppAllowed,
) -> gtk::MenuButton {
    let menu = gio::Menu::new();
    menu.append(Some(programs::SET_ALL), Some("allow.all"));
    menu.append(Some(programs::SET_CHOSEN), Some("allow.chosen"));
    let may_stop = matches!(
        a.allowed,
        programs::Allowed::All | programs::Allowed::Chosen
    );
    if may_stop {
        menu.append(Some(programs::SET_OFF), Some("allow.off"));
    }
    let b = gtk::MenuButton::builder()
        .label(a.allowed.word())
        .menu_model(&menu)
        .valign(gtk::Align::Center)
        .css_classes(["flat"])
        .build();
    let word = a.allowed.word();
    let says = format!("{} for {} {}: {word}", a.title, p.name, p.on);
    b.update_property(&[Property::Label(&says)]);
    note_words(&b, &says);
    let acts = gio::SimpleActionGroup::new();
    let act = |name: &str, does: Box<dyn Fn()>| {
        let one = gio::SimpleAction::new(name, None);
        one.connect_activate(move |_, _| does());
        acts.add_action(&one);
    };
    let (u, id) = (ui.clone(), a.id);
    act(
        "all",
        Box::new(move || set_allowed(&u, approval_set(&id, None))),
    );
    let u = ui.clone();
    act(
        "off",
        Box::new(move || set_allowed(&u, approval_revoke(&id))),
    );
    let (u, choices) = (ui.clone(), programs::choices_set(p, a));
    act(
        "chosen",
        Box::new(move || {
            let u2 = u.clone();
            let chosen = move |spaces: Vec<[u8; 32]>| {
                set_allowed(&u2, approval_set(&id, Some(&spaces)));
            };
            let d = choose_dialog(&choices, ("Cancel", "Save"), || {}, chosen);
            storing_ui::present_over(&u, &d);
        }),
    );
    b.insert_action_group("allow", Some(&acts));
    b
}

/// Changes what a program has, and says what the service said against it.
fn set_allowed<A: iface::typed::Ask + 'static>(ui: &Rc<Ui>, req: A)
where
    A::Reply: 'static,
{
    let u = ui.clone();
    glib::spawn_future_local(async move {
        if let Err(e) = service::asked(req).await {
            say(&u, &e, None);
        }
        refresh(&u);
    });
}

/// Something a program keeps, beside which are Rename…, and Delete… where
/// nobody else is in it, or Leave….
#[derive(Clone, Debug, PartialEq)]
struct Mine {
    space: [u8; 32],
    name: String,
    standing: Standing,
}

/// How the person stands in an application's space of theirs: nobody else
/// is in it, so that it is deleted, not left; or it ended for them.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Standing {
    alone: bool,
    ended: bool,
}

impl Standing {
    fn of(l: &iface::Leaving) -> Self {
        Standing {
            alone: l.alone,
            ended: l.ended,
        }
    }
}

async fn standing(space: &[u8; 32]) -> Standing {
    let r = service::asked(app_members(space)).await;
    r.map(|r| Standing::of(&r.leaving)).unwrap_or_default()
}

/// Under the name of what ended for the person.
fn ended_line() -> gtk::Label {
    let says = label(programs::ENDED, &["dim-label", "small"]);
    says.set_selectable(true);
    says
}

/// What programs of the person's keep: each space an application's row
/// lists that the person is in and did not join from somebody.
fn draw_yours(ui: &Rc<Ui>, all: Vec<Mine>) {
    let p = &ui.settings;
    p.yours.set_visible(!all.is_empty());
    if *p.yours_drawn.borrow() == all {
        return;
    }
    *p.yours_drawn.borrow_mut() = all.clone();
    clear_unfocused(ui, &p.yours_list);
    for m in all {
        let Mine {
            space,
            name,
            standing,
        } = m;
        let line = row(8);
        let words = column(2);
        words.set_hexpand(true);
        words.set_valign(gtk::Align::Center);
        let named = label(&name, &[]);
        named.set_selectable(true);
        words.append(&named);
        if standing.ended {
            words.append(&ended_line());
        }
        line.append(&words);
        line.append(&rename_button(ui, space, &name));
        line.append(&leave_button(ui, space, &name, standing.alone));
        p.yours_list.append(&line);
    }
}

/// Preferences › Programs: every approval for one space, from before a
/// program was asked about once (D366), on every device, under what it
/// covers (D105), each with Revoke while it stands. Shown where there are
/// any, or where the service knows no other kind. Drawn again only when it
/// changes. A service that cannot list them shows nothing. Those `mine` the
/// person may leave from here.
fn draw_approvals(
    ui: &Rc<Ui>,
    all: Option<Vec<iface::ApprovalShown>>,
    mine: Vec<Mine>,
    older: bool,
) {
    let p = &ui.settings;
    let shown = all.as_ref().is_some_and(|a| !older || !a.is_empty());
    p.approvals.set_visible(shown);
    p.approvals.set_title(if older {
        programs::OLDER_TITLE
    } else {
        "Programs you allowed"
    });
    let now = (all.unwrap_or_default(), mine);
    if p.approvals_drawn.borrow().as_ref() == Some(&now) {
        return;
    }
    *p.approvals_drawn.borrow_mut() = Some(now.clone());
    let (all, mine) = now;
    clear_unfocused(ui, &p.approvals_list);
    if all.is_empty() {
        let none = label(model::APPROVALS_NONE, &["dim-label"]);
        none.set_selectable(true);
        p.approvals_list.append(&none);
    }
    for (covers, approvals) in model::approvals_by_space(&all) {
        let space = approvals.first().and_then(|a| a.space);
        let leaves = mine.iter().find(|m| Some(m.space) == space);
        let top = row(8);
        let joined = p
            .taken_drawn
            .borrow()
            .iter()
            .flatten()
            .any(|t| Some(t.space) == space && t.left != Some(true));
        let head = label(
            programs::approved_heading(&covers, space, leaves.is_some() || joined),
            &["heading"],
        );
        head.set_selectable(true);
        head.set_hexpand(true);
        top.append(&head);
        if let Some(m) = leaves {
            top.append(&rename_button(ui, m.space, &covers));
            top.append(&leave_button(ui, m.space, &covers, m.standing.alone));
        }
        p.approvals_list.append(&top);
        if leaves.is_some_and(|m| m.standing.ended) {
            p.approvals_list.append(&ended_line());
        }
        for a in approvals {
            let line = row(8);
            let words = column(2);
            words.set_hexpand(true);
            words.append(&one_line(&a.name, &[]));
            let may = label(&model::approval_line(a), &["dim-label", "small"]);
            may.set_selectable(true);
            words.append(&may);
            let program = label(&a.program, &["dim-label", "caption"]);
            program.set_selectable(true);
            words.append(&program);
            line.append(&words);
            if !a.revoked {
                let revoke = gtk::Button::with_label("Revoke");
                revoke.add_css_class("flat");
                revoke.set_valign(gtk::Align::Center);
                revoke
                    .update_property(&[Property::Label(&format!("Revoke {} on {covers}", a.name))]);
                let (u, id) = (ui.clone(), a.id);
                revoke.connect_clicked(move |b| {
                    b.set_sensitive(false);
                    let u = u.clone();
                    glib::spawn_future_local(async move {
                        if let Err(e) = service::asked(approval_revoke(&id)).await {
                            say(&u, &e, None);
                        }
                        refresh(&u);
                    });
                });
                line.append(&revoke);
            }
            p.approvals_list.append(&line);
        }
    }
}

/// Preferences › Programs, beside the approvals: each space the person
/// joined for their programs (`app-taken`, D320), what it is and which
/// programs on this device have it, with Revoke while it stands and
/// Leave… (D321), or Delete…, as the person's `standings` in them say, in
/// the same order. A service that cannot list them shows nothing. What the person left
/// is under Recently deleted.
fn draw_taken(ui: &Rc<Ui>, all: Option<Vec<iface::AppTaken>>, standings: Vec<Standing>) {
    let p = &ui.settings;
    p.taken.set_visible(all.is_some());
    let mut all = all.unwrap_or_default();
    all.retain(|t| t.left != Some(true));
    if p.taken_drawn.borrow().as_ref() == Some(&all) && *p.taken_standing.borrow() == standings {
        return;
    }
    *p.taken_standing.borrow_mut() = standings.clone();
    *p.taken_drawn.borrow_mut() = Some(all.clone());
    clear_unfocused(ui, &p.taken_list);
    if all.is_empty() {
        let none = label(programs::TAKEN_NONE, &["dim-label"]);
        none.set_selectable(true);
        p.taken_list.append(&none);
    }
    for (t, standing) in all.into_iter().zip(standings) {
        let line = column(4);
        let words = column(2);
        words.set_hexpand(true);
        let named = programs::taken_name(&t);
        let name = one_line(&named, &["heading"]);
        name.set_selectable(true);
        words.append(&name);
        let says = label(&programs::taken_line(&t), &["dim-label", "small"]);
        says.set_selectable(true);
        words.append(&says);
        if standing.ended {
            words.append(&ended_line());
        }
        // Rename… and Leave… beside it, as beside what the programs keep;
        // the others under them, as a narrow window has no room for four.
        let (top, under) = (row(8), row(8));
        top.append(&words);
        line.append(&top);
        under.set_halign(gtk::Align::End);
        line.append(&under);
        if !t.revoked {
            let revoke = gtk::Button::with_label(programs::TAKEN_REVOKE);
            revoke.add_css_class("flat");
            revoke.set_valign(gtk::Align::Center);
            let tells = format!("Revoke {named} for programs");
            revoke.update_property(&[Property::Label(&tells)]);
            note_words(&revoke, &tells);
            let (u, id) = (ui.clone(), t.id);
            revoke.connect_clicked(move |b| {
                b.set_sensitive(false);
                let u = u.clone();
                glib::spawn_future_local(async move {
                    if let Err(e) = service::asked(app_taken_revoke(&id)).await {
                        say(&u, &e, None);
                    }
                    refresh(&u);
                });
            });
            under.append(&revoke);
        }
        // Who is in it, with Add as a contact on those who are not
        // (D324), as in a group.
        let members = gtk::Button::with_label(programs::TAKEN_MEMBERS);
        members.add_css_class("flat");
        members.set_valign(gtk::Align::Center);
        let tells = programs::members_title(&named);
        members.update_property(&[Property::Label(&tells)]);
        note_words(&members, &tells);
        let (u, space, name) = (ui.clone(), t.space, named.clone());
        members.connect_clicked(move |_| app_members_dialog(&u, space, &name));
        under.append(&members);
        top.append(&rename_button(ui, t.space, &named));
        top.append(&leave_button(ui, t.space, &named, standing.alone));
        p.taken_list.append(&line);
    }
}

/// The members dialog of an application's space, and what it last drew.
struct AppMembersOpen {
    dialog: adw::Dialog,
    list: gtk::Box,
    space: [u8; 32],
    name: String,
    drawn: Option<(Vec<iface::Member>, Vec<[u8; 8]>)>,
}

/// Who is in an application's space the person took (`app-members`, 236),
/// from Preferences › Programs: each by the name this person sees, a
/// contact with the check mark, with their role; and beside each who is
/// not a contact Add as a contact, or, once invited, Withdraw, as a
/// group's Details offers (D324). Drawn again while open.
fn app_members_dialog(ui: &Rc<Ui>, space: [u8; 32], name: &str) {
    if let Some(open) = ui.state.borrow_mut().app_members_open.take() {
        open.dialog.force_close();
    }
    let col = column(12);
    margins(&col, 18, 18);
    col.append(&label(programs::MEMBERS_SAYS, &["dim-label"]));
    let list = column(8);
    col.append(&list);
    let view = adw::ToolbarView::new();
    view.add_top_bar(&adw::HeaderBar::new());
    view.set_content(Some(
        &gtk::ScrolledWindow::builder()
            .hscrollbar_policy(gtk::PolicyType::Never)
            .propagate_natural_height(true)
            .child(&col)
            .build(),
    ));
    let d = adw::Dialog::builder()
        .title(programs::members_title(name))
        .content_width(440)
        .content_height(520)
        .child(&view)
        .build();
    let done = done_button(&d);
    col.append(&done);
    d.set_focus(Some(&done));
    let u = ui.clone();
    d.connect_closed(move |closed| {
        let mut s = u.state.borrow_mut();
        if s.app_members_open
            .as_ref()
            .is_some_and(|o| &o.dialog == closed)
        {
            s.app_members_open = None;
        }
    });
    ui.state.borrow_mut().app_members_open = Some(AppMembersOpen {
        dialog: d.clone(),
        list,
        space,
        name: name.to_owned(),
        drawn: None,
    });
    d.present(Some(&ui.window));
    let u = ui.clone();
    glib::spawn_future_local(async move { load_app_members(&u).await });
}

/// The open members dialog's list, asked anew; drawn again only where its
/// members, or the person's invitations among them, changed. A service
/// that cannot say says why, in the list.
async fn load_app_members(ui: &Rc<Ui>) {
    let Some(space) = ui.state.borrow().app_members_open.as_ref().map(|o| o.space) else {
        return;
    };
    let asked = service::asked(app_members(&space)).await;
    let (list, name) = {
        let s = ui.state.borrow();
        let Some(open) = s.app_members_open.as_ref().filter(|o| o.space == space) else {
            return;
        };
        (open.list.clone(), open.name.clone())
    };
    let members = match asked {
        Ok(r) => r.members,
        Err(e) => {
            clear(&list);
            let why = label(&e, &["dim-label"]);
            why.set_selectable(true);
            list.append(&why);
            if let Some(open) = ui.state.borrow_mut().app_members_open.as_mut() {
                open.drawn = None;
            }
            return;
        }
    };
    let invited: Vec<[u8; 8]> = {
        let listed = &ui.state.borrow().space_invitations;
        members
            .iter()
            .filter(|m| crate::invited::mine_for(listed, &space, &m.id).is_some())
            .map(|m| m.id)
            .collect()
    };
    let now = (members, invited);
    {
        let mut s = ui.state.borrow_mut();
        let Some(open) = s.app_members_open.as_mut() else {
            return;
        };
        if open.drawn.as_ref() == Some(&now) {
            return;
        }
        open.drawn = Some(now.clone());
    }
    clear_unfocused(ui, &list);
    let members = now.0;
    let named = named_members(ui, &name, &members);
    for (m, n) in members
        .iter()
        .zip(&named)
        .filter(|(m, _)| model::still_in(m))
    {
        let line = row(8);
        let picture = picture_here(ui, m.you, m.picture.as_deref());
        line.append(&face(&initial_of(&n.lead.name), picture.as_deref(), 28));
        let mut shown = n.lead.markup();
        if let Some(role) = model::role_label(&m.role) {
            shown = format!("{shown} · {role}");
        }
        let words = column(0);
        words.set_hexpand(true);
        words.set_valign(gtk::Align::Center);
        let top = row(6);
        let lead = one_line(&n.lead.text(), &[]);
        lead.set_markup(&shown);
        lead.set_selectable(true);
        top.append(&lead);
        if n.contact {
            top.append(&contact_mark());
        }
        words.append(&top);
        if let Some(b) = &n.beneath {
            let l = one_line(&b.whole(), &["dim-label", "caption"]);
            l.set_markup(&b.whole_markup());
            words.append(&l);
        }
        if let Some(same) = &n.same {
            words.append(&label(same, &["warning", "caption"]));
        }
        for untrusted in model::member_untrusted_lines(m) {
            words.append(&label(&untrusted, &["warning", "caption"]));
        }
        let invite = invite_button(ui, &space, m, &n.said(), true, &words);
        line.append(&words);
        if let Some(b) = invite {
            line.append(&b);
        }
        list.append(&line);
    }
    if let Some(left) = model::left_line(&members) {
        list.append(&label(&left, &["dim-label", "small"]));
    }
}

/// Who is in an application's space the person took, every page of them.
pub(crate) fn app_members(space: &[u8; 32]) -> iface::AppMembersArgs {
    iface::AppMembersArgs {
        space: Some(records::id(space)),
        ..iface::AppMembersArgs::new()
    }
}

/// Rename…, beside an application's space the person is in, known by its
/// id: another may have the same name.
fn rename_button(ui: &Rc<Ui>, space: [u8; 32], name: &str) -> gtk::Button {
    let rename = gtk::Button::with_label(programs::RENAME);
    rename.add_css_class("flat");
    rename.set_valign(gtk::Align::Center);
    let tells = crate::asking::rename_title(name);
    rename.update_property(&[Property::Label(&tells)]);
    note_words(&rename, &tells);
    let (u, name) = (ui.clone(), name.to_owned());
    rename.connect_clicked(move |_| {
        let (u, name) = (u.clone(), name.clone());
        glib::spawn_future_local(async move {
            match service::asked(app_members(&space)).await {
                Ok(r) => {
                    asking_ui::rename_window(&u, space, &name, crate::asking::others_in(&r.members))
                }
                Err(e) => say(&u, &e, None),
            }
        });
    });
    rename
}

/// Leave…, beside an application's space the person is in.
/// Delete… in its place where nobody else is: `alone`.
fn leave_button(ui: &Rc<Ui>, space: [u8; 32], name: &str, alone: bool) -> gtk::Button {
    let (words, does) = match alone {
        true => (programs::DELETE, crate::asking::DELETE),
        false => (programs::TAKEN_LEAVE, crate::asking::LEAVE),
    };
    let leave = gtk::Button::with_label(words);
    leave.add_css_class("flat");
    leave.add_css_class("error");
    leave.set_valign(gtk::Align::Center);
    let tells = format!("{does} {name}");
    leave.update_property(&[Property::Label(&tells)]);
    note_words(&leave, &tells);
    let (u, name) = (ui.clone(), name.to_owned());
    leave.connect_clicked(move |_| {
        let (u, name) = (u.clone(), name.clone());
        glib::spawn_future_local(async move {
            // Who else is in it: with nobody it is deleted, not left.
            match service::asked(app_members(&space)).await {
                Ok(r) => asking_ui::leave_from_preferences(&u, space, &name, &r),
                Err(e) => say(&u, &e, None),
            }
        });
    });
    leave
}

/// An always-on device that is new: which of the person's groups to share
/// it with, each to tick, asked once. A group it is shared with already
/// comes ticked, and unticked, Share stops it there; since a host is named
/// unasked only in a relationship (D166), that is a group the person
/// shared it with before. With no group there is nothing to ask.
fn draw_new_devices(ui: &Rc<Ui>, groups: &[Conversation]) {
    let new = ui.state.borrow().new_devices.clone();
    let groups: Vec<&Conversation> = groups.iter().filter(|g| g.is_group()).collect();
    for d in new {
        if groups.is_empty() {
            device_asked_about(ui, &d.key);
            continue;
        }
        let card = column(6);
        card.add_css_class("card");
        card.add_css_class("roomy");
        margins(&card, 8, 10);
        card.append(&label(&model::new_device_question(&d.name), &[]));
        let mut ticks: Vec<(gtk::CheckButton, [u8; 32], model::Reach)> = Vec::new();
        for g in &groups {
            let tick = gtk::CheckButton::with_label(&g.name);
            let at = (d.key.clone(), g.group.unwrap_or_default());
            let choice = ui.state.borrow().ticked.get(&at).copied();
            tick.set_active(model::device_ticked(choice, &g.reach));
            let (u, a) = (ui.clone(), at.clone());
            tick.connect_toggled(move |t| {
                u.state.borrow_mut().ticked.insert(a.clone(), t.is_active());
            });
            card.append(&tick);
            ticks.push((tick, at.1, g.reach.clone()));
        }
        card.append(&label(model::NEW_DEVICE_SEEN, &["dim-label", "small"]));
        let buttons = row(8);
        let share = gtk::Button::with_label(model::SHARE);
        share.add_css_class("suggested-action");
        let (u, key) = (ui.clone(), d.key.clone());
        share.connect_clicked(move |_| {
            let changes: Vec<([u8; 32], bool)> = ticks
                .iter()
                .filter_map(|(t, g, r)| model::device_share(r, t.is_active()).map(|s| (*g, s)))
                .collect();
            let (u, key) = (u.clone(), key.clone());
            glib::spawn_future_local(async move {
                for (group, share) in changes {
                    Answer::Reach(share_with(&group, share)).send(&u).await;
                }
                device_asked_about(&u, &key);
                refresh(&u);
            });
        });
        let not_now = gtk::Button::with_label(model::NOT_NOW);
        let (u, key) = (ui.clone(), d.key.clone());
        not_now.connect_clicked(move |_| {
            device_asked_about(&u, &key);
            refresh(&u);
        });
        buttons.append(&share);
        buttons.append(&not_now);
        card.append(&buttons);
        ui.waiting.append(&card);
    }
}

/// Who is in a group, with what this person may do about each, and
/// beneath them who has left it.
fn draw_members(ui: &Rc<Ui>, c: &Conversation, members: &[iface::Member]) {
    let list = &ui.chat.members;
    let Some(group) = c.group else {
        clear(list);
        *ui.chat.members_drawn.borrow_mut() = None;
        return;
    };
    // What this person may do about each is what their role is in it, and
    // nothing in a group that ended for them.
    let mine = members
        .iter()
        .find(|m| m.you && !model::taken_out(m))
        .map(|m| &*m.role)
        .filter(|_| c.open())
        .unwrap_or("");
    *ui.chat.my_role.borrow_mut() = (c.id.clone(), mine.to_owned());
    draw_writing(ui, c);
    draw_moves(ui, c);
    // Drawn again only where something of it changed: a refresh for
    // anything else leaves the lines, and a menu open on one, as they are.
    // The service may list the same people in another order. The group's
    // name is in what its menus say, so it is part of it.
    // The person's own invitations waiting there (D324) change the lines.
    let invited: Vec<[u8; 8]> = {
        let listed = &ui.state.borrow().space_invitations;
        members
            .iter()
            .filter(|m| crate::invited::mine_for(listed, &group, &m.id).is_some())
            .map(|m| m.id)
            .collect()
    };
    let whose = format!(
        "{}\n{}\n{:?}\n{invited:?}",
        c.id, c.name, c.asked_take_on_ids
    );
    let now = (whose, c.open(), mine.to_owned(), members.to_vec());
    let same = ui
        .chat
        .members_drawn
        .borrow()
        .as_ref()
        .is_some_and(|was| model::same_people(was, &now));
    if same {
        return;
    }
    *ui.chat.members_drawn.borrow_mut() = Some(now);
    clear(list);
    let named = named_members(ui, &c.name, members);
    // The service goes on listing someone who has left, or was taken out
    // when it moved on, and says so of them. They are not in it, so they
    // are not shown among its members.
    for (m, n) in members
        .iter()
        .zip(&named)
        .filter(|(m, _)| model::still_in(m))
    {
        let line = row(8);
        // Their picture opens their names (clients.md), but the person's own.
        let picture = picture_here(ui, m.you, m.picture.as_deref());
        let pic = face(&initial_of(&n.lead.name), picture.as_deref(), 28);
        if m.you {
            line.append(&pic);
        } else {
            let b = gtk::Button::new();
            b.set_child(Some(&pic));
            b.add_css_class("flat");
            b.add_css_class("circular");
            b.set_valign(gtk::Align::Center);
            let says = model::names_of(&n.lead);
            b.set_tooltip_text(Some(&says));
            b.update_property(&[Property::Label(&says)]);
            let (u, id) = (ui.clone(), m.id);
            b.connect_clicked(move |_| show_names(&u, records::id(&id), Some(group)));
            line.append(&b);
        }
        // Who leads, and whose the name is (D141); a contact with the
        // check mark; each one's role beside their name: Owner, Admin, or
        // Reader.
        let mut name = n.lead.markup();
        if let Some(role) = model::role_label(&m.role) {
            name = format!("{name} · {role}");
        }
        let words = column(0);
        words.set_hexpand(true);
        words.set_valign(gtk::Align::Center);
        let top = row(6);
        let lead = one_line(&n.lead.text(), &[]);
        lead.set_markup(&name);
        top.append(&lead);
        if n.contact {
            top.append(&contact_mark());
        }
        words.append(&top);
        // Beneath, the group's name for them, with whose it is; and the
        // same-name warning.
        if let Some(b) = &n.beneath {
            let l = one_line(&b.whole(), &["dim-label", "caption"]);
            l.set_markup(&b.whole_markup());
            words.append(&l);
        }
        if let Some(same) = &n.same {
            words.append(&label(same, &["warning", "caption"]));
        }
        // Someone this device knows to be contested or frozen, beside
        // their name: which of the two (D276), then the service's words.
        for untrusted in model::member_untrusted_lines(m) {
            words.append(&label(&untrusted, &["warning", "caption"]));
        }
        // How this person reaches them, in words (D89).
        if let Some(reach) = model::reach_words(m) {
            words.append(&one_line(&reach, &["dim-label", "caption"]));
        }
        // Someone in it who is not a contact (D324): Add as a contact, or,
        // once invited, that it waits, with Withdraw.
        let invite = invite_button(ui, &group, m, &n.said(), c.open(), &words);
        line.append(&words);
        if let Some(b) = invite {
            line.append(&b);
        }
        // Make admin is its own item; Change role… offers the rest.
        let admin = model::may_make_admin(mine, &m.role, m.you);
        let mut roles = if m.you {
            Vec::new()
        } else {
            model::roles_offered(mine, &m.role)
        };
        if admin {
            roles.retain(|r| *r != "admin");
            if roles.iter().all(|r| *r == m.role) {
                roles.clear();
            }
        }
        let out = model::may_take_out(mine, &m.role, m.you);
        // To the owner: ask them to take it on, or take the ask back (D293).
        let hand = model::may_hand_on(mine, m).then(|| model::was_asked_take_on(c, &m.id));
        // Asking whoever looks after the group to introduce them (D244),
        // beside adding them directly.
        let meet = !m.you && !m.contact;
        if out || admin || !roles.is_empty() || hand.is_some() || meet {
            line.append(&member_menu(
                ui,
                c,
                &group,
                m,
                (out, admin, hand, meet),
                roles,
            ));
        }
        list.append(&line);
    }
    // Beneath them, who has left.
    if let Some(left) = model::left_line(members) {
        list.append(&label(&left, &["dim-label", "small"]));
    }
    if let Some(out) = model::taken_out_members_line(members) {
        list.append(&label(&out, &["dim-label", "small"]));
    }
}

/// Beside a member of a shared space, a group or an application's space,
/// who is not a contact (D324): Add as a contact, which asks `space-invite`
/// with the space's id and the member's (never a name: one who is not a
/// contact is named by the name they gave themselves, which another may
/// give too); or, once invited, that it waits, said beneath their name in
/// `words`, with Withdraw. None for the person, a contact, someone this
/// device knows to be contested or frozen, or where the space is not
/// `open` for them. A refusal is said as the service words it (the
/// short-lived "this space needs a new key…" among them), and the button
/// can be pressed again.
fn invite_button(
    ui: &Rc<Ui>,
    space: &[u8; 32],
    m: &iface::Member,
    shown: &str,
    open: bool,
    words: &gtk::Box,
) -> Option<gtk::Button> {
    let stranger = !m.you && !m.contact && open;
    let trusted = m.contested != Some(true) && m.frozen != Some(true);
    if !(stranger && trusted) {
        return None;
    }
    let waiting = {
        let listed = &ui.state.borrow().space_invitations;
        crate::invited::mine_for(listed, space, &m.id).map(|i| i.id)
    };
    let shown = shown.to_owned();
    let b = match waiting {
        Some(id) => {
            // Whole, on two lines if need be: the row is narrow beside
            // Withdraw.
            words.append(&label(
                crate::invited::INVITED_MARK,
                &["dim-label", "caption"],
            ));
            let b = gtk::Button::with_label(crate::invited::WITHDRAW);
            let says = format!("{} the invitation for {shown}", crate::invited::WITHDRAW);
            b.update_property(&[Property::Label(&says)]);
            note_words(&b, &says);
            let u = ui.clone();
            b.connect_clicked(move |b| {
                b.set_sensitive(false);
                withdraw_space_invitation(&u, id, shown.clone());
            });
            b
        }
        None => {
            let b = gtk::Button::with_label(crate::invited::ADD_AS_CONTACT);
            let says = format!("{} {shown}", crate::invited::ADD_AS_CONTACT);
            b.update_property(&[Property::Label(&says)]);
            note_words(&b, &says);
            let (u, req) = (ui.clone(), space_invite(space, &m.id));
            b.connect_clicked(move |b| {
                b.set_sensitive(false);
                let (u, req, name, b) = (u.clone(), req.clone(), shown.clone(), b.clone());
                glib::spawn_future_local(async move {
                    match service::asked(req).await {
                        Ok(_) => say(&u, &crate::invited::invited_line(&name), None),
                        Err(e) => {
                            b.set_sensitive(true);
                            say(&u, &e, None)
                        }
                    }
                    refresh(&u);
                });
            });
            b
        }
    };
    b.add_css_class("flat");
    b.set_valign(gtk::Align::Center);
    Some(b)
}

/// What this person may do about one member of a group: take them out of
/// it, or change their role, each asked first in a dialog.
fn member_menu(
    ui: &Rc<Ui>,
    c: &Conversation,
    group: &[u8; 32],
    m: &iface::Member,
    (out, admin, hand, meet): (bool, bool, Option<bool>, bool),
    roles: Vec<&'static str>,
) -> gtk::MenuButton {
    let menu = gtk::MenuButton::new();
    menu.set_icon_name("view-more-symbolic");
    menu.add_css_class("flat");
    menu.set_valign(gtk::Align::Center);
    let says = format!("What to do about {}", m.name);
    menu.set_tooltip_text(Some(&says));
    menu.update_property(&[Property::Label(&says)]);
    let pop = gtk::Popover::new();
    let items = column(0);
    let (name, who, role) = (c.name.clone(), m.name.clone(), m.role.to_string());
    let id = m.id;
    if meet {
        let b = menu_item("Ask to meet", "system-users-symbolic");
        let (u, p, req) = (ui.clone(), pop.clone(), ask_to_meet(group, &id));
        b.connect_clicked(move |_| {
            p.popdown();
            let (u, req) = (u.clone(), req.clone());
            glib::spawn_future_local(async move {
                match service::asked(req).await {
                    Ok(_) => say(&u, "Asked", None),
                    Err(e) => say(&u, &e, None),
                }
            });
        });
        items.append(&b);
    }
    if admin {
        let b = menu_item(&format!("{}…", model::MAKE_ADMIN), "starred-symbolic");
        let (u, p, g, name, m) = (ui.clone(), pop.clone(), *group, name.clone(), m.clone());
        b.connect_clicked(move |_| {
            p.popdown();
            make_admin(&u, &g, &name, &m);
        });
        items.append(&b);
    }
    if !roles.is_empty() {
        let b = menu_item("Change role…", "system-users-symbolic");
        let (u, p, g, name, who, role) = (
            ui.clone(),
            pop.clone(),
            *group,
            name.clone(),
            who.clone(),
            role.clone(),
        );
        b.connect_clicked(move |_| {
            p.popdown();
            change_role(&u, &g, &name, (&who, &id), &role, &roles);
        });
        items.append(&b);
    }
    match hand {
        Some(false) => {
            let b = menu_item(model::HAND_ON, "go-next-symbolic");
            let (u, p, g, name, who) = (ui.clone(), pop.clone(), *group, name.clone(), who.clone());
            b.connect_clicked(move |_| {
                p.popdown();
                ask_hand_on(&u, &g, &name, (&who, &id));
            });
            items.append(&b);
        }
        Some(true) => {
            let b = menu_item(model::WITHDRAW_ASK, "edit-undo-symbolic");
            let (u, p, req, done) = (
                ui.clone(),
                pop.clone(),
                hand_on(group, &id, false),
                model::hand_on_asked_line(&who, &name, false),
            );
            b.connect_clicked(move |_| {
                p.popdown();
                send_change(&u, req.clone(), done.clone());
            });
            items.append(&b);
        }
        None => {}
    }
    if out {
        let b = menu_item("Take out of the group…", "list-remove-symbolic");
        let (u, p, g) = (ui.clone(), pop.clone(), *group);
        b.connect_clicked(move |_| {
            p.popdown();
            take_out_of_group(&u, &g, &name, (&who, &id));
        });
        items.append(&b);
    }
    pop.set_child(Some(&items));
    menu.set_popover(Some(&pop));
    menu
}

/// A confirmation over the window (AdwAlertDialog): a heading, what is
/// said, what is put under it, and Cancel beside the answer, which `act`
/// carries out; a destructive answer is red (design language §3).
fn asking(
    ui: &Rc<Ui>,
    title: &str,
    says: &str,
    under: Option<&gtk::Widget>,
    answer: &str,
    destructive: bool,
    act: impl Fn() + 'static,
) {
    let d = adw::AlertDialog::new(Some(title), Some(says));
    if let Some(w) = under {
        d.set_extra_child(Some(w));
    }
    d.add_response("cancel", "Cancel");
    d.add_response("yes", answer);
    d.set_response_appearance(
        "yes",
        if destructive {
            adw::ResponseAppearance::Destructive
        } else {
            adw::ResponseAppearance::Suggested
        },
    );
    d.set_default_response(Some(if destructive { "cancel" } else { "yes" }));
    d.set_close_response("cancel");
    d.connect_response(Some("yes"), move |_, _| act());
    storing_ui::present_over(ui, &d);
}

/// Asks before taking someone out of a group, saying what it does, and
/// sends it. The service's answer is said as it gives it.
fn take_out_of_group(ui: &Rc<Ui>, group: &[u8; 32], name: &str, (who, id): (&str, &[u8; 8])) {
    let req = take_out_of(group, id);
    let done = model::taken_out_line(who, name);
    let u = ui.clone();
    asking(
        ui,
        &model::take_out_title(who, name),
        &model::take_out_says(who, name),
        None,
        model::TAKE_OUT,
        true,
        move || send_change(&u, req.clone(), done.clone()),
    );
}

/// Takes a member who can no longer be trusted out of a group this person
/// owns, by their id, asked first as any taking out is.
fn take_frozen_out(ui: &Rc<Ui>, group: &[u8; 32], name: &str, f: &model::FrozenShown) {
    let req = iface::GroupRemoveArgs {
        group: Some(records::id(group)),
        who: Some(records::id(&f.id)),
    };
    let done = model::taken_out_line(&f.name, name);
    let u = ui.clone();
    asking(
        ui,
        &model::take_out_title(&f.name, name),
        &model::take_out_says(&f.name, name),
        None,
        model::TAKE_OUT,
        true,
        move || send_change(&u, req.clone(), done.clone()),
    );
}

/// Asks which role to give someone in a group, among those this person
/// may give, and sends it.
fn change_role(
    ui: &Rc<Ui>,
    group: &[u8; 32],
    name: &str,
    (who, id): (&str, &[u8; 8]),
    now: &str,
    roles: &[&str],
) {
    let choices = column(8);
    let mut first: Option<gtk::CheckButton> = None;
    let picked = Rc::new(RefCell::new(now.to_owned()));
    for (role, called, what) in model::ROLES.iter().filter(|r| roles.contains(&r.0)) {
        let b = gtk::CheckButton::with_label(&format!("{called}: {what}"));
        b.set_widget_name(role);
        if let Some(f) = &first {
            b.set_group(Some(f));
        } else {
            first = Some(b.clone());
        }
        b.set_active(*role == now);
        let (p, role) = (picked.clone(), role.to_string());
        b.connect_toggled(move |b| {
            if b.is_active() {
                *p.borrow_mut() = role.clone();
            }
        });
        choices.append(&b);
    }
    if roles.contains(&"reader") {
        let says = format!("{} {}", model::LOWER_ROLE_SAYS, model::replaces_line(name));
        choices.append(&label(&says, &["dim-label", "small"]));
    }
    let (u, group, name, who, now, id) = (
        ui.clone(),
        *group,
        name.to_owned(),
        who.to_owned(),
        now.to_owned(),
        *id,
    );
    asking(
        ui,
        &model::role_title(&who, &name),
        &format!("What may {who} do in {name}?"),
        Some(choices.upcast_ref()),
        model::CHANGE_ROLE,
        false,
        move || {
            let role = picked.borrow().clone();
            if role == now {
                return;
            }
            let req = role_of(&group, &id, &role);
            send_change(&u, req, model::role_changed_line(&who, &role, &name));
        },
    );
}

/// Sends a change to who is in a group, and says `done` once it is made,
/// or the service's words where it is not. A group that moved on is
/// followed to its new id when the list is drawn.
fn send_change<A: iface::typed::Ask + 'static>(ui: &Rc<Ui>, req: A, done: String)
where
    A::Reply: 'static,
{
    let u = ui.clone();
    glib::spawn_future_local(async move {
        match service::asked(req).await {
            Ok(_) => say(&u, &done, None),
            Err(e) => say(&u, &e, None),
        }
        refresh(&u);
    });
}

/// A dialog that picks people: with a name above them for a new group, or
/// just one person.
// Three callers, each giving every one of them.
#[allow(clippy::too_many_arguments)]
fn pick_people(
    ui: &Rc<Ui>,
    title: &str,
    action: &str,
    named: bool,
    one: bool,
    at_least: usize,
    people: Vec<Conversation>,
    done: impl Fn(&Rc<Ui>, String, Vec<Conversation>) + 'static,
) {
    let adding = Adding::default();
    pick_people_with(
        ui, title, action, named, one, at_least, people, adding, done,
    );
}

/// What a dialog that adds people says beyond them, in the step itself:
/// the note on every add (D241, D254), redrawn as people are ticked, and
/// whatever else the step asks (New group's always-on device, D182).
#[derive(Default)]
struct Adding {
    note: Option<Box<NoteOf>>,
    more: Option<gtk::Widget>,
}

/// The note said of those ticked so far.
type NoteOf = dyn Fn(&[String]) -> String;

/// [`pick_people`], with what [`Adding`] says.
#[allow(clippy::too_many_arguments)]
fn pick_people_with(
    ui: &Rc<Ui>,
    title: &str,
    action: &str,
    named: bool,
    one: bool,
    at_least: usize,
    people: Vec<Conversation>,
    adding: Adding,
    done: impl Fn(&Rc<Ui>, String, Vec<Conversation>) + 'static,
) {
    let win = gtk::Window::builder()
        .title(title)
        .transient_for(&ui.window)
        .modal(true)
        .default_width(380)
        .default_height(460)
        .build();
    let col = column(10);
    margins(&col, 16, 16);
    col.append(&label(title, &["heading"]));
    let name = gtk::Entry::new();
    name.set_placeholder_text(Some("Name"));
    name.update_property(&[Property::Label("Name")]);
    name.set_visible(named);
    col.append(&name);
    if named {
        col.append(&label("Who is in it", &["dim-label"]));
    }
    let list = gtk::ListBox::new();
    list.add_css_class("boxed-list");
    list.set_selection_mode(if one {
        gtk::SelectionMode::Single
    } else {
        gtk::SelectionMode::None
    });
    let mut picks: Vec<(gtk::CheckButton, Conversation)> = Vec::new();
    for c in people {
        let r = gtk::ListBoxRow::new();
        r.set_widget_name(&c.id);
        // Each by the name the list leads with, whose it is (D141).
        let lead = model::list_lead(&c).text();
        if one {
            let l = label(&lead, &[]);
            margins(&l, 10, 12);
            r.set_child(Some(&l));
        } else {
            let b = gtk::CheckButton::with_label(&lead);
            r.set_child(Some(&b));
            picks.push((b, c.clone()));
        }
        r.set_tooltip_text(Some(&c.name));
        note_words(&r, &c.name);
        list.append(&r);
    }
    let scroll = gtk::ScrolledWindow::builder()
        .child(&list)
        .vexpand(true)
        .min_content_height(200)
        .hscrollbar_policy(gtk::PolicyType::Never)
        .build();
    col.append(&scroll);
    // The note on every add, said of whoever is ticked so far.
    if let Some(note) = adding.note {
        let says = label(&note(&[]), &["dim-label", "small"]);
        says.set_xalign(0.0);
        col.append(&says);
        let boxes: Vec<(gtk::CheckButton, String)> = picks
            .iter()
            .map(|(b, c)| (b.clone(), c.name.clone()))
            .collect();
        let note: Rc<NoteOf> = Rc::from(note);
        for (b, _) in &boxes {
            let (all, says, note) = (boxes.clone(), says.clone(), note.clone());
            b.connect_toggled(move |_| {
                let ticked: Vec<String> = all
                    .iter()
                    .filter(|(b, _)| b.is_active())
                    .map(|(_, n)| n.clone())
                    .collect();
                says.set_text(&note(&ticked));
            });
        }
    }
    if let Some(more) = &adding.more {
        col.append(more);
    }
    let buttons = row(8);
    buttons.set_halign(gtk::Align::End);
    let cancel = gtk::Button::with_label("Cancel");
    let go = gtk::Button::with_label(action);
    go.add_css_class("suggested-action");
    buttons.append(&cancel);
    buttons.append(&go);
    // Only once as many are picked as it takes: two for a group call.
    if !one && at_least > 1 {
        go.set_sensitive(false);
        let boxes: Vec<gtk::CheckButton> = picks.iter().map(|(b, _)| b.clone()).collect();
        for b in &boxes {
            let (all, go) = (boxes.clone(), go.clone());
            b.connect_toggled(move |_| {
                let n = all.iter().filter(|b| b.is_active()).count();
                go.set_sensitive(n >= at_least);
            });
        }
    }
    col.append(&buttons);
    win.set_child(Some(&col));
    let w = win.clone();
    cancel.connect_clicked(move |_| w.close());
    let all: Vec<Conversation> = {
        let s = ui.state.borrow();
        s.conversations.clone()
    };
    let (u, w, l, n) = (ui.clone(), win.clone(), list.clone(), name.clone());
    go.connect_clicked(move |_| {
        let chosen: Vec<Conversation> = if one {
            let id = l.selected_row().map(|r| r.widget_name().to_string());
            all.iter()
                .filter(|c| Some(&c.id) == id.as_ref())
                .cloned()
                .collect()
        } else {
            picks
                .iter()
                .filter(|(b, _)| b.is_active())
                .map(|(_, c)| c.clone())
                .collect()
        };
        if chosen.len() < at_least.max(1) {
            return;
        }
        let text = n.text().trim().to_owned();
        if named && text.is_empty() {
            n.grab_focus();
            return;
        }
        w.close();
        done(&u, text, chosen);
    });
    win.present();
}

/// The people this person may put in a group or introduce: those they
/// trust, other than `but`.
/// The contacts reached directly, to pick from, but those whose keys
/// (`Conversation::id`) are in `but`.
fn trusted_people(ui: &Ui, but: &[String]) -> Vec<Conversation> {
    let s = ui.state.borrow();
    let them = s
        .conversations
        .iter()
        .filter(|c| !c.is_group() && c.trusted);
    them.filter(|c| !but.contains(&c.id)).cloned().collect()
}

/// The ids of those picked, as a request names people: by id, never by a
/// name, which may be another's too (D141).
fn ids_of(chosen: &[Conversation]) -> Vec<[u8; 8]> {
    chosen
        .iter()
        .filter_map(|c| match c.chat {
            ChatId::Person(id) => Some(id),
            _ => None,
        })
        .collect()
}

fn new_group(ui: &Rc<Ui>) {
    let u = ui.clone();
    glib::spawn_future_local(async move {
        let what = always_on_addresses().await;
        new_group_asking(&u, what);
    });
}

/// Where this person's always-on devices can be reached, as the recovery
/// sheet names them: what a group they say yes to would see. Empty where
/// they have none, or the service cannot say.
async fn always_on_addresses() -> Vec<String> {
    let Ok(sheet) = service::asked(iface::RecoverySheetArgs::new()).await else {
        return Vec::new();
    };
    let own = records::own_hosts(&sheet);
    own.flat_map(|h| h.addresses.iter().cloned()).collect()
}

/// Whose devices a yes by hand in `space` names besides the person's own
/// always-on devices: those of contacts who keep their messages (D328).
fn friends_named(ui: &Ui, space: &str) -> Option<String> {
    let named = ui
        .state
        .borrow()
        .hosting
        .as_ref()
        .map(model::HostingList::named_with_mine)
        .unwrap_or_default();
    model::friends_named_line(&named, space)
}

/// New group: who is in it, the note that they see its whole history
/// (D254), and, where the person has an always-on device, whether the
/// group may see it, asked as it is made (D166, D182): unticked is the
/// person's no, and sent as one.
fn new_group_asking(ui: &Rc<Ui>, what: Vec<String>) {
    let people = trusted_people(ui, &[]);
    let share = (!what.is_empty()).then(|| choice(model::SHARE_HERE));
    let more = share.as_ref().map(|share| {
        let part = column(4);
        part.append(share);
        let mut says = model::share_question("this group", &what);
        if let Some(f) = friends_named(ui, "this group") {
            says = format!("{says} {f}");
        }
        let says = label(&says, &["dim-label", "small"]);
        says.set_xalign(0.0);
        part.append(&says);
        part.upcast::<gtk::Widget>()
    });
    let adding = Adding {
        note: Some(Box::new(|names: &[String]| {
            model::history_note(names, "the group", true)
        })),
        more,
    };
    pick_people_with(
        ui,
        "New group",
        "Make group",
        true,
        false,
        1,
        people,
        adding,
        move |u, name, chosen| {
            let (u, name) = (u.clone(), name.clone());
            let mut req = group_create(&name, &ids_of(&chosen));
            req.reach = share.as_ref().map(gtk::CheckButton::is_active);
            glib::spawn_future_local(async move {
                match service::asked(req).await {
                    Ok(v) => {
                        let said = model::shared_after(&v.name, v.waiting);
                        // A name the group gives someone that matches
                        // another's is warned of (D141).
                        let same = model::same_name_said(v.same_name.as_deref());
                        let said: Vec<String> = said.into_iter().chain(same).collect();
                        if !said.is_empty() {
                            say(&u, &said.join(" "), None);
                        }
                        ui_open_when_listed(&u, ChatId::Group(v.group).key())
                    }
                    Err(e) => say(&u, &e, None),
                }
            });
        },
    );
}

/// Opens a conversation once the list has it.
fn ui_open_when_listed(ui: &Rc<Ui>, id: String) {
    let u = ui.clone();
    glib::spawn_future_local(async move {
        for _ in 0..20 {
            refresh(&u);
            glib::timeout_future(std::time::Duration::from_millis(150)).await;
            if person(&u, &id).is_some() {
                show(&u, View::Chat(id));
                return;
            }
        }
    });
}

fn add_people(ui: &Rc<Ui>) {
    let Some(id) = who(ui) else { return };
    let Some(c) = person(ui, &id) else { return };
    // Those in it already, by id, as the members drawn say.
    let inside: Vec<String> = ui
        .chat
        .members_drawn
        .borrow()
        .as_ref()
        .map(|(_, _, _, members)| {
            members
                .iter()
                .filter(|m| model::still_in(m))
                .map(|m| ChatId::Person(m.id).key())
                .collect()
        })
        .unwrap_or_default();
    let people = trusted_people(ui, &inside);
    let title = format!("Add people to {}", c.name);
    let group = c.name.clone();
    let adding = Adding {
        note: Some(Box::new(move |names: &[String]| {
            model::history_note(names, &group, false)
        })),
        more: None,
    };
    pick_people_with(
        ui,
        &title,
        "Add people",
        false,
        false,
        1,
        people,
        adding,
        move |u, _, chosen| {
            let req = add_ids(c.chat, &ids_of(&chosen));
            let u = u.clone();
            glib::spawn_future_local(async move {
                match service::asked(req).await {
                    Ok(r) => {
                        if let Some(same) = model::same_name_said(r.same_name.as_deref()) {
                            say(&u, &same, None);
                        }
                    }
                    Err(e) => say(&u, &e, None),
                }
                refresh(&u);
            });
        },
    );
}

fn introduce(ui: &Rc<Ui>) {
    let Some(id) = who(ui) else { return };
    let Some(c) = person(ui, &id) else { return };
    let people = trusted_people(ui, std::slice::from_ref(&c.id));
    let title = format!("Introduce {} to…", c.name);
    // The name the person introduces them as, their own claim, which goes
    // with the introduction beside the name they give themselves: Introduce
    // as, to start with (D143). A petname is never sent.
    let named_as = gtk::Entry::new();
    named_as.set_placeholder_text(Some(model::INTRODUCE_AS));
    named_as.set_text(c.public_name.as_deref().unwrap_or_default());
    let part = column(4);
    part.append(&label(model::INTRODUCE_AS, &["dim-label"]));
    part.append(&named_as);
    part.append(&label(model::INTRODUCE_AS_SAYS, &["dim-label", "small"]));
    let adding = Adding {
        note: None,
        more: Some(part.upcast()),
    };
    pick_people_with(
        ui,
        &title,
        "Introduce",
        false,
        true,
        1,
        people,
        adding,
        move |u, _, chosen| {
            let Some(to) = chosen.first() else { return };
            let (ChatId::Person(who), ChatId::Person(whom)) = (c.chat, to.chat) else {
                return;
            };
            let typed = named_as.text().trim().to_owned();
            let mut req = introduce_ids(&who, &whom);
            req.name = (!typed.is_empty()).then_some(typed);
            let (u, said) = (
                u.clone(),
                format!("Asked {} whether to meet {}", to.name, c.name),
            );
            glib::spawn_future_local(async move {
                match service::asked(req).await {
                    Ok(_) => say(&u, &said, None),
                    Err(e) => say(&u, &e, None),
                }
            });
        },
    );
}

/// Shares where this person's always-on device is with the group shown,
/// or stops: the service keeps the answer, and says what is shared.
fn share_here(ui: &Rc<Ui>, share: bool) {
    if ui.state.borrow().drawing {
        return;
    }
    let Some(id) = who(ui) else { return };
    let ChatId::Group(group) = chat_of(ui, &id) else {
        return;
    };
    let u = ui.clone();
    glib::spawn_future_local(async move {
        Answer::Reach(share_with(&group, share)).send(&u).await;
        refresh(&u);
    });
}

/// Whether this person's devices introduce people in the group shown who
/// ask to meet, without asking them (D167): theirs alone, never seen by
/// the group.
fn introduce_unasked(ui: &Rc<Ui>, on: bool) {
    if ui.state.borrow().drawing {
        return;
    }
    let Some(id) = who(ui) else { return };
    let ChatId::Group(group) = chat_of(ui, &id) else {
        return;
    };
    let req = iface::GroupSetArgs {
        group: Some(records::id(&group)),
        introduce_unasked: Some(on),
        ..iface::GroupSetArgs::new()
    };
    let u = ui.clone();
    glib::spawn_future_local(async move {
        if let Err(e) = service::asked(req).await {
            say(&u, &e, None);
        }
        refresh(&u);
    });
}

/// Leave group, confirmed (design language §3), saying what the others see.
/// What leaving would leave behind is asked first (D89): an owner leaving
/// others with nobody to look after the group chooses someone, and where
/// this person's devices have been passing messages between two members
/// who name no host there, that is said, with "may".
/// Beneath a group's members: to its owner, each member asked to take it
/// on who has not, with Withdraw (D293); to whoever added them, those a
/// move left out, with Add again (D295). Drawn again only where it
/// changed, so that a refresh leaves a button being pressed as it is.
fn draw_handing(ui: &Rc<Ui>, c: &Conversation) {
    let list = &ui.chat.handing;
    let Some(group) = c.group.filter(|_| c.open()) else {
        clear(list);
        list.set_widget_name("");
        return;
    };
    let asked = if c.role.as_deref() == Some("owner") {
        model::asked_take_on(c)
    } else {
        Vec::new()
    };
    let left_out = model::not_added(c);
    let key = format!("{}|{asked:?}|{left_out:?}", c.id);
    if list.widget_name() == key {
        return;
    }
    list.set_widget_name(&key);
    clear(list);
    for (name, id) in asked {
        let line = row(8);
        let l = label(&model::asked_take_on_line(&name), &["dim-label"]);
        l.set_hexpand(true);
        line.append(&l);
        let b = gtk::Button::with_label(model::WITHDRAW);
        b.add_css_class("flat");
        b.set_valign(gtk::Align::Center);
        b.update_property(&[Property::Label(&format!("{}: {name}", model::WITHDRAW))]);
        let (u, req, done) = (
            ui.clone(),
            hand_on(&group, &id, false),
            model::hand_on_asked_line(&name, &c.name, false),
        );
        b.connect_clicked(move |_| send_change(&u, req.clone(), done.clone()));
        line.append(&b);
        list.append(&line);
    }
    let names: Vec<String> = left_out.iter().map(|(n, _)| n.clone()).collect();
    if let Some(says) = model::not_added_line(&names, &c.name) {
        // With OK, which puts the note aside on this device (D305).
        let line = row(8);
        let l = label(&says, &["dim-label", "small"]);
        l.set_hexpand(true);
        line.append(&l);
        let ok = gtk::Button::with_label(model::NOT_ADDED_SEEN);
        ok.add_css_class("flat");
        ok.set_valign(gtk::Align::Center);
        let (u, req) = (ui.clone(), not_added_seen(&group));
        ok.connect_clicked(move |b| {
            b.set_sensitive(false);
            let (u, req) = (u.clone(), req.clone());
            glib::spawn_future_local(async move {
                if let Err(e) = service::asked(req).await {
                    say(&u, &e, None);
                }
                refresh(&u);
            });
        });
        line.append(&ok);
        list.append(&line);
        for (name, id) in left_out {
            let b = gtk::Button::with_label(&model::add_again(&name));
            b.add_css_class("flat");
            b.set_halign(gtk::Align::Start);
            let (u, req, gname) = (ui.clone(), add_to_group(&group, &[id]), c.name.clone());
            b.connect_clicked(move |_| {
                // The note on every add (D254), as any adding says it.
                let note = model::history_note(std::slice::from_ref(&name), &gname, false);
                let (u2, req) = (u.clone(), req.clone());
                let done = format!("Added {name} to {gname}.");
                asking(
                    &u,
                    &model::add_again(&name),
                    &note,
                    None,
                    "Add",
                    false,
                    move || send_change(&u2, req.clone(), done.clone()),
                );
            });
            list.append(&b);
        }
    }
}

/// Asks the owner before starting a group fresh (D294), saying that what
/// was deleted is left behind, and sends it.
fn ask_start_fresh(ui: &Rc<Ui>) {
    let Some(c) = who(ui).and_then(|id| person(ui, &id)) else {
        return;
    };
    let Some(group) = c.group else { return };
    let u = ui.clone();
    let name = c.name.clone();
    asking(
        ui,
        &model::start_fresh_title(&c.name),
        &model::start_fresh_says(&c.name),
        None,
        model::START_FRESH_ANSWER,
        false,
        move || {
            let (u, name) = (u.clone(), name.clone());
            glib::spawn_future_local(async move {
                match service::asked(start_fresh(&group)).await {
                    Ok(_) => say(&u, &model::started_fresh_line(&name), None),
                    Err(e) => say(&u, &e, None),
                }
                refresh(&u);
            });
        },
    );
}

/// Asks the owner before asking a member to take the group on (D293),
/// saying what it means and that the group sees it, and sends it.
fn ask_hand_on(ui: &Rc<Ui>, group: &[u8; 32], name: &str, (who, id): (&str, &[u8; 8])) {
    let req = hand_on(group, id, true);
    let done = model::hand_on_asked_line(who, name, true);
    let u = ui.clone();
    asking(
        ui,
        &model::hand_on_title(who, name),
        &model::hand_on_says(who, name),
        None,
        model::HAND_ON_ASK,
        false,
        move || send_change(&u, req.clone(), done.clone()),
    );
}

fn ask_leave_group(ui: &Rc<Ui>) {
    let Some(id) = who(ui) else { return };
    ask_leave(ui, id, true);
}

/// Leaving the group `id`, asked first as any leaving is; from its
/// Details (`open_here`, asked only while it is still the one shown), or
/// from its row under Calls. A group made for a call that holds messages
/// or files says that they go with it. Nothing leaves one by itself.
fn ask_leave(ui: &Rc<Ui>, id: String, open_here: bool) {
    let Some(c) = person(ui, &id) else { return };
    let Some(group) = c.group else { return };
    let u = ui.clone();
    glib::spawn_future_local(async move {
        let leaving = service::asked(leaving_what(&group))
            .await
            .ok()
            .map(model::Leaving::from);
        let members: Vec<iface::Member> = match &leaving {
            Some(l) if l.choose_admin || !l.relayed_for.is_empty() => {
                members_of(&group).await.unwrap_or_default()
            }
            _ => Vec::new(),
        };
        if open_here && who(&u).as_deref() != Some(id.as_str()) {
            return;
        }
        let mut l = leaving.unwrap_or_default();
        // A group made for a call is named as it is shown.
        if l.name.is_empty() || c.for_call {
            l.name = c.name.clone();
        }
        let note = if c.for_call {
            let usage = service::asked(iface::SpaceUsageArgs::new()).await.ok();
            let files = usage.as_ref().is_some_and(|v| {
                v.spaces
                    .iter()
                    .any(|u| u.space == group && u.live_bytes > 0)
            });
            model::leaving_call_group_line(c.last.is_some(), files)
        } else {
            None
        };
        leave_dialog(&u, &group, &l, &members, note);
    });
}

/// The dialog that leaves: Cancel, and Leave group; with someone to
/// choose, a tick for each of the others, Leave greyed until one is
/// ticked; with a warning, Introduce them first where that can be done
/// from here, and Leave anyway.
fn leave_dialog(
    ui: &Rc<Ui>,
    group: &[u8; 32],
    l: &model::Leaving,
    members: &[iface::Member],
    note: Option<String>,
) {
    const LEAVES: &str = "Its messages stop coming to you, and the others see that you left. \
                          Someone in it can add you again.";
    let warning = l.relayed_warning();
    let (title, says) = if l.choose_admin {
        (
            l.who_looks_after(),
            format!(
                "You own {}. Once you leave, nobody in it can add anyone, you included, unless \
                 someone looks after it. Choose who does: they become its admins.",
                l.name
            ),
        )
    } else {
        (format!("Leave {}?", l.name), LEAVES.to_owned())
    };
    let d = adw::AlertDialog::new(Some(&title), Some(&says));
    let under = column(8);
    let ticks: Ticked<(gtk::CheckButton, [u8; 8])> = Rc::default();
    if l.choose_admin {
        let others = members.iter().filter(|m| !m.you && model::still_in(m));
        let list = gtk::ListBox::new();
        list.add_css_class("boxed-list");
        list.set_selection_mode(gtk::SelectionMode::None);
        list.update_property(&[Property::Label(&title)]);
        for m in others {
            let tick = gtk::CheckButton::new();
            let r = adw::ActionRow::builder().title(&m.name).build();
            r.add_prefix(&tick);
            r.set_activatable_widget(Some(&tick));
            list.append(&r);
            ticks.borrow_mut().push((tick, m.id));
        }
        under.append(&list);
    }
    if let Some(w) = &warning {
        under.append(&label(w, &["warning"]));
    }
    if let Some(n) = &note {
        under.append(&label(n, &["warning"]));
    }
    if l.choose_admin || warning.is_some() || note.is_some() {
        d.set_extra_child(Some(&under));
    }
    let introductions = l.introductions(members);
    d.add_response("cancel", "Cancel");
    if warning.is_some() && !introductions.is_empty() {
        d.add_response("introduce", "Introduce them first");
    }
    let leave = if warning.is_some() {
        "Leave anyway"
    } else {
        "Leave group"
    };
    d.add_response("leave", leave);
    d.set_response_appearance("leave", adw::ResponseAppearance::Destructive);
    d.set_default_response(Some("cancel"));
    d.set_close_response("cancel");
    if l.choose_admin {
        d.set_response_enabled("leave", false);
        for (tick, _) in ticks.borrow().iter() {
            let (d, ticks) = (d.clone(), ticks.clone());
            tick.connect_toggled(move |_| {
                let any = ticks.borrow().iter().any(|(t, _)| t.is_active());
                d.set_response_enabled("leave", any);
            });
        }
    }
    let (u, group, anyway) = (ui.clone(), *group, warning.is_some());
    d.connect_response(Some("leave"), move |_, _| {
        let admins: Vec<[u8; 8]> = ticks
            .borrow()
            .iter()
            .filter(|(t, _)| t.is_active())
            .map(|(_, who)| *who)
            .collect();
        leave_group(&u, &group, &admins, anyway);
    });
    let (u, pairs) = (ui.clone(), l.relayed_for.clone());
    d.connect_response(Some("introduce"), move |_, _| {
        let (u, pairs, introductions) = (u.clone(), pairs.clone(), introductions.clone());
        glib::spawn_future_local(async move {
            for (a, b) in &introductions {
                if let Err(e) = service::asked(introduce_ids(a, b)).await {
                    say(&u, &e, None);
                    return;
                }
            }
            let names: Vec<String> = pairs
                .iter()
                .filter(|p| introductions.contains(&(p.a_id, p.b_id)))
                .map(|p| format!("{} and {}", p.a, p.b))
                .collect();
            say(&u, &model::introduced_first_line(&names), None);
        });
    });
    d.present(Some(&ui.window));
}

fn leave_group(ui: &Rc<Ui>, group: &[u8; 32], admins: &[[u8; 8]], anyway: bool) {
    let req = leave(group, admins, anyway);
    let u = ui.clone();
    glib::spawn_future_local(async move {
        match service::asked(req).await {
            Ok(v) => {
                show(&u, View::Nobody);
                if let Some(line) = model::admins_made_line(&v.admins) {
                    say(&u, &line, None);
                }
            }
            Err(e) => say(&u, &e, None),
        }
        refresh(&u);
    });
}

/// Back in a group this person left, which they owned or looked after
/// (D89), from Groups you left.
fn rejoin_group(ui: &Rc<Ui>, r: &model::Rejoin) {
    let req = rejoin(&r.group);
    let u = ui.clone();
    glib::spawn_future_local(async move {
        match service::asked(req).await {
            Ok(v) => {
                let name = v.name;
                let line = model::rejoined_line(&name, v.shared, v.waiting);
                let same = v.same_name.unwrap_or_default();
                let line = model::with_same(line, &same);
                // A yes given before leaving stands, and may be changed in
                // the group's Details, where the choice is (D280).
                if model::rejoin_changes(v.shared, v.waiting) {
                    let (w, id) = (u.clone(), ChatId::Group(v.group).key());
                    let change = move || {
                        open_conversation(&w, &id);
                        w.chat.about.set_active(true);
                    };
                    note(
                        &u,
                        &line,
                        None,
                        Some((model::REJOIN_CHANGE, Box::new(change))),
                    );
                } else {
                    say(&u, &line, None);
                }
                u.state.borrow_mut().opening = Some((name, false));
            }
            Err(e) => say(&u, &e, None),
        }
        refresh(&u);
    });
}

async fn load_files(ui: &Rc<Ui>, status: &iface::StatusReply) {
    let path = ui.state.borrow().path.clone();
    let listing = service::asked(files_in(&path)).await;
    // Another folder was opened meanwhile, and is asked for next: this
    // one's files are not drawn in it, where what is done to one would be
    // done to its namesake there.
    if ui.state.borrow().path != path {
        return;
    }
    let mounted = status.mounted.is_some();
    ui.files.open.set_visible(mounted);
    let Ok(v) = listing else {
        ui.files.list.remove_all();
        ui.files.drawn.borrow_mut().clear();
        ui.files.title.set_text("Files");
        ui.files
            .note
            .set_text("Your files have not arrived on this device yet.");
        return;
    };
    let place = model::Place::from(&v.place);
    let (title, note) = place.heading(&path, &model::folder_name(status.mounted.as_deref()));
    ui.files.title.set_text(&title);
    ui.files.note.set_text(&note);
    ui.files
        .talk
        .set_visible(place.shared() && place.chat().is_some());
    // A folder of people holds nothing else.
    ui.files.add.set_visible(!place.category());
    ui.files.new_folder.set_visible(!place.category());
    ui.files.deleted.set_visible(!place.category());
    {
        let mut st = ui.state.borrow_mut();
        st.place = place;
        st.listed = v.files;
        st.mounted = mounted;
        st.retention = status.retention.clone();
    }
    draw_crumbs(ui, &path);
    draw_files(ui);
    let conflicts = service::asked(iface::ConflictsArgs::new()).await;
    let many = conflicts.map_or(0, |c| c.conflicts.len());
    ui.files.two.set_visible(many > 0);
    ui.files.two.set_text(&match many {
        1 => "One file has two versions. Both are in the folder, under two names.".to_owned(),
        n => format!("{n} files have two versions. Both are in the folder, under two names."),
    });
}

/// Where the folder is: Files, then each folder down to this one. Each is a
/// place to go, up to, and to drop something on to move it there.
fn draw_crumbs(ui: &Rc<Ui>, path: &str) {
    let from = format!("{path:?} {}", ui.state.borrow().place.category());
    if ui.files.crumbs_drawn.replace(from.clone()) == from {
        return;
    }
    clear(&ui.files.crumbs);
    // At the top, the title says where it is.
    ui.files.crumbs_line.set_visible(!path.is_empty());
    if path.is_empty() {
        return;
    }
    let mut steps = vec![("Files".to_owned(), String::new())];
    let mut at = String::new();
    for part in path.split('/').filter(|p| !p.is_empty()) {
        at = model::joined(&at, part);
        steps.push((part.to_owned(), at.clone()));
    }
    let last = steps.len() - 1;
    for (i, (name, to)) in steps.into_iter().enumerate() {
        if i > 0 {
            ui.files.crumbs.append(&label("›", &["dim-label"]));
        }
        let b = gtk::Button::with_label(&name);
        b.add_css_class("flat");
        if i == last {
            b.add_css_class("heading");
        }
        let words = if to.is_empty() {
            "Go to your files".to_owned()
        } else {
            format!("Go to {name}")
        };
        b.update_property(&[Property::Label(&words)]);
        let (u, t) = (ui.clone(), to.clone());
        b.connect_clicked(move |_| {
            u.state.borrow_mut().path = t.clone();
            leave_look(&u);
            u.files.search.set_text("");
            refresh(&u);
        });
        // A folder of people takes nothing dropped on it.
        let people = ui.state.borrow().place.category() && i == last;
        if !people {
            drop_into(ui, &b, &to);
        }
        ui.files.crumbs.append(&b);
    }
}

/// Lets something of the folder be dragged onto `on` to move it into the
/// folder at `folder`, and files from this computer (the desktop, Files)
/// be dropped there to be added, as Add files does.
fn drop_into(ui: &Rc<Ui>, on: &impl IsA<gtk::Widget>, folder: &str) {
    let f = folder.to_owned();
    take_drops(ui, on, move |_| Some(f.clone()));
}

/// Lets files from this computer be dropped anywhere on the folder shown,
/// to be added to it, as Add files does; a folder of people takes none.
fn drop_here(ui: &Rc<Ui>, on: &impl IsA<gtk::Widget>) {
    take_drops(ui, on, |u| {
        let st = u.state.borrow();
        (!st.place.category()).then(|| st.path.clone())
    });
}

/// A drop target for both: a path of the Cardinal folder, dragged from a
/// row and moved, or a list of files from outside, copied in. Files from
/// outside are only ever copied, so the program they came from never takes
/// them away as it would after a move.
fn take_drops(
    ui: &Rc<Ui>,
    on: &impl IsA<gtk::Widget>,
    folder: impl Fn(&Rc<Ui>) -> Option<String> + 'static,
) {
    let target = gtk::DropTarget::new(
        glib::Type::INVALID,
        gdk::DragAction::MOVE | gdk::DragAction::COPY,
    );
    // Files first: a file manager may offer its files as words too.
    target.set_types(&[gdk::FileList::static_type(), String::static_type()]);
    let outside = |t: &gtk::DropTarget| {
        t.current_drop()
            .is_some_and(|d| d.formats().contains_type(gdk::FileList::static_type()))
    };
    let pick = move |t: &gtk::DropTarget| {
        if outside(t) {
            gdk::DragAction::COPY
        } else {
            gdk::DragAction::MOVE
        }
    };
    target.connect_enter(move |t, _, _| pick(t));
    target.connect_motion(move |t, _, _| pick(t));
    let u = ui.clone();
    target.connect_drop(move |_, value, _, _| {
        let Some(f) = folder(&u) else { return false };
        if let Ok(files) = value.get::<gdk::FileList>() {
            let paths: Vec<std::path::PathBuf> =
                files.files().iter().filter_map(|f| f.path()).collect();
            if paths.is_empty() {
                return false;
            }
            put_files(&u, f, paths);
            return true;
        }
        let Ok(from) = value.get::<String>() else {
            return false;
        };
        if !model::can_move(&from, &f) {
            return false;
        }
        move_into(&u, &from, &f);
        true
    });
    on.add_controller(target);
}

/// Moves a file or folder into another folder, under the same name.
fn move_into(ui: &Rc<Ui>, from: &str, folder: &str) {
    let name = from.rsplit('/').next().unwrap_or(from).to_owned();
    let to = model::joined(folder, &name);
    let place = folder
        .rsplit('/')
        .next()
        .filter(|l| !l.is_empty())
        .unwrap_or("your files")
        .to_owned();
    let (u, req) = (ui.clone(), move_to(from, &to));
    glib::spawn_future_local(async move {
        match service::asked(req).await {
            Ok(_) => say(&u, &format!("Moved {name} to {place}"), None),
            Err(e) => say(&u, &e, None),
        }
        refresh(&u);
    });
}

/// A row of Details that opens the conversation's shared folder in Files.
fn shared_files_row() -> adw::ActionRow {
    let r = adw::ActionRow::builder()
        .title("Shared files")
        .activatable(true)
        .build();
    r.add_prefix(&gtk::Image::from_icon_name("folder-symbolic"));
    r.add_suffix(&gtk::Image::from_icon_name("go-next-symbolic"));
    r
}

/// Details' row of a space suite (D206), hidden until a suite is said,
/// and Move to a stronger suite…, put beneath its list, so that the
/// row's words keep their width.
fn new_suite_row() -> (adw::ActionRow, gtk::Button) {
    let r = adw::ActionRow::builder().title("Suite").build();
    r.set_subtitle_selectable(true);
    let b = gtk::Button::with_label(model::MOVE_TO_STRONGER);
    b.add_css_class("flat");
    b.set_halign(gtk::Align::Start);
    b.set_visible(false);
    r.set_visible(false);
    (r, b)
}

/// Draws a suite row for `c`: its suite in words, and the move where one
/// is offered.
fn draw_suite(row: &adw::ActionRow, button: &gtk::Button, c: &Conversation) {
    let said = c.suite.map(model::suite_words);
    if let Some((title, holds)) = &said {
        row.set_title(title);
        row.set_subtitle(holds.unwrap_or(""));
    }
    row.set_visible(said.is_some());
    // A list of its own goes with it.
    if let Some(list) = row.parent().filter(|l| l.first_child() == l.last_child()) {
        list.set_visible(said.is_some());
    }
    button.set_visible(model::move_offered(c).is_some());
}

/// One divider where a moved conversation's parts meet (D225).
fn divider_widget(d: &model::PartDivider) -> gtk::Box {
    let b = column(2);
    b.add_css_class("part-divider");
    b.set_margin_top(14);
    b.set_margin_bottom(8);
    b.append(&gtk::Separator::new(gtk::Orientation::Horizontal));
    let t = label(&d.title, &["caption-heading"]);
    t.set_xalign(0.5);
    t.set_justify(gtk::Justification::Center);
    t.set_margin_top(6);
    b.append(&t);
    if let Some(cut) = &d.cut {
        let c = label(cut, &["caption", "dim-label"]);
        c.set_xalign(0.5);
        c.set_justify(gtk::Justification::Center);
        b.append(&c);
    }
    b
}

/// Asks before moving the conversation on show to a stronger suite, and
/// moves it on the person's word alone (`contact-move`, `group-move`: a
/// window MUST NOT send either without it).
fn ask_move(ui: &Rc<Ui>) {
    let Some(c) = who(ui).and_then(|id| person(ui, &id)) else {
        return;
    };
    let Some(to) = model::move_offered(&c) else {
        return;
    };
    let (title, says, answer) = model::move_question(&c, to);
    let u = ui.clone();
    asking(ui, &title, &says, None, &answer, false, move || {
        let (u, c) = (u.clone(), c.clone());
        glib::spawn_future_local(async move {
            let done = match (c.chat, c.group) {
                (_, Some(group)) => service::asked(group_move(&group, to))
                    .await
                    .map(|_| model::moved_line(&c, to, None)),
                (ChatId::Person(id), None) => service::asked(contact_move(&id, to))
                    .await
                    .map(|r| model::moved_line(&c, to, Some(r.sent))),
                _ => return,
            };
            match done {
                Ok(said) => say(&u, &said, None),
                Err(e) => say(&u, &e, None),
            }
            refresh(&u);
        });
    });
}

/// `starts-at-boot`, set: this device starts before anyone signs in.
pub(crate) fn starts_at_boot(on: bool) -> iface::StartsAtBootArgs {
    iface::StartsAtBootArgs { on: Some(on) }
}

/// `contact-move`, the person's conversation with `who` to `suite`.
pub(crate) fn contact_move(who: &[u8; 8], suite: u64) -> iface::ContactMoveArgs {
    iface::ContactMoveArgs {
        who: Some(cardinal_interface::typed::Reference::Id(who.to_vec())),
        suite: Some(suite),
    }
}

/// `group-move`, the group `group` to `suite`.
pub(crate) fn group_move(group: &[u8; 32], suite: u64) -> iface::GroupMoveArgs {
    iface::GroupMoveArgs {
        group: Some(cardinal_interface::typed::Reference::Id(group.to_vec())),
        suite: Some(suite),
    }
}

/// One row in a boxed list of its own.
fn boxed(r: &impl IsA<gtk::Widget>) -> gtk::ListBox {
    let list = gtk::ListBox::new();
    list.add_css_class("boxed-list");
    list.set_selection_mode(gtk::SelectionMode::None);
    list.append(r);
    list
}

/// Opens the folder shared with someone: found by who it is shared with,
/// as the service lists each category's folders, and not by their name.
/// What is in a folder of the Cardinal folder, by its path ("" for the top).
pub(crate) fn files_in(path: &str) -> iface::FilesArgs {
    iface::FilesArgs {
        path: Some(path.to_owned()),
        ..iface::FilesArgs::new()
    }
}

fn open_shared(ui: &Rc<Ui>, who: &str) {
    let (u, who) = (ui.clone(), who.to_owned());
    glib::spawn_future_local(async move {
        let Some(path) = shared_folder(&who).await else {
            return say(&u, "There is no folder shared with them yet.", None);
        };
        show(&u, View::Files);
        u.state.borrow_mut().path = path;
        leave_look(&u);
        refresh(&u);
    });
}

/// The path of the folder shared with `who`, a person or a group by its
/// conversation's id, as the service lists each category's folders.
async fn shared_folder(who: &str) -> Option<String> {
    let mut found = None;
    let top = service::asked(files_in("")).await.ok()?.files;
    for c in top.iter().filter(|e| e.category == Some(true)) {
        let Ok(inside) = service::asked(files_in(&c.name)).await else {
            continue;
        };
        // `who` is the window's key for the conversation.
        let of = |e: &&FileEntry| match (e.group, e.who) {
            (Some(g), _) => ChatId::Group(g).key() == who,
            (None, w) => w.is_some_and(|w| ChatId::Person(w).key() == who),
        };
        if let Some(e) = inside.files.iter().find(of) {
            found = Some(model::joined(&c.name, &e.name));
        }
    }
    found
}

/// The rows of the folder, as sorted and searched now, from what the
/// service last said, where that is not what they show already.
fn draw_files(ui: &Rc<Ui>) {
    let now = glib::DateTime::now_local().expect("the time");
    let (path, place, entries, sort, mounted) = {
        let st = ui.state.borrow();
        let search = ui.files.search.text();
        let shown = model::shown_files(&st.listed, st.sort, &search);
        // Who carried a file here is said by its group, and today's times
        // without their day.
        let carried: Vec<Option<String>> = shown
            .iter()
            .filter(|e| e.carried == Some(true))
            .map(|e| carried_by(ui, e))
            .collect();
        let from = format!(
            "{:?}",
            (
                (&st.path, &st.place, &shown, st.sort, st.mounted),
                (st.files_narrow, &st.retention, search.trim().is_empty()),
                (carried, now.ymd()),
            )
        );
        if ui.files.drawn.replace(from.clone()) == from {
            drop(st);
            let waiting = ui.files.thumbs_wait.take();
            ui.state.borrow_mut().thumbs_to_make.extend(waiting);
            make_thumbs(ui);
            return;
        }
        (
            st.path.clone(),
            st.place.clone(),
            shown,
            st.sort,
            st.mounted,
        )
    };
    for (b, by) in [
        (&ui.files.by_name, model::Sort::Name),
        (&ui.files.by_time, model::Sort::Modified),
        (&ui.files.by_size, model::Sort::Size),
    ] {
        let words = if by == sort {
            format!("{} ▾", by.word())
        } else {
            by.word().to_owned()
        };
        b.set_label(&words);
        if by == sort {
            b.add_css_class("heading");
        } else {
            b.remove_css_class("heading");
        }
    }
    ui.files.list.remove_all();
    ui.state.borrow_mut().thumbs_to_make.clear();
    ui.files.thumbs_wait.borrow_mut().clear();
    for e in &entries {
        ui.files
            .list
            .append(&file_row(ui, &path, e, &place, mounted, &now));
    }
    if entries.is_empty() {
        let r = gtk::ListBoxRow::new();
        let searched = !ui.files.search.text().trim().is_empty();
        let words = if searched {
            "Nothing here has that in its name"
        } else {
            "Nothing here yet"
        };
        let l = label(words, &["dim-label"]);
        margins(&l, 12, 12);
        r.set_child(Some(&l));
        r.set_activatable(false);
        ui.files.list.append(&r);
    }
    make_thumbs(ui);
}

/// One row of the folder: its picture or icon, its name and who added it
/// where that was someone else, when it changed and how big it is, and what
/// can be done with it, by its menu or a right click. A file or folder can be
/// dragged onto a folder, and a folder takes what is dropped on it.
fn file_row(
    ui: &Rc<Ui>,
    path: &str,
    e: &FileEntry,
    place: &model::Place,
    mounted: bool,
    now: &glib::DateTime,
) -> gtk::ListBoxRow {
    let line = row(12);
    margins(&line, 4, 12);
    let slot = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    slot.set_size_request(ROW_PICTURE, ROW_PICTURE);
    slot.set_valign(gtk::Align::Center);
    slot.set_hexpand(false);
    let icon = if e.category == Some(true) || e.group.is_some() {
        "system-users-symbolic"
    } else if e.who.is_some() {
        "avatar-default-symbolic"
    } else if e.folder {
        "folder-symbolic"
    } else if thumbs::is_picture(&e.name) {
        "image-x-generic-symbolic"
    } else if thumbs::is_pdf(&e.name) {
        "x-office-document-symbolic"
    } else {
        "text-x-generic-symbolic"
    };
    let image = gtk::Image::from_icon_name(icon);
    image.set_pixel_size(24);
    image.set_size_request(ROW_PICTURE, ROW_PICTURE);
    slot.append(&image);
    line.append(&slot);
    let words = column(0);
    words.set_hexpand(true);
    words.set_valign(gtk::Align::Center);
    words.append(&one_line(&e.name, &["heading"]));
    if let Some(by) = &e.added_by {
        words.append(&one_line(
            &format!("Added by {by}"),
            &["dim-label", "small"],
        ));
    }
    // Put here on a state this person's devices could not check
    // (clients.md): by whom, as the group it is in says.
    if e.carried == Some(true) {
        words.append(&label(
            &model::carried_line(carried_by(ui, e).as_deref()),
            &["warning", "small"],
        ));
    }
    line.append(&words);
    let column_of = |text: String, width: i32, end: bool| {
        let l = one_line(&text, &["dim-label", "small"]);
        l.set_size_request(width, -1);
        l.set_xalign(if end { 1.0 } else { 0.0 });
        l.set_margin_end(if end { 10 } else { 0 });
        l
    };
    let time = e.time.filter(|_| !e.folder).map(|t| model::when(t, now));
    let size = e.size.filter(|_| !e.folder).map(model::size);
    // Narrow, the time gives way to the name.
    if !ui.state.borrow().files_narrow {
        line.append(&column_of(time.unwrap_or_default(), TIME_WIDTH, false));
    }
    line.append(&column_of(size.unwrap_or_default(), SIZE_WIDTH, true));
    let movable = e.category != Some(true) && e.who.is_none() && e.group.is_none();
    if movable {
        line.append(&file_menu(ui, path, e, place, mounted));
    } else {
        let room = gtk::Box::new(gtk::Orientation::Horizontal, 0);
        room.set_size_request(MENU_WIDTH, -1);
        line.append(&room);
    }
    let r = gtk::ListBoxRow::new();
    r.set_child(Some(&line));
    r.set_activatable(true);
    r.set_widget_name(&e.name);
    let full = model::joined(path, &e.name);
    if movable {
        // Dragged by its row.
        let drag = gtk::DragSource::new();
        drag.set_actions(gdk::DragAction::MOVE);
        drag.set_content(Some(&gdk::ContentProvider::for_value(&full.to_value())));
        let shown = line.clone();
        drag.connect_drag_begin(move |src, _| {
            src.set_icon(Some(&gtk::WidgetPaintable::new(Some(&shown))), 0, 0);
        });
        r.add_controller(drag);
        // And its menu on a right click, where the click was.
        let click = gtk::GestureClick::new();
        click.set_button(3);
        let (u, f, entry, pl) = (ui.clone(), path.to_owned(), e.clone(), place.clone());
        click.connect_pressed(move |g, _, x, y| {
            g.set_state(gtk::EventSequenceState::Claimed);
            let Some(at) = g.widget() else { return };
            let pop = file_popover(&u, &f, &entry, &pl, mounted);
            pop.set_parent(&at);
            pop.set_pointing_to(Some(&gdk::Rectangle::new(x as i32, y as i32, 1, 1)));
            pop.set_position(gtk::PositionType::Bottom);
            pop.set_halign(gtk::Align::Start);
            pop.connect_closed(|p| {
                let p = p.clone();
                glib::idle_add_local_once(move || p.unparent());
            });
            pop.popup();
        });
        r.add_controller(click);
    }
    if e.folder && e.category != Some(true) {
        drop_into(ui, &r, &full);
    }
    if !e.folder {
        thumb_for(ui, &full, e, &slot);
    }
    r
}

/// Who put a file here on a state this person's devices could not check, as
/// the group it is in says.
fn carried_by(ui: &Rc<Ui>, e: &FileEntry) -> Option<String> {
    e.group
        .and_then(|g| person(ui, &ChatId::Group(g).key()))
        .and_then(|c| c.carried_by)
}

/// A small picture of a file to make, and the slot to show it in.
struct Thumb {
    path: String,
    name: String,
    to: std::path::PathBuf,
    slot: glib::WeakRef<gtk::Box>,
}

/// Shows a small picture of a picture or a PDF this device holds, where one
/// is made already, or asks for one: where this device keeps all of the
/// person's files, or for a picture it keeps as it comes, so that showing a
/// folder fetches nothing.
fn thumb_for(ui: &Rc<Ui>, path: &str, e: &FileEntry, slot: &gtk::Box) {
    let picture = thumbs::is_picture(&e.name);
    if !(picture || thumbs::is_pdf(&e.name)) || e.size.unwrap_or(0) > THUMB_AT_MOST {
        return;
    }
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    (path, e.size, e.time).hash(&mut h);
    let to = cache("thumbs").join(format!("file-{:016x}.png", h.finish()));
    if to.exists() {
        copies::used(&to);
        show_thumb(slot, &to);
        return;
    }
    // On demand, a device keeps pictures up to 16 MiB as they come, and
    // fetches the rest when opened.
    let keeps_all = ui.state.borrow().retention != "on-demand";
    if !keeps_all && (!picture || e.size.unwrap_or(0) > 16 << 20) {
        return;
    }
    ui.state.borrow_mut().thumbs_to_make.push_back(Thumb {
        path: path.to_owned(),
        name: e.name.clone(),
        to,
        slot: slot.downgrade(),
    });
}

fn show_thumb(slot: &gtk::Box, file: &std::path::Path) {
    clear(slot);
    // An image at a fixed size fits the picture in, whatever its shape.
    let pic = gtk::Image::from_file(file);
    pic.set_pixel_size(ROW_PICTURE);
    pic.set_size_request(ROW_PICTURE, ROW_PICTURE);
    pic.add_css_class("thumb");
    slot.append(&pic);
}

/// Makes the small pictures asked for, one at a time and off the window's
/// thread: a copy of the file is saved out of Cardinal, drawn small, and
/// let go.
fn make_thumbs(ui: &Rc<Ui>) {
    if std::mem::replace(&mut ui.state.borrow_mut().making_thumbs, true) {
        return;
    }
    let u = ui.clone();
    glib::spawn_future_local(async move {
        loop {
            let next = u.state.borrow_mut().thumbs_to_make.pop_front();
            let Some(job) = next else { break };
            if job.to.exists() {
                if let Some(slot) = job.slot.upgrade() {
                    show_thumb(&slot, &job.to);
                }
                continue;
            }
            let copy = cache("thumbs").join("from").join(&job.name);
            let _ = std::fs::create_dir_all(cache("thumbs").join("from"));
            if service::asked(save_out(&job.path, &copy, None))
                .await
                .is_err()
            {
                if job.slot.upgrade().is_some() {
                    u.files.thumbs_wait.borrow_mut().push(job);
                }
                continue;
            }
            let (to, name) = (job.to.clone(), job.name.clone());
            let made = gio::spawn_blocking(move || {
                let made = thumbs::make(&copy, &name, &to, ROW_PICTURE * 2);
                let _ = std::fs::remove_file(&copy);
                made
            })
            .await
            .is_ok_and(|r| r.is_ok());
            if let (true, Some(slot)) = (made, job.slot.upgrade()) {
                show_thumb(&slot, &job.to);
            }
        }
        u.state.borrow_mut().making_thumbs = false;
    });
}

/// Picks a folder to move something into: a small window to go through the
/// folders in, and Move here.
fn move_dialog(ui: &Rc<Ui>, from: &str) {
    let name = from.rsplit('/').next().unwrap_or(from).to_owned();
    let title = format!("Move {name}");
    let win = gtk::Window::builder()
        .title(&title)
        .transient_for(&ui.window)
        .modal(true)
        .default_width(380)
        .default_height(420)
        .build();
    let col = column(10);
    margins(&col, 16, 16);
    col.append(&label(&title, &["heading"]));
    let top = row(8);
    let up = icon_button("go-up-symbolic", "Up one folder");
    let at = one_line("", &["dim-label"]);
    at.set_hexpand(true);
    top.append(&up);
    top.append(&at);
    col.append(&top);
    let list = gtk::ListBox::new();
    list.add_css_class("boxed-list");
    list.set_selection_mode(gtk::SelectionMode::None);
    let scroll = gtk::ScrolledWindow::builder()
        .hscrollbar_policy(gtk::PolicyType::Never)
        .vexpand(true)
        .child(&list)
        .build();
    col.append(&scroll);
    let buttons = row(8);
    buttons.set_halign(gtk::Align::End);
    let cancel = gtk::Button::with_label("Cancel");
    let here = gtk::Button::with_label("Move here");
    here.add_css_class("suggested-action");
    buttons.append(&cancel);
    buttons.append(&here);
    col.append(&buttons);
    win.set_child(Some(&col));
    let w = win.clone();
    cancel.connect_clicked(move |_| w.close());

    // The folder being looked in, and whether it is a folder of people.
    let looking: Rc<RefCell<(String, bool)>> = Rc::new(RefCell::new((String::new(), false)));
    let (l, a, list2, here2, up2, from2) = (
        looking.clone(),
        at.clone(),
        list.clone(),
        here.clone(),
        up.clone(),
        from.to_owned(),
    );
    let to: Rc<dyn Fn(String)> = Rc::new(move |folder: String| {
        let (l, a, list, here, up, from) = (
            l.clone(),
            a.clone(),
            list2.clone(),
            here2.clone(),
            up2.clone(),
            from2.clone(),
        );
        glib::spawn_future_local(async move {
            let Ok(v) = service::asked(files_in(&folder)).await else {
                return;
            };
            let place = model::Place::from(&v.place);
            *l.borrow_mut() = (folder.clone(), place.category());
            a.set_text(&if folder.is_empty() {
                "Files".to_owned()
            } else {
                format!("Files › {}", folder.replace('/', " › "))
            });
            up.set_sensitive(!folder.is_empty());
            here.set_sensitive(!place.category() && model::can_move(&from, &folder));
            list.remove_all();
            let entries: Vec<FileEntry> = v.files;
            let mut any = false;
            for e in entries.iter().filter(|e| e.folder) {
                let inside = model::joined(&folder, &e.name);
                // Not into itself.
                if inside == from || inside.starts_with(&format!("{from}/")) {
                    continue;
                }
                any = true;
                let line = row(10);
                margins(&line, 8, 10);
                line.append(&gtk::Image::from_icon_name(if e.who.is_some() {
                    "avatar-default-symbolic"
                } else if e.category == Some(true) || e.group.is_some() {
                    "system-users-symbolic"
                } else {
                    "folder-symbolic"
                }));
                line.append(&one_line(&e.name, &[]));
                let r = gtk::ListBoxRow::new();
                r.set_child(Some(&line));
                note_words(&r, &e.name);
                r.set_widget_name(&inside);
                list.append(&r);
            }
            if !any {
                let r = gtk::ListBoxRow::new();
                let l = label("No folders here", &["dim-label"]);
                margins(&l, 10, 10);
                r.set_child(Some(&l));
                r.set_activatable(false);
                list.append(&r);
            }
        });
    });
    let t = to.clone();
    list.connect_row_activated(move |_, r| {
        let inside = r.widget_name().to_string();
        if !inside.is_empty() {
            t(inside);
        }
    });
    let (t, l) = (to.clone(), looking.clone());
    up.connect_clicked(move |_| {
        let folder = l.borrow().0.clone();
        t(folder
            .rsplit_once('/')
            .map(|(a, _)| a.to_owned())
            .unwrap_or_default());
    });
    let (u, w, l, f) = (ui.clone(), win.clone(), looking.clone(), from.to_owned());
    here.connect_clicked(move |_| {
        let folder = l.borrow().0.clone();
        w.close();
        move_into(&u, &f, &folder);
    });
    // Where it is now, to start.
    let start = from
        .rsplit_once('/')
        .map(|(a, _)| a.to_owned())
        .unwrap_or_default();
    to(start);
    win.present();
}

/// Something a menu item does.
type Act = Box<dyn Fn(&Rc<Ui>)>;

/// What can be done with a file or folder: open it, keep a copy, share it,
/// move, rename or delete it, behind a button at the end of its row.
fn file_menu(
    ui: &Rc<Ui>,
    folder: &str,
    e: &FileEntry,
    place: &model::Place,
    mounted: bool,
) -> gtk::MenuButton {
    let menu = gtk::MenuButton::new();
    menu.set_icon_name("view-more-symbolic");
    menu.add_css_class("flat");
    menu.set_valign(gtk::Align::Center);
    let says = format!("What to do with {}", e.name);
    menu.set_tooltip_text(Some(&says));
    menu.update_property(&[Property::Label(&says)]);
    // Made when opened, so that a folder of many files makes no menus.
    let (u, f, entry, pl) = (ui.clone(), folder.to_owned(), e.clone(), place.clone());
    menu.set_create_popup_func(move |m| {
        m.set_popover(Some(&file_popover(&u, &f, &entry, &pl, mounted)));
    });
    menu
}

/// The menu of a file or folder.
fn file_popover(
    ui: &Rc<Ui>,
    folder: &str,
    e: &FileEntry,
    place: &model::Place,
    mounted: bool,
) -> gtk::Popover {
    let pop = gtk::Popover::new();
    let items = column(0);
    let path = model::joined(folder, &e.name);
    let add = |words: &str, act: Act| {
        let b = gtk::Button::with_label(words);
        b.add_css_class("flat");
        if let Some(l) = b.child().and_downcast::<gtk::Label>() {
            l.set_xalign(0.0);
        }
        let (u, pop) = (ui.clone(), pop.clone());
        b.connect_clicked(move |_| {
            pop.popdown();
            act(&u);
        });
        items.append(&b);
    };
    let (p, n) = (path.clone(), e.name.clone());
    if e.folder {
        add(
            "Open",
            Box::new(move |u| {
                u.state.borrow_mut().path = p.clone();
                leave_look(u);
                u.files.search.set_text("");
                refresh(u);
            }),
        );
    } else {
        add("Open", Box::new(move |u| open_file(u, &p, &n)));
    }
    if mounted {
        let p = path.clone();
        add("Show in folder", Box::new(move |u| show_in_folder(u, &p)));
    }
    if !e.folder {
        let (p, n) = (path.clone(), e.name.clone());
        add("Save a copy…", Box::new(move |u| save_as(u, &p, &n)));
    }
    if place.shared() {
        let p = path.clone();
        add("Save to my files", Box::new(move |u| save_to_mine(u, &p)));
    }
    if !e.folder && thumbs::is_picture(&e.name) {
        // `set_picture` asks by name still, with the id as hex.
        match (
            place.shared(),
            place.who.map(|w| hex(&w)),
            place.name.clone(),
        ) {
            // in a folder shared with one person: theirs
            (true, Some(who), Some(name)) => {
                let p = path.clone();
                add(
                    &format!("Use as picture for {name}"),
                    Box::new(move |u| set_picture(u, &who, &p)),
                );
            }
            (false, _, _) if !place.category() => {
                let p = path.clone();
                add(
                    "Use as picture for…",
                    Box::new(move |u| picture_for_whom(u, &p)),
                );
            }
            _ => {}
        }
    }
    if model::offers_versions(e, place) {
        let (p, n) = (path.clone(), e.name.clone());
        let chat = place.chat().filter(|_| place.shared());
        add(
            "Versions…",
            Box::new(move |u| versions_dialog(u, &p, &n, chat.clone())),
        );
    }
    let (p, n) = (path.clone(), e.name.clone());
    add(
        "Share with…",
        Box::new(move |u| share_dialog(u, Sharing::Folder(p.clone(), n.clone()))),
    );
    let p = path.clone();
    add("Move to…", Box::new(move |u| move_dialog(u, &p)));
    let (f, n) = (folder.to_owned(), e.name.clone());
    add("Rename", Box::new(move |u| rename_file(u, &f, &n)));
    let (p, n, with) = (
        path,
        e.name.clone(),
        place
            .name
            .clone()
            .filter(|_| place.shared())
            .map(|n| match place.group {
                Some(_) => format!("everyone in {n}"),
                None => n,
            }),
    );
    add(
        "Delete",
        Box::new(move |u| delete_file(u, &p, &n, with.as_deref())),
    );
    pop.set_child(Some(&items));
    pop
}

/// A folder of this window's own cache.
fn cache(what: &str) -> std::path::PathBuf {
    glib::user_cache_dir().join(crate::DIR).join(what)
}

/// Opens a file in the application this computer opens such files with.
/// `CARDINAL_UI_OPENED` names a file to note it in instead, for tests.
fn launch(ui: &Rc<Ui>, file: &std::path::Path) {
    if let Some(log) = std::env::var_os("CARDINAL_UI_OPENED") {
        use std::io::Write;
        let noted = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(log)
            .and_then(|mut f| writeln!(f, "{}", file.display()));
        if let Err(e) = noted {
            say(ui, &e.to_string(), None);
        }
        return;
    }
    let uri = gio::File::for_path(file).uri();
    if let Err(e) = gio::AppInfo::launch_default_for_uri(&uri, None::<&gio::AppLaunchContext>) {
        say(ui, &e.to_string(), None);
    }
}

/// Where the Cardinal folder is mounted, as `status` says; nothing where it
/// is not, or the service cannot be asked.
async fn mounted() -> Option<String> {
    service::asked(iface::StatusArgs::new()).await.ok()?.mounted
}

/// Opens a file of the Cardinal folder: through the folder when it is shown,
/// or from a copy made for the purpose.
fn open_file(ui: &Rc<Ui>, path: &str, name: &str) {
    let (ui, path, name) = (ui.clone(), path.to_owned(), name.to_owned());
    glib::spawn_future_local(async move {
        let mounted = mounted().await;
        let file = match mounted.as_deref() {
            Some(m) => std::path::Path::new(m).join(&path),
            None => {
                let stamp = glib::real_time().to_string();
                let to = cache("open").join(stamp).join(&name);
                if let Some(dir) = to.parent() {
                    let _ = std::fs::create_dir_all(dir);
                }
                let at = where_at(&ui);
                if let Err(e) = service::asked(save_out(&path, &to, None)).await {
                    return say(&ui, &e, None);
                }
                copies::wrote(&to);
                if where_at(&ui) != at {
                    return;
                }
                to
            }
        };
        launch(&ui, &file);
    });
}

/// Shows the folder a file is in, with the file picked out where the file
/// manager can do that.
fn show_in_folder(ui: &Rc<Ui>, path: &str) {
    let (ui, path) = (ui.clone(), path.to_owned());
    glib::spawn_future_local(async move {
        let Some(mounted) = mounted().await else {
            return;
        };
        let file = std::path::Path::new(&mounted).join(&path);
        let folder = file.parent().map(|p| p.to_path_buf()).unwrap_or_default();
        let uri = gio::File::for_path(&file).uri().to_string();
        let shown = match gio::bus_get_future(gio::BusType::Session).await {
            Ok(bus) => bus
                .call_future(
                    Some("org.freedesktop.FileManager1"),
                    "/org/freedesktop/FileManager1",
                    "org.freedesktop.FileManager1",
                    "ShowItems",
                    Some(&(vec![uri], "").to_variant()),
                    None,
                    gio::DBusCallFlags::NONE,
                    2000,
                )
                .await
                .is_ok(),
            Err(_) => false,
        };
        if !shown {
            launch(&ui, &folder);
        }
    });
}

/// Saves a copy of a file where the person chooses on this computer.
/// `CARDINAL_UI_SAVE_DIR` names a folder instead, for tests.
fn save_as(ui: &Rc<Ui>, path: &str, name: &str) {
    let (u, path) = (ui.clone(), path.to_owned());
    let save = move |to: std::path::PathBuf| {
        let (u, req) = (u.clone(), save_out(&path, &to, None));
        glib::spawn_future_local(async move {
            match service::asked(req).await {
                Ok(_) => {
                    let name = to.file_name().map(|n| n.to_string_lossy().into_owned());
                    say(&u, &format!("Saved {}", name.unwrap_or_default()), None);
                }
                Err(e) => say(&u, &e, None),
            }
        });
    };
    if let Some(dir) = std::env::var_os("CARDINAL_UI_SAVE_DIR") {
        return save(std::path::Path::new(&dir).join(name));
    }
    let dialog = gtk::FileDialog::new();
    dialog.set_initial_name(Some(name));
    dialog.save(Some(&ui.window), gio::Cancellable::NONE, move |chosen| {
        if let Some(to) = chosen.ok().and_then(|f| f.path()) {
            save(to);
        }
    });
}

/// Keeps a copy of something shared in the person's own files.
fn save_to_mine(ui: &Rc<Ui>, path: &str) {
    let (ui, req) = (ui.clone(), copy_to_mine(path));
    glib::spawn_future_local(async move {
        match service::asked(req).await {
            Ok(_) => say(&ui, "Saved to your files", None),
            Err(e) => say(&ui, &e, None),
        }
    });
}

/// What loads a list again.
type Loader = Rc<dyn Fn()>;

/// Opens an earlier version of a file without bringing it back: a copy of
/// it, under the file's own name, kept with the files of the conversation
/// of those it is shared with (`chat`), or else with the person's own.
fn open_version(ui: &Rc<Ui>, path: &str, name: &str, version: u64, chat: Option<&str>) {
    let to = model::version_file(&cache(""), chat, path, version, name);
    // Opened a little while ago, it is there still.
    if to.exists() {
        return launch(ui, &to);
    }
    let (ui, req) = (ui.clone(), save_out(path, &to, Some(version)));
    glib::spawn_future_local(async move {
        if let Some(dir) = to.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        match service::asked(req).await {
            Ok(_) => {
                copies::wrote(&to);
                launch(&ui, &to);
            }
            Err(e) => say(&ui, &e, None),
        }
    });
}

/// The versions of a file, newest first, each with when and who wrote it,
/// or on which device: the one there now opens; an earlier one opens as a
/// copy, or is restored. Restoring keeps what is there now as an earlier
/// version.
fn versions_dialog(ui: &Rc<Ui>, path: &str, name: &str, chat: Option<String>) {
    let title = format!("Versions of {name}");
    let win = gtk::Window::builder()
        .title(&title)
        .transient_for(&ui.window)
        .modal(true)
        .default_width(420)
        .default_height(440)
        .build();
    let col = column(10);
    margins(&col, 16, 16);
    col.append(&label(&title, &["heading"]));
    col.append(&label(
        "Restoring an earlier version keeps the one there now among these.",
        &["dim-label", "small"],
    ));
    let list = gtk::ListBox::new();
    list.add_css_class("boxed-list");
    list.set_selection_mode(gtk::SelectionMode::None);
    let scroll = gtk::ScrolledWindow::builder()
        .hscrollbar_policy(gtk::PolicyType::Never)
        .vexpand(true)
        .child(&list)
        .build();
    col.append(&scroll);
    let close = gtk::Button::with_label("Close");
    close.set_halign(gtk::Align::End);
    col.append(&close);
    win.set_child(Some(&col));
    let w = win.clone();
    close.connect_clicked(move |_| w.close());
    let load: Rc<RefCell<Option<Loader>>> = Rc::new(RefCell::new(None));
    let (u, l, p, n, again) = (
        ui.clone(),
        list.clone(),
        path.to_owned(),
        name.to_owned(),
        load.clone(),
    );
    let fill: Loader = Rc::new(move || {
        let (u, list, p, n, again) = (u.clone(), l.clone(), p.clone(), n.clone(), again.clone());
        let chat = chat.clone();
        glib::spawn_future_local(async move {
            let got = service::asked(history_of(&p)).await;
            clear_list(&list);
            let versions = match got {
                Ok(v) => model::versions_of(&v.versions),
                Err(e) => {
                    let r = gtk::ListBoxRow::new();
                    let l = label(&e, &["dim-label"]);
                    margins(&l, 10, 10);
                    r.set_child(Some(&l));
                    r.set_activatable(false);
                    list.append(&r);
                    return;
                }
            };
            let now = glib::DateTime::now_local().ok();
            for v in model::versions_shown(versions) {
                let when = now
                    .as_ref()
                    .map(|now| model::version_title(&v, now))
                    .unwrap_or_default();
                let r = adw::ActionRow::builder()
                    .title(&when)
                    .subtitle(model::version_line(&v))
                    .build();
                if v.current {
                    let open = gtk::Button::with_label("Open");
                    open.add_css_class("flat");
                    open.set_valign(gtk::Align::Center);
                    open.update_property(&[Property::Label(&format!("Open {n}"))]);
                    let (u, p, n) = (u.clone(), p.clone(), n.clone());
                    open.connect_clicked(move |_| open_file(&u, &p, &n));
                    r.add_suffix(&open);
                } else {
                    let open = gtk::Button::with_label("Open");
                    open.add_css_class("flat");
                    open.set_valign(gtk::Align::Center);
                    open.update_property(&[Property::Label(&format!(
                        "Open the version of {when}"
                    ))]);
                    {
                        let (u, p, n, c, number) =
                            (u.clone(), p.clone(), n.clone(), chat.clone(), v.version);
                        open.connect_clicked(move |_| {
                            open_version(&u, &p, &n, number, c.as_deref())
                        });
                    }
                    r.add_suffix(&open);
                    let restore = gtk::Button::with_label("Restore");
                    restore.add_css_class("flat");
                    restore.set_valign(gtk::Align::Center);
                    restore.update_property(&[Property::Label(&format!(
                        "Restore the version of {when}"
                    ))]);
                    let (u, p, again, number) = (u.clone(), p.clone(), again.clone(), v.version);
                    restore.connect_clicked(move |b| {
                        b.set_sensitive(false);
                        let (u, p, again) = (u.clone(), p.clone(), again.clone());
                        glib::spawn_future_local(async move {
                            match service::asked(restore_version(&p, number)).await {
                                Ok(_) => say(&u, "Restored", None),
                                Err(e) => say(&u, &e, None),
                            }
                            if let Some(f) = again.borrow().clone() {
                                f();
                            }
                            refresh(&u);
                        });
                    });
                    r.add_suffix(&restore);
                }
                list.append(&r);
            }
        });
    });
    *load.borrow_mut() = Some(fill.clone());
    // Closed, the loop between the list and its loader is let go.
    win.connect_close_request(move |_| {
        load.borrow_mut().take();
        glib::Propagation::Proceed
    });
    fill();
    win.present();
}

/// What was deleted from the folder shown, the most recent first, each
/// with when, by whom and how large, and Restore. Where two of one name
/// were deleted, Restore says which by its id; and where what comes back
/// is shown under another name, beside another of its name, a note says
/// so.
fn deleted_dialog(ui: &Rc<Ui>) {
    let folder = ui.state.borrow().path.clone();
    let title = "Recently deleted";
    let win = gtk::Window::builder()
        .title(title)
        .transient_for(&ui.window)
        .modal(true)
        .default_width(440)
        .default_height(440)
        .build();
    let col = column(10);
    margins(&col, 16, 16);
    col.append(&label(title, &["heading"]));
    let shown = folder.rsplit('/').next().filter(|l| !l.is_empty());
    col.append(&label(
        &match shown {
            Some(f) => format!("What was deleted from {f}"),
            None => "What was deleted from your files".to_owned(),
        },
        &["dim-label", "small"],
    ));
    let list = gtk::ListBox::new();
    list.add_css_class("boxed-list");
    list.set_selection_mode(gtk::SelectionMode::None);
    let scroll = gtk::ScrolledWindow::builder()
        .hscrollbar_policy(gtk::PolicyType::Never)
        .vexpand(true)
        .child(&list)
        .build();
    col.append(&scroll);
    let close = gtk::Button::with_label("Close");
    close.set_halign(gtk::Align::End);
    col.append(&close);
    win.set_child(Some(&col));
    let w = win.clone();
    close.connect_clicked(move |_| w.close());
    let load: Rc<RefCell<Option<Loader>>> = Rc::new(RefCell::new(None));
    let (u, l, again) = (ui.clone(), list.clone(), load.clone());
    let fill: Loader = Rc::new(move || {
        let (u, list, folder, again) = (u.clone(), l.clone(), folder.clone(), again.clone());
        glib::spawn_future_local(async move {
            let got = service::asked(deleted_in(&folder)).await;
            clear_list(&list);
            let line = |words: &str| {
                let r = gtk::ListBoxRow::new();
                let l = label(words, &["dim-label"]);
                margins(&l, 10, 10);
                r.set_child(Some(&l));
                r.set_activatable(false);
                r
            };
            let listed: Vec<model::DeletedFile> = match got {
                Ok(v) => v.files.iter().map(Into::into).collect(),
                Err(e) => return list.append(&line(&e)),
            };
            if listed.is_empty() {
                list.append(&line("Nothing was deleted here"));
            }
            let now = glib::DateTime::now_local().ok();
            for d in &listed {
                let r = adw::ActionRow::builder()
                    .title(&d.name)
                    .subtitle(
                        now.as_ref()
                            .map(|now| model::deleted_line(d, now))
                            .unwrap_or_default(),
                    )
                    .build();
                r.set_title_lines(1);
                let restore = gtk::Button::with_label("Restore");
                restore.add_css_class("flat");
                restore.set_valign(gtk::Align::Center);
                restore.update_property(&[Property::Label(&format!("Restore {}", d.name))]);
                let id = model::undelete_needs_id(&listed, &d.name).then_some(d.id);
                let (u, again, name) = (u.clone(), again.clone(), d.name.clone());
                let path = model::joined(&folder, &d.name);
                restore.connect_clicked(move |b| {
                    b.set_sensitive(false);
                    let (u, again, name, req) = (
                        u.clone(),
                        again.clone(),
                        name.clone(),
                        undelete(&path, id.as_ref()),
                    );
                    glib::spawn_future_local(async move {
                        match service::asked(req).await {
                            Ok(v) => say(&u, &model::undeleted_note(&name, &v.path), None),
                            Err(e) => say(&u, &e, None),
                        }
                        if let Some(f) = again.borrow().clone() {
                            f();
                        }
                        refresh(&u);
                    });
                });
                r.add_suffix(&restore);
                list.append(&r);
            }
        });
    });
    *load.borrow_mut() = Some(fill.clone());
    win.connect_close_request(move |_| {
        load.borrow_mut().take();
        glib::Propagation::Proceed
    });
    fill();
    win.present();
}

/// Takes every row out of a list.
fn clear_list(list: &gtk::ListBox) {
    while let Some(r) = list.first_child() {
        list.remove(&r);
    }
}

/// Asks for a name, in a small window of its own.
fn ask_name(
    ui: &Rc<Ui>,
    title: &str,
    initial: &str,
    button: &str,
    then: impl Fn(String) + 'static,
) {
    let win = gtk::Window::builder()
        .title(title)
        .transient_for(&ui.window)
        .modal(true)
        .default_width(340)
        .resizable(false)
        .build();
    let col = column(12);
    margins(&col, 16, 16);
    col.append(&label(title, &["heading"]));
    let entry = gtk::Entry::new();
    entry.set_text(initial);
    entry.update_property(&[Property::Label(title)]);
    col.append(&entry);
    let buttons = row(8);
    buttons.set_halign(gtk::Align::End);
    let cancel = gtk::Button::with_label("Cancel");
    let ok = gtk::Button::with_label(button);
    ok.add_css_class("suggested-action");
    buttons.append(&cancel);
    buttons.append(&ok);
    col.append(&buttons);
    win.set_child(Some(&col));
    let w = win.clone();
    cancel.connect_clicked(move |_| w.close());
    let then = Rc::new(then);
    let (w, e, t) = (win.clone(), entry.clone(), then.clone());
    ok.connect_clicked(move |_| {
        let name = e.text().trim().to_owned();
        if !name.is_empty() {
            w.close();
            t(name);
        }
    });
    let o = ok.clone();
    entry.connect_activate(move |_| o.emit_clicked());
    win.present();
    entry.grab_focus();
}

fn new_folder(ui: &Rc<Ui>) {
    let folder = ui.state.borrow().path.clone();
    let u = ui.clone();
    ask_name(ui, "New folder", "", "Make", move |name| {
        let (u, req) = (u.clone(), mkdir(&model::joined(&folder, &name)));
        glib::spawn_future_local(async move {
            if let Err(e) = service::asked(req).await {
                say(&u, &e, None);
            }
            refresh(&u);
        });
    });
}

fn rename_file(ui: &Rc<Ui>, folder: &str, name: &str) {
    let (u, folder, old) = (ui.clone(), folder.to_owned(), name.to_owned());
    ask_name(ui, "Rename", name, "Rename", move |new| {
        if new == old {
            return;
        }
        let req = move_to(&model::joined(&folder, &old), &model::joined(&folder, &new));
        let u = u.clone();
        glib::spawn_future_local(async move {
            if let Err(e) = service::asked(req).await {
                say(&u, &e, None);
            }
            refresh(&u);
        });
    });
}

/// Asks first: a deleted file goes from every device, and from someone else's
/// too when it was shared.
fn delete_file(ui: &Rc<Ui>, path: &str, name: &str, shared_with: Option<&str>) {
    let detail = match shared_with {
        Some(who) => format!("It goes for {who} too."),
        None => "It goes from all your devices.".to_owned(),
    };
    let (u, path) = (ui.clone(), path.to_owned());
    asking(
        ui,
        &format!("Delete {name}?"),
        &detail,
        None,
        "Delete",
        true,
        move || {
            let (u, req) = (u.clone(), remove(&path));
            glib::spawn_future_local(async move {
                if let Err(e) = service::asked(req).await {
                    say(&u, &e, None);
                }
                refresh(&u);
            });
        },
    );
}

/// Copies files from this computer into the folder shown.
/// `CARDINAL_UI_PICK` names one instead, for tests.
fn add_files(ui: &Rc<Ui>) {
    let folder = ui.state.borrow().path.clone();
    let u = ui.clone();
    let put = move |paths: Vec<std::path::PathBuf>| put_files(&u, folder.clone(), paths);
    if let Some(path) = std::env::var_os("CARDINAL_UI_PICK") {
        return put(vec![std::path::PathBuf::from(path)]);
    }
    gtk::FileDialog::new().open_multiple(Some(&ui.window), gio::Cancellable::NONE, move |picked| {
        let Ok(files) = picked else { return };
        let paths: Vec<std::path::PathBuf> = (0..files.n_items())
            .filter_map(|i| files.item(i).and_downcast::<gio::File>())
            .filter_map(|f| f.path())
            .collect();
        put(paths);
    });
}

/// Copies files from this computer's disk into `folder` of the Cardinal
/// folder, saying what was added. A folder is not a file Add files can
/// pick, so one dropped is said and left out.
fn put_files(ui: &Rc<Ui>, folder: String, paths: Vec<std::path::PathBuf>) {
    let u = ui.clone();
    glib::spawn_future_local(async move {
        let mut added = Vec::new();
        for p in paths {
            let name = p
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default();
            if p.is_dir() {
                say(&u, &model::folder_not_added(&name), None);
                continue;
            }
            match service::asked(put(&p.to_string_lossy(), &folder)).await {
                Ok(_) => added.push(name),
                Err(e) => say(&u, &e, None),
            }
        }
        match added.len() {
            0 => {}
            1 => say(&u, &format!("Added {}", added[0]), None),
            n => say(&u, &format!("Added {n} files"), None),
        }
        refresh(&u);
    });
}

/// Picks someone to share a file with, and sends it to the folder shared
/// with them, with a message if one is written.
/// What is being shared: a file or folder of the Cardinal folder, by its
/// path there and name, or files on this computer's disk (from Files).
#[derive(Clone)]
enum Sharing {
    Folder(String, String),
    Disk(Vec<std::path::PathBuf>),
}

/// Files on this computer, handed to the window (from Files' right-click
/// menu): the window comes forward and asks who to share them with.
pub fn share_files(app: &gtk::Application, files: Vec<std::path::PathBuf>) {
    activate(app, false);
    let Some(ui) = WINDOW.with(|w| w.borrow().clone()) else {
        return;
    };
    if !files.is_empty() {
        share_dialog(&ui, Sharing::Disk(files));
    }
}

/// Shares files from this computer's disk with `who`. With a message they
/// go in it, which also puts them in the folder shared with them; without
/// one, those already in the Cardinal folder are shared from there and the
/// rest copied in, and the conversation shows nothing.
async fn share_from_disk(
    who: &str,
    files: &[std::path::PathBuf],
    text: &str,
) -> Result<(), String> {
    let status = service::asked(iface::StatusArgs::new()).await?;
    let mount = status.mounted.map(std::path::PathBuf::from);
    // Each by its true name, links followed, off the main thread (a file in
    // the Cardinal folder is asked of the service): a link is shared as
    // what it leads to, and the folder is known however it was reached.
    let given = files.to_vec();
    let (mount, found) = gio::spawn_blocking(move || {
        let real = |p: &std::path::Path| std::fs::canonicalize(p).unwrap_or_else(|_| p.to_owned());
        let mount = mount.map(|m| real(&m));
        let found: Vec<(std::path::PathBuf, bool)> = given
            .iter()
            .map(|f| {
                let f = real(f);
                let dir = f.is_dir();
                (f, dir)
            })
            .collect();
        (mount, found)
    })
    .await
    .map_err(|_| "Those files could not be looked at.".to_owned())?;
    let in_folder = |f: &std::path::Path| mount.as_deref().and_then(|m| model::in_folder(m, f));
    let (folders, plain): (Vec<_>, Vec<_>) = found.into_iter().partition(|(_, dir)| *dir);
    let folders: Vec<_> = folders.into_iter().map(|(f, _)| f).collect();
    let plain: Vec<_> = plain.into_iter().map(|(f, _)| f).collect();
    let mut inside = Vec::new();
    let mut outside = Vec::new();
    for f in &folders {
        match in_folder(f) {
            Some(p) => inside.push(p),
            None => outside.push(f.to_string_lossy().into_owned()),
        }
    }
    if text.is_empty() {
        for f in &plain {
            match in_folder(f) {
                Some(p) => inside.push(p),
                None => outside.push(f.to_string_lossy().into_owned()),
            }
        }
    } else {
        // With a message it is sent, with whatever files there are.
        let attach: Vec<String> = plain
            .iter()
            .map(|f| f.to_string_lossy().into_owned())
            .collect();
        // `who` is the start of their id in hex, sent as text (as it was).
        let said = iface::SayArgs {
            who: Some(iface::typed::Reference::Typed(who.to_owned())),
            text: Some(text.to_owned()),
            attach: Some(attach),
            ..iface::SayArgs::new()
        };
        service::asked(said).await?;
    }
    if !inside.is_empty() {
        service::asked(share_paths(who, inside, None)).await?;
    }
    if !outside.is_empty() {
        let to = shared_folder(who)
            .await
            .ok_or("There is no folder shared with them yet.")?;
        for f in outside {
            service::asked(put(&f, &to)).await?;
        }
    }
    Ok(())
}

fn share_dialog(ui: &Rc<Ui>, what: Sharing) {
    let title = match &what {
        Sharing::Folder(_, name) => format!("Share {name}"),
        Sharing::Disk(files) if files.len() == 1 => format!(
            "Share {}",
            files[0]
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default()
        ),
        Sharing::Disk(files) => format!("Share {} files", files.len()),
    };
    let win = gtk::Window::builder()
        .title(&title)
        .transient_for(&ui.window)
        .modal(true)
        .default_width(380)
        .default_height(460)
        .build();
    let col = column(10);
    margins(&col, 16, 16);
    col.append(&label(&title, &["heading"]));
    let search = gtk::SearchEntry::new();
    search.set_placeholder_text(Some("Search people"));
    search.update_property(&[Property::Label("Search people")]);
    col.append(&search);
    let list = gtk::ListBox::new();
    list.add_css_class("boxed-list");
    list.set_selection_mode(gtk::SelectionMode::Single);
    let scroll = gtk::ScrolledWindow::builder()
        .child(&list)
        .vexpand(true)
        .min_content_height(200)
        .hscrollbar_policy(gtk::PolicyType::Never)
        .build();
    col.append(&scroll);
    let message = gtk::Entry::new();
    message.set_placeholder_text(Some("A message, if you like"));
    message.update_property(&[Property::Label("A message, if you like")]);
    col.append(&message);
    let buttons = row(8);
    buttons.set_halign(gtk::Align::End);
    let cancel = gtk::Button::with_label("Cancel");
    let share = gtk::Button::with_label("Share");
    share.add_css_class("suggested-action");
    share.set_sensitive(false);
    buttons.append(&cancel);
    buttons.append(&share);
    col.append(&buttons);
    win.set_child(Some(&col));

    let s = search.clone();
    list.set_filter_func(move |r| {
        let q = s.text().to_lowercase();
        q.is_empty()
            || r.tooltip_text()
                .is_some_and(|n| n.to_lowercase().contains(&q))
    });
    let l = list.clone();
    search.connect_search_changed(move |_| l.invalidate_filter());
    let l = list.clone();
    search.connect_activate(move |_| {
        // Enter picks the first person shown.
        let mut i = 0;
        while let Some(r) = l.row_at_index(i) {
            if r.is_child_visible() {
                l.select_row(Some(&r));
                break;
            }
            i += 1;
        }
    });
    let b = share.clone();
    list.connect_row_selected(move |_, r| b.set_sensitive(r.is_some()));
    let w = win.clone();
    cancel.connect_clicked(move |_| w.close());
    let (u, w, l, m) = (ui.clone(), win.clone(), list.clone(), message.clone());
    share.connect_clicked(move |_| {
        let Some(r) = l.selected_row() else { return };
        let who = r.widget_name().to_string();
        let shown = r.tooltip_text().map(|t| t.to_string()).unwrap_or_default();
        let text = m.text().trim().to_owned();
        let (u, what) = (u.clone(), what.clone());
        w.close();
        glib::spawn_future_local(async move {
            let done = match what {
                Sharing::Folder(path, _) => {
                    let req = share_paths(&who, vec![path], Some(&text));
                    service::asked(req).await.map(drop)
                }
                Sharing::Disk(files) => share_from_disk(&who, &files, &text).await,
            };
            match done {
                Ok(()) => say(&u, &format!("Shared with {shown}"), None),
                Err(e) => say(&u, &e, None),
            }
            refresh(&u);
        });
    });
    let b = share.clone();
    message.connect_activate(move |_| b.emit_clicked());

    let l = list.clone();
    glib::spawn_future_local(async move {
        let Ok(v) = service::asked(iface::ContactsArgs::new()).await else {
            return;
        };
        let people: Vec<&iface::Contact> = v.contacts.iter().filter(|c| !c.refused).collect();
        let mut categories: Vec<&str> = people.iter().map(|c| c.category.as_str()).collect();
        categories.sort();
        categories.dedup();
        let mut people = people;
        people.sort_by_key(|c| (c.category.as_str(), c.name.to_lowercase()));
        for c in people {
            let name = c.name.as_str();
            let line = row(10);
            margins(&line, 8, 10);
            line.append(&gtk::Image::from_icon_name("avatar-default-symbolic"));
            let n = one_line(name, &[]);
            n.set_hexpand(true);
            line.append(&n);
            // With more than one category, each person says where they are.
            if categories.len() > 1 {
                line.append(&one_line(&c.category, &["dim-label", "small"]));
            }
            let r = gtk::ListBoxRow::new();
            r.set_child(Some(&line));
            // Their id, the start of it as the service gives it, as text:
            // `share` and `say` still take it so, as a person would type it.
            r.set_widget_name(&hex(&c.identity));
            r.set_tooltip_text(Some(name));
            l.append(&r);
        }
    });
    win.present();
    search.grab_focus();
}

/// Escape closes a dialog.
fn closes_on_escape(win: &gtk::Window) {
    let keys = gtk::EventControllerKey::new();
    let w = win.clone();
    keys.connect_key_pressed(move |_, key, _, _| {
        if key == gtk::gdk::Key::Escape {
            w.close();
            return glib::Propagation::Stop;
        }
        glib::Propagation::Proceed
    });
    win.add_controller(keys);
}

/// The guardians part of the devices page: this person's own, a change or a
/// recovery of theirs under way, and the people they guard. Drawn again
/// only when what the service says, or a wait it gives, changes.
fn draw_guardians(ui: &Rc<Ui>) {
    let ui = ui.clone();
    glib::spawn_future_local(async move {
        let mine = service::asked(iface::GuardiansArgs::new())
            .await
            .unwrap_or_else(|_| model::no_guardians());
        let theirs = service::asked(iface::GuardingArgs::new())
            .await
            .unwrap_or_else(|_| model::no_guarding());
        let now = theirs.now_ms;
        // What the service says, but for its clock.
        let said = iface::GuardingReply {
            now_ms: 0,
            ..theirs.clone()
        };
        let local_now = glib::real_time() as u64 / 1000;
        let drawn = format!(
            "{:?}",
            (
                &mine,
                &said,
                model::guarding_waits_shown(&theirs, now),
                model::own_waits_shown(&mine, local_now)
            )
        );
        if *ui.devices.drawn.borrow() == drawn {
            return;
        }
        *ui.devices.drawn.borrow_mut() = drawn;
        draw_mine(&ui, &mine);
        draw_guarding(&ui, &theirs, now);
        // A wait that ends offers what it held back, then.
        if let Some(ms) = model::next_wait(&theirs, now) {
            let u = ui.clone();
            glib::timeout_add_local_once(std::time::Duration::from_millis(ms + 200), move || {
                draw_guardians(&u)
            });
        }
    });
}

/// This person's own guardians, a change of them that waits, and any
/// recovery of theirs under way.
fn draw_mine(ui: &Rc<Ui>, mine: &iface::GuardiansReply) {
    let d = &ui.devices;
    let shown = model::mine_shown(mine, glib::real_time() as u64 / 1000);
    d.guardians.set_text(&shown.text);
    d.choose_guardians.set_label(shown.choose);
    // Who was asked, and who can be chosen now, as the service says.
    d.ready.set_text(&shown.said);
    d.ready.set_visible(!shown.said.is_empty());
    clear(&d.changing);
    draw_shown(ui, &d.changing, &shown.changing);
    clear(&d.recovering);
    draw_shown(ui, &d.recovering, &shown.recovering);
}

/// Those who asked this person to guard them, those they accepted, and
/// the people they guard.
fn draw_guarding(ui: &Rc<Ui>, theirs: &iface::GuardingReply, now: u64) {
    let d = &ui.devices;
    clear(&d.guarding);
    draw_shown(ui, &d.guarding, &model::guarding_shown(theirs, now));
}

/// What the guardians part shows, in `col`, each line and button as
/// [`model::Shown`] says.
fn draw_shown(ui: &Rc<Ui>, col: &gtk::Box, items: &[model::Shown]) {
    use model::Shown;
    for item in items {
        match item {
            Shown::Line(text, classes) => col.append(&label(text, classes)),
            Shown::NotMe { print, tip } => {
                let object = gtk::Button::with_label("It is not me");
                object.set_halign(gtk::Align::Start);
                object.add_css_class("destructive-action");
                if let Some(tip) = tip {
                    object.set_tooltip_text(Some(tip));
                }
                let (u, print) = (ui.clone(), print.clone());
                object.connect_clicked(move |_| {
                    let (u, print) = (u.clone(), print.clone());
                    glib::spawn_future_local(async move {
                        match service::asked(guardians_object(&print)).await {
                            Ok(_) => say(
                                &u,
                                "Your guardians now wait twice as long. Tell them it is not you.",
                                None,
                            ),
                            Err(e) => say(&u, &e, None),
                        }
                        draw_guardians(&u);
                    });
                });
                col.append(&object);
            }
            Shown::AskedBy { name, who } => {
                let line = row(12);
                let words = label(&model::asked_to_guard(name), &[]);
                words.set_hexpand(true);
                line.append(&words);
                let accept = gtk::Button::with_label("Accept");
                accept.set_valign(gtk::Align::Center);
                accept.add_css_class("suggested-action");
                accept.update_property(&[Property::Label(&format!("Accept guarding {name}"))]);
                let (u, name, who) = (ui.clone(), name.clone(), *who);
                accept.connect_clicked(move |_| {
                    let (u, n) = (u.clone(), name.clone());
                    glib::spawn_future_local(async move {
                        match service::asked(guarding_accept(&n, who.as_ref())).await {
                            Ok(v) => say(
                                &u,
                                &format!(
                                    "You accepted. {} can now choose you as a guardian.",
                                    v.name
                                ),
                                None,
                            ),
                            Err(e) => say(&u, &e, None),
                        }
                        draw_guardians(&u);
                    });
                });
                line.append(&accept);
                col.append(&line);
            }
            Shown::Guards {
                name,
                who,
                line: said,
            } => {
                let line = row(12);
                let words = label(said, &[]);
                words.set_hexpand(true);
                line.append(&words);
                let invite = gtk::Button::with_label("Recovery invitation…");
                invite.set_valign(gtk::Align::Center);
                invite.set_tooltip_text(Some(&format!(
                    "For {name}'s new device, if they lose all of theirs"
                )));
                invite.update_property(&[Property::Label(&format!(
                    "A recovery invitation for {name}"
                ))]);
                let (u, n, who) = (ui.clone(), name.clone(), *who);
                invite.connect_clicked(move |_| {
                    let (u, n) = (u.clone(), n.clone());
                    glib::spawn_future_local(async move {
                        match service::asked(guarding_invite(&who)).await {
                            Ok(v) => show_invitation(
                                &u,
                                "Recovery invitation",
                                &format!("For {n}'s new device"),
                                &format!(
                                    "Send {n} this invitation, or show it to them. On their new \
                                     device they choose “I lost my devices”, then “My guardians \
                                     can help”, and paste it. Their device then shows five words, which \
                                     they read to you themselves before you agree."
                                ),
                                &v.code,
                            ),
                            // Whole, as Invite someone says it: a passing
                            // note cuts a refusal that says what to do
                            // (D316's names three ways).
                            Err(e) => show_refused(
                                &u,
                                "Recovery invitation",
                                &format!("For {n}'s new device"),
                                &model::invite_refused(&e, "").0,
                            ),
                        }
                    });
                });
                line.append(&invite);
                col.append(&line);
            }
            Shown::Under(items) => {
                let more = column(6);
                more.set_margin_start(16);
                draw_shown(ui, &more, items);
                col.append(&more);
            }
            Shown::Heeding {
                act,
                name,
                who,
                print,
            } => {
                let buttons = row(8);
                let who = *who;
                if let Some((act, caution)) = act {
                    let act = *act;
                    let go = gtk::Button::with_label(act.button());
                    go.add_css_class("suggested-action");
                    let (u, n, caution) = (ui.clone(), name.clone(), caution.clone());
                    go.connect_clicked(move |_| {
                        heed(&u, act, (&n, &who), caution.as_deref(), None)
                    });
                    buttons.append(&go);
                }
                let never = gtk::Button::with_label("Never confirm this one…");
                never.add_css_class("flat");
                let (u, n, p) = (ui.clone(), name.clone(), print.clone());
                never.connect_clicked(move |_| never_confirm(&u, (&n, &who), &p));
                buttons.append(&never);
                col.append(&buttons);
            }
            Shown::ConfirmChange {
                name,
                who,
                caution,
                print,
            } => {
                let go = gtk::Button::with_label(Heed::Change.button());
                go.set_halign(gtk::Align::Start);
                go.add_css_class("suggested-action");
                let (u, n, caution, print) =
                    (ui.clone(), name.clone(), caution.clone(), print.clone());
                let who = *who;
                go.connect_clicked(move |_| {
                    heed(
                        &u,
                        Heed::Change,
                        (&n, &who),
                        caution.as_deref(),
                        print.as_deref(),
                    )
                });
                col.append(&go);
            }
        }
    }
}

/// The words of a fingerprint as typed: letters only, any separator.
fn typed_words(text: &str) -> usize {
    text.split(|c: char| !c.is_alphabetic())
        .filter(|w| !w.is_empty())
        .count()
}

/// Shows the service's warning, asks for "I understand", and for a
/// recovery the five words the person reads out; then does it.
fn heed(
    ui: &Rc<Ui>,
    act: Heed,
    (name, who): (&str, &[u8; 32]),
    caution: Option<&str>,
    change: Option<&str>,
) {
    let who = *who;
    let win = gtk::Window::builder()
        .title(act.title(name))
        .transient_for(&ui.window)
        .modal(true)
        .default_width(460)
        .build();
    let col = column(12);
    margins(&col, 16, 16);
    col.append(&label(&act.title(name), &["heading"]));
    let warning = label(caution.unwrap_or(""), &["warning"]);
    col.append(&warning);
    if caution.is_none() {
        // The warning comes from the service, whichever way it is asked.
        let w = warning.clone();
        glib::spawn_future_local(async move {
            if let Ok(v) = service::asked(guarding_caution(&who)).await {
                w.set_text(&v.caution);
            }
        });
    }
    let understood = gtk::CheckButton::with_label("I understand");
    col.append(&understood);
    let print = gtk::Entry::new();
    if act != Heed::Change {
        col.append(&label(
            &format!("The five words {name} reads you from their new device"),
            &[],
        ));
        print.set_placeholder_text(Some("five words"));
        print.update_property(&[Property::Label("The five words they read you")]);
        print.set_activates_default(true);
        col.append(&print);
    }
    let error = label("", &["warning"]);
    error.set_selectable(true);
    col.append(&error);
    let buttons = row(8);
    buttons.set_halign(gtk::Align::End);
    let cancel = gtk::Button::with_label("Cancel");
    let go = gtk::Button::with_label(act.button().trim_end_matches('…'));
    go.add_css_class("suggested-action");
    go.set_sensitive(false);
    buttons.append(&cancel);
    buttons.append(&go);
    col.append(&buttons);
    win.set_child(Some(&col));
    win.set_default_widget(Some(&go));
    let ready = {
        let (go, understood, print) = (go.clone(), understood.clone(), print.clone());
        move || {
            go.set_sensitive(
                understood.is_active() && (act == Heed::Change || typed_words(&print.text()) == 5),
            )
        }
    };
    let r = ready.clone();
    understood.connect_toggled(move |_| r());
    print.connect_changed(move |_| ready());
    let w = win.clone();
    cancel.connect_clicked(move |_| w.close());
    let (u, w, n, p, und, er) = (
        ui.clone(),
        win.clone(),
        name.to_owned(),
        print.clone(),
        understood.clone(),
        error.clone(),
    );
    let change = change.map(str::to_owned);
    go.connect_clicked(move |_| {
        let understood = und.is_active();
        let (heard, change) = (p.text().trim().to_owned(), change.clone());
        let (u, w, n, er) = (u.clone(), w.clone(), n.clone(), er.clone());
        glib::spawn_future_local(async move {
            let done = match act {
                Heed::Change => service::asked(confirm_change(&who, change.as_deref(), understood))
                    .await
                    .map(drop),
                Heed::Endorse => service::asked(endorse(&who, &heard, understood))
                    .await
                    .map(drop),
                Heed::Confirm => service::asked(confirm_recovery(&who, &heard, understood))
                    .await
                    .map(drop),
            };
            match done {
                Ok(_) => {
                    w.close();
                    say(&u, &act.done(&n), None);
                    draw_guardians(&u);
                }
                Err(e) => er.set_text(&e),
            }
        });
    });
    closes_on_escape(&win);
    win.present();
}

/// Never to confirm a recovery of someone this person guards, on all their
/// devices: for one the person says is not theirs, or a new device they
/// lost before it was done.
fn never_confirm(ui: &Rc<Ui>, (name, who): (&str, &[u8; 32]), print: &str) {
    let who = *who;
    let win = gtk::Window::builder()
        .title("Never confirm this recovery")
        .transient_for(&ui.window)
        .modal(true)
        .default_width(440)
        .build();
    let col = column(12);
    margins(&col, 16, 16);
    col.append(&label(
        &format!("Never confirm this recovery of {name}?"),
        &["heading"],
    ));
    col.append(&label(
        &format!(
            "Do this when {name} tells you this one is not theirs, or that they lost that \
             new device and started over. All your devices keep to it, and it cannot be \
             undone. Its five words: “{print}”."
        ),
        &[],
    ));
    let error = label("", &["warning"]);
    col.append(&error);
    let buttons = row(8);
    buttons.set_halign(gtk::Align::End);
    let cancel = gtk::Button::with_label("Cancel");
    let never = gtk::Button::with_label("Never confirm it");
    never.add_css_class("destructive-action");
    buttons.append(&cancel);
    buttons.append(&never);
    col.append(&buttons);
    win.set_child(Some(&col));
    let w = win.clone();
    cancel.connect_clicked(move |_| w.close());
    let (u, w, p, er) = (ui.clone(), win.clone(), print.to_owned(), error.clone());
    never.connect_clicked(move |_| {
        let req = guarding_never(&who, &p);
        let (u, w, er) = (u.clone(), w.clone(), er.clone());
        glib::spawn_future_local(async move {
            match service::asked(req).await {
                Ok(_) => {
                    w.close();
                    draw_guardians(&u);
                }
                Err(e) => er.set_text(&e),
            }
        });
    });
    closes_on_escape(&win);
    win.present();
}

/// An invitation to pass on, as text and as a QR code: a guardian's for
/// the person's new device, or a new device's for a guardian there.
fn show_invitation(ui: &Rc<Ui>, title: &str, heading: &str, says: &str, code: &str) {
    show_code_for(ui, title, heading, says, code, None);
}

/// The same, with `more` said above the code, and the window it is in.
fn show_code_for(
    ui: &Rc<Ui>,
    title: &str,
    heading: &str,
    says: &str,
    code: &str,
    more: Option<&gtk::Widget>,
) -> gtk::Window {
    let win = gtk::Window::builder()
        .title(title)
        .transient_for(&ui.window)
        .modal(true)
        .default_width(460)
        .build();
    let col = column(10);
    margins(&col, 16, 16);
    col.append(&label(heading, &["heading"]));
    col.append(&label(says, &["dim-label"]));
    if let Some(w) = more {
        col.append(w);
    }
    let qr = gtk::DrawingArea::new();
    qr.set_halign(gtk::Align::Center);
    draw_qr(&qr, code);
    col.append(&qr);
    let shown = gtk::Label::new(Some(code));
    shown.set_selectable(true);
    shown.set_focusable(false);
    shown.set_wrap(true);
    shown.set_wrap_mode(gtk::pango::WrapMode::Char);
    shown.add_css_class("monospace");
    col.append(&shown);
    // Taller than the screen in large text, it scrolls, its buttons in
    // view.
    let scroll = gtk::ScrolledWindow::builder()
        .hscrollbar_policy(gtk::PolicyType::Never)
        .propagate_natural_height(true)
        .max_content_height(560)
        .child(&col)
        .build();
    let whole = column(0);
    whole.append(&scroll);
    let buttons = row(8);
    margins(&buttons, 16, 16);
    buttons.set_halign(gtk::Align::End);
    let copy = gtk::Button::with_label("Copy");
    let done = gtk::Button::with_label("Done");
    done.add_css_class("suggested-action");
    buttons.append(&copy);
    buttons.append(&done);
    whole.append(&buttons);
    win.set_child(Some(&whole));
    let c = code.to_owned();
    copy.connect_clicked(move |b| b.clipboard().set_text(&c));
    let w = win.clone();
    done.connect_clicked(move |_| w.close());
    closes_on_escape(&win);
    win.present();
    // Not the invitation, which would show all of it marked.
    done.grab_focus();
    win
}

/// Where something asked for was not made: the service's refusal, whole,
/// in a dialog of its own, under the heading the thing would have had.
fn show_refused(ui: &Rc<Ui>, title: &str, heading: &str, why: &str) {
    log_said(why);
    let win = gtk::Window::builder()
        .title(title)
        .transient_for(&ui.window)
        .modal(true)
        .default_width(460)
        .build();
    let col = column(10);
    margins(&col, 16, 16);
    col.append(&label(heading, &["heading"]));
    let said = label(why, &[]);
    said.set_selectable(true);
    said.set_focusable(false);
    col.append(&said);
    let done = gtk::Button::with_label("Done");
    done.set_halign(gtk::Align::End);
    done.add_css_class("suggested-action");
    col.append(&done);
    win.set_child(Some(&col));
    let w = win.clone();
    done.connect_clicked(move |_| w.close());
    closes_on_escape(&win);
    win.present();
    done.grab_focus();
}

/// Trusted contacts this person could ask to be a guardian.
async fn trusted_contacts() -> Vec<(String, [u8; 8])> {
    let Ok(v) = service::asked(iface::ContactsArgs::new()).await else {
        return Vec::new();
    };
    v.contacts
        .into_iter()
        .filter(|c| c.trusted && !c.refused)
        .map(|c| (c.name, c.identity))
        .collect()
}

/// Asking people to be guardians: each is told, and accepts on their own
/// device, which makes what guards this person alone.
fn ask_guardians(ui: &Rc<Ui>) {
    let win = gtk::Window::builder()
        .title("Ask someone to be a guardian")
        .transient_for(&ui.window)
        .modal(true)
        .default_width(420)
        .default_height(380)
        .build();
    let col = column(10);
    margins(&col, 16, 16);
    col.append(&label("Ask someone to be a guardian", &["heading"]));
    col.append(&label(
        "Someone you trust, who would know it is really you. They are asked on their \
         own device; once they accept, you can choose them. Nobody is told who your \
         other guardians are.",
        &["dim-label"],
    ));
    let list = column(6);
    let scroll = gtk::ScrolledWindow::builder()
        .child(&list)
        .vexpand(true)
        .min_content_height(160)
        .hscrollbar_policy(gtk::PolicyType::Never)
        .build();
    col.append(&scroll);
    let done = gtk::Button::with_label("Done");
    done.set_halign(gtk::Align::End);
    col.append(&done);
    win.set_child(Some(&col));
    let w = win.clone();
    done.connect_clicked(move |_| w.close());
    let (u, l) = (ui.clone(), list.clone());
    glib::spawn_future_local(async move {
        let mine = service::asked(iface::GuardiansArgs::new())
            .await
            .unwrap_or_else(|_| model::no_guardians());
        let asked = |id: &[u8; 8], name: &str| {
            model::listed(id, name, mine.asked_ids.as_deref(), &mine.asked)
        };
        let ready = |id: &[u8; 8], name: &str| {
            model::listed(id, name, mine.ready_ids.as_deref(), &mine.ready)
        };
        let people = trusted_contacts().await;
        if people.is_empty() {
            l.append(&label(
                "Guardians are people you trust. Invite someone first.",
                &["dim-label"],
            ));
        }
        for (name, id) in people {
            let line = row(12);
            let who = label(&name, &[]);
            who.set_hexpand(true);
            line.append(&who);
            let asking = gtk::Button::with_label("Ask");
            asking.update_property(&[Property::Label(&format!("Ask {name}"))]);
            // What the service says of them already.
            if ready(&id, &name) {
                asking.set_label("Accepted");
                asking.set_sensitive(false);
            } else if asked(&id, &name) {
                asking.set_label("Asked");
                asking.set_sensitive(false);
            }
            let u = u.clone();
            asking.connect_clicked(move |b| {
                let (u, b) = (u.clone(), b.clone());
                glib::spawn_future_local(async move {
                    match service::asked(guardians_ask(&id)).await {
                        Ok(_) => {
                            b.set_label("Asked");
                            b.set_sensitive(false);
                        }
                        Err(e) => say(&u, &e, None),
                    }
                });
            });
            line.append(&asking);
            l.append(&line);
        }
    });
    closes_on_escape(&win);
    win.present();
}

/// Choosing guardians, or changing them: those who accepted, how many must
/// agree, and how long they wait. The first guardians take the recovery
/// words; a change waits for the guardians in office to confirm it.
fn choose_guardians(ui: &Rc<Ui>) {
    let win = gtk::Window::builder()
        .title("Choose guardians")
        .transient_for(&ui.window)
        .modal(true)
        .default_width(420)
        .default_height(520)
        .build();
    let col = column(10);
    margins(&col, 16, 16);
    let heading = label("Choose guardians", &["heading"]);
    col.append(&heading);
    let why = label(
        "People you trust who accepted being your guardian. Nobody is told who the \
         others are. More than half of them must agree before anyone can take your \
         place, and only after a wait you choose.",
        &["dim-label"],
    );
    col.append(&why);
    let list = column(4);
    let scroll = gtk::ScrolledWindow::builder()
        .child(&list)
        .vexpand(true)
        .min_content_height(140)
        .hscrollbar_policy(gtk::PolicyType::Never)
        .build();
    col.append(&scroll);
    let rules = row(8);
    rules.append(&label("Any", &[]));
    let threshold = gtk::SpinButton::with_range(1.0, 32.0, 1.0);
    threshold.update_property(&[Property::Label("How many must agree")]);
    rules.append(&threshold);
    rules.append(&label("of them, after", &[]));
    let delays = ["1 day", "3 days", "7 days", "30 days"];
    let delay = gtk::DropDown::from_strings(&delays);
    delay.set_selected(2);
    delay.update_property(&[Property::Label("How long they wait")]);
    rules.append(&delay);
    col.append(&rules);
    let words = gtk::PasswordEntry::new();
    words.set_show_peek_icon(true);
    words.set_property("placeholder-text", "Your 24 recovery words");
    words.update_property(&[Property::Label("Your 24 recovery words")]);
    col.append(&words);
    let error = label("", &["warning"]);
    error.set_selectable(true);
    col.append(&error);
    let buttons = row(8);
    buttons.set_halign(gtk::Align::End);
    let cancel = gtk::Button::with_label("Cancel");
    let set = gtk::Button::with_label("Choose them");
    set.add_css_class("suggested-action");
    set.set_sensitive(false);
    buttons.append(&cancel);
    buttons.append(&set);
    col.append(&buttons);
    win.set_child(Some(&col));
    let w = win.clone();
    cancel.connect_clicked(move |_| w.close());

    let checks: Ticked<([u8; 8], gtk::CheckButton)> = Rc::default();
    // More than half of those chosen, which is what the service takes.
    let fit = {
        let (checks, threshold, set) = (checks.clone(), threshold.clone(), set.clone());
        move || {
            let n = checks
                .borrow()
                .iter()
                .filter(|(_, c)| c.is_active())
                .count() as f64;
            let least = (n / 2.0).floor() + 1.0;
            threshold.set_range(least.min(n.max(1.0)), n.max(1.0));
            set.set_sensitive(n >= 1.0);
        }
    };
    let (l, ch, f) = (list.clone(), checks.clone(), fit.clone());
    let (hd, wy, wd, st) = (heading.clone(), why.clone(), words.clone(), set.clone());
    glib::spawn_future_local(async move {
        let mine = service::asked(iface::GuardiansArgs::new())
            .await
            .unwrap_or_else(|_| model::no_guardians());
        let now =
            |id: &[u8; 8], name: &str| model::listed(id, name, mine.ids.as_deref(), &mine.names);
        // A change asks no words: the guardians in office confirm it.
        if mine.guardians > 0 {
            hd.set_text("Change guardians");
            wy.set_text(&format!(
                "Choose who your guardians should be, from those who accepted. Your \
                 guardians now confirm the change, after {}; until then they stay your \
                 guardians. Someone you name again accepts again first.",
                mine.delay_text
            ));
            wd.set_visible(false);
            st.set_label("Ask them to confirm");
        }
        let asked = |id: &[u8; 8], name: &str| {
            model::listed(id, name, mine.asked_ids.as_deref(), &mine.asked)
        };
        let ready = |id: &[u8; 8], name: &str| {
            model::listed(id, name, mine.ready_ids.as_deref(), &mine.ready)
        };
        let people = trusted_contacts().await;
        for (name, id) in &people {
            let line = row(8);
            let check = gtk::CheckButton::with_label(name);
            check.set_active(now(id, name));
            let f = f.clone();
            check.connect_toggled(move |_| f());
            line.append(&check);
            // Only someone who accepted can be named: the service says who.
            let note = if ready(id, name) {
                "accepted"
            } else if asked(id, name) {
                "asked, no answer yet"
            } else if now(id, name) {
                "your guardian now: kept, they accept again"
            } else {
                "not asked yet"
            };
            line.append(&label(note, &["dim-label", "small"]));
            l.append(&line);
            ch.borrow_mut().push((*id, check));
        }
        if people.is_empty() {
            l.append(&label(
                "Guardians are people you trust. Invite someone first.",
                &["dim-label"],
            ));
        }
        f();
    });
    let (u, w, ch, t, dl, wd, er) = (
        ui.clone(),
        win.clone(),
        checks.clone(),
        threshold.clone(),
        delay.clone(),
        words.clone(),
        error.clone(),
    );
    set.connect_clicked(move |_| {
        let who: Vec<[u8; 8]> = ch
            .borrow()
            .iter()
            .filter(|(_, c)| c.is_active())
            .map(|(n, _)| *n)
            .collect();
        let days = [1u64, 3, 7, 30][dl.selected().min(3) as usize];
        let words = wd.is_visible().then(|| wd.text().trim().to_owned());
        let req = guardians_set(&who, t.value() as u64, days * 86_400, words);
        let (u, w, er) = (u.clone(), w.clone(), er.clone());
        glib::spawn_future_local(async move {
            match service::asked(req).await {
                Ok(v) => {
                    w.close();
                    if v.pending {
                        say(&u, "Your guardians are asked to confirm the change.", None);
                    } else {
                        say(&u, "Your guardians are chosen.", None);
                    }
                    draw_guardians(&u);
                }
                Err(e) => er.set_text(&e),
            }
        });
    });
    closes_on_escape(&win);
    win.present();
}

/// How wide, in characters, the words of the recovery pages grow.
const WORDS_WIDE: i32 = 64;

/// How far a recovery has come, a line a step, as the service says.
fn draw_progress(ui: &Rc<Ui>, v: &iface::RecoverReply) {
    let s = &ui.setup;
    let shown = model::progress(v);
    s.fingerprint.set_text(&shown.fingerprint);
    clear(&s.progress);
    for (done, words) in shown.steps {
        let line = row(8);
        let mark = label(if done { "✓" } else { "○" }, &[]);
        mark.set_valign(gtk::Align::Start);
        line.append(&mark);
        let said = label(&words, if done { &[][..] } else { &["dim-label"][..] });
        said.set_hexpand(true);
        said.set_max_width_chars(WORDS_WIDE);
        line.append(&said);
        s.progress.append(&line);
    }
    let in_effect = shown.in_effect;
    s.finishing.set_visible(in_effect);
    s.another_code.set_sensitive(!in_effect);
    s.another.set_sensitive(!in_effect);
    s.invite_here.set_sensitive(!in_effect);
    *s.held.borrow_mut() = shown.held;
}

/// Finishes a recovery in effect: this device becomes the person's.
fn finish_recovery(ui: &Rc<Ui>, without_account: bool) {
    let s = &ui.setup;
    let req = recover_finish(without_account);
    s.busy.set(true);
    s.recover_finish.set_sensitive(false);
    s.finish_said.set_text("Finishing…");
    let u = ui.clone();
    glib::spawn_future_local(async move {
        let done = service::asked(req).await;
        let s = &u.setup;
        s.busy.set(false);
        s.recover_finish.set_sensitive(true);
        match done {
            Ok(v) => {
                s.finish_said.set_text("");
                // Step 4: the words, until proved.
                steps_ui::finished(&u, &model::finished(&v).words);
                refresh(&u);
            }
            Err(e) => s.finish_said.set_text(&e),
        }
    });
}

/// Going on with no account is for good: asked plainly, first.
fn ask_without_account(ui: &Rc<Ui>) {
    let win = gtk::Window::builder()
        .title("Your account is not back yet")
        .transient_for(&ui.window)
        .modal(true)
        .default_width(440)
        .build();
    let col = column(12);
    margins(&col, 16, 16);
    col.append(&label(
        "None of your guardians has given your account back yet",
        &["heading"],
    ));
    col.append(&label(
        "It comes back once a guardian who holds it and this device are in touch, so \
         waiting a little may be enough. Going on without it starts you with an empty \
         account, for good: no contacts, conversations or preferences come back.",
        &[],
    ));
    col.append(&label("Go on without your account?", &["heading"]));
    let buttons = row(8);
    buttons.set_halign(gtk::Align::End);
    let wait = gtk::Button::with_label("Wait for it");
    wait.add_css_class("suggested-action");
    let without = gtk::Button::with_label("Go on without my account");
    without.add_css_class("destructive-action");
    buttons.append(&without);
    buttons.append(&wait);
    col.append(&buttons);
    win.set_child(Some(&col));
    let w = win.clone();
    wait.connect_clicked(move |_| w.close());
    let (u, w) = (ui.clone(), win.clone());
    without.connect_clicked(move |_| {
        w.close();
        finish_recovery(&u, true);
    });
    closes_on_escape(&win);
    win.present();
}

/// An invitation made on the new device for a guardian beside the person.
/// From the first page, it starts the recovery first: the guardian's device
/// then says whom it is for.
fn invite_guardian_here(ui: &Rc<Ui>, first: bool) {
    let u = ui.clone();
    glib::spawn_future_local(async move {
        let said = |e: &str| match first {
            true => u.setup.recover_said.set_text(e),
            false => u.setup.finish_said.set_text(e),
        };
        if first {
            if let Err(e) = service::asked(recover_start(None)).await {
                said(&e);
                return;
            }
        }
        match service::asked(iface::RecoverInviteArgs::new()).await {
            Ok(v) => {
                if first {
                    u.setup.recover_said.set_text("");
                    u.setup.finish_said.set_text("");
                    refresh(&u);
                }
                show_invitation(
                    &u,
                    "For a guardian here",
                    "For a guardian here with you",
                    "They take it up in Cardinal Contact, under New chat, Use an invitation, or by scanning it, and \
                     choose whom it is for. Only someone who guards you can use it; anyone \
                     else's device tells them so, and sends nothing back.",
                    &v.code,
                );
            }
            Err(e) => said(&e),
        }
    });
}

/// The setup page's way back with guardians: a guardian's recovery
/// invitation starts it; the five words to read out, and how far it has
/// come, are shown; more guardians are met by their invitation or one made
/// here; Finish brings the person back, with new words, and the devices to
/// pair again.
fn connect_recovering(ui: &Rc<Ui>) {
    let s = &ui.setup;
    let u = ui.clone();
    s.recover_back.connect_clicked(move |_| {
        u.setup.steps.set_visible_child_name("lost");
    });
    let u = ui.clone();
    let start = move || {
        let s = &u.setup;
        let code = s.recover_invitation.text().trim().to_owned();
        if code.is_empty() {
            return;
        }
        s.recover_said.set_text("Reaching your guardian's device…");
        let u = u.clone();
        glib::spawn_future_local(async move {
            match service::asked(recover_start(Some(&code))).await {
                Ok(v) => {
                    let s = &u.setup;
                    s.recover_invitation.set_text("");
                    s.recover_said.set_text("");
                    s.fingerprint.set_text(&v.fingerprint);
                    s.finish_said.set_text("");
                    refresh(&u);
                }
                Err(e) => u.setup.recover_said.set_text(&e),
            }
        });
    };
    let st = start.clone();
    s.recover_start.connect_clicked(move |_| st());
    s.recover_invitation.connect_activate(move |_| start());
    let u = ui.clone();
    s.another.connect_clicked(move |_| {
        let s = &u.setup;
        let code = s.another_code.text().trim().to_owned();
        if code.is_empty() {
            return;
        }
        let u = u.clone();
        glib::spawn_future_local(async move {
            match service::asked(recover_start(Some(&code))).await {
                Ok(_) => {
                    u.setup.another_code.set_text("");
                    u.setup
                        .finish_said
                        .set_text("That guardian has your recovery too.");
                }
                Err(e) => u.setup.finish_said.set_text(&e),
            }
        });
    });
    let u = ui.clone();
    s.invite_here
        .connect_clicked(move |_| invite_guardian_here(&u, false));
    let u = ui.clone();
    s.here_first
        .connect_clicked(move |_| invite_guardian_here(&u, true));
    let u = ui.clone();
    s.recover_finish.connect_clicked(move |_| {
        // What the service said last: no guardian gave the account back yet.
        if *u.setup.held.borrow() == 0 {
            ask_without_account(&u);
        } else {
            finish_recovery(&u, false);
        }
    });
    // While steps 1 to 3, or 5 to 7, are on show, how far the recovery has
    // come is asked again and again (each look asks `recover`, and
    // `contacts`, whose `unreached` no event tells of); never while it is
    // finishing.
    let u = ui.clone();
    glib::timeout_add_local(std::time::Duration::from_millis(1500), move || {
        let s = &u.setup;
        let on = u.whole.visible_child_name().as_deref() == Some("setup")
            && matches!(
                s.steps.visible_child_name().as_deref(),
                Some("recover" | "reading" | "after")
            );
        if on && !s.busy.get() {
            refresh(&u);
        }
        glib::ControlFlow::Continue
    });
}

fn draw_devices(ui: &Rc<Ui>, status: &iface::StatusReply) {
    let other_device = status.devices.len() > 1;
    let mut copies = vec![crate::storing::enough(status.copies.as_ref(), other_device).says];
    copies.extend(model::holder_lines(status.copies.as_ref()));
    ui.devices.copies.set_text(&copies.join("\n"));
    let devices: Vec<_> = status
        .devices
        .iter()
        .map(model::DeviceShown::from)
        .collect();
    let from = format!("{devices:?} {:?}", status.secrets);
    if ui.devices.list_drawn.replace(from.clone()) == from {
        return;
    }
    clear(&ui.devices.list);
    for d in devices {
        let line = row(12);
        line.add_css_class("rule");
        line.set_margin_bottom(4);
        let inner = row(12);
        margins(&inner, 10, 0);
        inner.set_hexpand(true);
        inner.append(&gtk::Image::from_icon_name("computer-symbolic"));
        let words = column(0);
        words.set_hexpand(true);
        words.append(&one_line(&d.name, &["heading"]));
        let seen = if d.online { "Online" } else { "Offline" };
        let note = [d.note, seen].into_iter().filter(|s| !s.is_empty());
        let note = note.collect::<Vec<_>>().join(" · ");
        words.append(&one_line(&note, &["dim-label", "small"]));
        if let Some(says) = &d.unreadable {
            words.append(&label(says, &["warning", "small"]));
        }
        // It runs software this one cannot sync with (D113).
        if d.old_software {
            words.append(&label(model::OLD_SOFTWARE, &["warning", "small"]));
        }
        // How this device keeps its secrets, and whether its disk is
        // encrypted, which a window tells its person (D147).
        if d.this {
            if let Some((says, warn)) = model::secrets_line(status.secrets.as_ref()) {
                let class = if warn { "warning" } else { "dim-label" };
                words.append(&label(&says, &[class, "small"]));
            }
        }
        // Under the words, which keep the whole width in large text and on
        // a narrow window.
        let buttons = row(4);
        words.append(&buttons);
        inner.append(&words);
        let name = d.name.clone();
        let rename = gtk::Button::with_label("Rename");
        rename.add_css_class("flat");
        rename.update_property(&[Property::Label(&format!("Rename {name}"))]);
        let (u, key) = (ui.clone(), d.key.clone());
        rename.connect_clicked(move |_| rename_device(&u, &key, &name));
        buttons.append(&rename);
        // This device, removed by a recovery it has not heard of, pairs
        // again on the person's word (D268).
        if d.this {
            let again = gtk::Button::with_label(steps_ui::PAIR_AGAIN);
            again.add_css_class("flat");
            let u = ui.clone();
            again.connect_clicked(move |_| steps_ui::ask_pair_again(&u));
            buttons.append(&again);
        }
        // Another of the person's devices can be removed from here.
        if !d.this {
            let remove = gtk::Button::with_label(model::REMOVE_DEVICE);
            remove.add_css_class("flat");
            remove.update_property(&[Property::Label(&format!("Remove {}", d.name))]);
            let (u, key, name) = (ui.clone(), d.key.clone(), d.name.clone());
            remove.connect_clicked(move |_| remove_device(&u, &key, &name));
            buttons.append(&remove);
        }
        line.append(&inner);
        ui.devices.list.append(&line);
    }
}

/// After a loss (clients.md, "Recovery, step by step", step 7): what the
/// window keeps of the review, of whom the person guards, and of who was
/// recovered, between one refresh and the next.
#[derive(Default)]
struct AfterLoss {
    /// The names of the person's devices, as `status` last said: a change
    /// one made that fell, made by one no longer among them, fell with its
    /// removal (D260).
    devices: Vec<String>,
    /// Whom a lost device held guardian keys for, in words, as `guarding`
    /// last said on this device (D247, D259); and the words the person
    /// said OK to, which are not shown above the chats again.
    lost_held: Option<String>,
    lost_held_seen: Option<String>,
    /// By the window's key of a conversation with a person: whether they
    /// were recovered by guardians, as `contacts` last said.
    recovered: std::collections::HashMap<String, bool>,
    /// The review, while it is open, and the box its spaces are drawn in.
    page: Option<(gtk::Window, gtk::Box)>,
    /// How many spaces wait for review, as `status` last said.
    reviews: u64,
    /// Each of the person's messages awaiting review that a conversation
    /// showed, by its id, to the conversation's key; and each marked Not
    /// me from here there (D281), until its space is kept.
    awaiting: std::collections::HashMap<[u8; 16], String>,
    marked: std::collections::HashMap<[u8; 16], String>,
}

/// Whether a device of the person's, by name, is no longer theirs, as
/// `status` last listed them; none is, before it has listed any.
fn gone_device(ui: &Ui) -> impl Fn(&str) -> bool {
    let devices = ui.state.borrow().after_loss.devices.clone();
    move |d: &str| !devices.is_empty() && !devices.iter().any(|x| x == d)
}

/// From `status`: how many spaces wait for the person's review, on show
/// until none do and leading to the review (D243); and, where the person's
/// devices changed (or on the first look), whom the person guards whose
/// keys a lost device held, which only the device that removed it says
/// (D247, D259).
async fn draw_after_loss(ui: &Rc<Ui>, status: &iface::StatusReply) {
    let n = status.reviews_waiting.unwrap_or(0);
    let devices: Vec<String> = status.devices.iter().map(|d| d.name.clone()).collect();
    let (changed, reviews_were, open) = {
        let mut s = ui.state.borrow_mut();
        let a = &mut s.after_loss;
        let changed = a.devices != devices;
        let was = a.reviews;
        a.devices = devices;
        a.reviews = n;
        (changed, was, a.page.is_some())
    };
    match model::reviews_waiting_line(n) {
        Some(line) => {
            ui.review.set_label(&line);
            ui.review.set_tooltip_text(Some(model::REVIEW_TITLE));
            if let Some(l) = ui.review.child().and_downcast::<gtk::Label>() {
                l.set_wrap(true);
                l.set_xalign(0.0);
                l.add_css_class("warning");
            }
            ui.review.set_visible(true);
        }
        None => ui.review.set_visible(false),
    }
    if open && n != reviews_were {
        draw_review(ui);
    }
    if changed {
        let said = service::asked(iface::GuardingArgs::new())
            .await
            .ok()
            .and_then(|t| model::lost_held_line(&t));
        let mut s = ui.state.borrow_mut();
        if s.after_loss.lost_held != said {
            s.after_loss.lost_held = said;
            drop(s);
            refresh(ui);
        }
    }
}

/// The review (clients.md step 7): each space the removed devices wrote in,
/// with the latest of what they wrote there, Not me from here beside each,
/// and Keep all; the journal as one line, with the people only the old
/// devices noted, marked; a space not here yet, to be reviewed when it
/// arrives. Nothing is written until the person says so for a space.
fn open_review(ui: &Rc<Ui>) {
    if let Some((w, _)) = &ui.state.borrow().after_loss.page {
        w.present();
        return;
    }
    let win = gtk::Window::builder()
        .title(model::REVIEW_TITLE)
        .transient_for(&ui.window)
        .modal(true)
        .default_width(560)
        .default_height(620)
        .build();
    let col = column(10);
    margins(&col, 16, 16);
    col.append(&label(model::REVIEW_TITLE, &["title-2"]));
    col.append(&label(model::REVIEW_WHY, &["dim-label"]));
    let list = column(12);
    let scroll = gtk::ScrolledWindow::builder()
        .child(&list)
        .vexpand(true)
        .hscrollbar_policy(gtk::PolicyType::Never)
        .build();
    col.append(&scroll);
    let close = gtk::Button::with_label("Close");
    close.set_halign(gtk::Align::End);
    let w = win.clone();
    close.connect_clicked(move |_| w.close());
    col.append(&close);
    win.set_child(Some(&col));
    closes_on_escape(&win);
    let u = ui.clone();
    win.connect_close_request(move |_| {
        u.state.borrow_mut().after_loss.page = None;
        glib::Propagation::Proceed
    });
    ui.state.borrow_mut().after_loss.page = Some((win.clone(), list));
    win.present();
    draw_review(ui);
}

/// The review's spaces, asked again and drawn.
fn draw_review(ui: &Rc<Ui>) {
    let ui = ui.clone();
    glib::spawn_future_local(async move {
        let listed = service::asked(iface::ReviewArgs::new()).await;
        // Which of them is the person's journal, and, where one waits, the
        // people only the old devices noted (D258).
        let journals: Vec<[u8; 8]> = service::asked(iface::StatusArgs::new())
            .await
            .map(|s| {
                s.spaces
                    .iter()
                    .filter(|x| x.kind == "journal")
                    .map(|x| x.id)
                    .collect()
            })
            .unwrap_or_default();
        let is_journal = |r: &iface::Review| journals.iter().any(|j| r.space.starts_with(j));
        let any_journal = listed.as_ref().is_ok_and(|l| {
            l.spaces
                .iter()
                .any(|r| is_journal(r) || r.name == "Your journal")
        });
        let people = if any_journal {
            let seen = iface::ContactsArgs {
                seen: Some(true),
                ..iface::ContactsArgs::new()
            };
            service::asked(seen)
                .await
                .map(|c| model::journal_people(&c.contacts))
                .unwrap_or_default()
        } else {
            Vec::new()
        };
        let Some((_, list)) = ui.state.borrow().after_loss.page.clone() else {
            return;
        };
        clear(&list);
        let spaces = match listed {
            Ok(l) => l.spaces,
            Err(e) => {
                list.append(&label(&e, &["warning"]));
                return;
            }
        };
        if spaces.is_empty() {
            list.append(&label("Nothing waits for your review.", &[]));
        }
        let now =
            glib::DateTime::now_local().unwrap_or_else(|_| glib::DateTime::now_utc().unwrap());
        for r in &spaces {
            let shown = model::review_shown(r, is_journal(r), &now);
            let journal =
                shown.latest.is_empty() && shown.note.as_deref() == Some(model::JOURNAL_NOTE);
            // The conversation it is, where the window can tell (D281).
            let chat = (!journal && r.held)
                .then(|| {
                    let s = ui.state.borrow();
                    model::review_chat(r, &s.after_loss.awaiting, &s.conversations)
                })
                .flatten();
            list.append(&review_card(
                &ui,
                &shown,
                if journal { &people } else { &[] },
                chat,
            ));
        }
    });
}

/// The messages of a space in the review, each by its id, with its Not me
/// from here.
type NotMe = Rc<RefCell<Vec<([u8; 16], gtk::CheckButton)>>>;

/// One space of the review: its name, the latest of what the removed
/// devices wrote, each with Not me from here, the way to the conversation
/// where every message awaiting review offers it too (D281), and Keep all
/// (Keep the rest once any is marked, here or there), which sends the
/// person's word for it.
fn review_card(
    ui: &Rc<Ui>,
    r: &model::ReviewShown,
    marked_people: &[String],
    chat: Option<String>,
) -> gtk::Box {
    let card = column(6);
    card.add_css_class("card");
    card.add_css_class("roomy");
    margins(&card, 8, 10);
    card.append(&label(&r.name, &["heading"]));
    if let Some(note) = &r.note {
        card.append(&label(note, &["dim-label", "small"]));
    }
    for p in marked_people {
        card.append(&label(p, &["warning", "small"]));
    }
    let keep = gtk::Button::with_label(model::KEEP_ALL);
    keep.add_css_class("suggested-action");
    keep.set_halign(gtk::Align::End);
    keep.update_property(&[Property::Label(&format!("{}: {}", model::KEEP_ALL, r.name))]);
    let marks: NotMe = Rc::default();
    // Marked in the conversation already, and not among those shown here.
    let elsewhere = |ui: &Ui, marks: &NotMe, chat: &Option<String>| {
        let ticked: Vec<[u8; 16]> = marks.borrow().iter().map(|(id, _)| *id).collect();
        let s = ui.state.borrow();
        model::not_me_marked(chat.as_deref(), &s.after_loss.marked, &[])
            .into_iter()
            .filter(|id| !ticked.contains(id))
            .collect::<Vec<_>>()
    };
    // The group changes that wait, first, each Keep or Not me (D334).
    let mut changes: Vec<([u8; 32], gtk::CheckButton)> = Vec::new();
    for (id, line) in &r.changes {
        let says = label(line, &[]);
        says.set_selectable(true);
        says.set_focusable(false);
        card.append(&says);
        let answers = row(12);
        let kept = gtk::CheckButton::with_label(model::KEEP_CHANGE);
        let not_me = gtk::CheckButton::with_label(model::NOT_ME_CHANGE);
        not_me.set_group(Some(&kept));
        kept.set_active(true);
        for (b, words) in [(&kept, model::KEEP_CHANGE), (&not_me, model::NOT_ME_CHANGE)] {
            b.update_property(&[Property::Label(&format!("{words}: {line}"))]);
            note_words(b, words);
            answers.append(b);
        }
        card.append(&answers);
        changes.push((*id, not_me));
    }
    if !changes.is_empty() {
        card.append(&label(model::CHANGE_SAYS, &["dim-label", "small"]));
    }
    let changes = Rc::new(changes);
    for (id, line) in &r.latest {
        let one = row(8);
        let says = label(line, &[]);
        says.set_hexpand(true);
        one.append(&says);
        let not_me = gtk::CheckButton::with_label(model::NOT_ME);
        not_me.update_property(&[Property::Label(&format!("{}: {line}", model::NOT_ME))]);
        not_me.set_valign(gtk::Align::Center);
        not_me.set_active(ui.state.borrow().after_loss.marked.contains_key(id));
        one.append(&not_me);
        marks.borrow_mut().push((*id, not_me));
        card.append(&one);
    }
    // What Keep says: Keep the rest once any is marked, here or in the
    // conversation.
    let words_now = {
        let (marks, changes, keep, name, chat, u) = (
            marks.clone(),
            changes.clone(),
            keep.clone(),
            r.name.clone(),
            chat.clone(),
            ui.clone(),
        );
        move || {
            let here = marks.borrow().iter().filter(|(_, c)| c.is_active()).count()
                + changes.iter().filter(|(_, c)| c.is_active()).count();
            let words = model::keep_words(here + elsewhere(&u, &marks, &chat).len());
            keep.set_label(words);
            keep.update_property(&[Property::Label(&format!("{words}: {name}"))]);
        }
    };
    for (id, c) in marks.borrow().iter() {
        let (u, id, chat, words_now) = (ui.clone(), *id, chat.clone(), words_now.clone());
        c.connect_toggled(move |c| {
            {
                let mut s = u.state.borrow_mut();
                match (c.is_active(), &chat) {
                    (true, Some(k)) => {
                        s.after_loss.marked.insert(id, k.clone());
                    }
                    _ => {
                        s.after_loss.marked.remove(&id);
                    }
                }
            }
            words_now();
        });
    }
    for (_, c) in changes.iter() {
        let words_now = words_now.clone();
        c.connect_toggled(move |_| words_now());
    }
    let more = elsewhere(ui, &marks, &chat).len();
    if more > 0 {
        card.append(&label(
            &model::marked_there_line(more),
            &["dim-label", "small"],
        ));
    }
    words_now();
    // The way to every message awaiting review, in the conversation.
    if let Some(key) = chat.clone() {
        let see = gtk::Button::with_label(model::REVIEW_SEE_ALL);
        see.add_css_class("flat");
        see.set_halign(gtk::Align::Start);
        see.update_property(&[Property::Label(&format!(
            "{}: {}",
            model::REVIEW_SEE_ALL,
            r.name
        ))]);
        let u = ui.clone();
        see.connect_clicked(move |_| {
            let page = u.state.borrow_mut().after_loss.page.take();
            if let Some((w, _)) = page {
                w.close();
            }
            open_conversation(&u, &key);
        });
        card.append(&see);
    }
    if r.held {
        let (u, space, name) = (ui.clone(), r.space, r.name.clone());
        let chat2 = chat.clone();
        keep.connect_clicked(move |b| {
            let ticked: Vec<[u8; 16]> = marks
                .borrow()
                .iter()
                .filter(|(_, c)| c.is_active())
                .map(|(id, _)| *id)
                .collect();
            let not_me = {
                let s = u.state.borrow();
                model::not_me_marked(chat2.as_deref(), &s.after_loss.marked, &ticked)
            };
            b.set_sensitive(false);
            let (u, b, name) = (u.clone(), b.clone(), name.clone());
            let changes_not_me: Vec<[u8; 32]> = changes
                .iter()
                .filter(|(_, c)| c.is_active())
                .map(|(id, _)| *id)
                .collect();
            let req = model::review_keep(&space, &not_me, &changes_not_me);
            let left_out = not_me.len() + changes_not_me.len();
            glib::spawn_future_local(async move {
                match service::asked(req).await {
                    Ok(_) => {
                        u.state
                            .borrow_mut()
                            .after_loss
                            .marked
                            .retain(|id, _| !not_me.contains(id));
                        say(&u, &model::review_kept_line(&name, left_out), None)
                    }
                    Err(e) => {
                        say(&u, &e, None);
                        b.set_sensitive(true);
                    }
                }
                draw_review(&u);
                refresh(&u);
            });
        });
        card.append(&keep);
    }
    card
}

/// Removes another of the person's devices, asked first: lost or stolen,
/// or no longer used (`spaces.md#authors`), each said plainly, with what
/// the removal would leave, from the service's preview (D305), asked as of
/// a lost one, which says what of its group changes would wait (D334). A preview
/// refused as the removal would be is said instead; one the service cannot
/// give (it needs the words first, or the service knows no preview) leaves
/// the dialog as it was, and the removal says it after.
fn remove_device(ui: &Rc<Ui>, key: &str, name: &str) {
    let (u, key, name) = (ui.clone(), key.to_owned(), name.to_owned());
    glib::spawn_future_local(async move {
        let preview = match service::refused_typed(removal(&key, Some(true), None, true)).await {
            Ok(r) => Some(r),
            Err(e) if e.status == iface::status::FAILED => return say(&u, &e.why, None),
            Err(_) => None,
        };
        ask_remove_device(&u, &key, &name, preview.as_ref());
    });
}

fn ask_remove_device(
    ui: &Rc<Ui>,
    key: &str,
    name: &str,
    preview: Option<&iface::RemoveDeviceReply>,
) {
    let d = adw::AlertDialog::new(Some(&model::remove_device_title(name)), None);
    d.set_body(&model::remove_device_body(
        name,
        preview,
        &ui.state.borrow().conversations,
    ));
    d.add_response("cancel", "Cancel");
    d.add_response("retired", model::REMOVE_RETIRED);
    d.add_response("lost", model::REMOVE_LOST);
    d.set_response_appearance("lost", adw::ResponseAppearance::Destructive);
    d.set_default_response(Some("cancel"));
    d.set_close_response("cancel");
    let (u, key) = (ui.clone(), key.to_owned());
    d.connect_response(None, move |_, answer| {
        let lost = match answer {
            "lost" => true,
            "retired" => false,
            _ => return,
        };
        send_removal(&u, &key, lost, None);
    });
    d.present(Some(&ui.window));
}

/// `remove-device`, with the person's words where the service asked for
/// them (error 5); what it says, which software MUST show, after.
fn send_removal(ui: &Rc<Ui>, key: &str, lost: bool, words: Option<String>) {
    let req = removal(key, Some(lost), words, false);
    let (u, key) = (ui.clone(), key.to_owned());
    glib::spawn_future_local(async move {
        match service::refused_typed(req).await {
            Ok(r) => {
                let lines = model::removed_lines(&r, lost, &u.state.borrow().conversations);
                if lines.len() > 1 {
                    let d = adw::AlertDialog::new(Some(&format!("Removed {}", r.name)), None);
                    d.set_body(&lines.join("\n\n"));
                    // What a successor carried of its messages, offered for
                    // deletion there (D295); the rest stays.
                    let carried = carried_deletions(r.carried.as_deref().unwrap_or_default());
                    if !carried.is_empty() {
                        d.add_response("delete", model::DELETE_CARRIED);
                        d.set_response_appearance("delete", adw::ResponseAppearance::Destructive);
                        let w = u.clone();
                        d.connect_response(Some("delete"), move |_, _| {
                            let (w, carried) = (w.clone(), carried.clone());
                            glib::spawn_future_local(async move {
                                let mut done = 0;
                                for req in carried {
                                    match service::asked(req).await {
                                        Ok(_) => done += 1,
                                        Err(e) => say(&w, &e, None),
                                    }
                                }
                                if done > 0 {
                                    say(&w, &model::carried_deleted_line(done), None);
                                }
                                refresh(&w);
                            });
                        });
                    }
                    d.add_response("ok", "OK");
                    d.set_default_response(Some("ok"));
                    d.set_close_response("ok");
                    d.present(Some(&u.window));
                } else {
                    say(&u, &lines[0], None);
                }
            }
            Err(e) if e.status == iface::status::NEEDS_WORDS => {
                ask_words_to_remove(&u, &key, lost, &e.why)
            }
            Err(e) => say(&u, &e.why, None),
        }
        refresh(&u);
    });
}

/// Each message a successor carried of a removed device's, deleted in that
/// group (`delete-message`).
pub(crate) fn carried_deletions(carried: &[iface::CarriedWork]) -> Vec<iface::DeleteMessageArgs> {
    carried
        .iter()
        .flat_map(|w| {
            w.messages
                .iter()
                .map(|m| delete_message((None, Some(records::id(&w.group))), m))
        })
        .collect()
}

/// The service says only the recovery words can remove it: they are asked
/// for, and the removal sent again with them.
fn ask_words_to_remove(ui: &Rc<Ui>, key: &str, lost: bool, why: &str) {
    let words = gtk::PasswordEntry::new();
    words.set_show_peek_icon(true);
    words.set_property("placeholder-text", "Your 24 recovery words");
    words.update_property(&[Property::Label("Your 24 recovery words")]);
    let d = adw::AlertDialog::new(
        Some("Your recovery words"),
        Some(&model::remove_words_says(why)),
    );
    d.set_extra_child(Some(&words));
    d.add_response("cancel", "Cancel");
    d.add_response("remove", model::REMOVE);
    d.set_response_appearance("remove", adw::ResponseAppearance::Destructive);
    d.set_default_response(Some("remove"));
    d.set_close_response("cancel");
    let (u, key) = (ui.clone(), key.to_owned());
    d.connect_response(Some("remove"), move |_, _| {
        let typed = words
            .text()
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        send_removal(&u, &key, lost, Some(typed));
    });
    d.present(Some(&ui.window));
}

/// Renames one of the person's devices, this one or another, on all of them.
fn rename_device(ui: &Rc<Ui>, key: &str, name: &str) {
    let (u, key, old) = (ui.clone(), key.to_owned(), name.to_owned());
    ask_name(ui, "Rename device", name, "Rename", move |new| {
        if new == old {
            return;
        }
        let (u, key) = (u.clone(), key.clone());
        glib::spawn_future_local(async move {
            let req = device_rename(&key, &new);
            // An older service says it is older (service::said).
            if let Err(e) = service::asked(req).await {
                say(&u, &e, None);
            }
            refresh(&u);
        });
    });
}

fn send(ui: &Rc<Ui>) {
    let Some(id) = who(ui) else { return };
    let text = ui.chat.entry.text().trim().to_owned();
    let files = ui.chat.attaching.borrow().clone();
    if text.is_empty() && files.is_empty() {
        return;
    }
    let editing = ui.chat.editing.borrow_mut().take();
    let replying = ui.chat.replying.borrow_mut().take();
    let edit = editing
        .as_ref()
        .map(|m| edit_message(whose(ui, &id), m, &text));
    let said = say_args(chat_of(ui, &id), &text, replying, files.clone());
    let says = ui.chat.doing_says.text();
    ui.chat.doing.set_visible(false);
    send_no_files(ui);
    ui.chat.entry.set_text("");
    ui.chat.pinned.set(true);
    let ui = ui.clone();
    glib::spawn_future_local(async move {
        let sent = match edit {
            Some(req) => service::asked(req).await.map(drop),
            None => service::asked(said).await.map(drop),
        };
        if let Err(e) = sent {
            not_sent(&ui, &id, &text, editing, replying, says, &files);
            say(&ui, &e, None);
        } else if editing.is_none() {
            // A photo taken for the message is in Cardinal now.
            let taken = cache("camera");
            for f in files.iter().map(std::path::Path::new) {
                if f.starts_with(&taken) {
                    let _ = std::fs::remove_file(f);
                }
            }
        }
        refresh(&ui);
    });
}

/// A message that was not sent, put back as it was in its own conversation:
/// where that one is still shown, in the field, before whatever was written
/// since; otherwise with that conversation's draft, never in another's.
fn not_sent(
    ui: &Rc<Ui>,
    id: &str,
    text: &str,
    editing: Option<[u8; 16]>,
    replying: Option<[u8; 16]>,
    says: glib::GString,
    files: &[String],
) {
    if who(ui).as_deref() != Some(id) {
        let mut s = ui.state.borrow_mut();
        let since = s.drafts.get(id).map_or("", String::as_str);
        let kept = model::put_back(text, since);
        s.drafts.insert(id.to_owned(), kept);
        return;
    }
    let chat = &ui.chat;
    chat.entry
        .set_text(&model::put_back(text, &chat.entry.text()));
    chat.entry.to_end();
    let begun = chat.editing.borrow().is_some() || chat.replying.borrow().is_some();
    if !begun && (editing.is_some() || replying.is_some()) {
        *chat.editing.borrow_mut() = editing;
        *chat.replying.borrow_mut() = replying;
        chat.doing_says.set_text(&says);
        chat.doing.set_visible(true);
    }
    for f in files {
        add_file(ui, f);
    }
}

/// What sending a message says: its words, the message it answers, and the
/// files with it, said as a list even when there are none.
pub(crate) fn say_args(
    chat: ChatId,
    text: &str,
    reply_to: Option<[u8; 16]>,
    attach: Vec<String>,
) -> iface::SayArgs {
    iface::SayArgs {
        who: chat.who(),
        group: chat.group(),
        text: Some(text.to_owned()),
        reply_to: reply_to.map(|m| iface::typed::Reference::Id(m.to_vec())),
        attach: Some(attach),
    }
}

/// Marks a conversation read, as far as its newest message.
pub(crate) fn mark_read(chat: ChatId) -> iface::MarkReadArgs {
    iface::MarkReadArgs {
        who: chat.who(),
        group: chat.group(),
    }
}

// ---- What the window asks of the service's settings, hosting, pairing
// ---- and invitations, each in one place, so that the same-bytes test
// ---- asks the same.

/// What the person copied, for their other devices.
pub(crate) fn clip_copy(text: &str) -> iface::ClipCopyArgs {
    iface::ClipCopyArgs {
        text: Some(text.to_owned()),
    }
}

/// "Empty now", of one space, by its id, or of all.
pub(crate) fn history_empty(space: Option<&[u8; 32]>) -> iface::HistoryEmptyArgs {
    iface::HistoryEmptyArgs {
        space: space.map(|s| records::id(s)),
    }
}

/// How long history is kept, in days, for every space.
pub(crate) fn keep_old(days: i32) -> iface::KeepOldArgs {
    iface::KeepOldArgs {
        keep: Some(days.to_string()),
        space: None,
    }
}

/// "Is this your network?", answered.
pub(crate) fn network_mine(mine: bool) -> iface::NetworkArgs {
    iface::NetworkArgs {
        mine: Some(mine),
        name: None,
    }
}

/// Routers on every device, or on this one.
pub(crate) fn router(on: bool, this_device: bool) -> iface::RouterArgs {
    iface::RouterArgs {
        on: Some(on),
        this_device: this_device.then_some(true),
    }
}

/// Bluetooth's mode (D74).
pub(crate) fn bluetooth_set(mode: &str) -> iface::BluetoothArgs {
    iface::BluetoothArgs {
        mode: Some(mode.to_owned()),
    }
}

/// An offer to host a contact, by the window's key for them, on these
/// devices, with what may wait and be relayed for them a day.
pub(crate) fn host_offer(
    who: &str,
    devices: &[String],
    envelopes: u64,
    relay_mb: u64,
) -> iface::HostOfferArgs {
    iface::HostOfferArgs {
        who: Some(records::held(who)),
        devices: Some(devices.to_vec()),
        envelopes: Some(envelopes),
        relay_mb: Some(relay_mb),
    }
}

/// One of the person's devices renamed, by its key as Your devices holds it.
pub(crate) fn device_rename(key: &str, name: &str) -> iface::DeviceRenameArgs {
    iface::DeviceRenameArgs {
        device: Some(records::held(key)),
        name: Some(name.to_owned()),
    }
}

/// An invitation: for hosts alone or not, at an address typed, if any.
pub(crate) fn invite(hosts_only: bool, address: &str) -> iface::InviteArgs {
    iface::InviteArgs {
        hosts_only: Some(hosts_only),
        address: (!address.is_empty()).then(|| address.to_owned()),
        ..iface::InviteArgs::new()
    }
}

/// The same, meant for someone, by the name the person typed (D110): sent
/// only where they typed one.
pub(crate) fn invite_for(hosts_only: bool, address: &str, meant_for: &str) -> iface::InviteArgs {
    let meant_for = meant_for.trim();
    iface::InviteArgs {
        meant_for: (!meant_for.is_empty()).then(|| meant_for.to_owned()),
        ..invite(hosts_only, address)
    }
}

/// The person's answer to a program's question: yes or no, and with a
/// yes, the space picked (D105), whom to share with and what they may do.
pub(crate) fn app_answer(
    id: u64,
    yes: bool,
    space: Option<&[u8; 32]>,
    people: &[[u8; 8]],
    role: Option<&str>,
) -> iface::AppAnswerArgs {
    let sharing = yes && !people.is_empty();
    iface::AppAnswerArgs {
        id: Some(id),
        yes: Some(yes),
        people: sharing.then(|| people.iter().map(|p| records::id(p)).collect()),
        role: role.filter(|_| sharing).map(str::to_owned),
        space: space.filter(|_| yes).map(|s| records::id(s)),
        ..iface::AppAnswerArgs::new()
    }
}

/// The yes to a program's one question (D366): to everything, or to the
/// `spaces` ticked. An empty list is said as one, for left out it would be
/// a yes to everything.
pub(crate) fn app_answer_spaces(id: u64, spaces: Option<&[[u8; 32]]>) -> iface::AppAnswerArgs {
    iface::AppAnswerArgs {
        id: Some(id),
        yes: Some(true),
        spaces: spaces.map(|all| all.iter().map(|s| records::id(s)).collect()),
        ..iface::AppAnswerArgs::new()
    }
}

/// What a program has of an application (D366), by its row's id: all, now
/// and later, or the `spaces` ticked alone, which may be none.
pub(crate) fn approval_set(id: &[u8; 16], spaces: Option<&[[u8; 32]]>) -> iface::ApprovalSetArgs {
    iface::ApprovalSetArgs {
        id: Some(records::id(id)),
        all: spaces.is_none().then_some(true),
        spaces: spaces.map(|all| all.iter().map(|s| records::id(s)).collect()),
    }
}

/// A space taken for programs withdrawn (D320), by its node's id.
pub(crate) fn app_taken_revoke(id: &[u8; 16]) -> iface::AppTakenRevokeArgs {
    iface::AppTakenRevokeArgs {
        id: Some(records::id(id)),
    }
}

/// Leaving an application's space (D321): with whom to make admins, by
/// the ids the service gave (`choose_admins`), never by name: a member who
/// is not a contact may share a name with another (round 1220d, "Found on
/// the way" 1); and whether anyway.
pub(crate) fn app_leave(space: &[u8; 32], admins: &[[u8; 8]], anyway: bool) -> iface::AppLeaveArgs {
    iface::AppLeaveArgs {
        space: Some(records::id(space)),
        admins: (!admins.is_empty()).then(|| admins.iter().map(|a| records::id(a)).collect()),
        anyway: anyway.then_some(true),
    }
}

/// Keeps the copy that `message` in the conversation or group `space`
/// carries (D368): one thing in this one of the person's, `into`, or as a
/// `new` one; with neither, where it goes without saying.
pub(crate) fn copy_keep(
    space: Option<Reference>,
    message: &[u8; 16],
    into: Option<[u8; 32]>,
    new: bool,
) -> iface::CopyKeepArgs {
    iface::CopyKeepArgs {
        space,
        message: Some(records::id(message)),
        into: into.map(|s| records::id(&s)),
        new: new.then_some(true),
    }
}

/// An approval revoked, by its id as `approvals` gave it.
pub(crate) fn approval_revoke(id: &[u8; 16]) -> iface::ApprovalRevokeArgs {
    iface::ApprovalRevokeArgs {
        id: Some(records::id(id)),
    }
}

/// An invitation taken up; a new device's for a recovery, for whom of
/// those this person guards, by their identity (`guarding` gives it).
pub(crate) fn accept(code: &str, whom: Option<&[u8; 32]>) -> iface::AcceptArgs {
    iface::AcceptArgs {
        code: Some(code.to_owned()),
        r#for: whom.map(|w| records::id(w)),
        ..iface::AcceptArgs::new()
    }
}

/// A code to show, for a device already in use, named as typed if it is.
pub(crate) fn pair_show(device: &str) -> iface::PairShowArgs {
    iface::PairShowArgs {
        device: (!device.is_empty()).then(|| device.to_owned()),
    }
}

/// The code another device shows, typed here; as an admin, if ticked; at
/// the address typed under Advanced, if one is, and else none, so that the
/// service looks for it.
pub(crate) fn pair_type(code: &str, at: &str, admin: bool) -> iface::PairTypeArgs {
    let at = at.trim();
    iface::PairTypeArgs {
        code: Some(code.to_owned()),
        at: (!at.is_empty()).then(|| at.to_owned()),
        admin: admin.then_some(true),
        ..iface::PairTypeArgs::new()
    }
}

// ---- What the window asks of guardians and of a recovery, each in one
// ---- place, so that the same-bytes test asks the same. Whom they name is
// ---- named as the window shows them, by name, as text.

fn by_name(who: &str) -> Option<Reference> {
    Some(Reference::Typed(who.to_owned()))
}

/// Asking a contact to be a guardian, by their id.
pub(crate) fn guardians_ask(who: &[u8; 8]) -> iface::GuardiansAskArgs {
    iface::GuardiansAskArgs {
        who: Some(records::id(who)),
    }
}

/// Choosing guardians, or changing them, of contacts by their ids; the
/// first take the words.
pub(crate) fn guardians_set(
    who: &[[u8; 8]],
    threshold: u64,
    delay: u64,
    words: Option<String>,
) -> iface::GuardiansSetArgs {
    iface::GuardiansSetArgs {
        who: Some(who.iter().map(|p| records::id(p)).collect()),
        threshold: Some(threshold),
        delay: Some(delay),
        words,
    }
}

/// "It is not me", of a change or a recovery by its fingerprint.
pub(crate) fn guardians_object(print: &str) -> iface::GuardiansObjectArgs {
    iface::GuardiansObjectArgs {
        fingerprint: Some(print.to_owned()),
    }
}

/// Accepting to guard someone: by the start of their identity where
/// `guarding` gives it (`asked_ids`, D283), since a name may be another's
/// too; by name where it gives none.
pub(crate) fn guarding_accept(name: &str, id: Option<&[u8; 8]>) -> iface::GuardingAcceptArgs {
    iface::GuardingAcceptArgs {
        who: match id {
            Some(id) => Some(records::id(id)),
            None => by_name(name),
        },
    }
}

// Someone guarded is named by their identity, as `guarding` gives it: a
// name may be another's too (D141).

/// A recovery invitation for someone guarded.
pub(crate) fn guarding_invite(who: &[u8; 32]) -> iface::GuardingInviteArgs {
    iface::GuardingInviteArgs {
        who: Some(records::id(who)),
        at: None,
    }
}

/// The service's warning, before a guardian does what it warns of.
pub(crate) fn guarding_caution(who: &[u8; 32]) -> iface::GuardingCautionArgs {
    iface::GuardingCautionArgs {
        who: Some(records::id(who)),
    }
}

/// Confirming someone's change of guardians.
pub(crate) fn confirm_change(
    who: &[u8; 32],
    print: Option<&str>,
    understood: bool,
) -> iface::GuardingConfirmChangeArgs {
    iface::GuardingConfirmChangeArgs {
        who: Some(records::id(who)),
        fingerprint: print.map(str::to_owned),
        understood: Some(understood),
    }
}

/// Agreeing to someone's recovery, with the five words they read out.
pub(crate) fn endorse(who: &[u8; 32], print: &str, understood: bool) -> iface::GuardingEndorseArgs {
    iface::GuardingEndorseArgs {
        who: Some(records::id(who)),
        fingerprint: Some(print.to_owned()),
        understood: Some(understood),
    }
}

/// Confirming someone's recovery, after the wait.
pub(crate) fn confirm_recovery(
    who: &[u8; 32],
    print: &str,
    understood: bool,
) -> iface::GuardingConfirmArgs {
    iface::GuardingConfirmArgs {
        who: Some(records::id(who)),
        fingerprint: Some(print.to_owned()),
        understood: Some(understood),
    }
}

/// Never to confirm one recovery of someone guarded.
pub(crate) fn guarding_never(who: &[u8; 32], print: &str) -> iface::GuardingNeverArgs {
    iface::GuardingNeverArgs {
        who: Some(records::id(who)),
        fingerprint: Some(print.to_owned()),
    }
}

/// Starting a recovery: by a guardian's invitation, or before any.
pub(crate) fn recover_start(code: Option<&str>) -> iface::RecoverStartArgs {
    iface::RecoverStartArgs {
        code: code.map(str::to_owned),
        identity: None,
    }
}

/// Restoring from the recovery sheet (`hosts.md#restore`): the words, and
/// the address and key of the host it names, the key as the person typed
/// it off the sheet, which the service reads and checks (D312).
pub(crate) fn restore_from_host(words: &str, at: &str, key: &str) -> iface::RestoreFromHostArgs {
    iface::RestoreFromHostArgs {
        words: Some(words.to_owned()),
        at: Some(at.to_owned()),
        key: Some(key.to_owned()),
    }
}

/// Coming back with the words and a contact's code (D341); `gone` on the
/// person's word that none of their other devices is left, with what they
/// call themselves, where they said.
pub(crate) fn restore_with_help(
    words: &str,
    code: &str,
    gone: Option<&str>,
) -> iface::RestoreWithHelpArgs {
    iface::RestoreWithHelpArgs {
        words: Some(words.to_owned()),
        code: Some(code.to_owned()),
        all_gone: gone.map(|_| true),
        name: gone.filter(|n| !n.is_empty()).map(str::to_owned),
    }
}

/// A code for a contact who lost every device to come back with, by their
/// id (D341); and what ends it, once it is no longer shown.
pub(crate) fn help_back(who: &[u8; 8]) -> iface::HelpBackArgs {
    iface::HelpBackArgs {
        who: Some(records::id(who)),
        at: None,
    }
}

pub(crate) fn cancel_invitation(id: &[u8; 16]) -> iface::CancelInvitationArgs {
    iface::CancelInvitationArgs {
        id: Some(records::id(id)),
    }
}

/// Asking a contact already reached to put the person back in touch with
/// another, after a recovery (`group-connect` `via`, D244, D256): both by
/// id; a note where the person wrote one.
pub(crate) fn reconnect_via(via: &[u8; 8], who: &[u8; 8], note: &str) -> iface::GroupConnectArgs {
    iface::GroupConnectArgs {
        via: Some(records::id(via)),
        who: Some(records::id(who)),
        note: (!note.is_empty()).then(|| note.to_owned()),
        ..iface::GroupConnectArgs::new()
    }
}

/// Finishing a recovery in effect: whether without the account. Nothing
/// says when the devices were lost (D212).
pub(crate) fn recover_finish(without_account: bool) -> iface::RecoverFinishArgs {
    iface::RecoverFinishArgs {
        without_account: without_account.then_some(true),
    }
}

/// A step of 5 to 7 set aside, or taken up again, held in the person's
/// account (`recover-steps`, D296).
pub(crate) fn recover_step_aside(step: u8, aside: bool) -> iface::RecoverStepsArgs {
    iface::RecoverStepsArgs {
        step: Some(u64::from(step)),
        set_aside: Some(aside),
        device: None,
        had: None,
    }
}

/// A device of step 5 the person no longer has, or still has (`had`),
/// by the start of its key, held in their account (D296).
pub(crate) fn recover_device(key: &[u8], had: bool) -> iface::RecoverStepsArgs {
    iface::RecoverStepsArgs {
        step: None,
        set_aside: None,
        device: Some(iface::Bytes::copy_from_slice(key)),
        had: Some(had),
    }
}

/// Undoing a group change kept after a recovery, by the group it moved to.
pub(crate) fn recover_undo(to: &[u8; 32]) -> iface::RecoverUndoArgs {
    iface::RecoverUndoArgs {
        to: Some(iface::Bytes::copy_from_slice(to)),
    }
}

/// The kept changes shown, seen: by the groups they moved to; and the kept
/// members, as they were given (D338).
pub(crate) fn kept_seen(
    to: &[[u8; 32]],
    members: &[iface::KeptMemberSeen],
) -> iface::RecoverKeptSeenArgs {
    iface::RecoverKeptSeenArgs {
        to: Some(
            to.iter()
                .map(|t| iface::Bytes::copy_from_slice(t))
                .collect(),
        ),
        members: (!members.is_empty()).then(|| members.to_vec()),
    }
}

/// Setting up: the person's name and the two words asked back.
pub(crate) fn setup_finish(name: &str, answers: &[String]) -> iface::SetupFinishArgs {
    iface::SetupFinishArgs {
        name: Some(name.to_owned()),
        answers: Some(answers.to_vec()),
        device: None,
    }
}

// ---- What the window asks of groups and of contacts, each in one place,
// ---- so that the same-bytes test asks the same (src/same_bytes.rs).

/// A request's `who`, for the person the window's key names: their id's
/// bytes, as the service gave it; or, where the key names no person, the
/// key as text, as the way by name sent it.
fn who_ref(ui: &Ui, key: &str) -> Reference {
    who_of(chat_of(ui, key), key)
}

/// [`who_ref`], for whose conversation it is.
pub(crate) fn who_of(chat: ChatId, key: &str) -> Reference {
    match chat {
        ChatId::Person(id) => records::id(&id),
        _ => Reference::Typed(key.to_owned()),
    }
}

/// A change to how this person regards a contact, or what they call them.
pub(crate) fn contact(who: Reference) -> iface::ContactArgs {
    iface::ContactArgs {
        who: Some(who),
        ..iface::ContactArgs::new()
    }
}

/// A contact's setting (`trust`, `hosts-only`, `refuse`, `unrefuse`,
/// `name-hosts`, `no-hosts`, `no-host`).
pub(crate) fn contact_setting(who: Reference, setting: &str) -> iface::ContactArgs {
    iface::ContactArgs {
        setting: Some(setting.to_owned()),
        ..contact(who)
    }
}

/// One always-on device of this person's taken out, for a contact (D75).
pub(crate) fn no_host(who: Reference, device: &str) -> iface::ContactArgs {
    iface::ContactArgs {
        host: Some(device.to_owned()),
        ..contact_setting(who, "no-host")
    }
}

/// The picture this person sees for a contact, from a file; an empty one
/// clears it.
pub(crate) fn contact_picture(who: Reference, from: &str) -> iface::ContactArgs {
    iface::ContactArgs {
        picture: Some(from.to_owned()),
        ..contact(who)
    }
}

/// What this person calls a contact; nothing, to call them what they call
/// themselves again.
pub(crate) fn contact_named(who: Reference, name: &str) -> iface::ContactArgs {
    iface::ContactArgs {
        name: Some(name.to_owned()),
        ..contact(who)
    }
}

/// What this person calls a contact to others, Introduce as (D143);
/// nothing, to clear it.
pub(crate) fn contact_public(who: Reference, name: &str) -> iface::ContactArgs {
    iface::ContactArgs {
        public_name: Some(name.to_owned()),
        ..contact(who)
    }
}

/// A request's `who` and `group`, for the conversation the window's key
/// names, as the way by name named it (`about`): a group's id or a
/// person's, as bytes; anything else as the text it is.
fn whose(ui: &Ui, key: &str) -> (Option<Reference>, Option<Reference>) {
    whose_of(chat_of(ui, key), key)
}

/// [`whose`], for whose conversation it is.
pub(crate) fn whose_of(chat: ChatId, key: &str) -> (Option<Reference>, Option<Reference>) {
    match (chat, key.strip_prefix(model::GROUP_ID)) {
        (ChatId::Group(g), _) => (None, Some(records::id(&g))),
        (ChatId::Person(p), _) => (Some(records::id(&p)), None),
        (ChatId::None, Some(g)) => (None, Some(Reference::Typed(g.to_owned()))),
        (ChatId::None, None) => (Some(Reference::Typed(key.to_owned())), None),
    }
}

/// A reaction to a message, or an empty one to take this person's back.
pub(crate) fn react_to(
    (who, group): (Option<Reference>, Option<Reference>),
    id: &[u8; 16],
    text: &str,
) -> iface::ReactArgs {
    iface::ReactArgs {
        who,
        id: Some(records::id(id)),
        text: Some(text.to_owned()),
        group,
    }
}

/// The owner asks a member to take a group on, or takes the ask back
/// (`ask` false, D293, D298).
pub(crate) fn hand_on(group: &[u8; 32], who: &[u8; 8], ask: bool) -> iface::GroupHandOnArgs {
    iface::GroupHandOnArgs {
        group: Some(records::id(group)),
        who: Some(records::id(who)),
        ask: Some(ask),
    }
}

/// The member's answer to being asked to take a group on (D293).
pub(crate) fn take_on(group: &[u8; 32], yes: bool) -> iface::GroupTakeOnArgs {
    iface::GroupTakeOnArgs {
        group: Some(records::id(group)),
        yes: Some(yes),
    }
}

/// `remove-device` of the device `key`: lost or not, with the person's
/// words where asked; or, as a `preview` (D305), what removing it would
/// show, removing nothing.
pub(crate) fn removal(
    key: &str,
    lost: Option<bool>,
    words: Option<String>,
    preview: bool,
) -> iface::RemoveDeviceArgs {
    iface::RemoveDeviceArgs {
        who: Some(records::held(key)),
        lost,
        words,
        preview: preview.then_some(true),
    }
}

/// The person puts aside the note of whom a move left out of a group
/// (D305), on this device.
pub(crate) fn not_added_seen(group: &[u8; 32]) -> iface::GroupNotAddedSeenArgs {
    iface::GroupNotAddedSeenArgs {
        group: Some(records::id(group)),
    }
}

/// The owner starts a group fresh (D294).
pub(crate) fn start_fresh(group: &[u8; 32]) -> iface::GroupStartFreshArgs {
    iface::GroupStartFreshArgs {
        group: Some(records::id(group)),
    }
}

/// One of this person's messages taken back, for everyone; or another's
/// taken down, in a group they own.
pub(crate) fn delete_message(
    (who, group): (Option<Reference>, Option<Reference>),
    id: &[u8; 16],
) -> iface::DeleteMessageArgs {
    iface::DeleteMessageArgs {
        who,
        id: Some(records::id(id)),
        group,
        back: None,
    }
}

/// A message this person took down in a group they own, put back.
pub(crate) fn put_back(
    of: (Option<Reference>, Option<Reference>),
    id: &[u8; 16],
) -> iface::DeleteMessageArgs {
    iface::DeleteMessageArgs {
        back: Some(true),
        ..delete_message(of, id)
    }
}

/// One of this person's messages, changed.
pub(crate) fn edit_message(
    (who, group): (Option<Reference>, Option<Reference>),
    id: &[u8; 16],
    text: &str,
) -> iface::EditMessageArgs {
    iface::EditMessageArgs {
        who,
        id: Some(records::id(id)),
        text: Some(text.to_owned()),
        group,
    }
}

/// A file that came with a message, saved where `to` says.
pub(crate) fn save_attachment(
    (who, group): (Option<Reference>, Option<Reference>),
    id: &[u8; 16],
    index: usize,
    to: &std::path::Path,
) -> iface::SaveAttachmentArgs {
    iface::SaveAttachmentArgs {
        who,
        id: Some(records::id(id)),
        index: Some(index as u64),
        to: Some(to.to_string_lossy().into_owned()),
        group,
    }
}

/// A file or folder of the Cardinal folder moved, or renamed, to `to`.
pub(crate) fn move_to(from: &str, to: &str) -> iface::MoveArgs {
    iface::MoveArgs {
        from: Some(from.to_owned()),
        to: Some(to.to_owned()),
    }
}

/// A new folder at `path`.
pub(crate) fn mkdir(path: &str) -> iface::MkdirArgs {
    iface::MkdirArgs {
        path: Some(path.to_owned()),
    }
}

/// A file or folder deleted, from every device.
pub(crate) fn remove(path: &str) -> iface::RemoveArgs {
    iface::RemoveArgs {
        path: Some(path.to_owned()),
    }
}

/// A file of this computer's disk copied into folder `to`.
pub(crate) fn put(from: &str, to: &str) -> iface::PutArgs {
    iface::PutArgs {
        from: Some(from.to_owned()),
        to: Some(to.to_owned()),
    }
}

/// A copy of something shared, kept in the person's own files.
pub(crate) fn copy_to_mine(from: &str) -> iface::CopyArgs {
    iface::CopyArgs {
        from: Some(from.to_owned()),
        to: Some(String::new()),
    }
}

/// A file of the Cardinal folder saved out to `to` on this computer, as it
/// is or as one of its versions was.
pub(crate) fn save_out(path: &str, to: &std::path::Path, version: Option<u64>) -> iface::SaveArgs {
    iface::SaveArgs {
        path: Some(path.to_owned()),
        to: Some(to.to_string_lossy().into_owned()),
        version,
    }
}

/// The versions of a file, every page of them.
pub(crate) fn history_of(path: &str) -> iface::HistoryArgs {
    iface::HistoryArgs {
        path: Some(path.to_owned()),
        ..iface::HistoryArgs::new()
    }
}

/// An earlier version of a file brought back.
pub(crate) fn restore_version(path: &str, version: u64) -> iface::RestoreArgs {
    iface::RestoreArgs {
        path: Some(path.to_owned()),
        version: Some(version),
    }
}

/// What was deleted from a folder, every page of it.
pub(crate) fn deleted_in(folder: &str) -> iface::DeletedArgs {
    iface::DeletedArgs {
        path: Some(folder.to_owned()),
        ..iface::DeletedArgs::new()
    }
}

/// Something deleted brought back: by its id, where two of its name were.
pub(crate) fn undelete(path: &str, id: Option<&[u8; 16]>) -> iface::UndeleteArgs {
    iface::UndeleteArgs {
        path: Some(path.to_owned()),
        id: id.map(|id| records::id(id)),
    }
}

/// Files of the Cardinal folder shared with someone, with a message where
/// there is one. `who` is the row's name, the start of their id in hex,
/// and goes as text, as it always has.
pub(crate) fn share_paths(who: &str, paths: Vec<String>, text: Option<&str>) -> iface::ShareArgs {
    iface::ShareArgs {
        who: Some(Reference::Typed(who.to_owned())),
        paths: Some(paths),
        text: text.map(str::to_owned),
        ..iface::ShareArgs::new()
    }
}

/// Everything this device knows of reaching a contact, every page of it.
pub(crate) fn contact_status(chat: ChatId, key: &str) -> iface::ContactStatusArgs {
    iface::ContactStatusArgs {
        who: whose_of(chat, key).0,
        ..iface::ContactStatusArgs::new()
    }
}

/// Yes to an introduction: to meet them, or to connect with them.
pub(crate) fn meet_through(id: &[u8; 16]) -> iface::IntroductionAcceptArgs {
    iface::IntroductionAcceptArgs {
        id: Some(records::id(id)),
    }
}

/// No thanks, to an introduction.
pub(crate) fn not_meet_through(id: &[u8; 16]) -> iface::IntroductionDeclineArgs {
    iface::IntroductionDeclineArgs {
        id: Some(records::id(id)),
    }
}

/// Joining a group this person was added to: with the answer about the
/// always-on device where they were asked it.
pub(crate) fn group_join(group: &[u8; 32], reach: Option<bool>) -> iface::GroupJoinArgs {
    iface::GroupJoinArgs {
        group: Some(records::id(group)),
        reach,
    }
}

/// Not joining it.
pub(crate) fn group_decline(group: &[u8; 32]) -> iface::GroupDeclineArgs {
    iface::GroupDeclineArgs {
        group: Some(records::id(group)),
    }
}

/// Sharing the always-on device with a group, or not.
pub(crate) fn share_with(group: &[u8; 32], share: bool) -> iface::GroupReachArgs {
    iface::GroupReachArgs {
        group: Some(records::id(group)),
        share: Some(share),
        ..iface::GroupReachArgs::new()
    }
}

/// A new group, of contacts by their ids: a petname may match another's
/// name (D141).
pub(crate) fn group_create(name: &str, people: &[[u8; 8]]) -> iface::GroupCreateArgs {
    iface::GroupCreateArgs {
        name: Some(name.to_owned()),
        people: Some(people.iter().map(|p| records::id(p)).collect()),
        ..iface::GroupCreateArgs::new()
    }
}

/// A new group made for a call, of contacts by their ids (D92).
pub(crate) fn call_group_create(name: &str, people: &[[u8; 8]]) -> iface::GroupCreateArgs {
    iface::GroupCreateArgs {
        name: Some(name.to_owned()),
        people: Some(people.iter().map(|p| records::id(p)).collect()),
        for_call: Some(true),
        ..iface::GroupCreateArgs::new()
    }
}

/// Contacts added to a group, by their ids: those added to its call.
pub(crate) fn add_to_group(group: &[u8; 32], people: &[[u8; 8]]) -> iface::GroupAddArgs {
    iface::GroupAddArgs {
        group: Some(records::id(group)),
        people: Some(people.iter().map(|p| records::id(p)).collect()),
        ..iface::GroupAddArgs::new()
    }
}

/// Contacts added to the group shown, by their ids.
pub(crate) fn add_ids(chat: ChatId, people: &[[u8; 8]]) -> iface::GroupAddArgs {
    iface::GroupAddArgs {
        group: chat.group(),
        people: Some(people.iter().map(|p| records::id(p)).collect()),
        ..iface::GroupAddArgs::new()
    }
}

/// A group made for a call kept as an ordinary group, by `name` (D92).
pub(crate) fn keep_call_group(chat: ChatId, name: &str) -> iface::GroupSetArgs {
    iface::GroupSetArgs {
        group: chat.group(),
        name: Some(name.to_owned()),
        for_call: Some(false),
        ..iface::GroupSetArgs::new()
    }
}

/// A member made an admin, by their id.
pub(crate) fn make_admin_of(group: &[u8; 32], who: &[u8; 8]) -> iface::GroupRoleArgs {
    iface::GroupRoleArgs {
        group: Some(records::id(group)),
        who: Some(records::id(who)),
        role: Some("admin".to_owned()),
    }
}

/// A member given another role, by their id: a name may be another's
/// too (D141).
pub(crate) fn role_of(group: &[u8; 32], who: &[u8; 8], role: &str) -> iface::GroupRoleArgs {
    iface::GroupRoleArgs {
        group: Some(records::id(group)),
        who: Some(records::id(who)),
        role: Some(role.to_owned()),
    }
}

/// A member taken out of a group, by their id.
pub(crate) fn take_out_of(group: &[u8; 32], who: &[u8; 8]) -> iface::GroupRemoveArgs {
    iface::GroupRemoveArgs {
        group: Some(records::id(group)),
        who: Some(records::id(who)),
    }
}

/// Asking to meet a member who is no contact, by their id.
pub(crate) fn ask_to_meet(group: &[u8; 32], who: &[u8; 8]) -> iface::GroupConnectArgs {
    iface::GroupConnectArgs {
        group: Some(records::id(group)),
        who: Some(records::id(who)),
        ..iface::GroupConnectArgs::new()
    }
}

/// The OK to the moves another of this person's devices made, by the group
/// each left, and, where the service said it of every one, where each went.
pub(crate) fn confirm_moves(
    group: &[u8; 32],
    moves: &[[u8; 32]],
    to: &[[u8; 32]],
) -> iface::GroupConfirmMoveArgs {
    let ids = |l: &[[u8; 32]]| l.iter().map(|g| iface::Bytes::copy_from_slice(g)).collect();
    iface::GroupConfirmMoveArgs {
        group: Some(records::id(group)),
        moves: Some(ids(moves)),
        to: (!to.is_empty()).then(|| ids(to)),
    }
}

/// Seen: the note of how a group moved on.
pub(crate) fn moved_seen(group: &[u8; 32]) -> iface::GroupMovedSeenArgs {
    iface::GroupMovedSeenArgs {
        group: Some(records::id(group)),
    }
}

/// What waits since a group moved on, posted again.
pub(crate) fn post_again(group: &[u8; 32]) -> iface::GroupPostAgainArgs {
    iface::GroupPostAgainArgs {
        group: Some(records::id(group)),
    }
}

/// What leaving a group would leave behind.
pub(crate) fn leaving_what(group: &[u8; 32]) -> iface::GroupLeavingArgs {
    iface::GroupLeavingArgs {
        group: Some(records::id(group)),
    }
}

/// Leaving a group: with whom it makes admins, and anyway, where leaving
/// was warned against.
pub(crate) fn leave(group: &[u8; 32], admins: &[[u8; 8]], anyway: bool) -> iface::GroupLeaveArgs {
    iface::GroupLeaveArgs {
        group: Some(records::id(group)),
        admins: (!admins.is_empty()).then(|| admins.iter().map(|a| records::id(a)).collect()),
        anyway: anyway.then_some(true),
    }
}

/// Back in a group this person left. As text, the hex `groups` gave: node
/// d89 (b77fa96) found the group to rejoin by name or by the start of its
/// id typed in, and not by its id as bytes ("there is no group …"); the
/// window has sent it so since, and still does, on purpose.
pub(crate) fn rejoin(group: &[u8; 32]) -> iface::GroupRejoinArgs {
    iface::GroupRejoinArgs {
        group: Some(Reference::Typed(hex(group))),
    }
}

/// Asking one contact whether to meet another, by their ids: two whom
/// leaving a group would part, or two the person picked.
pub(crate) fn introduce_ids(who: &[u8; 8], to: &[u8; 8]) -> iface::IntroduceArgs {
    iface::IntroduceArgs {
        who: Some(records::id(who)),
        to: Some(records::id(to)),
        ..iface::IntroduceArgs::new()
    }
}

/// Whose conversation the window's key names, as the service gave it: the
/// listed one's; or, for one not listed, as the key itself says.
fn chat_of(ui: &Ui, key: &str) -> ChatId {
    let s = ui.state.borrow();
    let listed = s.conversations.iter().find(|c| c.id == key);
    listed.map_or_else(|| ChatId::of_key(key), |c| c.chat)
}

/// Sends how this person regards the one on show.
/// Sets the picture this person sees for someone, from a file of the one
/// folder or one on this computer; an empty `from` clears it. Only this
/// person's devices see it.
fn set_picture(ui: &Rc<Ui>, who: &str, from: &str) {
    let req = contact_picture(who_ref(ui, who), from);
    let ui = ui.clone();
    let cleared = from.is_empty();
    glib::spawn_future_local(async move {
        match service::asked(req).await {
            Ok(_) if cleared => {}
            Ok(_) => say(&ui, "Picture set", None),
            Err(e) => say(&ui, &e, None),
        }
        refresh(&ui);
    });
}

/// A picture that came in a conversation, as someone's picture: fetched
/// first if this window has not kept it yet.
fn picture_from_message(
    ui: &Rc<Ui>,
    who: &str,
    message: &[u8; 16],
    index: usize,
    kept: &std::path::Path,
) {
    if kept.exists() {
        return set_picture(ui, who, &kept.display().to_string());
    }
    make_parent(kept);
    let req = save_attachment(whose(ui, who), message, index, kept);
    let (u, w, k) = (ui.clone(), who.to_owned(), kept.to_path_buf());
    glib::spawn_future_local(async move {
        match service::asked(req).await {
            Ok(_) => {
                copies::wrote(&k);
                set_picture(&u, &w, &k.display().to_string());
            }
            Err(e) => say(&u, &e, None),
        }
    });
}

/// One of this person's own pictures, as someone's: whose is asked.
fn picture_for_whom(ui: &Rc<Ui>, path: &str) {
    let people: Vec<Conversation> = ui
        .state
        .borrow()
        .conversations
        .iter()
        .filter(|c| !c.is_group())
        .cloned()
        .collect();
    let p = path.to_owned();
    pick_people(
        ui,
        "Use as picture for…",
        "Use",
        false,
        true,
        1,
        people,
        move |u, _, chosen| {
            if let Some(c) = chosen.first() {
                set_picture(u, &c.id, &p);
            }
        },
    );
}

/// Picks a picture on this computer for the person shown.
fn pick_picture(ui: &Rc<Ui>) {
    let Some(id) = who(ui) else { return };
    pick_image(ui, "Their picture", move |ui, path| {
        set_picture(ui, &id, &path.display().to_string());
    });
}

/// Picks a picture on this computer. `CARDINAL_UI_PICK` names one instead,
/// for tests; where that is a file ending in `.pick`, the one its text names.
fn pick_image(ui: &Rc<Ui>, title: &str, then: impl Fn(&Rc<Ui>, &std::path::Path) + 'static) {
    if let Some(path) = std::env::var_os("CARDINAL_UI_PICK") {
        let path = std::path::PathBuf::from(path);
        let named = path.extension().is_some_and(|e| e == "pick");
        return match std::fs::read_to_string(&path).ok().filter(|_| named) {
            Some(p) => then(ui, std::path::Path::new(p.trim())),
            None => then(ui, &path),
        };
    }
    let dialog = gtk::FileDialog::new();
    dialog.set_title(title);
    let filter = gtk::FileFilter::new();
    filter.set_name(Some("Pictures"));
    filter.add_mime_type("image/*");
    let filters = gio::ListStore::new::<gtk::FileFilter>();
    filters.append(&filter);
    dialog.set_filters(Some(&filters));
    if let Some(pictures) = glib::user_special_dir(glib::UserDirectory::Pictures) {
        dialog.set_initial_folder(Some(&gio::File::for_path(pictures)));
    }
    let u = ui.clone();
    dialog.open(Some(&ui.window), gio::Cancellable::NONE, move |r| {
        if let Some(path) = r.ok().and_then(|f| f.path()) {
            then(&u, &path);
        }
    });
}

/// Calls the person shown by the name they gave themselves again.
fn clear_name(ui: &Rc<Ui>) {
    let Some(id) = who(ui) else { return };
    let req = contact_named(who_ref(ui, &id), "");
    let ui = ui.clone();
    glib::spawn_future_local(async move {
        if let Err(e) = service::asked(req).await {
            say(&ui, &e, None);
        }
        refresh(&ui);
    });
}

/// Changes the name this person gives themselves, on all their devices.
fn change_me(ui: &Rc<Ui>) {
    let now = ui.devices.you.widget_name().to_string();
    let u = ui.clone();
    ask_name(ui, "Your name", &now, "Change", move |new| {
        let u = u.clone();
        glib::spawn_future_local(async move {
            let req = iface::MeArgs { name: Some(new) };
            match service::asked(req).await {
                Ok(_) => say(&u, own_picture::SOON_SEEN, None),
                Err(e) => say(&u, &e, None),
            }
            refresh(&u);
        });
    });
}

fn regard(ui: &Rc<Ui>, setting: &'static str) {
    if ui.state.borrow().drawing {
        return;
    }
    let Some(id) = who(ui) else { return };
    let req = contact_setting(who_ref(ui, &id), setting);
    let ui = ui.clone();
    glib::spawn_future_local(async move {
        if let Err(e) = service::asked(req).await {
            say(&ui, &e, None);
        }
        refresh(&ui);
    });
}

fn rename(ui: &Rc<Ui>) {
    let Some(id) = who(ui) else { return };
    let req = contact_named(who_ref(ui, &id), &ui.chat.name.text());
    let ui = ui.clone();
    glib::spawn_future_local(async move {
        match service::asked(req).await {
            // A name that matches another's is kept, and warned of.
            Ok(r) => {
                if let Some(same) = model::same_name_said(r.same_name.as_deref()) {
                    let name = r.name.as_deref().unwrap_or_default();
                    say(&ui, &format!("{} {same}", model::renamed_line(name)), None);
                }
            }
            Err(e) => say(&ui, &e, None),
        }
        refresh(&ui);
    });
}

/// Introduce as: the name this person gives the one shown to others,
/// which their introductions carry and a group they are added to is
/// offered (D143); empty clears it. What it is now is said, with the
/// same-name warning where one stands.
fn set_public_name(ui: &Rc<Ui>) {
    let Some(id) = who(ui) else { return };
    let req = contact_public(who_ref(ui, &id), ui.chat.public.text().trim());
    let ui = ui.clone();
    glib::spawn_future_local(async move {
        match service::asked(req).await {
            Ok(r) => {
                let line = model::public_name_line(r.public_name.as_deref());
                say(
                    &ui,
                    &model::with_same(line, r.same_name.as_deref().unwrap_or_default()),
                    None,
                );
            }
            Err(e) => say(&ui, &e, None),
        }
        refresh(&ui);
    });
}

/// Helping a contact who lost every device come back (`help-back`, D341):
/// what is at stake, said first; then the code, for as long as it is shown.
fn ask_help_back(ui: &Rc<Ui>) {
    let Some(c) = who(ui).and_then(|id| person(ui, &id)) else {
        return;
    };
    let Some(id) = c.chat.person() else { return };
    ask_help_of(ui, id, &c.name);
}

/// The same from what this person keeps for them, which comes back with it.
fn ask_help_of(ui: &Rc<Ui>, id: [u8; 8], name: &str) {
    let (u, name) = (ui.clone(), name.to_owned());
    let mut says = model::help_back_says(&name);
    if keeps_for(ui, &id) {
        says = format!("{says}\n\n{}", crate::storing::kept_comes_back(&name));
    }
    asking(
        ui,
        &format!("{}?", model::help_back_title(&name)),
        &says,
        None,
        "Show the code",
        false,
        move || show_help_back(&u, id, &name),
    );
}

/// Whether this person keeps a copy of their things.
fn keeps_for(ui: &Ui, who: &[u8; 8]) -> bool {
    let st = ui.state.borrow();
    let list = st.storing.as_ref();
    list.and_then(|l| crate::storing::standing(l, &records::hex(who), true))
        .is_some_and(|s| s.accepted)
}

fn show_help_back(ui: &Rc<Ui>, who: [u8; 8], name: &str) {
    let (u, name) = (ui.clone(), name.to_owned());
    glib::spawn_future_local(async move {
        say(&u, "Making the code…", None);
        let done = service::asked(help_back(&who)).await;
        if let Some(t) = u.toast.take() {
            t.dismiss();
        }
        let v = match done {
            Ok(v) => v,
            Err(e) => {
                show_refused(
                    &u,
                    &model::help_back_title(&name),
                    "There is no code to show",
                    &model::sentence(e.trim()),
                );
                return;
            }
        };
        let under = column(10);
        if keeps_for(&u, &who) {
            under.append(&label(&crate::storing::kept_comes_back(&name), &[]));
        }
        let reach = model::help_back_reach(&name, v.through.as_deref());
        under.append(&label(&reach, &[]));
        let win = show_code_for(
            &u,
            &model::help_back_title(&name),
            &format!("For {name}'s new device"),
            model::HELP_BACK_HOW,
            &v.code,
            Some(under.upcast_ref()),
        );
        // Closed in any way, the code is no more; the window hidden or the
        // program ended closes this too.
        let w = u.clone();
        win.connect_close_request(move |_| {
            if let Some(end) = end_help(&w) {
                glib::spawn_future_local(async move {
                    if let Err(e) = end.await {
                        eprintln!("the code to come back with was not ended: {e}");
                    }
                });
            }
            glib::Propagation::Proceed
        });
        u.state.borrow_mut().helping = Some((win, v.id));
    });
}

/// What ends the code to come back with that is on show, if one is.
fn end_help(ui: &Ui) -> Option<impl std::future::Future<Output = Result<(), String>>> {
    let (_, id) = ui.state.borrow_mut().helping.take()?;
    Some(async move { service::asked(cancel_invitation(&id)).await.map(drop) })
}

/// Refuse, confirmed (design language §3): what it does, said before.
fn ask_refuse(ui: &Rc<Ui>) {
    let Some(c) = who(ui).and_then(|id| person(ui, &id)) else {
        return;
    };
    let d = adw::AlertDialog::new(
        Some(&format!("Refuse {}?", c.name)),
        Some(&format!(
            "This ends everything with {} and hides them. They are not told. What you \
             already shared stays shared.",
            c.name
        )),
    );
    d.add_response("cancel", "Cancel");
    d.add_response("refuse", "Refuse");
    d.set_response_appearance("refuse", adw::ResponseAppearance::Destructive);
    d.set_default_response(Some("cancel"));
    d.set_close_response("cancel");
    let u = ui.clone();
    d.connect_response(Some("refuse"), move |_, _| refuse(&u));
    d.present(Some(&ui.window));
}

fn refuse(ui: &Rc<Ui>) {
    let Some(id) = who(ui) else { return };
    let name = person(ui, &id).map(|c| c.name).unwrap_or_default();
    let req = contact_setting(who_ref(ui, &id), "refuse");
    let ui = ui.clone();
    glib::spawn_future_local(async move {
        match service::asked(req).await {
            Ok(v) => {
                // The service names the groups where they still see the
                // always-on device's address, now and not again.
                let reach = v.reach.unwrap_or_default();
                if !reach.is_empty() {
                    ui.state.borrow_mut().refused = Some((name.clone(), reach));
                }
                show(&ui, View::Nobody);
                say(
                    &ui,
                    &format!("{name} refused. They are not told."),
                    Some(id),
                );
            }
            Err(e) => say(&ui, &e, None),
        }
    });
}

fn undo_refusal(ui: &Rc<Ui>) {
    let Some(id) = ui.state.borrow_mut().undo.take() else {
        return;
    };
    // Not refused after all: nothing is asked about them.
    ui.state.borrow_mut().refused = None;
    if let Some(t) = ui.toast.take() {
        t.dismiss();
    }
    let req = contact_setting(who_ref(ui, &id), "unrefuse");
    let ui = ui.clone();
    glib::spawn_future_local(async move {
        if let Err(e) = service::asked(req).await {
            say(&ui, &e, None);
        }
        refresh(&ui);
    });
}

fn make_invitation(ui: &Rc<Ui>) {
    let hosts_only = ui.add.hosts_only.is_active();
    let address = ui.add.address.text().trim().to_owned();
    let meant_for = ui.add.meant_for.text().trim().to_owned();
    make_it(ui, (hosts_only, address, meant_for), false);
}

/// Makes an invitation and shows it; `far` where the person said yes to a
/// friend's device passing on whoever uses this one (D348).
fn make_it(ui: &Rc<Ui>, of: (bool, String, String), far: bool) {
    let (hosts_only, address, meant_for) = of.clone();
    let req = iface::InviteArgs {
        from_afar: far.then_some(true),
        ..invite_for(hosts_only, &address, &meant_for)
    };
    let ui = ui.clone();
    ui.add.refused.set_visible(false);
    glib::spawn_future_local(async move {
        match service::asked(req).await {
            Ok(v) => {
                draw_reach_of(
                    &ui,
                    &ui.add.reach,
                    &model::invite_reach(&v, far),
                    move |u| make_it(u, u.add.made_of.borrow().clone(), true),
                );
                *ui.add.made_of.borrow_mut() = of;
                let code = v.code;
                let meant = (!meant_for.is_empty()).then_some(meant_for.as_str());
                ui.add.ready.set_text(&model::invitation_ready(meant));
                ui.add.meant_for.set_text("");
                ui.add.code.set_text(&code);
                ui.add.made.set_visible(true);
                ui.add.copy.set_label("Copy");
                ui.add.code.set_visible(false);
                ui.add.show_code.set_label("Show code");
                draw_qr(&ui.add.qr, &code);
                ui.state.borrow_mut().invitation = Some(code);
            }
            Err(e) => {
                // On the page, whole: a passing note cuts a refusal that
                // says what to do (D316's names three ways), and one of
                // them, an address, is typed under Advanced.
                let (line, open) = model::invite_refused(&e, &address);
                log_said(&line);
                ui.add.refused.set_text(&line);
                ui.add.refused.set_visible(true);
                if open {
                    ui.add.advanced.set_expanded(true);
                }
                set_buttons(&ui.add.reach, true);
            }
        }
    });
}

/// Under an invitation: from where it works, and, where a friend's device
/// could pass someone on, what that gives and who sees what, with the
/// button that makes it again so.
fn draw_reach_of(
    ui: &Rc<Ui>,
    into: &gtk::Box,
    r: &model::InviteReach,
    again: impl Fn(&Rc<Ui>) + 'static,
) {
    clear(into);
    into.set_visible(r.line.is_some() || r.offer.is_some());
    if let Some(line) = &r.line {
        into.append(&label(line, &[]));
    }
    if let Some(offer) = &r.offer {
        into.append(&label(offer, &[]));
        let b = gtk::Button::with_label(model::FROM_ANYWHERE);
        b.set_halign(gtk::Align::Start);
        let u = ui.clone();
        b.connect_clicked(move |b| {
            b.set_sensitive(false);
            again(&u);
        });
        into.append(&b);
    }
}

/// The buttons among what is in `of`, on or off.
fn set_buttons(of: &gtk::Box, on: bool) {
    let mut child = of.first_child();
    while let Some(w) = child {
        child = w.next_sibling();
        if w.is::<gtk::Button>() {
            w.set_sensitive(on);
        }
    }
}

/// Asks, and while nobody at the other end is on (error 7) asks again
/// every [`model::LOOK_AGAIN`], as long as `still` says the person waits:
/// nothing where they stopped meanwhile, but for a yes that came anyway.
/// `off` is called each time it is found so.
async fn until_on<A: iface::typed::Ask + Clone + 'static>(
    args: A,
    still: impl Fn() -> bool,
    off: impl Fn(),
) -> Option<Result<A::Reply, api::Refused>>
where
    A::Reply: Send + 'static,
{
    let mut waiting = model::Waiting::default();
    loop {
        match service::refused_typed(args.clone()).await {
            Ok(v) => return Some(Ok(v)),
            Err(_) if !still() => return None,
            Err(e) if waiting.again(e.status) => off(),
            Err(e) => return Some(Err(e)),
        }
        glib::timeout_future(model::LOOK_AGAIN).await;
        if !still() {
            return None;
        }
    }
}

/// The person stopped waiting for whoever made an invitation, or left the
/// page, or closed the window: nothing is asked again.
fn stop_waiting(ui: &Ui) {
    ui.add.using.set(ui.add.using.get() + 1);
    if ui.add.stop.get_visible() {
        ui.add.stop.set_visible(false);
        ui.add.said.set_text("");
    }
}

/// Draws the invitation dark on light whatever the theme, with the border a
/// scanner needs, in whole pixels so that no edge blurs.
fn draw_qr(area: &gtk::DrawingArea, code: &str) {
    let Some(qr) = Qr::of(code) else {
        area.set_draw_func(|_, _, _, _| {});
        return;
    };
    let side = (qr.side() * QR_PIXELS) as i32;
    area.set_content_width(side);
    area.set_content_height(side);
    area.set_draw_func(move |_, cr, w, h| {
        let pixels = (w.min(h) as usize / qr.side()).max(1) as f64;
        cr.set_source_rgb(1.0, 1.0, 1.0);
        cr.rectangle(
            0.0,
            0.0,
            pixels * qr.side() as f64,
            pixels * qr.side() as f64,
        );
        let _ = cr.fill();
        cr.set_source_rgb(0.0, 0.0, 0.0);
        for y in 0..qr.width {
            for x in 0..qr.width {
                if qr.is_dark(x, y) {
                    let (px, py) = ((x + qr::QUIET) as f64, (y + qr::QUIET) as f64);
                    cr.rectangle(px * pixels, py * pixels, pixels, pixels);
                }
            }
        }
        let _ = cr.fill();
    });
}

/// Scrolls a page to something just shown. It has no place on the page until
/// the next frame is laid out, so this waits for the frame after.
fn scroll_to(page: &gtk::ScrolledWindow, shown: &impl IsA<gtk::Widget>) {
    let Some(view) = page.child().and_downcast::<gtk::Viewport>() else {
        return;
    };
    let shown = shown.clone().upcast::<gtk::Widget>();
    let frames = Cell::new(0);
    page.add_tick_callback(move |_, _| {
        frames.set(frames.get() + 1);
        if frames.get() < 2 {
            return glib::ControlFlow::Continue;
        }
        view.scroll_to(&shown, None);
        glib::ControlFlow::Break
    });
}

fn use_invitation(ui: &Rc<Ui>) {
    let code = ui.add.accept.text().trim().to_owned();
    if code.is_empty() {
        return;
    }
    stop_waiting(ui);
    let run = ui.add.using.get();
    ui.add.said.remove_css_class("error");
    ui.add.said.set_text("Connecting…");
    let ui = ui.clone();
    glib::spawn_future_local(async move {
        let done = until_on(
            accept(&code, None),
            || ui.add.using.get() == run,
            || {
                if !ui.add.stop.get_visible() {
                    ui.add.said.set_text(model::NOBODY_ON);
                    ui.add.stop.set_visible(true);
                    scroll_to(&ui.add.page, &ui.add.stop);
                    announce(&ui, model::NOBODY_ON);
                }
            },
        )
        .await;
        let Some(done) = done else { return };
        if ui.add.using.get() == run {
            ui.add.stop.set_visible(false);
        } else {
            // Stopped, and it was used all the same: said where they are.
            if let Ok(v) = &done {
                if v.recovery_of.is_none() {
                    say(&ui, &format!("Connected to {}.", v.name), None);
                }
                refresh(&ui);
            }
            return;
        }
        match done {
            // The new device of someone this person guards: a recovery, not
            // a contact, shown with the people they guard.
            Ok(v) if v.recovery_of.is_some() => {
                ui.add.accept.set_text("");
                ui.add.said.set_text(
                    "That is the new device of someone you guard. Their recovery is under \
                     People you guard, in Preferences › Recovery.",
                );
                refresh(&ui);
            }
            // Someone already a contact: back in touch, nothing new (D109).
            Ok(v) if v.again == Some(true) => {
                ui.add.accept.set_text("");
                ui.add.said.set_text(&model::reached_again(&v.name));
                refresh(&ui);
            }
            // Connected: by the name they are shown by, theirs where the
            // person gave none, and the same-name warning (D141).
            Ok(v) => {
                ui.add.accept.set_text("");
                let mut said = vec!["Connected.".to_owned()];
                said.extend(model::named_after(
                    &v.name,
                    v.own.unwrap_or(true),
                    v.suggested.as_deref(),
                    v.same_name.as_deref(),
                ));
                ui.add.said.set_text(&said.join(" "));
                refresh(&ui);
            }
            // A new device's invitation made before it knew whom it
            // recovers: the guardian says whom, of those they guard.
            Err(e) if e.status == api::NEEDS_FOR => {
                ui.add.said.set_text(&e.why);
                ask_whom(&ui, &code);
            }
            Err(e) => {
                // An error stays beside its field, in words, and keeps what
                // was typed (§9).
                ui.add.said.add_css_class("error");
                ui.add.said.set_text(&model::invitation_error(&e.why));
                scroll_to(&ui.add.page, &ui.add.said);
            }
        }
    });
}

/// Whom a new device's recovery invitation is for, of those this person
/// guards, as their contacts call them; then takes it up for them.
fn ask_whom(ui: &Rc<Ui>, code: &str) {
    let win = gtk::Window::builder()
        .title("Whom is this for?")
        .transient_for(&ui.window)
        .modal(true)
        .default_width(420)
        .build();
    let col = column(10);
    margins(&col, 16, 16);
    col.append(&label("Whom is this for?", &["heading"]));
    col.append(&label(
        "This is the new device of someone you guard, here with you. Choose who they \
         are. Their device then shows five words for them to read to you.",
        &["dim-label"],
    ));
    let list = column(6);
    col.append(&list);
    let cancel = gtk::Button::with_label("Cancel");
    cancel.set_halign(gtk::Align::End);
    col.append(&cancel);
    win.set_child(Some(&col));
    let w = win.clone();
    cancel.connect_clicked(move |_| w.close());
    let (u, w, l, code) = (ui.clone(), win.clone(), list.clone(), code.to_owned());
    glib::spawn_future_local(async move {
        let theirs = service::asked(iface::GuardingArgs::new())
            .await
            .unwrap_or_else(|_| model::no_guarding());
        for g in theirs.guarding {
            let (name, id) = (g.name, g.id);
            let pick = gtk::Button::with_label(&name);
            let (u, w, code) = (u.clone(), w.clone(), code.clone());
            pick.connect_clicked(move |_| {
                let (u, w, code, name) = (u.clone(), w.clone(), code.clone(), name.clone());
                glib::spawn_future_local(async move {
                    match service::asked(accept(&code, Some(&id))).await {
                        Ok(_) => {
                            w.close();
                            u.add.accept.set_text("");
                            u.add.said.set_text(&format!(
                                "That is {name}'s new device. Their recovery is under People \
                                 you guard, on Your devices."
                            ));
                            refresh(&u);
                        }
                        Err(e) => u.add.said.set_text(&e),
                    }
                });
            });
            l.append(&pick);
        }
    });
    closes_on_escape(&win);
    win.present();
}

fn begin_setup(ui: &Rc<Ui>) {
    let ui = ui.clone();
    glib::spawn_future_local(async move {
        let begun = match service::asked(iface::SetupBeginArgs::new()).await {
            Ok(v) => v,
            Err(e) => {
                say(&ui, &e, None);
                return;
            }
        };
        let words = begun.words;
        let at: Vec<usize> = begun.ask.iter().map(|&a| a as usize).collect();
        let s = &ui.setup;
        while let Some(c) = s.words.first_child() {
            s.words.remove(&c);
        }
        for (i, w) in words.iter().enumerate() {
            let cell = label(&format!("{}. {w}", i + 1), &["mono"]);
            s.words.attach(&cell, (i / 8) as i32, (i % 8) as i32, 1, 1);
        }
        if let [a, b] = at[..] {
            s.first_asks.set_text(&format!("Word number {}", a + 1));
            s.first
                .update_property(&[Property::Label(&format!("Word number {}", a + 1))]);
            s.second_asks.set_text(&format!("Word number {}", b + 1));
            s.second
                .update_property(&[Property::Label(&format!("Word number {}", b + 1))]);
        }
        s.steps.set_visible_child_name("words");
    });
}

fn finish_setup(ui: &Rc<Ui>) {
    let s = &ui.setup;
    let answers = [s.first.text().to_string(), s.second.text().to_string()];
    let name = s.name.text().to_string();
    let ui = ui.clone();
    glib::spawn_future_local(async move {
        match service::asked(setup_finish(&name, &answers)).await {
            Ok(_) => {
                ui.setup.first.set_text("");
                ui.setup.second.set_text("");
                refresh(&ui);
            }
            Err(e) => ui.setup.said.set_text(&e),
        }
    });
}

/// Asks what to call this device, offering the machine's name, before it
/// is added to the person's others. Their own name is not asked again.
fn name_this_device(ui: &Rc<Ui>) {
    let ui = ui.clone();
    glib::spawn_future_local(async move {
        let status = service::asked(iface::StatusArgs::new()).await.ok();
        if ui.setup.device.text().is_empty() {
            ui.setup
                .device
                .set_text(status.as_ref().map_or("", |s| s.name.as_str()));
        }
        ui.setup.steps.set_visible_child_name("device");
        ui.setup.device.grab_focus();
    });
}

/// Shows a code to type on a device already in use, and waits for it.
fn join_devices(ui: &Rc<Ui>) {
    let device = ui.setup.device.text().trim().to_owned();
    let ui = ui.clone();
    // Not taken up from `status` while it is asked for here.
    ui.setup.following.set(true);
    ui.setup.pair_new.set_sensitive(false);
    glib::spawn_future_local(async move {
        let shown = match service::asked(pair_show(&device)).await {
            Ok(v) => v,
            Err(e) => {
                ui.setup.following.set(false);
                ui.setup.pair_new.set_sensitive(true);
                say(&ui, &e, None);
                return;
            }
        };
        show_code_page(&ui, &shown.code, &shown.addrs);
        follow_pairing(&ui).await;
    });
}

/// The page with a code on show: the code, its addresses, nothing yet
/// said of it.
fn show_code_page(ui: &Rc<Ui>, code: &str, addrs: &[String]) {
    let s = &ui.setup;
    s.code.set_text(code);
    show_pair_addrs(&s.addrs, addrs);
    code_shown(s, true);
    s.joining.set_text("");
    s.pair_said.set_text("");
    s.pair_said.set_visible(false);
    s.pair_new.set_visible(false);
    s.pair_new.set_sensitive(true);
    s.pair_back.set_sensitive(true);
    s.left.replace(None);
    ui.whole.set_visible_child_name("setup");
    s.steps.set_visible_child_name("pairing");
}

/// The code, what to do with it and its addresses, shown; or hidden, once
/// its pairing failed and it can no longer be typed.
fn code_shown(s: &Setup, on: bool) {
    s.pair_how.set_visible(on);
    s.code.set_visible(on);
    s.addrs_more.set_visible(on);
}

/// Follows the code on show until this device joins, the pairing fails,
/// or the person leaves the page (or another code is followed).
async fn follow_pairing(ui: &Rc<Ui>) {
    let s = &ui.setup;
    let me = s.follow.get() + 1;
    s.follow.set(me);
    s.following.set(true);
    let mine = || s.follow.get() == me;
    loop {
        glib::timeout_future_seconds(1).await;
        if !mine() {
            return;
        }
        let Ok(v) = service::asked(iface::PairStatusArgs::new()).await else {
            break;
        };
        if !mine() {
            return;
        }
        match &*v.state {
            "joining" => {
                let line = model::joining_line(v.admin.as_deref(), v.power.as_deref());
                s.joining.set_text(&line);
            }
            "joined" => {
                s.following.set(false);
                // Said again past the page, which goes: joining may be
                // over before it was asked.
                if let Some(line) = model::joined_line(v.power.as_deref()) {
                    say(ui, line, None);
                }
                refresh(ui);
                return;
            }
            "failed" => {
                s.joining
                    .set_text(&model::pair_failed_line(v.error.as_deref()));
                code_shown(s, false);
                s.pair_new.set_visible(true);
                break;
            }
            _ => {}
        }
    }
    if mine() {
        s.following.set(false);
    }
}

/// Back from the code on show, or from a pairing that failed: the service
/// stops the code (`pair-stop`, D315) and clears the failure (D317), so
/// that it does not come back when the window opens again; then the start
/// is shown, or with `new_code` another code. A service that does not
/// know `pair-stop`, or one from before D317, which keeps the failure, is
/// left all the same (this window does not take a failure up as it
/// opens). Once the device is being added it is refused, said, and the
/// page stays.
fn leave_pairing(ui: &Rc<Ui>, new_code: bool) {
    let ui = ui.clone();
    ui.setup.pair_back.set_sensitive(false);
    ui.setup.pair_new.set_sensitive(false);
    glib::spawn_future_local(async move {
        let r = service::refused_typed(iface::PairStopArgs::new()).await;
        let s = &ui.setup;
        s.pair_back.set_sensitive(true);
        s.pair_new.set_sensitive(true);
        let refused = r.as_ref().err().map(|e| (e.status, e.why.as_str()));
        if let Some(why) = model::pair_stop_stays(refused) {
            s.pair_said.set_text(&why);
            s.pair_said.set_visible(true);
            return;
        }
        s.follow.set(s.follow.get() + 1);
        s.following.set(false);
        s.left.replace(Some(s.code.text().to_string()));
        if new_code {
            join_devices(&ui);
            return;
        }
        s.joining.set_text("");
        s.pair_said.set_visible(false);
        s.pair_new.set_visible(false);
        s.steps.set_visible_child_name("start");
    });
}

/// Whether the page shown is a pairing that failed (its "Show a new code"
/// is shown then alone), the window shown or just hidden: the button's
/// own flag, not whether the window shows it.
fn failure_on_show(ui: &Ui) -> bool {
    ui.whole.visible_child_name().as_deref() == Some("setup")
        && ui.setup.steps.visible_child_name().as_deref() == Some("pairing")
        && ui.setup.pair_new.get_visible()
}

fn add_device(ui: &Rc<Ui>) {
    let code = ui.devices.code.text().trim().to_owned();
    if code.is_empty() {
        return;
    }
    ui.devices.said.set_text("Adding");
    let admin = ui.devices.add_admin.is_active();
    let at = ui.devices.add_at.text().to_string();
    let ui = ui.clone();
    glib::spawn_future_local(async move {
        match service::asked(pair_type(&code, &at, admin)).await {
            Ok(v) => {
                ui.devices.code.set_text("");
                ui.devices.add_at.set_text("");
                ui.devices.add_admin.set_active(false);
                let name = &v.name;
                ui.devices.said.set_text(&format!("{name} is added."));
                refresh(&ui);
            }
            Err(e) => ui.devices.said.set_text(&e),
        }
    });
}

fn connect(ui: &Rc<Ui>) {
    let u = ui.clone();
    ui.review.connect_clicked(move |_| open_review(&u));
    let u = ui.clone();
    ui.setup.begin.connect_clicked(move |_| begin_setup(&u));
    connect_recovering(ui);
    steps_ui::connect(ui);
    let u = ui.clone();
    ui.setup.written.connect_clicked(move |_| {
        // Off the screen before they are asked for.
        while let Some(c) = u.setup.words.first_child() {
            u.setup.words.remove(&c);
        }
        u.setup.steps.set_visible_child_name("check");
    });
    let u = ui.clone();
    ui.setup.finish.connect_clicked(move |_| finish_setup(&u));
    let u = ui.clone();
    ui.setup.second.connect_activate(move |_| finish_setup(&u));
    let u = ui.clone();
    ui.setup
        .add_device
        .connect_clicked(move |_| name_this_device(&u));
    let u = ui.clone();
    ui.setup
        .show_code
        .connect_clicked(move |_| join_devices(&u));
    let u = ui.clone();
    ui.setup.device.connect_activate(move |_| join_devices(&u));
    let u = ui.clone();
    ui.setup
        .device_back
        .connect_clicked(move |_| u.setup.steps.set_visible_child_name("start"));
    let u = ui.clone();
    ui.setup
        .pair_back
        .connect_clicked(move |_| leave_pairing(&u, false));
    let u = ui.clone();
    ui.setup
        .pair_new
        .connect_clicked(move |_| leave_pairing(&u, true));

    let u = ui.clone();
    ui.people.connect_row_activated(move |_, r| {
        u.calls.unselect_all();
        show(&u, View::Chat(r.widget_name().to_string()));
    });
    // A group made for a call opens as any group does: its conversation,
    // and its files from there.
    let u = ui.clone();
    ui.calls.connect_row_activated(move |_, r| {
        u.people.unselect_all();
        show(&u, View::Chat(r.widget_name().to_string()));
    });
    let u = ui.clone();
    ui.calling.add.connect_clicked(move |b| call_people(&u, b));
    let u = ui.clone();
    ui.calling
        .row_add
        .connect_clicked(move |b| call_people(&u, b));
    let u = ui.clone();
    ui.calling.people_add.connect_clicked(move |_| {
        u.calling.people_pop.popdown();
        add_to_call(&u);
    });
    let u = ui.clone();
    ui.calling
        .answer_share
        .connect_clicked(move |_| answer_with_reach(&u, true));
    let u = ui.clone();
    ui.calling
        .answer_no_share
        .connect_clicked(move |_| answer_with_reach(&u, false));
    let u = ui.clone();
    ui.places.connect_row_activated(move |_, r| {
        let view = match r.widget_name().as_str() {
            "files" => View::Files,
            "devices" => View::Devices,
            _ => View::Add,
        };
        show(&u, view);
    });
    // The conversation's text size: as kept, Reset, and Ctrl with the
    // wheel over the conversation.
    apply_text_size(ui.state.borrow().text_size);
    let u = ui.clone();
    ui.chat
        .size_reset
        .connect_clicked(move |_| set_text_size(&u, 100));
    let wheel = gtk::EventControllerScroll::new(gtk::EventControllerScrollFlags::VERTICAL);
    wheel.set_propagation_phase(gtk::PropagationPhase::Capture);
    let u = ui.clone();
    wheel.connect_scroll(move |c, _, dy| {
        if !c
            .current_event_state()
            .contains(gdk::ModifierType::CONTROL_MASK)
            || dy == 0.0
        {
            return glib::Propagation::Proceed;
        }
        let now = u.state.borrow().text_size;
        set_text_size(
            &u,
            model::text_size_step(now, if dy < 0.0 { 1 } else { -1 }),
        );
        glib::Propagation::Stop
    });
    ui.chat.scroller.add_controller(wheel);
    // A touchpad's or touchscreen's pinch, from the size at its start, to
    // the nearest stop.
    let pinch = gtk::GestureZoom::new();
    let from = Rc::new(Cell::new(100u32));
    let (u, f) = (ui.clone(), from.clone());
    pinch.connect_begin(move |_, _| f.set(u.state.borrow().text_size));
    let (u, f) = (ui.clone(), from.clone());
    pinch.connect_scale_changed(move |_, scale| {
        let want = f64::from(f.get()) * scale;
        let near = *model::TEXT_SIZES
            .iter()
            .min_by(|a, b| {
                (f64::from(**a) - want)
                    .abs()
                    .total_cmp(&(f64::from(**b) - want).abs())
            })
            .unwrap_or(&100);
        if near != u.state.borrow().text_size {
            set_text_size(&u, near);
        }
    });
    ui.chat.scroller.add_controller(pinch);
    // Light or dark, for the few colours of this window's own.
    let w = ui.window.clone();
    let dark = move |m: &adw::StyleManager| {
        if m.is_dark() {
            w.add_css_class("dark");
        } else {
            w.remove_css_class("dark");
        }
    };
    let manager = adw::StyleManager::default();
    dark(&manager);
    manager.connect_dark_notify(dark);
    // Narrow or not, for what breakpoints cannot set: the header's menu.
    let u = ui.clone();
    ui.one_pane.connect_apply(move |_| narrowed(&u, true));
    let u = ui.clone();
    ui.one_pane.connect_unapply(move |_| narrowed(&u, false));
    // Files' rows say the time only where the column for it shows.
    let u = ui.clone();
    ui.window.connect_current_breakpoint_notify(move |w| {
        let narrow = w
            .current_breakpoint()
            .is_some_and(|b| b == u.files_narrow || b == u.one_pane);
        files_narrowed(&u, narrow);
    });
    // Preferences closed: no longer asked for.
    let u = ui.clone();
    ui.prefs
        .connect_closed(move |_| u.state.borrow_mut().prefs_open = false);
    // While Preferences is open the keyboard is in it, or in a dialog over
    // it: with the button that had it gone, as what it did is drawn, Escape
    // would close nothing.
    let u = ui.clone();
    ui.window.connect_focus_widget_notify(move |_| {
        let u = u.clone();
        glib::idle_add_local_once(move || {
            let in_dialog = gtk::prelude::GtkWindowExt::focus(&u.window)
                .is_some_and(|f| f.ancestor(adw::Dialog::static_type()).is_some());
            if !in_dialog && u.state.borrow().prefs_open {
                u.prefs.child_focus(gtk::DirectionType::TabForward);
            }
        });
    });
    // Its text size slider, live.
    if let Some(scale) = ui.settings.text_size.clone() {
        let u = ui.clone();
        scale.connect_value_changed(move |s| {
            // To the nearest stop.
            let v = s.value() as u32;
            let near = *model::TEXT_SIZES
                .iter()
                .min_by_key(|t| t.abs_diff(v))
                .unwrap_or(&100);
            if u.state.borrow().text_size != near {
                set_text_size(&u, near);
            }
        });
    }
    // Any key brings a call's faded buttons back.
    let keys = gtk::EventControllerKey::new();
    keys.set_propagation_phase(gtk::PropagationPhase::Capture);
    let u = ui.clone();
    keys.connect_key_pressed(move |_, _, _, _| {
        let c = &u.calling;
        c.stirred.set(std::time::Instant::now());
        if c.faded.get() {
            fade_controls(&c.buttons, &c.faded, false);
        }
        glib::Propagation::Proceed
    });
    ui.window.add_controller(keys);
    // The content's header follows the page on show.
    let u = ui.clone();
    ui.stack
        .connect_visible_child_name_notify(move |_| head_for_page(&u));
    head_for_page(ui);
    // Details closed by a click beside it, when over the conversation.
    let u = ui.clone();
    ui.chat.panel.connect_show_sidebar_notify(move |p| {
        if u.chat.about.is_active() != p.shows_sidebar() {
            u.chat.about.set_active(p.shows_sidebar());
        }
    });
    // Esc closes Details.
    let esc = gtk::ShortcutController::new();
    esc.set_scope(gtk::ShortcutScope::Managed);
    let u = ui.clone();
    esc.add_shortcut(gtk::Shortcut::new(
        gtk::ShortcutTrigger::parse_string("Escape"),
        Some(gtk::CallbackAction::new(move |_, _| {
            if u.chat.about.is_active() {
                u.chat.about.set_active(false);
                glib::Propagation::Stop
            } else {
                glib::Propagation::Proceed
            }
        })),
    ));
    ui.chat.panel.add_controller(esc);
    // Send is there only with something to send.
    let u = ui.clone();
    ui.chat.entry.on_changed(move |_| can_send(&u));
    can_send(ui);
    let u = ui.clone();
    ui.invite_first
        .connect_clicked(move |_| show(&u, View::Add));
    let u = ui.clone();
    ui.network_close.connect_clicked(move |_| {
        u.network_bar.set_visible(false);
        let key = u.state.borrow().network.clone();
        if let Some(key) = key {
            let at = network_dismissed_at(&key);
            if let Some(dir) = at.parent() {
                let _ = std::fs::create_dir_all(dir);
            }
            let _ = std::fs::write(at, b"");
        }
    });
    let u = ui.clone();
    ui.search
        .connect_search_changed(move |_| u.people.invalidate_filter());

    let u = ui.clone();
    ui.calling
        .answer
        .connect_clicked(move |_| call_command(&u, "call-answer"));
    let u = ui.clone();
    ui.calling
        .ask_show
        .connect_clicked(move |_| show_their_video(&u, true));
    let u = ui.clone();
    ui.calling.hide.connect_clicked(move |_| {
        u.calling.hid.set(true);
        show_their_video(&u, false)
    });
    if let Some(file) = std::env::var_os("CARDINAL_UI_BUTTONS") {
        report_buttons(ui, std::path::PathBuf::from(file));
    }
    let u = ui.clone();
    ui.calling.camera.connect_toggled(move |b| {
        if let Some(v) = u
            .calling
            .sound
            .borrow()
            .as_ref()
            .and_then(|s| s.video.clone())
        {
            v.camera
                .store(b.is_active(), std::sync::atomic::Ordering::Relaxed);
        }
        // Turned on, it takes the others' video again, Hide video or not.
        if b.is_active() {
            u.calling.hid.set(false);
        }
        refresh(&u);
    });
    let u = ui.clone();
    ui.calling.end.connect_clicked(move |_| {
        u.notices.borrow_mut().decline_here();
        call_command(&u, "call-end")
    });
    // Back in front: what is open there has been seen. Only then, since a
    // popover takes the focus from the window and gives it back, and a
    // refresh would draw again what the popover was opened on.
    let u = ui.clone();
    ui.window.connect_is_active_notify(move |w| {
        let Some(id) = focused(&u).filter(|_| w.is_active()) else {
            return;
        };
        let unread = person(&u, &id).is_some_and(|c| c.unread > 0);
        if unread || u.notices.borrow().tells_of(&id) {
            refresh(&u);
        }
    });
    let u = ui.clone();
    ui.calling.mute.connect_toggled(move |b| {
        if b.is_active() {
            set_call_words(b.upcast_ref(), "microphone-disabled-symbolic", "Unmute");
        } else {
            set_call_words(
                b.upcast_ref(),
                "microphone-sensitivity-high-symbolic",
                "Mute",
            );
        }
        announce(&u, if b.is_active() { "Muted" } else { "Unmuted" });
        if let Some(s) = u.calling.sound.borrow().as_ref() {
            s.set_muted(b.is_active());
        }
    });

    let chat = &ui.chat;
    let u = ui.clone();
    chat.shared.connect_clicked(move |_| {
        if let Some(id) = who(&u) {
            open_shared(&u, &id);
        }
    });
    let u = ui.clone();
    let shared_files = move || {
        let with = *u.calling.with.borrow();
        if let Some(chat) = with {
            u.state.borrow_mut().call_aside = true;
            open_shared(&u, &chat.key());
        }
    };
    let s = shared_files.clone();
    ui.calling.shared.connect_clicked(move |_| s());
    ui.calling
        .row_shared
        .connect_clicked(move |_| shared_files());
    let u = ui.clone();
    ui.call_bar_back.connect_clicked(move |_| {
        u.state.borrow_mut().call_aside = false;
        refresh(&u);
    });
    let u = ui.clone();
    ui.files.talk.connect_clicked(move |_| {
        let with = u.state.borrow().place.chat();
        if let Some(id) = with {
            show(&u, View::Chat(id));
        }
    });
    let u = ui.clone();
    chat.call.connect_clicked(move |_| {
        u.calling.camera_first.set(false);
        start_call(&u);
    });
    let u = ui.clone();
    chat.video_call.connect_clicked(move |_| {
        u.calling.camera_first.set(true);
        start_call(&u);
    });
    let u = ui.clone();
    chat.entry.on_send(move || send(&u));
    let u = ui.clone();
    chat.send.connect_clicked(move |_| send(&u));
    let u = ui.clone();
    chat.doing_stop.connect_clicked(move |_| stop_doing(&u));
    let u = ui.clone();
    chat.attach_pop.connect_show(move |_| look_for_camera(&u));
    let u = ui.clone();
    chat.take_photo.connect_clicked(move |_| {
        u.chat.attach_pop.popdown();
        take_photo(&u);
    });
    let u = ui.clone();
    chat.pick_photo.connect_clicked(move |_| {
        u.chat.attach_pop.popdown();
        pick_file(&u, true);
    });
    let u = ui.clone();
    chat.pick_any.connect_clicked(move |_| {
        u.chat.attach_pop.popdown();
        pick_file(&u, false);
    });
    let u = ui.clone();
    chat.attached_stop
        .connect_clicked(move |_| send_no_files(&u));
    // The narrow header's menu: what the hidden buttons would offer now,
    // each a flat item that does what its button does.
    let items = column(0);
    let more = gtk::Popover::new();
    more.set_child(Some(&items));
    let mut entries: Vec<(gtk::Button, gtk::Widget)> = Vec::new();
    for (words, icon, w) in [
        (
            "Call",
            "call-start-symbolic",
            ui.chat.call.clone().upcast::<gtk::Widget>(),
        ),
        (
            "Video call",
            "camera-video-symbolic",
            ui.chat.video_call.clone().upcast(),
        ),
        (
            "Details",
            "sidebar-show-right-symbolic",
            ui.chat.about.clone().upcast(),
        ),
    ] {
        let item = menu_item(words, icon);
        items.append(&item);
        let (pop, target) = (more.clone(), w.clone());
        item.connect_clicked(move |_| {
            pop.popdown();
            if let Some(t) = target.downcast_ref::<gtk::ToggleButton>() {
                t.set_active(!t.is_active());
            } else if let Some(b) = target.downcast_ref::<gtk::Button>() {
                b.emit_clicked();
            }
        });
        entries.push((item, w));
    }
    more.connect_show(move |_| {
        for (item, w) in &entries {
            // Its own flags: its box is the one hidden at this width.
            item.set_visible(w.property::<bool>("visible") && w.property::<bool>("sensitive"));
            // Its words as the button's own now: "Call everyone" in a group.
            if let Some(t) = w.tooltip_text() {
                if let Some(l) = item
                    .child()
                    .and_then(|c| c.last_child())
                    .and_downcast::<gtk::Label>()
                {
                    l.set_text(&t);
                }
                item.update_property(&[Property::Label(&t)]);
                note_words(item, &t);
            }
        }
    });
    ui.head_more.set_popover(Some(&more));
    let u = ui.clone();
    chat.about.connect_toggled(move |b| {
        u.chat.panel.set_show_sidebar(b.is_active());
        if !b.is_active() {
            u.chat.details_nav.pop_to_tag("details");
        }
    });
    let u = ui.clone();
    chat.add_people.connect_clicked(move |_| add_people(&u));
    let u = ui.clone();
    chat.keep.connect_clicked(move |_| keep_group(&u));
    let u = ui.clone();
    chat.share_here
        .connect_toggled(move |b| share_here(&u, b.is_active()));
    let u = ui.clone();
    chat.introduce_unasked
        .connect_active_notify(move |b| introduce_unasked(&u, b.is_active()));
    let u = ui.clone();
    chat.tell_where
        .connect_toggled(move |b| tell_where(&u, b.is_active()));
    let u = ui.clone();
    ui.network_yes
        .connect_clicked(move |_| answer_network(&u, true));
    let u = ui.clone();
    ui.network_no
        .connect_clicked(move |_| answer_network(&u, false));
    let u = ui.clone();
    ui.settings
        .mine
        .connect_active_notify(move |s| answer_network(&u, s.is_active()));
    let u = ui.clone();
    ui.settings
        .everywhere
        .connect_active_notify(move |s| set_switch(&u, router(s.is_active(), false)));
    let u = ui.clone();
    ui.settings
        .this_device
        .connect_active_notify(move |s| set_switch(&u, router(s.is_active(), true)));
    let u = ui.clone();
    ui.settings.read_markers.connect_active_notify(move |s| {
        set_switch(
            &u,
            iface::ReadMarkersArgs {
                on: Some(s.is_active()),
            },
        )
    });
    let u = ui.clone();
    ui.settings
        .boot
        .connect_active_notify(move |s| set_switch(&u, starts_at_boot(s.is_active())));
    // Bluetooth's two switches make one of three modes (D74).
    let u = ui.clone();
    ui.settings.nearby.connect_active_notify(move |s| {
        let mode = model::bluetooth_mode(s.is_active(), u.settings.closed_too.is_active());
        set_switch(&u, bluetooth_set(mode))
    });
    let u = ui.clone();
    ui.settings.closed_too.connect_active_notify(move |s| {
        let mode = model::bluetooth_mode(true, s.is_active());
        set_switch(&u, bluetooth_set(mode))
    });
    storing_ui::connect(ui);
    // Storage (D85): emptying all history now, and how long it is kept.
    let u = ui.clone();
    ui.settings
        .empty_all
        .connect_clicked(move |_| empty_history(&u, None));
    let u = ui.clone();
    ui.settings.keep.connect_clicked(move |_| {
        let days = u.settings.keep_days.value_as_int().max(0);
        let u = u.clone();
        glib::spawn_future_local(async move {
            let p = &u.settings;
            let said = match service::asked(keep_old(days)).await {
                Ok(_) if days == 0 => "No history is kept.".to_owned(),
                Ok(v) => format!("History is kept for {}.", v.keep),
                Err(e) => e,
            };
            p.storage_said.set_text(&said);
            p.storage_said.set_visible(true);
            let usage = service::asked(iface::SpaceUsageArgs::new()).await.ok();
            draw_storage(&u, usage.as_ref());
        });
    });
    let u = ui.clone();
    chat.leave.connect_clicked(move |_| ask_leave_group(&u));
    let u = ui.clone();
    chat.start_fresh
        .connect_clicked(move |_| ask_start_fresh(&u));
    let u = ui.clone();
    chat.introduce.connect_activated(move |_| introduce(&u));
    let u = ui.clone();
    chat.help_back.connect_clicked(move |_| ask_help_back(&u));
    let u = ui.clone();
    chat.connection_row
        .connect_activated(move |_| u.chat.details_nav.push_by_tag("connection"));
    for b in [&ui.chat.move_suite, &ui.chat.group_move_suite] {
        let u = ui.clone();
        b.connect_clicked(move |_| ask_move(&u));
    }
    let u = ui.clone();
    chat.hero_call
        .connect_clicked(move |_| u.chat.call.emit_clicked());
    let u = ui.clone();
    chat.hero_video
        .connect_clicked(move |_| u.chat.video_call.emit_clicked());
    let u = ui.clone();
    chat.hero_files
        .connect_clicked(move |_| u.chat.shared.emit_clicked());
    for r in [&chat.shared_row, &chat.group_shared_row] {
        let u = ui.clone();
        r.connect_activated(move |_| u.chat.shared.emit_clicked());
    }
    let u = ui.clone();
    chat.name.connect_entry_activated(move |_| rename(&u));
    let u = ui.clone();
    chat.name.connect_apply(move |_| rename(&u));
    let u = ui.clone();
    chat.public
        .connect_entry_activated(move |_| set_public_name(&u));
    let u = ui.clone();
    chat.public.connect_apply(move |_| set_public_name(&u));
    let u = ui.clone();
    chat.names_row
        .connect_activated(move |_| names_of_shown(&u));
    // Tapping someone's picture opens their names (clients.md).
    for at in [&chat.face, &chat.picture] {
        let tap = gtk::GestureClick::new();
        let u = ui.clone();
        tap.connect_released(move |_, _, _, _| names_of_shown(&u));
        at.add_controller(tap);
    }
    let u = ui.clone();
    chat.clear_name.connect_clicked(move |_| clear_name(&u));
    let u = ui.clone();
    chat.set_picture.connect_clicked(move |_| pick_picture(&u));
    own_picture_ui::connect(ui);
    let u = ui.clone();
    chat.use_picture.connect_clicked(move |_| {
        let id = who(&u);
        let theirs = id.as_ref().and_then(|id| person(&u, id)?.picture);
        if let (Some(id), Some(theirs)) = (id, theirs) {
            set_picture(&u, &id, &theirs);
        }
    });
    let u = ui.clone();
    chat.clear_picture.connect_clicked(move |_| {
        if let Some(id) = who(&u) {
            set_picture(&u, &id, "");
        }
    });
    let u = ui.clone();
    ui.devices
        .change_you
        .connect_clicked(move |_| change_me(&u));
    let u = ui.clone();
    ui.devices
        .choose_guardians
        .connect_clicked(move |_| choose_guardians(&u));
    let u = ui.clone();
    ui.devices
        .ask_guardians
        .connect_clicked(move |_| ask_guardians(&u));
    let u = ui.clone();
    chat.direct.connect_toggled(move |b| {
        if b.is_active() {
            regard(&u, "trust");
        }
    });
    let u = ui.clone();
    chat.hosts_only.connect_toggled(move |b| {
        if b.is_active() {
            regard(&u, "hosts-only");
        }
    });
    let u = ui.clone();
    chat.reach_through.connect_active_notify(move |b| {
        regard(
            &u,
            if b.is_active() {
                "introductions"
            } else {
                "no-introductions"
            },
        );
    });
    let u = ui.clone();
    chat.refuse.connect_clicked(move |_| ask_refuse(&u));

    // Follow the newest message until the person scrolls back; at the
    // bottom again, follow it again. What is at the bottom of the view stays
    // there when the view gets shorter or taller (the box written in growing
    // a line, the window resized), and scrolling chooses what is at the
    // bottom. Only the person lets go of the bottom: the view also moves as
    // it is laid out (a picture coming in, a message wrapping), and a
    // place said while it is laid out is not drawn, so where it should be is
    // said again once it is (`stick`).
    let adj = chat.scroller.vadjustment();
    let from_bottom = Rc::new(Cell::new(0.0f64));
    // When the person last scrolled, dragged or pressed a key on it.
    let moved: Rc<Cell<Option<std::time::Instant>>> = Rc::default();
    let dragging = Rc::new(Cell::new(false));
    let wheel = gtk::EventControllerScroll::new(gtk::EventControllerScrollFlags::BOTH_AXES);
    wheel.set_propagation_phase(gtk::PropagationPhase::Capture);
    let m = moved.clone();
    wheel.connect_scroll(move |_, _, _| {
        m.set(Some(std::time::Instant::now()));
        glib::Propagation::Proceed
    });
    chat.scroller.add_controller(wheel);
    let drag = gtk::GestureDrag::new();
    drag.set_propagation_phase(gtk::PropagationPhase::Capture);
    let (m, d) = (moved.clone(), dragging.clone());
    drag.connect_drag_begin(move |_, _, _| {
        d.set(true);
        m.set(Some(std::time::Instant::now()));
    });
    let (m, d) = (moved.clone(), dragging.clone());
    drag.connect_drag_end(move |_, _, _| {
        d.set(false);
        m.set(Some(std::time::Instant::now()));
    });
    chat.scroller.add_controller(drag);
    let keys = gtk::EventControllerKey::new();
    keys.set_propagation_phase(gtk::PropagationPhase::Capture);
    let m = moved.clone();
    keys.connect_key_pressed(move |_, _, _, _| {
        m.set(Some(std::time::Instant::now()));
        glib::Propagation::Proceed
    });
    chat.scroller.add_controller(keys);
    // For tests that drive the window: where the view is, as it changes.
    let report = std::env::var_os("CARDINAL_UI_REPORT").is_some();
    let u = ui.clone();
    let tell = move |a: &gtk::Adjustment| {
        if report {
            let below = a.upper() - a.page_size() - a.value();
            let box_height = u.chat.entry.widget.height();
            eprintln!(
                "view below={below:.0} page={:.0} box={box_height} pinned={} above={:.0}",
                a.page_size(),
                u.chat.pinned.get(),
                a.value()
            );
        }
    };
    let t = tell.clone();
    adj.connect_value_changed(move |a| t(a));
    let u = ui.clone();
    let fb = from_bottom.clone();
    adj.connect_value_changed(move |a| {
        let below = a.upper() - a.page_size() - a.value();
        fb.set(below.max(0.0));
        let by_person = dragging.get()
            || moved
                .get()
                .is_some_and(|t| t.elapsed() < std::time::Duration::from_millis(1500));
        if below <= 24.0 {
            u.chat.pinned.set(true);
        } else if by_person {
            u.chat.pinned.set(false);
        }
    });
    // Where the view is to be, said now and again once it is laid out.
    let queued = Rc::new(Cell::new(false));
    let u = ui.clone();
    let stick = move |below: f64| {
        let a = u.chat.scroller.vadjustment();
        a.set_value(a.upper() - a.page_size() - below);
        if queued.replace(true) {
            return;
        }
        let (u, queued) = (u.clone(), queued.clone());
        glib::idle_add_local_once(move || {
            queued.set(false);
            let a = u.chat.scroller.vadjustment();
            let below = if u.chat.pinned.get() { 0.0 } else { below };
            a.set_value(a.upper() - a.page_size() - below);
            if let Some(c) = u.chat.scroller.child() {
                c.queue_allocate();
            }
        });
    };
    let u = ui.clone();
    let s = stick.clone();
    let t = tell.clone();
    adj.connect_upper_notify(move |a| {
        t(a);
        if u.chat.pinned.get() {
            s(0.0);
        }
    });
    // Scrolled to the top: the page of messages before these.
    let u = ui.clone();
    chat.scroller.connect_edge_reached(move |_, edge| {
        // Following the newest, the view is at the top only while it is
        // being laid out, not because the person went there.
        if edge == gtk::PositionType::Top && !u.chat.pinned.get() && u.chat.undrawn.get() == 0 {
            ask_older(&u);
        }
    });
    let u = ui.clone();
    adj.connect_page_size_notify(move |a| {
        let below = if u.chat.pinned.get() {
            0.0
        } else {
            from_bottom.get()
        };
        stick(below);
        tell(a);
    });

    let u = ui.clone();
    ui.files.list.connect_row_activated(move |_, r| {
        let name = r.widget_name().to_string();
        let (path, folder) = {
            let s = u.state.borrow();
            let folder = s
                .listed
                .iter()
                .find(|e| e.name == name)
                .is_none_or(|e| e.folder);
            (model::joined(&s.path, &name), folder)
        };
        if !folder {
            return open_file(&u, &path, &name);
        }
        u.state.borrow_mut().path = path;
        leave_look(&u);
        u.files.search.set_text("");
        refresh(&u);
    });
    for (b, by) in [
        (&ui.files.by_name, model::Sort::Name),
        (&ui.files.by_time, model::Sort::Modified),
        (&ui.files.by_size, model::Sort::Size),
    ] {
        let u = ui.clone();
        b.connect_clicked(move |_| {
            u.state.borrow_mut().sort = by;
            draw_files(&u);
        });
    }
    let u = ui.clone();
    ui.files
        .search
        .connect_search_changed(move |_| draw_files(&u));
    let u = ui.clone();
    ui.files.add.connect_clicked(move |_| add_files(&u));
    drop_here(ui, &ui.files.page);
    let u = ui.clone();
    ui.files.new_folder.connect_clicked(move |_| new_folder(&u));
    let u = ui.clone();
    ui.files
        .deleted
        .connect_clicked(move |_| deleted_dialog(&u));
    let u = ui.clone();
    ui.files.open.connect_clicked(move |_| {
        let u = u.clone();
        glib::spawn_future_local(async move {
            let Some(mounted) = mounted().await else {
                return;
            };
            let path = u.state.borrow().path.clone();
            let folder = gio::File::for_path(std::path::Path::new(&mounted).join(path));
            let none = None::<&gio::AppLaunchContext>;
            if let Err(e) = gio::AppInfo::launch_default_for_uri(&folder.uri(), none) {
                say(&u, &e.to_string(), None);
            }
        });
    });

    let u = ui.clone();
    ui.devices.add.connect_clicked(move |_| add_device(&u));
    let u = ui.clone();
    ui.devices.code.connect_activate(move |_| add_device(&u));
    let u = ui.clone();
    ui.devices.add_at.connect_activate(move |_| add_device(&u));

    let u = ui.clone();
    ui.add.make.connect_clicked(move |_| make_invitation(&u));
    let u = ui.clone();
    ui.add
        .meant_for
        .connect_activate(move |_| make_invitation(&u));
    let u = ui.clone();
    ui.add.copy.connect_clicked(move |b| {
        if let Some(code) = u.state.borrow().invitation.as_deref() {
            u.window.clipboard().set_text(code);
            b.set_label("Copied");
        }
    });
    let u = ui.clone();
    ui.add.show_qr.connect_clicked(move |b| {
        let shown = !u.add.qr.is_visible();
        u.add.qr.set_visible(shown);
        b.set_label(if shown {
            "Hide QR code"
        } else {
            "Show QR code"
        });
        if shown {
            scroll_to(&u.add.page, &u.add.qr);
        }
    });
    let u = ui.clone();
    ui.add.show_code.connect_clicked(move |b| {
        let shown = !u.add.code.is_visible();
        u.add.code.set_visible(shown);
        b.set_label(if shown { "Hide code" } else { "Show code" });
    });
    let u = ui.clone();
    ui.add.connect.connect_clicked(move |_| use_invitation(&u));
    let u = ui.clone();
    ui.add.stop.connect_clicked(move |_| stop_waiting(&u));
    let u = ui.clone();
    ui.add.accept.connect_activate(move |_| use_invitation(&u));
}

/// A row's name for the search box.
trait ForFilter {
    fn accessible_name_for_filter(&self) -> Option<String>;
}

impl ForFilter for gtk::ListBoxRow {
    fn accessible_name_for_filter(&self) -> Option<String> {
        let line = self.child()?.downcast::<gtk::Box>().ok()?;
        let words = line
            .first_child()?
            .next_sibling()?
            .downcast::<gtk::Box>()
            .ok()?;
        let name = words.first_child()?.downcast::<gtk::Label>().ok()?;
        Some(name.text().to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::{lifted_above, square_of, with_formats};
    use gtk::prelude::*;

    /// A face from a picture of any shape is its middle square, so that it
    /// is round and centred where it is put: twice the size across, for a
    /// screen of two pixels to a point, or the picture's own if smaller.
    #[test]
    fn a_face_is_the_middle_square_of_its_picture() {
        let dir = std::env::temp_dir().join(format!("cardinal-face-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        for (w, h, size, side) in [(640, 480, 112, 224), (300, 900, 40, 80), (50, 30, 112, 30)] {
            let p = gtk::gdk_pixbuf::Pixbuf::new(gtk::gdk_pixbuf::Colorspace::Rgb, false, 8, w, h)
                .unwrap();
            p.fill(0x3366ccff);
            let file = dir.join(format!("{w}x{h}.png"));
            p.savev(&file, "png", &[]).unwrap();
            let t = square_of(&file, size).unwrap();
            assert_eq!((t.width(), t.height()), (side, side), "{w}x{h} at {size}");
        }
        assert!(square_of(&dir.join("none.png"), 40).is_none());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// An answer takes voice alone, whatever the ring offered: video is
    /// taken later, on Show video, by a new answer.
    #[test]
    fn answering_takes_voice_alone() {
        let answer = with_formats(crate::named!({"cmd": "call-answer"}), false);
        assert_eq!(
            answer["format_names"],
            crate::named!([crate::call::VOICE_FORMAT])
        );
        // What is named already, and a group's, are left as they are.
        let named = crate::named!({"cmd": "call-answer", "format_names": ["x"]});
        assert_eq!(with_formats(named.clone(), true), named);
        let group = crate::named!({"cmd": "call-start", "group": "ab"});
        assert_eq!(with_formats(group.clone(), true), group);
        let other = crate::named!({"cmd": "call-end"});
        assert_eq!(with_formats(other.clone(), true), other);
    }

    /// A face's name, or the self-view, that the compact row would cover
    /// goes just above it; one beside it, or above it already, stays.
    #[test]
    fn what_the_compact_row_would_cover_sits_above_it() {
        let row = (300, 620, 400, 40);
        // A name at the bottom left of a face over the row's left end.
        assert_eq!(lifted_above(row, (308, 630, 60, 20)), Some(594));
        // Beside it.
        assert_eq!(lifted_above(row, (20, 630, 60, 20)), None);
        assert_eq!(lifted_above(row, (700, 630, 60, 20)), None);
        // Well above it.
        assert_eq!(lifted_above(row, (308, 400, 60, 20)), None);
        // Just above, but too close: a gap is kept.
        assert_eq!(lifted_above(row, (308, 597, 60, 20)), Some(594));
    }
}
