//! The steps of `competition_names_of_website.feature`, carried out against the application's
//! tournaments over Postgres. They are in the infrastructure crate's runner because they put the
//! application's steps, in `application/support/`, in front of what the infrastructure stands up
//! behind them, in `infrastructure/support/postgres/postgres_accounts.rs`, which only the
//! infrastructure may name; this puts the two together and defines no steps of its own. Asking for
//! the names has its own steps in
//! `application/support/tournaments/websites/listing_competition_names_of_website.rs`, and what it
//! answered is asked about by those of the names of a website's tournaments, in
//! `listing_tournament_names_of_website.rs`. The competitions named are put in by the steps of the
//! operations that add, archive and restore them, each in its own file beside those, and those
//! every feature about tournaments shares are in `tournaments.rs`. Not a harness of cargo's:
//! cucumber reads the feature and calls them, and there are no tests besides (`AI.md` section 1).

/// What the runner carries out of these steps: `competition_names_of_website.feature`, over Postgres, as every steps file of the
/// accounts' world's is (`over_postgres.rs`).
pub fn carried_out() -> crate::runner::Carried {
    crate::over_postgres::accounts(
        "specs/application/operations/tournaments/websites/competition_names_of_website.feature",
    )
}
