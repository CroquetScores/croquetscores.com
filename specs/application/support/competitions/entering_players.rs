//! The steps of entering a tournament's player in one of its competitions, over the world of the
//! application's features about accounts and tournaments: enterings sent through the mediator the
//! application's tournaments are stood up in, of the player the scenario names, or of a bye, in the
//! competition it names, in the tournament it asks about; and who the competition has, and in what
//! order, read back from where the competition is kept. The competition a request asks about is
//! found as correcting one finds it, in `support/competitions/updating_competitions.rs`, and a
//! player written as the scenario says as changing a world ranking name writes one, in
//! `support/tournaments/its_players/changing_world_ranking_names.rs`. Included by the steps of each
//! feature that enters a player in a competition, or asks who a competition has.
use croquetscores_application::operations::competitions::enter_player::EnterPlayer;
use croquetscores_domain::tournaments::competition::{Competition, CompetitionPlayerId};
use croquetscores_domain::tournaments::tournament_player::TournamentPlayerId;
use cucumber::{given, then, when};

use crate::accounts::Accounts;
use crate::adding_competitions::round_index;

/// The place a word names, the first being 1, as a competition's order counts its places.
///
/// # Panics
///
/// Where `word` is not first to fifth, as `round_index` says.
pub(crate) fn place_counted(word: &str) -> i64 {
    i64::try_from(round_index(word)).expect("a place of five at most") + 1
}

impl Accounts {
    /// The tournament player `name`, as their id is written, unless the scenario wrote another; a
    /// bye is the tournament player whose every digit is 0.
    ///
    /// # Panics
    ///
    /// Where the scenario wrote no player and looks at no tournament, the tournament it looks at
    /// has no player called `name`, or the application's tournaments are not stood up. Otherwise
    /// never in practice: only where `TournamentPlayerId::bye` does, and it says why it does not.
    pub(crate) async fn player_asked_about(&mut self, name: Option<&str>) -> String {
        if let Some(written) = self.tournaments.player_written_as.take() {
            return written;
        }
        let Some(name) = name else {
            return TournamentPlayerId::bye().to_string();
        };
        let looked_at = self.tournament_looked_at();
        let Some(tournament) = self.tournaments_keeping().tournament(&looked_at).await else {
            // Refused before the player is looked for, so any player's id will do.
            return TournamentPlayerId::mint().to_string();
        };
        tournament
            .players()
            .into_iter()
            .find(|player| player.name().as_str() == name)
            .unwrap_or_else(|| panic!("The tournament has no player called {name}."))
            .id()
            .to_string()
    }

    /// Sends an entering of `player`, or of a bye where it is `None`, in `competition`, as
    /// `account`, at the scenario's moment, in the place `place` where it says one, and keeps what
    /// it was answered with.
    ///
    /// # Panics
    ///
    /// Where the scenario looks at no tournament, the tournament it looks at has no competition
    /// called `competition` or no player called `player`, the application's tournaments are not
    /// stood up, reading the tournament's events fails, or the mediator panics on the entering.
    /// Where `player_asked_about` does, as it says.
    async fn enter_in(
        &mut self,
        account: &str,
        player: Option<&str>,
        competition: &str,
        place: Option<i64>,
    ) {
        let tournament = self.tournament_asked_about().await;
        let (competition, _, _) = self.competition_to_update(competition).await;
        let player = self.player_asked_about(player).await;
        let command = EnterPlayer::new(account, &tournament, &competition, &player, self.moment())
            .in_place(place);
        let outcome = self.mediator().send(command).await;
        self.tournaments.competition_player_entered = self.answered_or_refused(outcome);
    }

    /// The competition `name` of the tournament looked at, as it is kept.
    ///
    /// # Panics
    ///
    /// Where the scenario looks at no tournament, nothing is kept of it, it has no competition
    /// called `name`, or what is kept of the competition is not a competition. Otherwise never in
    /// practice: only where `Competition::from_stream` does, and it says why it does not.
    pub(crate) async fn competition_as_kept(&self, name: &str) -> Competition {
        let id = self.competition_called(name).await.reference.id().clone();
        let events = self.tournaments_keeping().stream_events(id.value()).await;
        Competition::from_stream(id, &events).expect("a competition")
    }

    /// The tournament player called `name`.
    ///
    /// # Panics
    ///
    /// Where the scenario looks at no tournament, nothing is kept of it, or it has no player called
    /// `name`.
    pub(crate) async fn tournament_player_called(&self, name: &str) -> TournamentPlayerId {
        self.the_tournament()
            .await
            .players()
            .into_iter()
            .find(|player| player.name().as_str() == name)
            .unwrap_or_else(|| panic!("The tournament has no player called {name}."))
            .id()
            .clone()
    }

