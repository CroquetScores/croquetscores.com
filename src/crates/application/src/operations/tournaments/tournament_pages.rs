//! What the public pages of a tournament ask of the read models, so that a page asks the events
//! nothing. The application names what it asks; the infrastructure keeps the answer.

use std::collections::HashMap;

use async_trait::async_trait;

use crate::failure::Failure;
use crate::operations::tournaments::tournament_for_readers::CompetitionOfTournament;

/// A tournament as every page of it knows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TournamentOfPage {
    /// Its id, as it is written.
    pub id: String,
    /// The host of the website it is on.
    pub website: String,
    /// What it is called.
    pub name: String,
    /// Its subtitle, in Markdown, or nothing where it has none.
    pub subtitle: Option<String>,
    /// Where it is found now, as "2026/ac/spring-open".
    pub address: String,
    /// Whether it is archived.
    pub archived: bool,
    /// Its sport, by its code, as "ac".
    pub sport: String,
    /// The country it is played in, by its code, as "au".
    pub country: String,
    /// The first day it is played, written "2026-03-12".
    pub starts: String,
    /// The last day it is played, written the same way.
    pub finishes: String,
    /// The competitions in use, in its order, for its section bar.
    pub competitions: Vec<CompetitionOfTournament>,
    /// Its format by its name, as "Teams", which says whether it is played by teams, or nothing
    /// where the read models were made before it was kept: only the pages that need it refuse for
    /// want of it.
    pub format: Option<String>,
    /// Whether a test level on matches is drawn and not decided by nets.
    pub level_tests_drawn: bool,
}

/// A player of a tournament, as its players' pages list them and lead to them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlayerOfTournamentPage {
    /// Their id, as it is written.
    pub player_id: String,
    /// What the tournament calls them now.
    pub name: String,
    /// What the world rankings know them by, which is their name where none was given.
    pub world_ranking_name: String,
    /// What they represent, or nothing.
    pub representing: Option<String>,
    /// Their handicap as the number it is, or nothing.
    pub handicap: Option<String>,
    /// The name of the flag they fly, or nothing.
    pub flag: Option<String>,
    /// What finds them within the tournament. Nothing only for an archived player kept before it
    /// was said, whom nobody is sent to.
    pub slug: Option<String>,
    /// Whether they are archived.
    pub archived: bool,
}

/// A player of a team, as the tournament's players' pages know them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TeamPlayerOfTournamentPage {
    /// Their id, as it is written.
    pub player_id: String,
    /// What the tournament calls them now.
    pub name: String,
    /// What the world rankings know them by, which is their name where none was given.
    pub world_ranking_name: String,
    /// As for a tournament's own player.
    pub slug: Option<String>,
    /// Whether they are archived.
    pub archived: bool,
}

/// A team of a tournament, with its players, as the tournament's players' pages know it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TeamOfTournamentPage {
    /// Its id, as it is written.
    pub id: String,
    /// What it is called.
    pub name: String,
    /// As "ENG", which is how a game of a test names the team.
    pub short_name: String,
    /// The name of the flag it flies, which its players fly in a test, or nothing.
    pub flag: Option<String>,
    /// Whether it is archived.
    pub archived: bool,
    /// Its players, archived ones among them, in the team's order.
    pub players: Vec<TeamPlayerOfTournamentPage>,
}

/// Everybody who plays in a tournament, archived ones among them.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PeopleOfTournament {
    /// The tournament's own players, which a tournament played by teams has none of.
    pub players: Vec<PlayerOfTournamentPage>,
    /// Its teams in its order, each with its players.
    pub teams: Vec<TeamOfTournamentPage>,
}

