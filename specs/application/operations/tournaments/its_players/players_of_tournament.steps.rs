//! The steps of `players_of_tournament.feature`, carried out against the application's tournaments
//! over Postgres. They are in the infrastructure crate's runner because they put the application's
//! steps, in `application/support/`, in front of what the infrastructure stands up behind them, in
//! `infrastructure/support/postgres/postgres_accounts.rs`, which only the infrastructure may name;
//! this puts the two together and defines no steps of its own. Listing a tournament's players has
//! its own steps in `application/support/tournaments/its_players/listing_players.rs`; what is done
//! to the players and the competitions before they are listed is in the support of each operation
//! that does it, and the games played in `asking_games.rs`. Not a harness of cargo's: cucumber
//! reads the feature and calls them, and there are no tests besides (`AI.md` section 1).

/// What the runner carries out of these steps: `players_of_tournament.feature`, over Postgres, as every steps file of the
/// accounts' world's is (`over_postgres.rs`).
pub fn carried_out() -> crate::runner::Carried {
    crate::over_postgres::accounts(
        "specs/application/operations/tournaments/its_players/players_of_tournament.feature",
    )
}
