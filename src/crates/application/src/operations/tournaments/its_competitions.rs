//! A tournament's competitions: blocks, knockouts, Swisses and tests added, updated, archived,
//! restored and moved, and what their games, standings and placings are.

pub mod add_block;
pub mod add_knockout;
pub mod add_losers_knockout;
pub mod add_swiss;
pub mod add_test;
pub mod archive_competition;
pub mod change_competition_kind;
pub mod competition_games;
pub mod competition_standings;
pub mod competitions_of_tournament;
pub mod games_of_tournament;
pub mod games_that_count;
pub mod games_to_tell;
pub mod knockout_play_of_kept;
pub mod move_competition;
pub mod outcome_of_match;
pub mod placings_of_block;
pub mod restore_competition;
pub mod standings_of_block;
pub mod standings_of_swiss;
pub mod team_standings;
pub mod test_operations;
pub mod tournament_rankings;
pub mod update_block;
pub mod update_knockout;
pub mod update_swiss;
pub mod update_test;
