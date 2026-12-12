//! The steps of `tournament_player/id.feature`, carried out against
//! `rust/crates/domain/src/tournaments/tournament_player/id.rs`. Not a harness of cargo's: cucumber
//! reads the feature and calls these, and there are no tests besides (`AI.md` section 1).
#![warn(clippy::pedantic)]
#[path = "../../support/id_steps.rs"]
mod id_steps;

use croquetscores_domain::tournaments::tournament_player::TournamentPlayerId;
use cucumber::{World, given};

id_steps::id_steps!(TournamentPlayerId);

// There is one kind here, so there is nothing for this to choose. It says in the
// scenario what the ids in it are of.
/// Names the kind of id the scenario is about.
#[given("the tournament player kind of id")]
fn the_kind_of_id(_world: &mut Ids) {}

fn main() {
    // Run to the end and say what happened, and fail when a step has no
    // definition, since a scenario that quietly did nothing would read as one
    // that passed.
    futures::executor::block_on(Ids::cucumber().fail_on_skipped().run_and_exit(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../specs/rust/domain/tournaments/tournament_player/id.feature"
    )));
}
