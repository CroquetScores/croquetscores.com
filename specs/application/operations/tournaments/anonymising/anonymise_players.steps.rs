//! The steps of `anonymise_players.feature`, carried out against the application's tournaments
//! over Postgres. They are in the infrastructure crate's runner because they put the application's
//! steps, in `application/support/`, in front of what the infrastructure stands up behind them, in
//! `infrastructure/support/postgres/postgres_accounts.rs`, which only the infrastructure may name,
//! and the store behind them rewrites a player's events as the site's does; this puts the two
//! together and defines no steps of its own. Anonymising players has its own steps in
//! `application/support/tournaments/anonymising/anonymising_players.rs`; the rest are those of the
//! tournaments, players, games and pages the feature reads back. Not a harness of cargo's: cucumber
//! reads the feature and calls them, and there are no tests besides (`AI.md` section 1).

/// What the runner carries out of these steps: `anonymise_players.feature`, over Postgres, as every steps file of the
/// accounts' world's is (`over_postgres.rs`).
pub fn carried_out() -> crate::runner::Carried {
    crate::over_postgres::accounts(
        "specs/application/operations/tournaments/anonymising/anonymise_players.feature",
    )
}
