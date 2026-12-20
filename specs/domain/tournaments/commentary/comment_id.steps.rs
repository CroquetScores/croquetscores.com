//! The steps of `comment_id.feature`, carried out against
//! `src/crates/domain/src/tournaments/commentary/comment_id.rs`. Not a harness of cargo's:
//! cucumber reads the feature and calls these, and there are no tests besides (`AI.md` section 1).
use crate::support::id_steps;

use croquetscores_domain::tournaments::commentary::CommentId;
use cucumber::given;

id_steps::id_steps!(CommentId);

// There is one kind here, so there is nothing for this to choose. It says in the
// scenario what the ids in it are of.
/// Names the kind of id the scenario is about.
#[given("the comment kind of id")]
fn the_kind_of_id(_world: &mut Ids) {}

/// What the runner carries out of these steps: `comment_id.feature`.
pub fn carried_out() -> crate::runner::Carried {
    crate::runner::Carried::of::<Ids>("specs/domain/tournaments/commentary/comment_id.feature")
}
