//! The steps of `test_control.feature` that give the site tournaments and what they hold: blocks,
//! players, games, teams, tests, knockouts, managers, scorers and notes, and what the control tells
//! of them.

// The steps, a module for each part of a tournament.
#[path = "tournaments/in_the_block.rs"]
mod in_the_block;
#[path = "tournaments/knockouts_and_swisses.rs"]
mod knockouts_and_swisses;
#[path = "tournaments/managers.rs"]
mod managers;
#[path = "tournaments/page_and_notes.rs"]
mod page_and_notes;
#[path = "tournaments/players.rs"]
mod players;
#[path = "tournaments/teams.rs"]
mod teams;
#[path = "tournaments/tournaments_made.rs"]
mod tournaments_made;
#[path = "tournaments/what_the_control_tells.rs"]
mod what_the_control_tells;