    /// The id `name` has in the competition `competition`.
    ///
    /// # Panics
    ///
    /// Where the scenario looks at no tournament, nothing is kept of it, it has no player called
    /// `name` or no competition called `competition`, or `name` is not in `competition`. Where
    /// `competition_as_kept` does, as it says.
    pub(crate) async fn competition_player_called(
        &self,
        competition: &str,
        name: &str,
    ) -> CompetitionPlayerId {
        let player = self.tournament_player_called(name).await;
        self.competition_as_kept(competition)
            .await
            .players()
            .into_iter()
            .find(|each| each.tournament_player() == &player)
            .unwrap_or_else(|| panic!("{name} is not in {competition}."))
            .id()
            .clone()
    }

    /// Who is in place `ordinal` of the competition `competition`, counting byes: a player by
    /// their name, or "a bye".
    ///
    /// # Panics
    ///
    /// Where `ordinal` is not first to fifth, `competition` has no one in that place, the one there
    /// is not a player of the tournament, or the scenario looks at no tournament, nothing is kept
    /// of it, or it has no competition called `competition`. Where `competition_as_kept` does, as
    /// it says. Otherwise never in practice: only where `Competition::all_players` or
    /// `CompetitionPlayer::is_bye` does, and each says why it does not.
    async fn player_in_place(&self, competition: &str, ordinal: &str) -> String {
        let holder = self
            .competition_as_kept(competition)
            .await
            .all_players()
            .into_iter()
            .nth(round_index(ordinal))
            .unwrap_or_else(|| panic!("{competition} has no {ordinal} player."));
        if holder.is_bye() {
            return "a bye".to_owned();
        }
        self.the_tournament()
            .await
            .players()
            .into_iter()
            .find(|player| player.id() == holder.tournament_player())
            .map(|player| player.name().as_str().to_owned())
            .expect("a player of the tournament")
    }

    /// What the competition `name` last recorded.
    ///
    /// # Panics
    ///
    /// Where nothing is recorded of the competition, or the scenario looks at no tournament,
    /// nothing is kept of it, or it has no competition called `name`. Otherwise never in practice:
    /// only where `Event::data` does, and it says why it does not.
    async fn last_recorded_of(&self, name: &str) -> serde_json::Value {
        let id = self.competition_called(name).await.reference.id().clone();
        let events = self.tournaments_keeping().stream_events(id.value()).await;
        events
            .last()
            .expect("Nothing is recorded of the competition.")
            .data()
    }
}

// Done before ------------------------------------------------------------------------------------

// Not refused: a scenario that says it was done is not about whether it could be.
/// Enters the player `name` in `competition`, and expects it done.
///
/// # Panics
///
/// Where entering them was refused, `address` is not an email address or no account was registered
/// at it, or the scenario looks at no tournament, the tournament it looks at has no competition
/// called `competition` or no player called `name`, the application's tournaments are not stood up,
/// reading the tournament's events fails, or the mediator panics on the entering. Where `enter_in`
/// does, as it says.
#[given(expr = "{string} has entered the player {string} in {string}")]
async fn has_entered(world: &mut Accounts, address: String, name: String, competition: String) {
    let account = world.account_id_for(&address);
    world
        .enter_in(account.value(), Some(&name), &competition, None)
        .await;
    assert_eq!(world.failure, None, "Entering the player was refused.");
}

/// Enters a bye in `competition`, and expects it done.
///
/// # Panics
///
/// Where entering the bye was refused, `address` is not an email address or no account was
/// registered at it, or the scenario looks at no tournament, the tournament it looks at has no
/// competition called `competition`, the application's tournaments are not stood up, reading the
/// tournament's events fails, or the mediator panics on the entering. Where `enter_in` does, as it
/// says.
#[given(expr = "{string} has entered a bye in {string}")]
async fn has_entered_a_bye(world: &mut Accounts, address: String, competition: String) {
    let account = world.account_id_for(&address);
    world
        .enter_in(account.value(), None, &competition, None)
        .await;
    assert_eq!(world.failure, None, "Entering the bye was refused.");
}

// Entering ---------------------------------------------------------------------------------------

/// Enters the player `name` in `competition`.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, or the scenario
/// looks at no tournament, the tournament it looks at has no competition called `competition` or no
/// player called `name`, the application's tournaments are not stood up, reading the tournament's
/// events fails, or the mediator panics on the entering. Where `enter_in` does, as it says.
#[when(
    expr = "the reader signed in to the account for {string} enters the player {string} in {string}"
)]
async fn enters(world: &mut Accounts, address: String, name: String, competition: String) {
    let account = world.account_id_for(&address);
    world
        .enter_in(account.value(), Some(&name), &competition, None)
        .await;
}

