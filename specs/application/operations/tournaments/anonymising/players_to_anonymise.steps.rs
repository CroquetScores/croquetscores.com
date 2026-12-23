//! The steps of `players_to_anonymise.feature`, carried out against the application's tournaments
//! over Postgres. They are in the infrastructure crate's runner because they put the application's
//! steps, in `application/support/`, in front of what the infrastructure stands up behind them, in
//! `infrastructure/support/postgres/postgres_accounts.rs`, which only the infrastructure may name;
//! this puts the two together and defines no steps of its own. Finding the players to anonymise,
//! and anonymising those found, have their steps in
//! `application/support/tournaments/anonymising/anonymising_players.rs`; who is found is put in by
//! the steps of the operations that add and archive them, each in its own file beside it. Not a
//! harness of cargo's: cucumber reads the feature and calls them, and there are no tests besides
//! (`AI.md` section 1).

/// What the runner carries out of these steps: `players_to_anonymise.feature`, over Postgres, as every steps file of the
/// accounts' world's is (`over_postgres.rs`).
pub fn carried_out() -> crate::runner::Carried {
    crate::over_postgres::accounts(
        "specs/application/operations/tournaments/anonymising/players_to_anonymise.feature",
    )
}
