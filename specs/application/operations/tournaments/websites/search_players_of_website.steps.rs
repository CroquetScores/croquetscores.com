//! The steps of `search_players_of_website.feature`, carried out against the application's
//! tournaments over Postgres. They are in the infrastructure crate's runner because they put the
//! application's steps, in `application/support/`, in front of what the infrastructure stands up
//! behind them, in `infrastructure/support/postgres/postgres_accounts.rs`, which only the
//! infrastructure may name; this puts the two together and defines no steps of its own. Searching
//! for players has its own step in
//! `application/support/tournaments/websites/searching_players_of_websites.rs`, and what it found
//! is asked in the words of a search of everything, in
//! `application/support/tournaments/websites/searching.rs`; who is searched for is put in by the
//! steps of the operations that add, change, archive and restore them, each in its own file beside
//! those, and those every feature about tournaments shares are in `tournaments.rs`. Not a harness
//! of cargo's: cucumber reads the feature and calls them, and there are no tests besides (`AI.md`
//! section 1).

/// What the runner carries out of these steps: `search_players_of_website.feature`, over Postgres, as every steps file of the
/// accounts' world's is (`over_postgres.rs`).
pub fn carried_out() -> crate::runner::Carried {
    crate::over_postgres::accounts(
        "specs/application/operations/tournaments/websites/search_players_of_website.feature",
    )
}
