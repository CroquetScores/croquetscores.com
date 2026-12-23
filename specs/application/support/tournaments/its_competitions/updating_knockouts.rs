//! The steps of correcting a tournament's knockout, over the world of the application's features
//! about accounts and tournaments: updates sent through the mediator the application's tournaments
//! are stood up in, of the competition the scenario names, in the tournament it looks at, saying
//! the knockout again as it is but for what the scenario says the update changes. What every update
//! says, and the competition it asks about, are the steps every feature about correcting a
//! competition shares, in `support/competitions/updating_competitions.rs`, and what came of them is
//! read by those every feature about adding one shares, in
//! `support/competitions/adding_competitions.rs`. Included by the steps of correcting a knockout.
use croquetscores_application::operations::tournaments::its_competitions::update_knockout::UpdateKnockout;
use croquetscores_domain::tournaments::tournament::{
    CompetitionInTournament, CompetitionRulesSaid, CompetitionShape,
};
use cucumber::{given, when};

use crate::accounts::Accounts;
use crate::adding_competitions::round_index;

/// The draw an update says: its places, and what each round is the best of.
struct DrawSaid {
    places: f64,
    rounds: Vec<f64>,
}

/// What an update says the knockout is to be.
struct KnockoutSaid {
    name: String,
    draw: DrawSaid,
    rules: Option<CompetitionRulesSaid>,
}

impl Accounts {
    /// The knockout as it is kept, but for what the scenario says the update changes. A draw given
    /// other places has the rounds those places need, each the best of 1, since the rounds it had
    /// were of another draw. Where the scenario says a round's best-of past the draw's last round,
    /// the draw has as many rounds as that, so that one with the wrong number can be said. One
    /// refused before what it says is looked at, as a competition the scenario wrote or one that is
    /// not a knockout is, is said with the least it could be.
    ///
    /// # Panics
    ///
    /// Where the scenario wrote no competition's id and looks at no tournament, the application's
    /// tournaments are not stood up or cannot be read, or the tournament has no competition called
    /// `name`.
    async fn knockout_update_of(&mut self, name: &str) -> (String, KnockoutSaid) {
        let (id, found, said) = self.competition_to_update(name).await;
        #[expect(
            clippy::cast_precision_loss,
            reason = "a draw's places and a round's games are small counts, which a float holds exactly"
        )]
        let (kept_name, kept) = match found {
            Some(CompetitionInTournament {
                reference,
                shape: CompetitionShape::Knockout { draw, .. },
                ..
            }) => (
                reference.name().to_string(),
                DrawSaid {
                    places: draw.places() as f64,
                    rounds: draw
                        .rounds()
                        .iter()
                        .map(|each| each.count() as f64)
                        .collect(),
                },
            ),
            Some(other) => (other.reference.name().to_string(), least_draw()),
            None => (name.to_owned(), least_draw()),
        };
        #[expect(
            clippy::float_cmp,
            reason = "places are whole numbers, which floats hold and compare exactly"
        )]
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "the rounds a draw's places need are at least 1 and few, so they fit"
        )]
        let mut draw = match said.places {
            Some(places) if places != kept.places => DrawSaid {
                places,
                rounds: vec![1.0; places.log2().ceil().max(1.0) as usize],
            },
            _ => kept,
        };
        for (&round, &games) in &said.round_best_of {
            if draw.rounds.len() <= round {
                draw.rounds.resize(round + 1, 1.0);
            }
            draw.rounds[round] = games;
        }
        (
            id,
            KnockoutSaid {
                name: said.name.unwrap_or(kept_name),
                draw,
                rules: said.rules,
            },
        )
    }

    /// Sends an update of the knockout `name` from the account written as `account`, noting what it
    /// was answered with.
    ///
    /// # Panics
    ///
    /// Where the application's tournaments are not stood up, reading the tournament's events fails,
    /// the scenario looks at no tournament and wrote none, the tournament has no competition called
    /// `name`, or the mediator panics on the update.
    async fn update_the_knockout(&mut self, account: &str, name: &str) {
        let tournament = self.tournament_asked_about().await;
        let (competition, knockout) = self.knockout_update_of(name).await;
        let command = UpdateKnockout::new(
            account,
            &tournament,
            &competition,
            &knockout.name,
            knockout.draw.places,
            knockout.draw.rounds,
            knockout.rules,
            self.moment(),
        );
        let outcome = self.mediator().send(command).await;
        self.answered_or_refused(outcome);
    }
}

/// The least a knockout's draw could be: two places, one round, the best of 1.
fn least_draw() -> DrawSaid {
    DrawSaid {
        places: 2.0,
        rounds: vec![1.0],
    }
}

// What the next update is to change -------------------------------------------------------------

#[given(expr = "the update gives the knockout a draw of {int} places")]
fn update_places(world: &mut Accounts, places: i32) {
    world.tournaments.competition_update.places = Some(f64::from(places));
}

/// Says the update makes the knockout's round `ordinal` the best of `games`.
///
/// # Panics
///
/// Where `ordinal` is not a round a scenario says, first to fifth.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the update makes its {word} round the best of {int}")]
fn update_round_best_of(world: &mut Accounts, ordinal: String, games: i32) {
    world
        .tournaments
        .competition_update
        .round_best_of
        .insert(round_index(&ordinal), f64::from(games));
}

// Done before ------------------------------------------------------------------------------------

// Not refused: a scenario that says it was done is not about whether it could be.
/// Updates the knockout `name` from the account registered at `address`, and expects it done.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, or the update was
/// refused or cannot be sent, as `update_the_knockout` says.
#[given(expr = "{string} has updated the knockout {string}")]
async fn has_updated(world: &mut Accounts, address: String, name: String) {
    let account = world.account_id_for(&address);
    world.update_the_knockout(account.value(), &name).await;
    assert_eq!(world.failure, None, "Updating the knockout was refused.");
}

// Updating ---------------------------------------------------------------------------------------

/// Updates the knockout `name` from the account registered at `address`.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, or the update cannot
/// be sent, as `update_the_knockout` says.
#[when(expr = "the reader signed in to the account for {string} updates the knockout {string}")]
async fn updates(world: &mut Accounts, address: String, name: String) {
    let account = world.account_id_for(&address);
    world.update_the_knockout(account.value(), &name).await;
}

/// Updates the knockout `name` from the account the scenario took hold of.
///
/// # Panics
///
/// Where no account has been taken hold of, or the update cannot be sent, as `update_the_knockout`
/// says.
#[when(expr = "the reader signed in to that account updates the knockout {string}")]
async fn that_account_updates(world: &mut Accounts, name: String) {
    let account = world.account_held();
    world.update_the_knockout(&account, &name).await;
}

/// Updates the knockout `name` from the account written as `written`.
///
/// # Panics
///
/// Where the update cannot be sent, as `update_the_knockout` says.
#[when(
    expr = "the reader signed in to the account written as {string} updates the knockout {string}"
)]
async fn the_account_written_as_updates(world: &mut Accounts, written: String, name: String) {
    world.update_the_knockout(&written, &name).await;
}
