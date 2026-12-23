//! The steps of `players_of_competition.feature`, carried out against the application's tournaments
//! over Postgres. They are in the infrastructure crate's runner because they put the application's
//! steps, in `application/support/`, in front of what the infrastructure stands up behind them, in
//! `infrastructure/support/postgres/postgres_accounts.rs`, which only the infrastructure may name;
//! this puts the two together and defines no steps of its own. Listing a competition's players has
//! its own steps in `application/support/competitions/listing_competition_players.rs`. What is done
//! to a competition's players before they are listed is each operation's own: entering one, and who
//! a competition has, in `entering_players.rs`; moving one, in `moving_competition_players.rs`,
//! with the way to move written as moving a team writes it, in `moving_teams.rs`; withdrawing one,
//! in `withdrawing_competition_players.rs`; and changing what one carries forward, in
//! `changing_carry_forwards.rs`. Games are not yet operations, so a game is made, and set aside, as
//! asking the games makes one, in `asking_games.rs`. The competition a request asks about is found
//! as correcting one finds it, in `updating_competitions.rs`, and the player named as every request
//! about a competition's player finds them, in `competition_requests.rs`. Beside them are adding
//! blocks' in `adding_blocks.rs`, knockouts' in `adding_knockouts.rs`, and what every feature about
//! adding a competition shares in `adding_competitions.rs`; adding players' in `adding_players.rs`,
//! archiving them in `archiving_players.rs`, restoring them in `restoring_players.rs` and
//! correcting them in `updating_players.rs`; archiving competitions' in
//! `archiving_competitions.rs`, and tournaments' in `archiving_tournaments.rs`; the tournament a
//! request names, in `team_requests.rs`; and what every feature about tournaments shares, the
//! tournament asked about among it, in `application/support/tournaments.rs`. Not a harness of
//! cargo's: cucumber reads the feature and calls them, and there are no tests besides (`AI.md`
//! section 1).

/// What the runner carries out of these steps: `players_of_competition.feature`, over Postgres, as every steps file of the
/// accounts' world's is (`over_postgres.rs`).
pub fn carried_out() -> crate::runner::Carried {
    crate::over_postgres::accounts(
        "specs/application/operations/competitions/players_of_competition.feature",
    )
}
