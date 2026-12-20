//! Remote guests: a VDO.Ninja room made on demand. The links are built by
//! [`openstentor_computer::guest`]; this module draws the random room name and opens the browser.

use openstentor_computer::guest::{Invite, ROOM_LENGTH};
use openstentor_i18n::tr;

/// Makes a room with a name drawn from the operating system's random source.
pub fn new_invite() -> Result<Invite, String> {
    let mut random = [0u8; ROOM_LENGTH];
    getrandom::fill(&mut random)
        .map_err(|_| tr!("The system could not give random numbers for the room name."))?;
    Ok(Invite::new(&random))
}

/// Opens the host's link with the default browser.
pub fn open_host(invite: &Invite) -> Result<(), String> {
    crate::platform::open(invite.host_link.as_ref())
        .map_err(|e| tr!("The browser could not be opened: {error}", error = e))
}

/// What the command line prints: the guest's link first, so that it is the easy one to copy.
pub fn describe(invite: &Invite) -> String {
    format!(
        "{}\n{}\n{}\n{}\n",
        tr!("Link for your guest (anyone who has it can join the room):"),
        invite.guest_link,
        tr!("Your link:"),
        invite.host_link
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use openstentor_computer::guest::is_room_name;

    #[test]
    fn two_invites_are_two_rooms_of_the_right_shape() {
        let (a, b) = (new_invite().expect("random"), new_invite().expect("random"));
        assert!(is_room_name(&a.room) && is_room_name(&b.room));
        assert_ne!(a.room, b.room);
    }

    #[test]
    fn the_text_gives_the_guest_link_before_the_host_link() {
        let invite = Invite::for_room("abc");
        let text = describe(&invite);
        let guest = text.find(&invite.guest_link).expect("guest link");
        let host = text.find(&invite.host_link).expect("host link");
        assert!(guest < host);
    }
}
