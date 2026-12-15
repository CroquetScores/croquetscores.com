//! What a tournament holds of each of its competitions: a reference to it, its shape, and how
//! it is played and counted. The competition itself, with its players and its games, is kept in
//! a stream of its own.

use super::CompetitionReference;
use crate::events::Maybe;
use crate::read_only_date::ReadOnlyDate;
use crate::tournaments::competition::CompetitionId;
use crate::tournaments::team::TeamId;
use crate::tournaments::value_objects::best_of::BestOf;
use crate::tournaments::value_objects::expected_matches::ExpectedMatches;
use crate::tournaments::value_objects::knockout_draw::KnockoutDraw;
use crate::tournaments::value_objects::rounds::Rounds;
use crate::tournaments::value_objects::test_group::TestGroup;
use crate::tournaments::value_objects::tie_break::TieBreak;

/// How a competition is played and counted, which each of a tournament's competitions says for
/// itself, since one tournament can hold both a handicap block and a level one.
#[derive(Debug, Clone, PartialEq)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "a field to each rule a competition says for itself, as its events keep them"
)]
pub struct CompetitionRules {
    /// Whether it is played with handicaps.
    pub handicap: bool,
    /// Whether a game in it can be drawn. A knockout's cannot, whatever this says.
    pub draws_allowed: bool,
    /// Whether its results count towards the world rankings.
    pub world_rankings: bool,
    /// The most hoops a game is played to, or nothing where there is no most. As kept, which
    /// is not asked to be a whole number of hoops.
    pub maximum_hoops: Option<f64>,
    /// Whether it is played as Advantage Golf Croquet, where the two players of a game have
    /// different targets and a game is decided by each one's scoring fraction rather than by
    /// hoops.
    pub advantage: bool,
}

/// What adding or updating a competition says of its rules. Each may be left unsaid, and what it
/// is then is the tournament's to decide, as it is for a tournament's own.
#[derive(Debug, Clone, Default)]
pub struct CompetitionRulesSaid {
    /// Whether it is played with handicaps.
    pub handicap: Option<bool>,
    /// Whether a game in it can be drawn.
    pub draws_allowed: Option<bool>,
    /// Whether its results count towards the world rankings.
    pub world_rankings: Option<bool>,
    /// A number, or nothing to say there is no most. Left unsaid is the usual for the sport.
    pub maximum_hoops: Maybe<f64>,
    /// Left unsaid, it is not Advantage.
    pub advantage: Option<bool>,
}

impl CompetitionRulesSaid {
    /// All of what `rules` are, said again.
    #[must_use]
    pub fn of(rules: &CompetitionRules) -> Self {
        Self {
            handicap: Some(rules.handicap),
            draws_allowed: Some(rules.draws_allowed),
            world_rankings: Some(rules.world_rankings),
            maximum_hoops: rules.maximum_hoops.map_or(Maybe::Null, Maybe::Value),
            advantage: Some(rules.advantage),
        }
    }
}

/// The round of a knockout, the first being 0, whose losers fill another.
#[derive(Debug, Clone, PartialEq)]
pub struct LosersOf {
    /// The knockout whose losers they are.
    pub competition_id: CompetitionId,
    /// The round, as it was kept.
    pub round: f64,
}

