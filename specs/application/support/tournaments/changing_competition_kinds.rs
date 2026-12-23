//! The steps of making a tournament's competition another kind, over the world of the application's
//! features about accounts and tournaments: changes sent through the mediator the application's
//! tournaments are stood up in, of the competition the scenario names, in the tournament it looks
//! at, saying the kind it is made and its shape as adding one of that kind begins it, but for what
//! the scenario says the update changes. The name is the competition's own unless the update says
//! another. What every update says, and the competition it asks about, are the steps every feature
//! about correcting a competition shares, in `support/competitions/updating_competitions.rs`.
//! Included by the steps of changing a competition's kind.
use croquetscores_application::operations::tournaments::its_competitions::add_block::BlockRequest;
use croquetscores_application::operations::tournaments::its_competitions::add_swiss::SwissRequest;
use croquetscores_application::operations::tournaments::its_competitions::change_competition_kind::{
    ChangeCompetitionKind, KindRequest, KnockoutShapeRequest,
};
use cucumber::{given, when};

use crate::accounts::Accounts;

impl Accounts {
    /// Sends a change of kind of the competition `name` from the account written as `account`,
    /// noting what it was answered with. A change that says no kind makes it a Swiss.
    ///
    /// # Panics
    ///
    /// Where the application's tournaments are not stood up, reading the tournament's events fails,
    /// the scenario looks at no tournament and wrote none, the tournament has no competition called
    /// `name`, or the mediator panics on the change.
    async fn change_the_kind(&mut self, account: &str, name: &str) {
        let tournament = self.tournament_asked_about().await;
        let (competition, found, said) = self.competition_to_update(name).await;
        let called = said.name.clone().unwrap_or_else(|| {
            found.map_or_else(
                || name.to_owned(),
                |found| found.reference.name().to_string(),
            )
        });
        let best_of = said.best_of.unwrap_or(1.0);
        let kind = match said.kind.as_deref() {
            Some("block") => KindRequest::Block(BlockRequest {
                name: called,
                best_of,
                rounds: said.rounds.unwrap_or(1.0),
                rules: said.rules,
                tie_break: said.tie_break,
            }),
            Some("knockout") => {
                let places = said.places.unwrap_or(8.0);
                #[expect(
                    clippy::cast_possible_truncation,
                    clippy::cast_sign_loss,
                    reason = "the rounds of a draw's places are few, so they fit"
                )]
                let rounds = (0..places.log2() as usize)
                    .map(|round| said.round_best_of.get(&round).copied().unwrap_or(1.0))
                    .collect();
                KindRequest::Knockout(KnockoutShapeRequest {
                    name: called,
                    places,
                    rounds,
                    rules: said.rules,
                })
            }
            _ => KindRequest::Swiss(SwissRequest {
                name: called,
                best_of,
                rules: said.rules,
            }),
        };
        let command =
            ChangeCompetitionKind::new(account, &tournament, &competition, kind, self.moment());
        let outcome = self.mediator().send(command).await;
        self.answered_or_refused(outcome);
    }
}

// What the next update is to change -------------------------------------------------------------

#[given(regex = r"^the update makes the competition an? (block|knockout|Swiss)$")]
fn update_makes_the_competition_a(world: &mut Accounts, kind: String) {
    world.tournaments.competition_update.kind = Some(kind);
}

// Changing ---------------------------------------------------------------------------------------

/// Makes the competition `name` another kind, from the account registered at `address`.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, or the change cannot
/// be sent, as `change_the_kind` says.
#[when(expr = "the reader signed in to the account for {string} changes the kind of {string}")]
async fn changes(world: &mut Accounts, address: String, name: String) {
    let account = world.account_id_for(&address);
    world.change_the_kind(account.value(), &name).await;
}

/// Makes the competition `name` another kind, from the account the scenario took hold of.
///
/// # Panics
///
/// Where no account has been taken hold of, or the change cannot be sent, as `change_the_kind`
/// says.
#[when(expr = "the reader signed in to that account changes the kind of {string}")]
async fn that_account_changes(world: &mut Accounts, name: String) {
    let account = world.account_held();
    world.change_the_kind(&account, &name).await;
}
