//! The steps of adding a knockout that takes the losers of another's round, over the world of the
//! application's features about accounts and tournaments: addings sent through the mediator the
//! application's tournaments are stood up in, of the losers knockout the scenario names, to the
//! tournament it looks at, taking the losers of the knockout and the round the scenario said, the
//! first round unless it said another; and who is in each place of a knockout, read from the
//! knockout as it is kept. What came of an adding is read besides by the steps every feature about
//! adding a competition shares, in `support/competitions/adding_competitions.rs`. Included by the
//! steps of adding a losers knockout.
use croquetscores_application::operations::tournaments::its_competitions::add_losers_knockout::AddLosersKnockout;
use croquetscores_domain::tournaments::competition::{Competition, CompetitionId, order_of_place};
use cucumber::{given, then, when};

use crate::accounts::Accounts;
use crate::adding_competitions::round_index;

impl Accounts {
    /// Adds the losers knockout `name` as the account written as `account`, to the tournament asked
    /// about, taking the losers the scenario said.
    ///
    /// # Panics
    ///
    /// Where the scenario has not said whose losers the knockout takes, looks at no tournament and
    /// has written none, the application's tournaments are not stood up, reading the tournament's
    /// events fails, or the mediator panics in sending the adding, as `Mediator::send` says.
    async fn add_the_losers_knockout(&mut self, account: &str, name: &str) {
        let tournament = self.tournament_asked_about().await;
        // Taken, not read, so that what a scenario says of the next losers knockout is not said of
        // every one after it.
        let said = std::mem::take(&mut self.tournaments.losers_knockout_said);
        let from = said
            .from
            .expect("The scenario has not said whose losers the knockout takes.");
        let command = AddLosersKnockout::new(
            account,
            &tournament,
            name,
            &from,
            said.round.unwrap_or(0.0),
            self.moment(),
        );
        let outcome = self.mediator().send(command).await;
        self.tournaments.competition_added = self.answered_or_refused(outcome);
    }

    /// The competition `name` of the tournament looked at, as it is kept.
    ///
    /// # Panics
    ///
    /// Where the tournament looked at has no competition called `name` or what is kept of it is not
    /// a competition. Otherwise never in practice: only where `Competition::from_stream` does, and
    /// it says why it does not.
    async fn competition_kept(&self, name: &str) -> Competition {
        let id = self.competition_called(name).await.reference.id().clone();
        let events = self.tournaments_keeping().stream_events(id.value()).await;
        Competition::from_stream(id, &events).expect("a competition")
    }

    /// Whoever is in the place `ordinal` of the competition `name`: a player by their name, a bye,
    /// or nobody.
    ///
    /// # Panics
    ///
    /// Where `ordinal` is not a place a scenario says, "first" to "fifth", the tournament looked at
    /// has no competition called `name` or what is kept of it is not a competition, or the holder
    /// of the place is no player of the tournament. Where `competition_kept` does, as it says.
    /// Otherwise never in practice: only where `Competition::all_players` or
    /// `CompetitionPlayer::is_bye` does, and each says why it does not.
    async fn in_place(&self, name: &str, ordinal: &str) -> Option<String> {
        let order = order_of_place(round_index(ordinal) as u64);
        let holder = self
            .competition_kept(name)
            .await
            .all_players()
            .into_iter()
            .find(|player| player.order() == order)?;
        if holder.is_bye() {
            return Some("a bye".to_owned());
        }
        let tournament = self.the_tournament().await;
        Some(
            tournament
                .players()
                .into_iter()
                .find(|player| player.id() == holder.tournament_player())
                .map(|player| player.name().as_str().to_owned())
                .expect("a player of the tournament"),
        )
    }
}

// What the next losers knockout is to be --------------------------------------------------------

/// Says the next losers knockout is to take the losers of the competition `name`.
///
/// # Panics
///
/// Where the tournament looked at has no competition called `name`, as
/// `Accounts::competition_called` says.
#[given(expr = "the losers knockout is to take the losers of {string}")]
async fn takes_losers_of(world: &mut Accounts, name: String) {
    let id = world
        .competition_called(&name)
        .await
        .reference
        .id()
        .to_string();
    world.tournaments.losers_knockout_said.from = Some(id);
}

#[given(expr = "the losers knockout is to take the losers of the competition written as {string}")]
fn takes_losers_of_written(world: &mut Accounts, written: String) {
    world.tournaments.losers_knockout_said.from = Some(written);
}

/// A competition's id of the right kind, which the tournament has never had.
#[given(
    expr = "the losers knockout is to take the losers of a competition the tournament does not have"
)]
fn takes_losers_of_none(world: &mut Accounts) {
    world.tournaments.losers_knockout_said.from = Some(CompetitionId::mint().to_string());
}

/// Named by its id, since an archived competition is renamed to free its name.
#[given(expr = "the losers knockout is to take the losers of the competition looked at")]
fn takes_losers_of_looked_at(world: &mut Accounts) {
    world.tournaments.losers_knockout_said.from = world
        .tournaments
        .competition_looking
        .as_ref()
        .map(ToString::to_string);
}