/// A competition of a tournament in use, as what it is rather than how it is shown.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompetitionInUse {
    /// Its id, as it is written.
    pub id: String,
    /// What kind it is: "block", "knockout", "swiss" or "test".
    pub kind: String,
    /// A test's first team, by its id as it is written, and nothing for any other competition.
    pub first_team: Option<String>,
    /// A test's second team, the same way.
    pub second_team: Option<String>,
    /// What each of a test's matches is the best of, as its teams are stood by it, and nothing for
    /// any other competition.
    pub best_of: Option<u32>,
    /// How many matches a test is expected to have, and nothing for any other competition.
    pub expected_matches: Option<u32>,
}

/// A competition as its own page knows it, and as it is played.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompetitionOfPage {
    /// Its id, as it is written.
    pub id: String,
    /// What it is called now.
    pub name: String,
    /// What kind it is: "block", "knockout", "swiss" or "test".
    pub kind: String,
    /// What each match is the best of: a block's and a test's, and nothing for a knockout or a
    /// Swiss, as the TypeScript keeps it.
    pub best_of: Option<u32>,
    /// How many matches two of its players play: a block's, nothing for any other.
    pub rounds: Option<u32>,
    /// How its players level on matches won are told apart, by code: a block's.
    pub tie_break: Option<String>,
    /// The most hoops a game is played to, as it was said, which is nothing for no most; or
    /// nothing at all where it was never said, which is the usual for the tournament's sport.
    pub maximum_hoops: Option<Option<u32>>,
    /// Whether it is played as Advantage Golf Croquet.
    pub advantage: bool,
}

/// A player entered in a competition, as a page shows them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlayerOfPage {
    /// What the competition's games name them by.
    pub entry_id: String,
    /// What the tournament keeps them by.
    pub player_id: String,
    /// What the tournament calls them now.
    pub name: String,
    /// What they represent, if anything.
    pub representing: Option<String>,
    /// Their handicap, if they have one.
    pub handicap: Option<String>,
    /// The flag they fly, if any.
    pub flag: Option<String>,
    /// What finds them within the tournament.
    pub slug: String,
    /// Whether they have withdrawn from the competition.
    pub withdrawn: bool,
}

/// What the public pages of a tournament read.
#[async_trait]
pub trait TournamentPages: Send + Sync + 'static {
    /// The tournament `id`, as it is written, or nothing where there is none.
    ///
    /// # Errors
    ///
    /// The read model's own failure.
    async fn tournament(&self, id: &str) -> Result<Option<TournamentOfPage>, Failure>;

    /// Every player of the tournament `tournament`, and of each of its teams, archived or not: an
    /// archived one is not found by a reader but is still named as the opponent in a game that was
    /// played.
    ///
    /// # Errors
    ///
    /// The read model's own failure.
    async fn people_of(&self, tournament: &str) -> Result<PeopleOfTournament, Failure>;

    /// What the tournament `tournament` calls each of its own players, archived or not, by their
    /// ids as they are written: as a line of a standing names a player, which asks nothing else of
    /// them, so a player kept with no slug is named too.
    ///
    /// # Errors
    ///
    /// The read model's own failure.
    async fn names_of_players(&self, tournament: &str) -> Result<HashMap<String, String>, Failure>;

    /// Every competition in use of the tournament `tournament`, in the tournament's order.
    ///
    /// # Errors
    ///
    /// The read model's own failure.
    async fn competitions_in_use(&self, tournament: &str)
    -> Result<Vec<CompetitionInUse>, Failure>;

    /// The competition of the tournament `tournament` found by `slug`, or nothing where it has
    /// none in use: an archived one is none, since a reader is not sent to it.
    ///
    /// # Errors
    ///
    /// The read model's own failure.
    async fn competition(
        &self,
        tournament: &str,
        slug: &str,
    ) -> Result<Option<CompetitionOfPage>, Failure>;

    /// The players entered in the competition `competition`, in its order.
    ///
    /// # Errors
    ///
    /// The read model's own failure, and a failure naming a player kept with no slug, whom a page
    /// could not lead to: the read models are to be made again.
    async fn players_of(&self, competition: &str) -> Result<Vec<PlayerOfPage>, Failure>;
}
