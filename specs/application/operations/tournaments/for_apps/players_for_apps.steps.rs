//! The steps of `players_for_apps.feature`, carried out against the application's tournaments
//! over Postgres. They are in the infrastructure crate's runner because they put the
//! application's steps, in `application/support/`, in front of what the infrastructure stands up
//! behind them, in `infrastructure/support/postgres/postgres_accounts.rs`, which only the
//! infrastructure may name; this puts the two together and defines no steps of its own. Asking for
//! the players of a competition for apps has its own steps in
//! `application/support/tournaments/for_apps/asking_for_players_for_apps.rs`, which finds a player
//! by their place as `reading_tournament_pages.rs` does. The rest are the steps
//! `games_for_apps.steps.rs` brings together, for the same reasons. Not a harness of cargo's:
//! cucumber reads the feature and calls them, and there are no tests besides (`AI.md` section 1).

/// What the runner carries out of these steps: `players_for_apps.feature`, over Postgres, as every steps file of the
/// accounts' world's is (`over_postgres.rs`).
pub fn carried_out() -> crate::runner::Carried {
    crate::over_postgres::accounts(
        "specs/application/operations/tournaments/for_apps/players_for_apps.feature",
    )
}