/// Says the next losers knockout is to take the losers of the `ordinal` round.
///
/// # Panics
///
/// Where `ordinal` is not a round a scenario says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[expect(
    clippy::cast_precision_loss,
    reason = "a round's index is at most 4, which a float holds exactly"
)]
#[given(expr = "the losers knockout is to take the losers of the {word} round")]
fn takes_losers_of_round(world: &mut Accounts, ordinal: String) {
    world.tournaments.losers_knockout_said.round = Some(round_index(&ordinal) as f64);
}

// Done before ------------------------------------------------------------------------------------

// Not refused: a scenario that says it was done is not about whether it could be.
/// Adds the losers knockout `name` as the account registered at `address`.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, adding the losers
/// knockout is refused, the scenario has not said whose losers the knockout takes, looks at no
/// tournament and has written none, the application's tournaments are not stood up, reading the
/// tournament's events fails, or the mediator panics in sending the adding, as `Mediator::send`
/// says.
#[given(expr = "{string} has added the losers knockout {string}")]
async fn has_added(world: &mut Accounts, address: String, name: String) {
    let account = world.account_id_for(&address);
    world.add_the_losers_knockout(account.value(), &name).await;
    assert_eq!(
        world.failure, None,
        "Adding the losers knockout was refused."
    );
}

// Adding -----------------------------------------------------------------------------------------

/// Adds the losers knockout `name` as the account registered at `address`.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, the scenario has not
/// said whose losers the knockout takes, looks at no tournament and has written none, the
/// application's tournaments are not stood up, reading the tournament's events fails, or the
/// mediator panics in sending the adding, as `Mediator::send` says.
#[when(expr = "the reader signed in to the account for {string} adds the losers knockout {string}")]
async fn adds(world: &mut Accounts, address: String, name: String) {
    let account = world.account_id_for(&address);
    world.add_the_losers_knockout(account.value(), &name).await;
}

/// Adds the losers knockout `name` as the account the scenario took hold of.
///
/// # Panics
///
/// Where no account has been taken hold of, the scenario has not said whose losers the knockout
/// takes, looks at no tournament and has written none, the application's tournaments are not stood
/// up, reading the tournament's events fails, or the mediator panics in sending the adding, as
/// `Mediator::send` says.
#[when(expr = "the reader signed in to that account adds the losers knockout {string}")]
async fn that_account_adds(world: &mut Accounts, name: String) {
    let account = world.account_held();
    world.add_the_losers_knockout(&account, &name).await;
}

/// Adds the losers knockout `name` as the account written as `written`.
///
/// # Panics
///
/// Where the scenario has not said whose losers the knockout takes, looks at no tournament and has
/// written none, the application's tournaments are not stood up, reading the tournament's events
/// fails, or the mediator panics in sending the adding, as `Mediator::send` says.
#[when(
    expr = "the reader signed in to the account written as {string} adds the losers knockout {string}"
)]
async fn the_account_written_as_adds(world: &mut Accounts, written: String, name: String) {
    world.add_the_losers_knockout(&written, &name).await;
}

// Who is in each place ---------------------------------------------------------------------------

/// Checks the competition `name` has `player` in its `ordinal` place.
///
/// # Panics
///
/// Where another or nobody is there, or `ordinal` is not a place a scenario says, the tournament
/// looked at has no competition called `name` or what is kept of it is not a competition, as
/// `Accounts::in_place` says.
#[then(expr = "the competition {string} has {string} in its {word} place")]
async fn has_in_place(world: &mut Accounts, name: String, player: String, ordinal: String) {
    assert_eq!(world.in_place(&name, &ordinal).await, Some(player));
}

/// Checks the competition `name` has a bye in its `ordinal` place.
///
/// # Panics
///
/// Where a player or nobody is there, or `ordinal` is not a place a scenario says, the tournament
/// looked at has no competition called `name` or what is kept of it is not a competition, as
/// `Accounts::in_place` says.
#[then(expr = "the competition {string} has a bye in its {word} place")]
async fn has_a_bye_in_place(world: &mut Accounts, name: String, ordinal: String) {
    assert_eq!(
        world.in_place(&name, &ordinal).await,
        Some("a bye".to_owned())
    );
}

/// Checks the competition `name` has nobody in its `ordinal` place.
///
/// # Panics
///
/// Where somebody is there, or `ordinal` is not a place a scenario says, the tournament looked at
/// has no competition called `name` or what is kept of it is not a competition, as
/// `Accounts::in_place` says.
#[then(expr = "the competition {string} has nobody in its {word} place")]
async fn has_nobody_in_place(world: &mut Accounts, name: String, ordinal: String) {
    assert_eq!(world.in_place(&name, &ordinal).await, None);
}

/// Checks the competition `name` does not have the tournament's player `player`.
///
/// # Panics
///
/// Where it has them, the tournament looked at has no player called `player`, or the tournament
/// looked at has no competition called `name` or what is kept of it is not a competition. Where
/// `competition_kept` does, as it says.
#[then(expr = "the competition {string} does not have {string}")]
async fn does_not_have(world: &mut Accounts, name: String, player: String) {
    let tournament = world.the_tournament().await;
    let named = tournament
        .players()
        .into_iter()
        .find(|each| each.name().as_str() == player)
        .unwrap_or_else(|| panic!("The tournament has no player called {player}."))
        .id()
        .clone();
    assert!(
        !world
            .competition_kept(&name)
            .await
            .players()
            .iter()
            .any(|each| each.tournament_player() == &named),
        "{player} is in {name}."
    );
}
