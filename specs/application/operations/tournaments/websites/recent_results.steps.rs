//! The steps of `recent_results.feature`, carried out against the application's tournaments over
//! Postgres. They are in the infrastructure crate's runner because they put the application's
//! steps, in `application/support/`, in front of what the infrastructure stands up behind them, in
//! `infrastructure/support/postgres/postgres_accounts.rs`, which only the infrastructure may name;
//! this puts the two together and defines no steps of its own. Asking for the recent results has
//! its own steps in `application/support/tournaments/websites/listing_recent_results.rs`, and what
//! was answered is said in those every list of a website's tournaments shares, in
//! `listing_tournaments_of_website.rs`; the players, competitions and games are put in through the
//! domain, in `asking_games.rs`, so that the list does not wait on the operations that add them;
//! archiving a tournament is in `archiving_tournaments.rs`, and the steps every feature about
//! tournaments shares are in `tournaments.rs`. Not a harness of cargo's: cucumber reads the feature
//! and calls them, and there are no tests besides (`AI.md` section 1).

/// What the runner carries out of these steps: `recent_results.feature`, over Postgres, as every steps file of the
/// accounts' world's is (`over_postgres.rs`).
pub fn carried_out() -> crate::runner::Carried {
    crate::over_postgres::accounts(
        "specs/application/operations/tournaments/websites/recent_results.feature",
    )
}
