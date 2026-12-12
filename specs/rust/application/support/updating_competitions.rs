//! What every feature about correcting a competition shares, over the world of the application's
//! features about accounts and tournaments: what the next update is to change, where the scenario
//! said, and the competition it asks about, found by its name in the tournament the scenario looks
//! at, or as the scenario wrote its id. Included by the steps of correcting each kind of
//! competition.
use croquetscores_domain::tournaments::competition::CompetitionId;
use croquetscores_domain::tournaments::tournament::{
    CompetitionInTournament, CompetitionRulesSaid,
};
use cucumber::given;

use crate::accounts::{Accounts, CompetitionUpdateSaid};

impl Accounts {
    fn competition_update_rules(&mut self) -> &mut CompetitionRulesSaid {
        self.tournaments
            .competition_update
            .rules
            .get_or_insert_with(CompetitionRulesSaid::default)
    }

    /// The competition an update asks about, as its id is written, and the competition as it is
    /// kept, where the update is not refused before it is looked at. What the scenario said is
    /// taken, so that it is said of this update alone.
    ///
    /// # Panics
    ///
    /// Where the scenario wrote no competition's id and looks at no tournament, the application's
    /// tournaments are not stood up or cannot be read, or the tournament has no competition called
    /// `name`.
    pub(crate) async fn competition_to_update(
        &mut self,
        name: &str,
    ) -> (
        String,
        Option<CompetitionInTournament>,
        CompetitionUpdateSaid,
    ) {
        let said = std::mem::take(&mut self.tournaments.competition_update);
        if let Some(written) = self.tournaments.competition_written_as.take() {
            return (written, None, said);
        }
        // A tournament there is not is refused before the competition is looked for, so any
        // competition's id will do.
        let looked_at = self.tournament_looked_at();
        if self
            .tournaments_keeping()
            .tournament(&looked_at)
            .await
            .is_none()
        {
            return (CompetitionId::mint().to_string(), None, said);
        }
        let found = self.competition_called(name).await;
        (found.reference.id().to_string(), Some(found), said)
    }
}

// What the next update is to change --------------------------------------------------------------

#[given(expr = "the update calls the competition {string}")]
fn update_calls(world: &mut Accounts, name: String) {
    world.tournaments.competition_update.name = Some(name);
}

#[given(expr = "the update makes the competition the best of {int}")]
fn update_best_of(world: &mut Accounts, games: i32) {
    world.tournaments.competition_update.best_of = Some(f64::from(games));
}

#[given(expr = "the update says the competition is played under handicap")]
fn update_under_handicap(world: &mut Accounts) {
    world.competition_update_rules().handicap = Some(true);
}

#[given(expr = "the update says the competition is Advantage")]
fn update_advantage(world: &mut Accounts) {
    world.competition_update_rules().advantage = Some(true);
}

#[given(expr = "the update says the competition is not Advantage")]
fn update_not_advantage(world: &mut Accounts) {
    world.competition_update_rules().advantage = Some(false);
}

/// A competition's id of the right kind, which the tournament has never had.
#[given(expr = "the competition asked about is one the tournament does not have")]
fn competition_not_had(world: &mut Accounts) {
    world.tournaments.competition_written_as = Some(CompetitionId::mint().to_string());
}

/// Named by the id of the competition looked at, since an archived competition is renamed to free
/// its name.
#[given(expr = "the competition asked about is the one looked at")]
fn competition_looked_at(world: &mut Accounts) {
    world.tournaments.competition_written_as = world
        .tournaments
        .competition_looking
        .as_ref()
        .map(ToString::to_string);
}

#[given(expr = "the competition asked about is written as {string}")]
fn competition_written_as(world: &mut Accounts, written: String) {
    world.tournaments.competition_written_as = Some(written);
}
