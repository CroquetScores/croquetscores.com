//! The steps of `events_of_tournament.feature`, carried out against the application's tournaments
//! over Postgres. They are in the infrastructure crate's runner because they put the application's
//! steps, in `application/support/`, in front of what the infrastructure stands up behind them, in
//! `infrastructure/support/postgres/postgres_accounts.rs`, which only the infrastructure may name;
//! this puts the two together and defines no steps of its own. Reading the events' own steps are in
//! `application/support/tournaments/itself/reading_tournament_events.rs`; what was done to the
//! tournament's competitions is done through the domain, by the steps of asking the games
//! (`application/support/ports/tournaments/asking_games.rs`, which ask `adding_competitions.rs`
//! which round is which), and commentaries and manager notes are started and added by their own
//! operations' steps, which ask `starting_commentaries.rs` and `adding_manager_notes.rs` to make
//! their requests. Not a harness of cargo's: cucumber reads the feature and calls them, and there
//! are no tests besides (`AI.md` section 1).

/// What the runner carries out of these steps: `events_of_tournament.feature`, over Postgres, as every steps file of the
/// accounts' world's is (`over_postgres.rs`).
pub fn carried_out() -> crate::runner::Carried {
    crate::over_postgres::accounts(
        "specs/application/operations/tournaments/itself/events_of_tournament.feature",
    )
}
