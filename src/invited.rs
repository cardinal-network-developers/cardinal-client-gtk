//! Becoming contacts from a shared space (D324), as the window shows it:
//! Add as a contact beside a member who is not one, the person's own
//! invitations waiting with Withdraw, the notice of one written for them
//! (`watch` event 8), once for each inviter, and the Invitations list,
//! declined ones included, each with Accept.
//!
//! Decides nothing: what to draw from what the service gave.

use std::collections::HashSet;

use cardinal_interface as iface;

/// Beside a member of a shared space who is not a contact.
pub const ADD_AS_CONTACT: &str = "Add as a contact";
/// Beside one invited, and beside each of the person's own in the list.
pub const WITHDRAW: &str = "Withdraw";
/// Under a member the person invited, until they answer.
pub const INVITED_MARK: &str = "Invited to be your contact";

/// Said once an invitation is written for a member.
pub fn invited_line(name: &str) -> String {
    format!(
        "You invited {name} to be a contact. They are told once, and can say yes when they like."
    )
}

/// Said once one is withdrawn.
pub fn withdrawn_line(name: &str) -> String {
    format!("Your invitation for {name} is withdrawn.")
}

/// Said once one is accepted: who is now a contact, by the name they are
/// shown by, and whose that name is, as any invitation used says (D141).
pub fn accepted_line(r: &iface::SpaceInvitationAcceptReply) -> String {
    let mut out = vec![format!("{} is now your contact.", r.name.trim())];
    out.extend(crate::model::named_after(
        &r.name,
        r.own.unwrap_or(true),
        r.suggested.as_deref(),
        r.same_name.as_deref(),
    ));
    out.join(" ")
}

/// The notice's answers.
pub const ACCEPT: &str = "Accept";
pub const NO_THANKS: &str = "No thanks";
/// Said after No thanks: the inviter is told nothing, and it stays listed.
pub const DECLINED_SAID: &str =
    "You said no. They are not told. It stays in Invitations, in the menu, if you change your mind.";

/// The list, from the menu.
pub const TITLE: &str = "Invitations";
pub const FOR_YOU: &str = "For you";
pub const YOURS: &str = "Yours";
pub const NONE: &str =
    "Nobody in the spaces you share has invited you to be a contact, and you have invited nobody.";
pub const SAYS: &str =
    "Invitations to be a contact from people you share a group or a space with. \
    Saying no tells them nothing; you can still accept one later.";

/// What the notice says (round 1220c): the inviter by the name they give
/// themselves, in quotation marks as such a name is (D141), never a
/// petname, and where it came from.
pub fn notice_line(name: &str, space: &str) -> String {
    let space = space.trim();
    let from = if space.is_empty() {
        String::new()
    } else {
        format!(", from {space}")
    };
    format!(
        "“{}” would like to be a contact (as they call themselves){from}.",
        name.trim()
    )
}

/// The other spaces the person shares with the inviter, said beside it.
pub fn shared_line(shared: &[String]) -> Option<String> {
    let shared: Vec<String> = shared
        .iter()
        .map(|s| s.trim().to_owned())
        .filter(|s| !s.is_empty())
        .collect();
    (!shared.is_empty())
        .then(|| format!("You are also both in {}.", crate::model::and_list(&shared)))
}

/// In the list, under one the person said no to.
pub const DECLINED_MARK: &str = "You said no to it. You can still accept it.";

/// In the list, of one for the person: the inviter's own name, where it
/// came from, the other spaces shared, and whether they said no.
pub fn for_you_lines(i: &iface::SpaceInvitation) -> Vec<String> {
    let mut out = Vec::new();
    let space = i.space_name.trim();
    if !space.is_empty() {
        out.push(format!("From {space}"));
    }
    out.extend(shared_line(i.shared.as_deref().unwrap_or_default()));
    if i.declined == Some(true) {
        out.push(DECLINED_MARK.to_owned());
    }
    out
}

