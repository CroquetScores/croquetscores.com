//! What the public API asks of the read models that keep what is in a tournament, so that it asks
//! the events nothing. The application names what it asks; the infrastructure keeps the answer.

use async_trait::async_trait;
use croquetscores_domain::read_only_date::ReadOnlyDate;

use crate::mediator::failure::Failure;

/// One of a tournament's competitions, as an app is told of it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompetitionForApps {
    /// Its id, as it is written.
    pub id: String,
    /// What it is called. A test is called by its two teams' short names.
    pub name: String,
    /// What kind it is: "block", "swiss", "knockout" or "test", the site's word for a match
    /// between two teams.
    pub kind: String,
    /// Where its page is on the public site, as "2026/ac/spring-open/competitions/block-a".
    pub address: String,
    /// When anything was last kept of it.
    pub changed_at: ReadOnlyDate,
}

/// One of a tournament's players, as an app is told of them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlayerForApps {
    /// Their id, as it is written.
    pub id: String,
    /// What the tournament calls them.
    pub name: String,
    /// What the world rankings know them by, which is their name where none was given.
    pub world_ranking_name: String,
    /// Their handicap as the number it is, or nothing.
    pub handicap: Option<String>,
    /// What they represent, or nothing where they represent nothing.
    pub representing: Option<String>,
    /// Their place in the tournament's order among the players in use, the first being 1: a count,
    /// and not the order the tournament keeps, which changes when the players are spaced out
    /// although nobody has moved.
    pub position: u32,
}

/// A player of a team, as an app is told of them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TeamPlayerForApps {
    /// Their id, as it is written.
    pub id: String,
    /// What the tournament calls them.
    pub name: String,
    /// What the world rankings know them by, which is their name where none was given.
    pub world_ranking_name: String,
}

/// A team of a tournament played by teams, and its players.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TeamForApps {
    /// Its id, as it is written.
    pub id: String,
    /// What it is called.
    pub name: String,
    /// What its tests are called by, as "ENG".
    pub short_name: String,
    /// Its players in use, by name.
    pub players: Vec<TeamPlayerForApps>,
}

/// A tournament as an app is told of it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TournamentForAppsRead {
    /// Its id, as it is written.
    pub id: String,
    /// What it is called.
    pub name: String,
    /// The first day it is played, written "2026-03-12".
    pub starts: String,
    /// The last day it is played, written the same way.
    pub finishes: String,
    /// The country it is played in, by its code, as "au".
    pub country: String,
    /// The region of that country it is played in, by its code, or nothing.
    pub region: Option<String>,
    /// Its sport, by its code, as "ac".
    pub sport: String,
    /// Where it is found on the site, as "2026/ac/spring-open".
    pub address: String,
    /// Whether its organiser said it is national.
    pub national: bool,
    /// Whether its organiser said it is international.
    pub international: bool,
    /// When anything was last kept of it.
    pub changed_at: ReadOnlyDate,
    /// Its competitions in use, in the tournament's order.
    pub competitions: Vec<CompetitionForApps>,
    /// Its players in use, in the tournament's order; none where it is played by teams.
    pub players: Vec<PlayerForApps>,
    /// Its teams in use, in the tournament's order; none where it is not played by teams.
    pub teams: Vec<TeamForApps>,
}

/// Who a competition is, as an answer about it begins.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompetitionHead {
    /// Its id, as it is written.
    pub id: String,
    /// What it is called.
    pub name: String,
    /// What kind it is: "block", "swiss", "knockout" or "test".
    pub kind: String,
    /// When anything was last kept of it.
    pub changed_at: ReadOnlyDate,
}

/// A competition looked for by the ids an app was given, or why it is not found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CompetitionOfApps {
    /// The website has no such tournament in use.
    NoTournament,
    /// The tournament has no such competition in use.
    NoCompetition,
    /// The competition.
    Competition {
        /// Who it is.
        head: CompetitionHead,
        /// Where its page is on the public site, as "2026/ac/spring-open/competitions/block-a".
        address: String,
        /// The rounds a block is played in, which no other kind is.
        rounds: Option<u64>,
    },
}

/// What the public API reads of what is in a tournament.
#[async_trait]
pub trait TournamentContents: Send + Sync + 'static {
    /// The tournament `tournament`, by its id as it is written, of the website `website`, with
    /// its competitions in use, its players and its teams; nothing where there is none there, or
    /// it is archived, and nothing for what is no id at all.
    ///
    /// # Errors
    ///
    /// The read model's own failure.
    async fn tournament(
        &self,
        website: &str,
        tournament: &str,
    ) -> Result<Option<TournamentForAppsRead>, Failure>;

    /// The competition `competition` of the tournament `tournament` of the website `website`, not
    /// archived, or why there is none.
    ///
    /// # Errors
    ///
    /// The read model's own failure.
    async fn competition(
        &self,
        website: &str,
        tournament: &str,
        competition: &str,
    ) -> Result<CompetitionOfApps, Failure>;
}
