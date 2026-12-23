//! The steps of `tournaments_changed_year.feature`, carried out against the application's
//! tournaments over Postgres. They are in the infrastructure crate's runner because they put the
//! application's steps, in `application/support/`, in front of what the infrastructure stands up
//! behind them, in `infrastructure/support/postgres/postgres_accounts.rs`, which only the
//! infrastructure may name; this puts the two together and defines no steps of its own. Asking for
//! the tournaments that changed year has its own steps in
//! `application/support/tournaments/itself/listing_tournaments_changed_year.rs`, and what the page
//! says besides its tournaments, and what the scenario says of the moment and the size of a page,
//! are said in those of a year's tournaments for an app, in `listing_tournaments_for_apps.rs`, with
//! those every list of a website's tournaments shares in `listing_tournaments_of_website.rs`;
//! tournaments are archived by the steps of `archiving_tournaments.rs`, and those every feature
//! about tournaments shares, moving and renaming one among them, are in `tournaments.rs`. Not a
//! harness of cargo's: cucumber reads the feature and calls them, and there are no tests besides
//! (`AI.md` section 1).

/// What the runner carries out of these steps: `tournaments_changed_year.feature`, over Postgres, as every steps file of the
/// accounts' world's is (`over_postgres.rs`).
pub fn carried_out() -> crate::runner::Carried {
    crate::over_postgres::accounts(
        "specs/application/operations/tournaments/itself/tournaments_changed_year.feature",
    )
}
