//! The steps of `start_commentary.feature`, carried out against the application's tournaments over
//! Postgres. They are in the infrastructure crate's runner because they put the application's
//! steps, in `application/support/`, in front of what the infrastructure stands up behind them, in
//! `infrastructure/support/postgres/postgres_accounts.rs`, which only the infrastructure may name;
//! this puts the two together and defines no steps of its own. Starting a commentary's own steps
//! are in `application/support/tournaments/its_commentaries/starting_commentaries.rs`, and those
//! every feature about commentaries shares in `application/support/commentaries/commentaries.rs`,
//! and those every feature about tournaments shares in `application/support/tournaments.rs`. Not a
//! harness of cargo's: cucumber reads the feature and calls them, and there are no tests besides
//! (`AI.md` section 1).

/// What the runner carries out of these steps: `start_commentary.feature`, over Postgres, as every steps file of the
/// accounts' world's is (`over_postgres.rs`).
pub fn carried_out() -> crate::runner::Carried {
    crate::over_postgres::accounts(
        "specs/application/operations/tournaments/its_commentaries/start_commentary.feature",
    )
}