/// In the list, of one of the person's own.
pub fn yours_line(i: &iface::SpaceInvitation) -> String {
    let space = i.space_name.trim();
    if space.is_empty() {
        "Waiting for them to accept.".to_owned()
    } else {
        format!("In {space}. Waiting for them to accept.")
    }
}

/// The list's two parts: those for the person, then their own, each in
/// the service's order.
pub fn split(
    listed: &[iface::SpaceInvitation],
) -> (Vec<&iface::SpaceInvitation>, Vec<&iface::SpaceInvitation>) {
    listed.iter().partition(|i| !i.mine)
}

/// The person's own invitation for a member of a space, waiting: the
/// member by the start of their identity, as `group-members` gives it.
pub fn mine_for<'a>(
    listed: &'a [iface::SpaceInvitation],
    space: &[u8; 32],
    member: &[u8; 8],
) -> Option<&'a iface::SpaceInvitation> {
    listed
        .iter()
        .find(|i| i.mine && &i.space == space && i.identity.starts_with(member))
}

/// What `watch` event 8 told: who invited the person, by the start of
/// their identity and the name they give themselves, and where.
#[derive(Clone, Debug, PartialEq)]
pub struct Told {
    pub identity: [u8; 8],
    pub name: String,
    pub space_name: String,
    pub id: [u8; 16],
}

/// A notice drawn: what it says and the invitation its answers name, the
/// newest listed from that inviter.
#[derive(Clone, Debug, PartialEq)]
pub struct Notice {
    pub identity: [u8; 8],
    pub id: [u8; 16],
    pub says: Vec<String>,
}

/// The notices this window shows: one for each inviter, however many
/// times it is told of them while it is open (D324: a newer invitation
/// from the same inviter tells nothing), until the person answers it.
#[derive(Default, Debug)]
pub struct Notices {
    told: HashSet<[u8; 8]>,
    waiting: Vec<Told>,
}

impl Notices {
    /// `watch` event 8: a notice of it, unless this inviter was noticed
    /// already. Whether one is shown.
    pub fn invited(&mut self, t: Told) -> bool {
        if !self.told.insert(t.identity) {
            return false;
        }
        self.waiting.push(t);
        true
    }

    /// Answered, here: the inviter's notice goes.
    pub fn answered(&mut self, identity: &[u8; 8]) {
        self.waiting.retain(|t| &t.identity != identity);
    }