/// What each kind of competition is besides what every competition is.
#[derive(Debug, Clone, PartialEq)]
pub enum CompetitionShape {
    /// A group of players who each play the others, ranked by what they win.
    Block {
        /// What each match is the best of.
        best_of: BestOf,
        /// How many times each pair of players meet.
        rounds: Rounds,
        /// How its players level on matches won are told apart.
        tie_break: TieBreak,
    },
    /// Players knocked out round by round.
    Knockout {
        /// How many places it has and what each round is the best of.
        draw: KnockoutDraw,
        /// Set where the knockout's players are the losers of a round of another knockout,
        /// put there as the matches are decided, not by hand.
        losers_of: Option<LosersOf>,
    },
    /// Players drawn each round against somebody who has done about as well.
    Swiss {
        /// What each match is the best of.
        best_of: BestOf,
    },
    /// A meeting of two of a tournament's teams, played over the days from `starts` to
    /// `finishes`, made of games between a player of each. Its name is its teams' short names,
    /// so it is not kept here.
    Test {
        /// The team it is first between, whose short name comes first in its name.
        first_team: TeamId,
        /// The team it is second between.
        second_team: TeamId,
        /// The first day it is played on, as the moment of its midnight in UTC.
        starts: ReadOnlyDate,
        /// The last day it is played on, as the moment of its midnight in UTC.
        finishes: ReadOnlyDate,
        /// How many matches it is expected to have.
        expected_matches: ExpectedMatches,
        /// What each match is the best of.
        best_of: BestOf,
        /// The group it is played in, if it is in one.
        group: Option<TestGroup>,
    },
}

/// The kind a block, a knockout or a Swiss is to be made, with the shape it is to have: what
/// changing a competition's kind says. A test is not one of them, since it is between teams and
/// has a shape of its own.
#[derive(Debug, Clone, PartialEq)]
pub enum KindToMake {
    /// A block, the best of `best_of`, played in `rounds`, going by `tie_break` or by what a block
    /// goes by unless it is told otherwise where none is said.
    Block {
        /// What each match is the best of.
        best_of: BestOf,
        /// How many times each pair of players meet.
        rounds: Rounds,
        /// How its players level on matches won are told apart, where it is said.
        tie_break: Option<TieBreak>,
    },
    /// A knockout with a draw of `draw`'s shape.
    Knockout {
        /// How many places it has and what each round is the best of.
        draw: KnockoutDraw,
    },
    /// A Swiss, the best of `best_of`.
    Swiss {
        /// What each match is the best of.
        best_of: BestOf,
    },
}

/// What is said of a test when it is added or updated, each as the tournament is asked for it.
#[derive(Debug, Clone)]
pub struct TestDetails<'a> {
    /// The team it is first between.
    pub first_team: &'a TeamId,
    /// The team it is second between.
    pub second_team: &'a TeamId,
    /// The day it starts on: only the day is kept.
    pub starts: ReadOnlyDate,
    /// The day it finishes on: only the day is kept.
    pub finishes: ReadOnlyDate,
    /// How many matches it is expected to have.
    pub expected_matches: ExpectedMatches,
    /// What each match is the best of.
    pub best_of: BestOf,
    /// The group it is played in, if it is in one.
    pub group: Option<TestGroup>,
    /// How it is played and counted, as said. Unsaid, each rule takes its default.
    pub rules: Option<&'a CompetitionRulesSaid>,
}

/// What has been played in a test, which is the test's to keep and so is asked of whatever is
/// asking. A match is started once its two players have a game in use, and an archived game
/// starts none.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TestPlayed {
    /// How many of its matches have started.
    pub matches_started: u64,
    /// The most games in use any two of its players have played.
    pub most_games_between_two: u64,
    /// Whether it has any game kept, archived or withdrawn among them: whether it may still be
    /// switched to or from Advantage, since a game of one is kept as a scoring fraction and a game
    /// of the other as typed points.
    pub has_games: bool,
}

/// One of a tournament's competitions: its reference, its shape, and its rules.
#[derive(Debug, Clone)]
pub struct CompetitionInTournament {
    /// What the tournament knows of it.
    pub reference: CompetitionReference,
    /// What kind it is.
    pub shape: CompetitionShape,
    /// How it is played and counted.
    pub rules: CompetitionRules,
}

/// What has been played in a knockout, by round, the first being 0: those with a match won by
/// playing it, and those with any game in use. Not the tournament's to know, so whatever asks
/// says.
#[derive(Debug, Clone, Default)]
pub struct KnockoutRoundsPlayed {
    /// The rounds with a match won by playing it.
    pub rounds_with_decided_match: Vec<u64>,
    /// The rounds with any game in use.
    pub rounds_with_games: Vec<u64>,
}
