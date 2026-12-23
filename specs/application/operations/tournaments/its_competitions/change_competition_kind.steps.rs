//! The steps of `change_competition_kind.feature`, carried out against the application's
//! tournaments over Postgres. They are in the infrastructure crate's runner because they put the
//! application's steps, in `application/support/`, in front of what the infrastructure stands up
//! behind them, in `infrastructure/support/postgres/postgres_accounts.rs`, which only the
//! infrastructure may name; this puts the two together and defines no steps of its own. Changing a
//! competition's kind has its own steps in
//! `application/support/tournaments/its_competitions/changing_competition_kinds.rs`, and shares
//! those of correcting any competition in `updating_competitions.rs` and a knockout in
//! `updating_knockouts.rs`; the players, entries and games made through the domain are in
//! `asking_games.rs` and `entering_players.rs`. Not a harness of cargo's: cucumber reads the
//! feature and calls them, and there are no tests besides (`AI.md` section 1).

/// What the runner carries out of these steps: `change_competition_kind.feature`, over Postgres, as every steps file of the
/// accounts' world's is (`over_postgres.rs`).
pub fn carried_out() -> crate::runner::Carried {
    crate::over_postgres::accounts(
        "specs/application/operations/tournaments/its_competitions/change_competition_kind.feature",
    )
}
