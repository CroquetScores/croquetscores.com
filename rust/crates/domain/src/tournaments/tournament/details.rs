//! What a tournament is created or updated with, as its managers say it.

use crate::read_only_date::ReadOnlyDate;
use crate::tournaments::value_objects::country::Country;
use crate::tournaments::value_objects::sport::Sport;
use crate::tournaments::value_objects::tournament_format::TournamentFormat;
use crate::tournaments::value_objects::tournament_name::TournamentName;
use crate::tournaments::value_objects::tournament_subtitle::TournamentSubtitle;

/// What creating a tournament says, and updating it says again. Its region, if it has one, is
/// given by its code and found among its country's, so that a region of another country is the
/// tournament's to refuse. National, international and whether a level test is drawn may each
/// be left unsaid, and what a tournament is when they are is its own to decide.
#[derive(Debug, Clone)]
pub struct TournamentDetails<'a> {
    /// What it is called.
    pub name: &'a TournamentName,
    /// When it starts.
    pub starts: ReadOnlyDate,
    /// When it finishes.
    pub finishes: ReadOnlyDate,
    /// How it is played.
    pub format: TournamentFormat,
    /// What it is played at.
    pub sport: Sport,
    /// The country it is played in.
    pub country: &'a Country,
    /// The code of the region of that country it is played in, if any.
    pub region: Option<&'a str>,
    /// What is said beneath its name, if anything.
    pub subtitle: Option<&'a TournamentSubtitle>,
    /// Whether a test level on matches is drawn, where that is said.
    pub level_tests_drawn: Option<bool>,
    /// Whether it is a national event, where that is said.
    pub national: Option<bool>,
    /// Whether it is an international event, where that is said.
    pub international: Option<bool>,
}

// Everything a tournament is apart from who runs it, as the last creating or updating left it.
