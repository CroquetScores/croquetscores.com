//! The steps of `command_handler.feature`, which are the steps every feature of what a request
//! passes through is written with, so they are together in `support/requests.rs`, where each is
//! defined once. Not a harness of cargo's: cucumber reads the feature and calls them, and there are
//! no tests besides (`AI.md` section 1).
use crate::requests;

use requests::Requests;

/// What the runner carries out of these steps: `command_handler.feature`.
pub fn carried_out() -> crate::runner::Carried {
    crate::runner::Carried::of::<Requests>("specs/application/mediator/command_handler.feature")
}
