//! The steps of `change_team_player_world_ranking_name.feature`, carried out against the
//! application's tournaments over Postgres. They are in the infrastructure crate's runner because
//! they put the application's steps, in `application/support/`, in front of what the infrastructure
//! stands up behind them, in `infrastructure/support/postgres/postgres_accounts.rs`, which only the
//! infrastructure may name; this puts the two together and defines no steps of its own. Changing a
//! team player's world ranking name has its own steps in
//! `application/support/tournaments/its_teams/changing_team_player_world_ranking_names.rs`, and
//! says what the name is to be with changing a tournament player's, in
//! `changing_world_ranking_names.rs`. Beside them are adding a tournament's players' in
//! `adding_players.rs`; adding a team's players' in `adding_team_players.rs`, and archiving them in
//! `archiving_team_players.rs`; adding teams' in `adding_teams.rs`, and archiving them in
//! `archiving_teams.rs`; archiving tournaments' in `archiving_tournaments.rs`; what every request
//! about a team shares in `team_requests.rs`, and every request about a team's player in
//! `team_player_requests.rs`; and what every feature about tournaments shares in
//! `application/support/tournaments.rs`. Not a harness of cargo's: cucumber reads the feature and
//! calls them, and there are no tests besides (`AI.md` section 1).

/// What the runner carries out of these steps: `change_team_player_world_ranking_name.feature`, over Postgres, as every steps file of the
/// accounts' world's is (`over_postgres.rs`).
pub fn carried_out() -> crate::runner::Carried {
    crate::over_postgres::accounts(
        "specs/application/operations/tournaments/its_teams/change_team_player_world_ranking_name.feature",
    )
}
