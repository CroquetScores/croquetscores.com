//! The steps of `archive_player.feature`, carried out against the application's tournaments over
//! Postgres. They are in the infrastructure crate's runner because they put the application's
//! steps, in `application/support/`, in front of what the infrastructure stands up behind them, in
//! `infrastructure/support/postgres/postgres_accounts.rs`, which only the infrastructure may name;
//! this puts the two together and defines no steps of its own. Archiving a tournament's player has
//! its own steps in `application/support/tournaments/its_players/archiving_players.rs`; adding and
//! entering players and adding competitions are in their own steps, the games played are made in
//! `asking_games.rs`, and what was recorded of a competition is said in
//! `archiving_team_players.rs`. Not a harness of cargo's: cucumber reads the feature and calls
//! them, and there are no tests besides (`AI.md` section 1).

/// What the runner carries out of these steps: `archive_player.feature`, over Postgres, as every steps file of the
/// accounts' world's is (`over_postgres.rs`).
pub fn carried_out() -> crate::runner::Carried {
    crate::over_postgres::accounts(
        "specs/application/operations/tournaments/its_players/archive_player.feature",
    )
}
