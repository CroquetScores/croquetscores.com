//! The steps of `archive_team_player.feature`, carried out against the application's tournaments
//! over Postgres. They are in the infrastructure crate's runner because they put the application's
//! steps, in `application/support/`, in front of what the infrastructure stands up behind them, in
//! `infrastructure/support/postgres/postgres_accounts.rs`, which only the infrastructure may name;
//! this puts the two together and defines no steps of its own. Archiving a team's player has its
//! own steps in `application/support/tournaments/its_teams/archiving_team_players.rs`. Beside them
//! are adding a tournament's players' in `adding_players.rs`, which describe a player; adding a
//! team's players' in `adding_team_players.rs`; adding teams' in `adding_teams.rs`, and archiving
//! them in `archiving_teams.rs`; archiving tournaments' in `archiving_tournaments.rs`; what every
//! request about a team shares in `team_requests.rs`, and every request about a team's player in
//! `team_player_requests.rs`; making a test and its games directly in `asking_games.rs`; and what
//! every feature about tournaments shares in `application/support/tournaments.rs`. Not a harness of
//! cargo's: cucumber reads the feature and calls them, and there are no tests besides (`AI.md`
//! section 1).

/// What the runner carries out of these steps: `archive_team_player.feature`, over Postgres, as every steps file of the
/// accounts' world's is (`over_postgres.rs`).
pub fn carried_out() -> crate::runner::Carried {
    crate::over_postgres::accounts(
        "specs/application/operations/tournaments/its_teams/archive_team_player.feature",
    )
}
