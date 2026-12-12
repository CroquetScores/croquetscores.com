//! The steps of `tournaments_changed_year.feature`, carried out against the application's
//! tournaments over Postgres. They are in the infrastructure crate's targets because they put the
//! application's steps, in `application/support/`, in front of what the infrastructure stands up
//! behind them, in `infrastructure/support/postgres_accounts.rs`, which only the infrastructure may
//! name; this puts the two together and defines no steps of its own. Asking for the tournaments
//! that changed year has its own steps in
//! `application/support/listing_tournaments_changed_year.rs`, and what the page says besides its
//! tournaments, and what the scenario says of the moment and the size of a page, are said in those
//! of a year's tournaments for an app, in `listing_tournaments_for_apps.rs`, with those every list
//! of a website's tournaments shares in `listing_tournaments_of_website.rs`; tournaments are
//! archived by the steps of `archiving_tournaments.rs`, and those every feature about tournaments
//! shares, moving and renaming one among them, are in `tournaments.rs`. Not a harness of cargo's:
//! cucumber reads the feature and calls them, and there are no tests besides (`AI.md` section 1).
#![warn(clippy::pedantic)]
#[path = "../../support/accounts.rs"]
#[allow(dead_code)]
mod accounts;
#[path = "../../support/archiving_tournaments.rs"]
#[allow(dead_code)]
mod archiving_tournaments;
#[path = "../../support/confirming.rs"]
#[allow(dead_code)]
mod confirming;
#[path = "../../../infrastructure/support/database.rs"]
#[allow(dead_code)]
mod database;
#[path = "../../../infrastructure/support/kept_accounts.rs"]
#[allow(dead_code)]
mod kept_accounts;
#[path = "../../support/listing_tournaments_changed_year.rs"]
mod listing_tournaments_changed_year;
#[path = "../../support/listing_tournaments_for_apps.rs"]
#[allow(dead_code)]
mod listing_tournaments_for_apps;
#[path = "../../support/listing_tournaments_of_website.rs"]
#[allow(dead_code)]
mod listing_tournaments_of_website;
#[path = "../../../infrastructure/support/old_site.rs"]
#[allow(dead_code)]
mod old_site;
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
#[path = "../../support/tournaments.rs"]
#[allow(dead_code)]
mod tournaments;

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
            "/../../../specs/rust/application/operations/tournaments/tournaments_changed_year.feature"
        ))
        .await;
    database::finish().await;
    if cucumber::writer::Stats::execution_has_failed(&writer) {
        std::process::exit(1);
    }
}
