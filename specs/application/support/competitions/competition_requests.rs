//! What requests about one of a tournament's competitions share, over the world of the
//! application's features about accounts and tournaments: the player a request names, as their id
//! in the competition is written; the player as the competition keeps them; and what the
//! competition recorded before a request, so that whether it recorded anything more can be told.
//! Who the competition has is read as entering a player reads it, in
//! `support/competitions/entering_players.rs`. Included by the steps of each feature that asks
//! something of a competition's player.
use croquetscores_domain::tournaments::competition::{CompetitionPlayer, CompetitionPlayerId};
use cucumber::then;

use crate::accounts::Accounts;

impl Accounts {
    /// Whether anything is kept of the tournament the scenario looks at.
    ///
    /// # Panics
    ///
    /// Where the scenario looks at no tournament, or the application's tournaments are not stood up
    /// or cannot be read.
    pub(crate) async fn tournament_is_kept(&self) -> bool {
        let looked_at = self.tournament_looked_at();
        self.tournaments_keeping()
            .tournament(&looked_at)
            .await
            .is_some()
    }

    /// The id the tournament player `name` has in the competition `competition`, as it is written;
    /// where the tournament asked about is not kept, it is refused before the player is looked
    /// for, so any id will do.
    ///
    /// # Panics
    ///
    /// Where the scenario looks at no tournament, or the application's tournaments are not stood up
    /// or cannot be read; or where the tournament is kept and has no player called `name`, no
    /// competition called `competition`, or `name` is not in it. Where `competition_player_called`
    /// does, as it says.
    pub(crate) async fn competition_player_written(&self, competition: &str, name: &str) -> String {
        if !self.tournament_is_kept().await {
            return CompetitionPlayerId::mint().to_string();
        }
        self.competition_player_called(competition, name)
            .await
            .to_string()
    }

    // Read back from where the competition is kept, so that what is asked of the player is what
    // a request left there, and not what it was sent.
    /// The tournament player `name` as the competition `competition` keeps them.
    ///
    /// # Panics
    ///
    /// Where the scenario looks at no tournament, the application's tournaments are not stood up or
    /// cannot be read, the tournament has no player called `name` or no competition called
    /// `competition`, or `name` is not in it. Where `competition_as_kept` does, as it says.
    pub(crate) async fn competitor_as_kept(
        &self,
        competition: &str,
        name: &str,
    ) -> CompetitionPlayer {
        let player = self.tournament_player_called(name).await;
        self.competition_as_kept(competition)
            .await
            .players()
            .into_iter()
            .find(|each| each.tournament_player() == &player)
            .cloned()
            .unwrap_or_else(|| panic!("{name} is not in {competition}."))
    }

    // Counted before a request about the competition `competition`, so that what the request
    // leaves recorded can be told from what was there; where the tournament asked about is not
    // kept, there is nothing to count, and nothing is asked of what was recorded.
    /// Counts the events the competition `competition` has recorded.
    ///
    /// # Panics
    ///
    /// Where the scenario looks at no tournament, or the application's tournaments are not stood up
    /// or cannot be read; or where the tournament is kept and has no competition called
    /// `competition`.
    pub(crate) async fn count_what_the_competition_recorded(&mut self, competition: &str) {
        if !self.tournament_is_kept().await {
            return;
        }
        let id = self
            .competition_called(competition)
            .await
            .reference
            .id()
            .clone();
        self.tournaments.competition_events_before = self
            .tournaments_keeping()
            .stream_events(id.value())
            .await
            .len();
    }
}

/// Checks the competition `competition` has recorded nothing since it was last counted.
///
/// # Panics
///
/// Where it has recorded more, the scenario looks at no tournament, the application's
/// tournaments are not stood up or cannot be read, or the tournament has no competition called
/// `competition`.
#[then(expr = "nothing more is recorded of the competition {string}")]
async fn nothing_more_recorded(world: &mut Accounts, competition: String) {
    let id = world
        .competition_called(&competition)
        .await
        .reference
        .id()
        .clone();
    let events = world.tournaments_keeping().stream_events(id.value()).await;
    assert_eq!(events.len(), world.tournaments.competition_events_before);
}
