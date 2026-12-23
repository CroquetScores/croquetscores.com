//! The runner of the application's own specs: every feature under `specs/application` carried out
//! against nothing but the application, each by the world of the steps file beside it, one steps
//! file after another (`application.feature`, ../domain/support/runner.rs). One program for them
//! all and not one to each steps file, as the domain's are, since building and linking a program
//! to each was most of what a build of them did.
//!
//! The folder's other features are carried out against Postgres, which only the infrastructure may
//! name, so they are carried out by a runner of the infrastructure's crate, `over_postgres.rs`.
//! Each runner reads which steps files the other carries out from its modules, and leaves them to
//! it.
//!
//! Run with `cargo test --locked --test application` in `src/`. A feature, or several, is named by
//! a glob from the root of the repository, as `-- --input specs/application/mediator.feature`, and
//! a scenario by its name, as `-- --name 'its name'`; told neither, every feature is carried out.

#[path = "../domain/support/runner.rs"]
#[allow(
    dead_code,
    reason = "shared by the runners of the domain and the application, each of which uses only part"
)]
mod runner;

#[path = "../domain/support/defined_twice.rs"]
#[allow(
    dead_code,
    reason = "shared with the infrastructure's runner, which alone looks for worlds named twice"
)]
mod defined_twice;

/// What steps files share, loaded once for them all: a file loaded as a module by each steps file
/// that uses it would be built once for each.
#[path = "support/examples.rs"]
#[allow(dead_code, reason = "each steps file uses only some of the examples")]
mod examples;
#[path = "support/requests.rs"]
#[allow(dead_code, reason = "each steps file uses only some of the requests")]
mod requests;

#[path = "application.steps.rs"]
mod application_steps;
#[path = "mediator/command.steps.rs"]
mod command;
#[path = "mediator/command_handler.steps.rs"]
mod command_handler;
#[path = "mediator/command_validator.steps.rs"]
mod command_validator;
#[path = "layers.steps.rs"]
mod layers;
#[path = "mediator.steps.rs"]
mod mediator;
#[path = "moments.steps.rs"]
mod moments;
#[path = "operations/tournaments/its_competitions/placings_of_block.steps.rs"]
mod placings_of_block;
#[path = "mediator/query_handler.steps.rs"]
mod query_handler;
#[path = "mediator/query_validator.steps.rs"]
mod query_validator;
#[path = "operations/help/search_help.steps.rs"]
mod search_help;
#[path = "mediator/validation_behaviour.steps.rs"]
mod validation_behaviour;
#[path = "operations/world_rankings/world_ranking_player_games_for_apps.steps.rs"]
mod world_ranking_player_games_for_apps;

// Only the list is made by the macro: a module declared inside one is not reached by rustfmt.
macro_rules! every {
    ($($steps:literal => $module:ident,)*) => {
        /// Every steps file the runner carries out, from specs/application, with what it carries
        /// out.
        fn every() -> Vec<(&'static str, runner::Carried)> {
            vec![$(($steps, $module::carried_out()),)*]
        }
    };
}

every! {
    "application.steps.rs" => application_steps,
    "mediator/command.steps.rs" => command,
    "mediator/command_handler.steps.rs" => command_handler,
    "mediator/command_validator.steps.rs" => command_validator,
    "layers.steps.rs" => layers,
    "mediator.steps.rs" => mediator,
    "moments.steps.rs" => moments,
    "operations/help/search_help.steps.rs" => search_help,
    "operations/tournaments/its_competitions/placings_of_block.steps.rs" => placings_of_block,
    "operations/world_rankings/world_ranking_player_games_for_apps.steps.rs" => world_ranking_player_games_for_apps,
    "mediator/query_handler.steps.rs" => query_handler,
    "mediator/query_validator.steps.rs" => query_validator,
    "mediator/validation_behaviour.steps.rs" => validation_behaviour,
}

/// The steps files of specs/application that the runner of its features over Postgres carries out,
/// from specs/application.
fn elsewhere() -> Vec<String> {
    runner::steps_of(
        &runner::root().join("specs/application/over_postgres.rs"),
        &runner::root().join("specs/application"),
    )
}

fn main() {
    if !runner::run("application", "specs/application", &every(), &elsewhere()) {
        std::process::exit(1);
    }
}
