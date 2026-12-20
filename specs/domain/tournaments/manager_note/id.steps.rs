//! The steps of `manager_note/id.feature`, carried out against
//! `src/crates/domain/src/tournaments/manager_note/id.rs`. Not a harness of cargo's: cucumber
//! reads the feature and calls these, and there are no tests besides (`AI.md` section 1).
use crate::support::id_steps;

use croquetscores_domain::tournaments::manager_note::ManagerNoteId;
use cucumber::given;

id_steps::id_steps!(ManagerNoteId);

// There is one kind here, so there is nothing for this to choose. It says in the
// scenario what the ids in it are of.
/// Names the kind of id the scenario is about.
#[given("the manager note kind of id")]
fn the_kind_of_id(_world: &mut Ids) {}

/// What the runner carries out of these steps: `id.feature`.
pub fn carried_out() -> crate::runner::Carried {
    crate::runner::Carried::of::<Ids>("specs/domain/tournaments/manager_note/id.feature")
}
