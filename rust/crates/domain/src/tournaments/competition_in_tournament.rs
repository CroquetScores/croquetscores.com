//! What a tournament holds of each of its competitions: a reference to it, its shape, and how
//! it is played and counted. The competition itself, with its players and its games, is kept in
//! a stream of its own.

use crate::events::Maybe;
use crate::tournaments::competition_id::CompetitionId;
use crate::tournaments::competition_reference::CompetitionReference;
use crate::tournaments::value_objects::best_of::BestOf;
use crate::tournaments::value_objects::knockout_draw::KnockoutDraw;
use crate::tournaments::value_objects::rounds::Rounds;
use crate::tournaments::value_objects::tie_break::TieBreak;

/// How a competition is played and counted, which each of a tournament's competitions says for
/// itself, since one tournament can hold both a handicap block and a level one.
#[derive(Debug, Clone, PartialEq)]
pub struct CompetitionRules {
    /// Whether it is played with handicaps.
    pub handicap: bool,
    /// Whether a game in it can be drawn. A knockout's cannot, whatever this says.
    pub draws_allowed: bool,
    /// Whether its results count towards the world rankings.
    pub world_rankings: bool,
    /// The most hoops a game is played to, or nothing where there is no most. As kept, which
    /// the old site does not ask to be a whole number of hoops.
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
