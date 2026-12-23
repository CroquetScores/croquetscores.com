//! The steps of `tournament_fingerprints.feature`, carried out against the application's
//! tournaments over Postgres. They are in the infrastructure crate's runner because they put the
//! application's steps, in `application/support/`, in front of what the infrastructure stands up
//! behind them, in `infrastructure/support/postgres/postgres_accounts.rs`, which only the
//! infrastructure may name; this puts the two together and defines no steps of its own. Asking for
//! the fingerprints has its own steps in
//! `application/support/tournaments/itself/asking_for_tournament_fingerprints.rs`. Beside them are
//! archiving tournaments' in `archiving_tournaments.rs` and restoring them in
//! `restoring_tournaments.rs`; adding players' in `adding_players.rs`; adding a manager's note in
//! `manager_notes.rs`; adding blocks' in `adding_blocks.rs`, with what every feature about adding a
//! competition shares in `adding_competitions.rs`; entering a player in a competition in
//! `entering_players.rs`, which finds the competition as correcting one does, in
//! `updating_competitions.rs`, the tournament asked about as `team_requests.rs` does, and a player
//! written as the scenario says as `changing_world_ranking_names.rs` does; and what every feature
//! about tournaments shares in `application/support/tournaments.rs`. Not a harness of cargo's:
//! cucumber reads the feature and calls them, and there are no tests besides (`AI.md` section 1).

/// What the runner carries out of these steps: `tournament_fingerprints.feature`, over Postgres, as every steps file of the
/// accounts' world's is (`over_postgres.rs`).
pub fn carried_out() -> crate::runner::Carried {
    crate::over_postgres::accounts(
        "specs/application/operations/tournaments/itself/tournament_fingerprints.feature",
    )
}
