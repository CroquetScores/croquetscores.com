//! Links to set a new password: what asking to set a password sends. Asking for a way back in will
//! send them too, and setting a new password will judge them here, as confirming's are judged in
//! confirmation_links.rs.

/// How long a link to set a new password works, in hours. An hour, where confirming's work for a
/// day, because whoever holds one can take the account, which whoever holds a link to confirm an
/// address cannot.
pub const SET_NEW_PASSWORD_LINK_HOURS: i64 = 1;
