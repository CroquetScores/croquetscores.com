//! The steps of `restore_competition.feature`, carried out against the application's tournaments
//! over Postgres. They are in the infrastructure crate's runner because they put the application's
//! steps, in `application/support/`, in front of what the infrastructure stands up behind them, in
//! `infrastructure/support/postgres/postgres_accounts.rs`, which only the infrastructure may name;
//! this puts the two together and defines no steps of its own. Restoring a competition has its own
//! steps in `application/support/tournaments/its_competitions/restoring_competitions.rs`, archiving
//! one and asking whether one is archived are in `archiving_competitions.rs`, and both find the
//! competition they ask about as correcting one does, in `updating_competitions.rs`. Beside them
//! are adding blocks' in `adding_blocks.rs`, knockouts' in `adding_knockouts.rs`, and losers
//! knockouts', with who is in each place of a knockout, in `adding_losers_knockouts.rs`, and what
//! every feature about adding a competition shares in `adding_competitions.rs`; archiving teams' in
//! `archiving_teams.rs`, and tournaments' in `archiving_tournaments.rs`; the players, teams, tests,
//! entries and games made through the domain, in `asking_games.rs`; the tournament a request asks
//! about, in `team_requests.rs`; and what every feature about tournaments shares in
//! `application/support/tournaments.rs`. Not a harness of cargo's: cucumber reads the feature and
//! calls them, and there are no tests besides (`AI.md` section 1).

/// What the runner carries out of these steps: `restore_competition.feature`, over Postgres, as every steps file of the
/// accounts' world's is (`over_postgres.rs`).
pub fn carried_out() -> crate::runner::Carried {
    crate::over_postgres::accounts(
        "specs/application/operations/tournaments/its_competitions/restore_competition.feature",
    )
}
