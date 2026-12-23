//! The steps of `public_commentaries_of_tournament.feature`, carried out against the application's
//! tournaments over Postgres. They are in the infrastructure crate's runner because they put the
//! application's steps, in `application/support/`, in front of what the infrastructure stands up
//! behind them, in `infrastructure/support/postgres/postgres_accounts.rs`, which only the
//! infrastructure may name; this puts the two together and defines no steps of its own. Reading a
//! tournament's commentaries has its own steps in
//! `application/support/tournaments/public_pages/reading_public_commentaries.rs`, and what every
//! public page says of its tournament is in `reading_tournament_pages.rs`. Beside them are
//! registering and confirming accounts' in `registering.rs` and `confirming.rs`, which forgets them
//! too; changing an account's name in `changing_name.rs`; starting commentaries and adding comments
//! in `commentaries.rs`; adding and editing manager notes in `manager_notes.rs`; adding blocks' in
//! `adding_blocks.rs`, with what every competition added shares in `adding_competitions.rs`;
//! archiving tournaments' in `archiving_tournaments.rs`; and what every feature about tournaments
//! shares in `application/support/tournaments.rs`. The rest are there because those name them. Not
//! a harness of cargo's: cucumber reads the feature and calls them, and there are no tests besides
//! (`AI.md` section 1).

/// What the runner carries out of these steps: `public_commentaries_of_tournament.feature`, over Postgres, as every steps file of the
/// accounts' world's is (`over_postgres.rs`).
pub fn carried_out() -> crate::runner::Carried {
    crate::over_postgres::accounts(
        "specs/application/operations/tournaments/public_pages/public_commentaries_of_tournament.feature",
    )
}