    /// The notices that stand, against what `space-invitations` lists:
    /// each with the newest invitation from its inviter for the person,
    /// whichever that is now. One the person said no to, on any device,
    /// goes; one with nothing listed to answer (not found yet, withdrawn,
    /// or taken up on another device) is not shown, and is again if the
    /// inviter writes another: it is still the one notice.
    pub fn standing(&mut self, listed: &[iface::SpaceInvitation]) -> Vec<Notice> {
        let from = |who: &[u8; 8]| {
            listed
                .iter()
                .filter(|i| !i.mine && i.identity.starts_with(who))
                .max_by_key(|i| i.told.unwrap_or(0))
        };
        self.waiting
            .retain(|t| from(&t.identity).is_none_or(|i| i.declined != Some(true)));
        let mut out = Vec::new();
        for t in &self.waiting {
            let Some(i) = from(&t.identity) else {
                continue;
            };
            let space = if i.space_name.trim().is_empty() {
                &t.space_name
            } else {
                &i.space_name
            };
            let mut says = vec![notice_line(&t.name, space)];
            says.extend(shared_line(i.shared.as_deref().unwrap_or_default()));
            out.push(Notice {
                identity: t.identity,
                id: i.id,
                says,
            });
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn listed(from: u8, mine: bool, space: &str) -> iface::SpaceInvitation {
        iface::new!(iface::SpaceInvitation {
            id: [from; 16],
            space: [9; 32],
            space_name: space.into(),
            identity: [from; 32],
            name: if mine { "Cy".into() } else { "Bo".into() },
            mine
        })
    }

    fn told(from: u8) -> Told {
        Told {
            identity: [from; 8],
            name: "Bo".into(),
            space_name: "Club".into(),
            id: [from; 16],
        }
    }

    /// D324: one notice per inviter, in the service's facts: their own
    /// name, marked as theirs, where from, and what else is shared; a
    /// second telling of the same inviter shows nothing more.
    #[test]
    fn one_notice_for_each_inviter() {
        let mut n = Notices::default();
        assert!(n.invited(told(2)));
        assert!(!n.invited(told(2)), "a newer one from Bo tells nothing");
        let mut bo = listed(2, false, "Club");
        bo.shared = Some(vec!["Choir".into(), "Porch".into()]);
        let shown = n.standing(&[bo.clone(), listed(3, true, "Club")]);
        assert_eq!(
            shown,
            [Notice {
                identity: [2; 8],
                id: [2; 16],
                says: vec![
                    "“Bo” would like to be a contact (as they call themselves), from Club.".into(),
                    "You are also both in Choir and Porch.".into()
                ]
            }]
        );
        // A newer invitation from Bo takes the older's place: the notice
        // answers it, and is still one.
        let mut newer = bo.clone();
        newer.id = [7; 16];
        assert_eq!(n.standing(&[newer.clone()])[0].id, [7; 16]);
        // Answered here, it goes; told again of Bo, nothing.
        n.answered(&[2; 8]);
        assert!(n.standing(&[newer.clone()]).is_empty());
        assert!(!n.invited(told(2)));
        assert!(n.standing(&[newer]).is_empty());
    }

    /// A notice shows while there is an invitation of its inviter's to
    /// answer, and goes for good once the person said no, on any device.
    #[test]
    fn a_notice_stands_while_its_invitation_is_listed() {
        let mut n = Notices::default();
        n.invited(told(2));
        n.invited(told(4));
        assert!(
            n.standing(&[]).is_empty(),
            "not listed yet: nothing to answer"
        );
        let mut cy = listed(4, false, "Choir");
        assert_eq!(n.standing(&[listed(2, false, "Club"), cy.clone()]).len(), 2);
        assert_eq!(
            n.standing(&[cy.clone()]).len(),
            1,
            "Bo's withdrawn: not shown"
        );
        cy.declined = Some(true);
        let left = n.standing(&[cy.clone(), listed(2, false, "Club")]);
        assert_eq!(left.len(), 1, "Bo's again, the one notice; Cy's declined");
        assert_eq!(left[0].identity, [2; 8]);
        cy.declined = None;
        assert_eq!(n.standing(&[cy]).len(), 0, "declined is for good");
    }

    /// The list: for the person, the inviter's own name with where from,
    /// what else is shared, and whether they said no; their own, waiting.
    #[test]
    fn the_list_says_where_each_came_from() {
        let mut bo = listed(2, false, "Club");
        bo.declined = Some(true);
        bo.shared = Some(vec!["Choir".into()]);
        assert_eq!(
            for_you_lines(&bo),
            [
                "From Club",
                "You are also both in Choir.",
                "You said no to it. You can still accept it."
            ]
        );
        let cy = listed(3, true, "Club");
        assert_eq!(yours_line(&cy), "In Club. Waiting for them to accept.");
        let all = [bo.clone(), cy.clone()];
        let (for_you, yours) = split(&all);
        assert_eq!((for_you, yours), (vec![&bo], vec![&cy]));
        assert_eq!(mine_for(&all, &[9; 32], &[3; 8]), Some(&cy));
        assert_eq!(
            mine_for(&all, &[9; 32], &[2; 8]),
            None,
            "not one of the person's"
        );
        assert_eq!(mine_for(&all, &[8; 32], &[3; 8]), None, "another space");
        assert_eq!(shared_line(&[]), None);
        let r = iface::SpaceInvitationAcceptReply {
            own: Some(false),
            suggested: Some("Bo".into()),
            ..iface::new!(iface::SpaceInvitationAcceptReply { name: "Bo".into() })
        };
        assert_eq!(
            accepted_line(&r),
            "Bo is now your contact. They call themselves “Bo”."
        );
        assert_eq!(
            notice_line(" Bo ", ""),
            "“Bo” would like to be a contact (as they call themselves)."
        );
    }
}
