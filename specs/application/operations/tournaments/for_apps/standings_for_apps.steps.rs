//! The steps of `standings_for_apps.feature`, carried out against the application's tournaments
//! over Postgres. They are in the infrastructure crate's runner because they put the application's
//! steps, in `application/support/`, in front of what the infrastructure stands up behind them, in
//! `infrastructure/support/postgres/postgres_accounts.rs`, which only the infrastructure may name;
//! this puts the two together and defines no steps of its own. Asking for the standings has its own
//! steps in `application/support/tournaments/for_apps/reading_standings_for_apps.rs`, and what was
//! answered is kept as `reading_tournament_pages.rs` keeps a page. Beside them are adding a
//! tournament's players' in `adding_players.rs`; adding blocks' in `adding_blocks.rs`, knockouts'
//! in `adding_knockouts.rs` and Swisses' in `adding_swisses.rs`, with what every competition added
//! shares in `adding_competitions.rs`; archiving tournaments' in `archiving_tournaments.rs`;
//! entering and withdrawing players, and playing and archiving games, all directly, in
//! `asking_games.rs`; and what every feature about tournaments shares in
//! `application/support/tournaments.rs`. The rest are included because those name them. Not a
//! harness of cargo's: cucumber reads the feature and calls them, and there are no tests besides
//! (`AI.md` section 1).

/// What the runner carries out of these steps: `standings_for_apps.feature`, over Postgres, as every steps file of the
/// accounts' world's is (`over_postgres.rs`).
pub fn carried_out() -> crate::runner::Carried {
    crate::over_postgres::accounts(
        "specs/application/operations/tournaments/for_apps/standings_for_apps.feature",
    )
}
