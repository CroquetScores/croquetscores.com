//! The steps of `import_world_ranking_players.feature`, carried out against the application's
//! accounts over Postgres, with a fake of the world rankings' site in place of the real one. They
//! are in the infrastructure crate's targets because they put the application's steps, in
//! `application/support/`, in front of what the infrastructure stands up behind them, in
//! `infrastructure/support/postgres_accounts.rs` and beside it, which only the infrastructure may
//! name; this puts the two together and defines no steps of its own. The import's own steps are in
//! `application/support/importing_world_ranking_players.rs`, and those every feature about the
//! world rankings shares in `application/support/world_rankings.rs`. Not a harness of cargo's:
//! cucumber reads the feature and calls them, and there are no tests besides (`AI.md` section 1).
#[path = "../../support/accounts.rs"]
#[allow(dead_code)]
mod accounts;
#[path = "../../support/adding_players.rs"]
#[allow(dead_code)]
mod adding_players;
#[path = "../../support/adding_team_players.rs"]
#[allow(dead_code)]
mod adding_team_players;
#[path = "../../support/adding_teams.rs"]
#[allow(dead_code)]
mod adding_teams;
#[path = "../../support/archiving_tournaments.rs"]
#[allow(dead_code)]
mod archiving_tournaments;
#[path = "../../support/confirming.rs"]
#[allow(dead_code)]
mod confirming;
#[path = "../../../infrastructure/support/database.rs"]
#[allow(dead_code)]
mod database;
#[path = "../../../infrastructure/support/fake_world_rankings.rs"]
mod fake_world_rankings;
#[path = "../../../infrastructure/support/imported_passwords.rs"]
#[allow(dead_code)]
mod imported_passwords;
#[path = "../../support/importing_world_ranking_players.rs"]
mod importing_world_ranking_players;
#[path = "../../../infrastructure/support/kept_accounts.rs"]
#[allow(dead_code)]
mod kept_accounts;
#[path = "../../support/opaque.rs"]
#[allow(dead_code)]
mod opaque;
#[path = "../../../infrastructure/support/postgres_accounts.rs"]
#[allow(dead_code)]
mod postgres_accounts;
#[path = "../../support/registering.rs"]
#[allow(dead_code)]
mod registering;
#[path = "../../support/sending_again.rs"]
#[allow(dead_code)]
mod sending_again;
#[path = "../../support/signing_in.rs"]
#[allow(dead_code)]
mod signing_in;
#[path = "../../support/signing_in_with_google.rs"]
#[allow(dead_code)]
mod signing_in_with_google;
#[path = "../../support/team_player_requests.rs"]
#[allow(dead_code)]
mod team_player_requests;
#[path = "../../support/team_requests.rs"]
#[allow(dead_code)]
mod team_requests;
#[path = "../../support/tournaments.rs"]
#[allow(dead_code)]
mod tournaments;
#[path = "../../../infrastructure/support/world_ranking_site.rs"]
mod world_ranking_site;
#[path = "../../support/world_rankings.rs"]
mod world_rankings;

use accounts::Accounts;
use cucumber::World;

#[tokio::main]
async fn main() {
    // Run to the end and say what happened, and fail when a step has no definition, since a
    // scenario that quietly did nothing would read as one that passed. Four at a time, each in its
    // own database, as making and dropping them is mostly waiting on the disk. A database is
    // dropped once its scenario is over, whether it passed or not.
    let writer = Accounts::cucumber()
        .fail_on_skipped()
        .max_concurrent_scenarios(4)
        .after(|_, _, _, _, world| {
            Box::pin(async move {
                if let Some(database) = world.and_then(|world| {
                    world
                        .behind
                        .0
                        .as_ref()?
                        .downcast_ref::<std::sync::Arc<postgres_accounts::PostgresAccounts>>()
                        .map(|postgres| postgres.database())
                }) {
                    database.discard().await;
                }
            })
        })
        .run(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../../specs/application/operations/world_rankings/import_world_ranking_players.feature"
        ))
        .await;
    database::finish().await;
    if cucumber::writer::Stats::execution_has_failed(&writer) {
        std::process::exit(1);
    }
}