/// Enters the player `name` in `competition`, as the account the scenario took hold of.
///
/// # Panics
///
/// Where no account has been taken hold of, or the scenario looks at no tournament, the tournament
/// it looks at has no competition called `competition` or no player called `name`, the
/// application's tournaments are not stood up, reading the tournament's events fails, or the
/// mediator panics on the entering. Where `enter_in` does, as it says.
#[when(expr = "the reader signed in to that account enters the player {string} in {string}")]
async fn that_account_enters(world: &mut Accounts, name: String, competition: String) {
    let account = world.account_held();
    world
        .enter_in(&account, Some(&name), &competition, None)
        .await;
}

/// Enters the player `name` in `competition`, as the account written as `written`.
///
/// # Panics
///
/// Where the scenario looks at no tournament, the tournament it looks at has no competition called
/// `competition` or no player called `name`, the application's tournaments are not stood up,
/// reading the tournament's events fails, or the mediator panics on the entering. Where `enter_in`
/// does, as it says.
#[when(
    expr = "the reader signed in to the account written as {string} enters the player {string} in {string}"
)]
async fn the_account_written_as_enters(
    world: &mut Accounts,
    written: String,
    name: String,
    competition: String,
) {
    world
        .enter_in(&written, Some(&name), &competition, None)
        .await;
}

/// The player the scenario said was asked about, written as it said.
///
/// # Panics
///
/// Where no player has been asked about, `address` is not an email address or no account was
/// registered at it, or the scenario looks at no tournament, the tournament it looks at has no
/// competition called `competition`, the application's tournaments are not stood up, reading the
/// tournament's events fails, or the mediator panics on the entering. Where `enter_in` does, as it
/// says.
#[when(
    expr = "the reader signed in to the account for {string} enters the player asked about in {string}"
)]
async fn enters_the_player_asked_about(world: &mut Accounts, address: String, competition: String) {
    assert!(
        world.tournaments.player_written_as.is_some(),
        "No player has been asked about."
    );
    let account = world.account_id_for(&address);
    world
        .enter_in(account.value(), None, &competition, None)
        .await;
}

/// Enters a bye in `competition`.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, or the scenario
/// looks at no tournament, the tournament it looks at has no competition called `competition`, the
/// application's tournaments are not stood up, reading the tournament's events fails, or the
/// mediator panics on the entering. Where `enter_in` does, as it says.
#[when(expr = "the reader signed in to the account for {string} enters a bye in {string}")]
async fn enters_a_bye(world: &mut Accounts, address: String, competition: String) {
    let account = world.account_id_for(&address);
    world
        .enter_in(account.value(), None, &competition, None)
        .await;
}

/// Enters a bye in the place `place` of `competition`.
///
/// # Panics
///
/// Where `place` is not first to fifth, or as entering a bye in a competition does. Where `enter_in`
/// does, as it says.
#[when(
    expr = "the reader signed in to the account for {string} enters a bye in the {word} place of {string}"
)]
async fn enters_a_bye_in_the_place(
    world: &mut Accounts,
    address: String,
    place: String,
    competition: String,
) {
    let account = world.account_id_for(&address);
    world
        .enter_in(
            account.value(),
            None,
            &competition,
            Some(place_counted(&place)),
        )
        .await;
}

/// Enters the player `name` in the place `place` of `competition`.
///
/// # Panics
///
/// Where `place` is not first to fifth, or as entering the player in a competition does. Where
/// `enter_in` does, as it says.
#[when(
    expr = "the reader signed in to the account for {string} enters the player {string} in the {word} place of {string}"
)]
async fn enters_in_the_place(
    world: &mut Accounts,
    address: String,
    name: String,
    place: String,
    competition: String,
) {
    let account = world.account_id_for(&address);
    world
        .enter_in(
            account.value(),
            Some(&name),
            &competition,
            Some(place_counted(&place)),
        )
        .await;
}

// What came of it --------------------------------------------------------------------------------

/// Checks the entering was answered with the id `name` has in `competition`.
///
/// # Panics
///
/// Where it was answered with another or refused, or `name` is not in `competition` of the
/// tournament the scenario looks at. Where `competition_player_called` does, as it says.
#[then(expr = "it is answered with the id of the player {string} in {string}")]
async fn answered_with_the_id(world: &mut Accounts, name: String, competition: String) {
    let found = world.competition_player_called(&competition, &name).await;
    assert_eq!(world.tournaments.competition_player_entered, Some(found));
}

