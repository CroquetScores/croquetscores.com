//! What an anonymised player is called and found at, from the uuid in their own id alone, so that
//! they read back the same every time. Said once, for the tournament that anonymises a player and
//! for the rewriting of the events that held their name, so that the two cannot drift apart. No two
//! players have the same id, so no two anonymised players have the same name or slug, which a
//! tournament and a team ask of their players.

/// The name an anonymised player is called, and known by in the world rankings, where `uuid` is
/// the part of their id after its kind.
#[must_use]
pub fn anonymised_name_of(uuid: &str) -> String {
    format!("Anonymised Player {uuid}")
}

/// The slug an anonymised player is found at, where `uuid` is the part of their id after its kind.
#[must_use]
pub fn anonymised_slug_of(uuid: &str) -> String {
    format!("anonymised-player-{uuid}")
}