/// Checks the entering was answered with the id every bye has.
///
/// # Panics
///
/// Where it was answered with another or refused. Otherwise never in practice: only where
/// `CompetitionPlayerId::bye` does, and it says why it does not.
#[then(expr = "it is answered with the id of a bye")]
fn answered_with_a_bye(world: &mut Accounts) {
    assert_eq!(
        world.tournaments.competition_player_entered,
        Some(CompetitionPlayerId::bye())
    );
}

/// Checks the player `name` is in `competition`.
///
/// # Panics
///
/// Where they are not, or the tournament the scenario looks at has no player called `name` or no
/// competition called `competition`. Where `competition_player_called` does, as it says.
#[then(expr = "the competition {string} has the player {string}")]
async fn has_the_player(world: &mut Accounts, competition: String, name: String) {
    world.competition_player_called(&competition, &name).await;
}

/// Checks the player `name` is not in `competition`.
///
/// # Panics
///
/// Where they are, or the tournament the scenario looks at has no player called `name` or no
/// competition called `competition`. Where `competition_as_kept` does, as it says.
#[then(expr = "the competition {string} does not have the player {string}")]
async fn does_not_have_the_player(world: &mut Accounts, competition: String, name: String) {
    let player = world.tournament_player_called(&name).await;
    assert!(
        world
            .competition_as_kept(&competition)
            .await
            .players()
            .iter()
            .all(|each| each.tournament_player() != &player),
        "{name} is in {competition}."
    );
}

/// Checks how many players `competition` has, byes left out.
///
/// # Panics
///
/// Where it has another number, or the tournament the scenario looks at has no competition called
/// `competition`. Where `competition_as_kept` does, as it says.
#[then(expr = "the competition {string} has {int} player(s)")]
async fn has_so_many_players(world: &mut Accounts, competition: String, count: usize) {
    assert_eq!(
        world
            .competition_as_kept(&competition)
            .await
            .players()
            .len(),
        count
    );
}

/// Checks how many byes `competition` has.
///
/// # Panics
///
/// Where it has another number, or the tournament the scenario looks at has no competition called
/// `competition`. Where `competition_as_kept` does, as it says. Otherwise never in practice: only
/// where `Competition::all_players` or `CompetitionPlayer::is_bye` does, and each says why it does
/// not.
#[then(expr = "the competition {string} has {int} bye(s)")]
async fn has_so_many_byes(world: &mut Accounts, competition: String, count: usize) {
    let byes = world
        .competition_as_kept(&competition)
        .await
        .all_players()
        .iter()
        .filter(|player| player.is_bye())
        .count();
    assert_eq!(byes, count);
}

/// Checks who is in place `ordinal` of `competition`.
///
/// # Panics
///
/// Where someone else or a bye is, or no one is, `ordinal` is not first to fifth, or the tournament
/// the scenario looks at has no competition called `competition`. Where `player_in_place` does, as
/// it says.
#[then(expr = "the {word} player of {string} is {string}")]
async fn player_in_place(world: &mut Accounts, ordinal: String, competition: String, name: String) {
    assert_eq!(world.player_in_place(&competition, &ordinal).await, name);
}

/// Checks a bye is in place `ordinal` of `competition`.
///
/// # Panics
///
/// Where a player is, or no one is, `ordinal` is not first to fifth, or the tournament the scenario
/// looks at has no competition called `competition`. Where `player_in_place` does, as it says.
#[then(expr = "the {word} player of {string} is a bye")]
async fn bye_in_place(world: &mut Accounts, ordinal: String, competition: String) {
    assert_eq!(world.player_in_place(&competition, &ordinal).await, "a bye");
}

/// Checks the last thing `competition` recorded was caused by `address`.
///
/// # Panics
///
/// Where it was caused by another account, nothing is recorded of it, no account was registered at
/// `address`, or the tournament the scenario looks at has no competition called `competition`.
/// Where `last_recorded_of` does, as it says.
#[then(
    expr = "the last thing the competition {string} recorded was caused by the account for {string}"
)]
async fn last_caused_by(world: &mut Accounts, competition: String, address: String) {
    let account = world.account_id_for(&address);
    assert_eq!(
        world.last_recorded_of(&competition).await["createdBy"].as_str(),
        Some(account.value())
    );
}

/// Checks the last thing `competition` recorded happened at `moment`.
///
/// # Panics
///
/// Where it happened at another, nothing is recorded of it, or the tournament the scenario looks at
/// has no competition called `competition`. Where `last_recorded_of` does, as it says.
#[then(expr = "the last thing the competition {string} recorded happened at {string}")]
async fn last_happened_at(world: &mut Accounts, competition: String, moment: String) {
    assert_eq!(
        world.last_recorded_of(&competition).await["occurredAt"].as_str(),
        Some(moment.as_str())
    );
}
