//! The players of a tournament, as its players' page shows them to anybody: every player not
//! archived, each leading to their own page, or for a tournament played by teams, its teams' players
//! team by team.

use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::text::by_name;

use crate::mediator::failure::Failure;
use crate::mediator::query::Query;
use crate::mediator::query_handler::QueryHandler;
use crate::operations::tournaments::its_notes::manager_note_operations::TournamentManagerNotes;
use crate::operations::tournaments::itself::tournament_operations::TournamentAddresses;
use crate::operations::tournaments::public_pages::tournament_for_readers::TournamentCommentaries;
use crate::operations::tournaments::public_pages::tournament_of_page::{
    TournamentHeading, format_of_page, heading_of, player_page_of, tournament_of_page,
};
use crate::operations::tournaments::public_pages::tournament_pages::TournamentPages;

/// The players of the tournament of the website being read found at `address`, now or before, as
/// its players' page shows them. For anybody, so it names nobody.
#[derive(Debug)]
pub struct PublicPlayersOfTournament {
    /// The host of the website being read, as a reader's browser names it.
    pub website: String,
    /// Where the tournament is found, as "2026/ac/spring-open".
    pub address: String,
}

/// A player as the players' page lists them and leads to them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlayerOfPlayers {
    /// What the tournament keeps them by, which never changes.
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
    /// Where their page is found, as "2026/ac/spring-open/players/sam-someone".
    pub address: String,
}

/// A team, by its name, and its players, as its players' page lists them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TeamOfPlayers {
    /// What it is called.
    pub name: String,
    /// Its players not archived, in alphabetical order of their names.
    pub players: Vec<TeamPlayerOfPlayers>,
}

/// A player in a team, as the players' page lists them and leads to them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TeamPlayerOfPlayers {
    /// What the tournament keeps them by, which never changes.
    pub player_id: String,
    /// What the tournament calls them now.
    pub name: String,
    /// What the world rankings know them by, which is their name where none was given.
    pub world_ranking_name: String,
    /// Where their page is found, as "2026/ac/spring-tests/players/pat-player".
    pub address: String,
}

/// A tournament as its players' page shows it: what it is, its sections, its players.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TournamentPlayersToRead {
    /// What every page of the tournament shows of it.
    pub tournament: TournamentHeading,
    /// Whether it is played by teams, whose players are their teams' rather than its own, and are
    /// answered in `teams`.
    pub played_by_teams: bool,
    /// Every player not archived, in alphabetical order of their names; none for a tournament
    /// played by teams.
    pub players: Vec<PlayerOfPlayers>,
    /// Each team not archived, in the tournament's order, with its players not archived; none for
    /// a Standard tournament.
    pub teams: Vec<TeamOfPlayers>,
}

impl Query for PublicPlayersOfTournament {
    type Answer = TournamentPlayersToRead;
}

/// What a tournament's players' page is read by: the read models alone, so that it asks the events
/// nothing.
pub struct PublicPlayersOfTournamentHandler {
    addresses: Arc<dyn TournamentAddresses>,
    pages: Arc<dyn TournamentPages>,
    notes: Arc<dyn TournamentManagerNotes>,
    commentaries: Arc<dyn TournamentCommentaries>,
}

impl std::fmt::Debug for PublicPlayersOfTournamentHandler {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("PublicPlayersOfTournamentHandler")
            .finish_non_exhaustive()
    }
}

impl PublicPlayersOfTournamentHandler {
    /// Reading the tournaments found by `addresses`, as `pages` keeps them, with the notes and the
    /// commentaries their section bars mark kept in `notes` and `commentaries`.
    #[must_use]
    pub fn new(
        addresses: Arc<dyn TournamentAddresses>,
        pages: Arc<dyn TournamentPages>,
        notes: Arc<dyn TournamentManagerNotes>,
        commentaries: Arc<dyn TournamentCommentaries>,
    ) -> Self {
        Self {
            addresses,
            pages,
            notes,
            commentaries,
        }
    }
}

/// An address no tournament of the website has been found at, or whose tournament is archived, is
/// refused as `PublicPlayersOfTournament.NoSuchTournament`. Names are compared as a reader looks
/// down a list for one, so that capitals and accents do not put a name out of its place.
#[async_trait]
impl QueryHandler for PublicPlayersOfTournamentHandler {
    type Query = PublicPlayersOfTournament;

    /// Answers the query.
    ///
    /// # Panics
    ///
    /// Never in practice: only where `by_name` does, and it says why it does not.
    async fn handle(
        &self,
        query: &PublicPlayersOfTournament,
    ) -> Result<TournamentPlayersToRead, Failure> {
        let tournament = tournament_of_page(
            self.addresses.as_ref(),
            self.pages.as_ref(),
            &query.website,
            &query.address,
            "PublicPlayersOfTournament.NoSuchTournament",
        )
        .await?;
        let address = &tournament.address;
        let people = self.pages.people_of(&tournament.id).await?;
        let mut players: Vec<PlayerOfPlayers> = people
            .players
            .into_iter()
            .filter(|player| !player.archived)
            .map(|player| PlayerOfPlayers {
                address: player_page_of(address, player.slug.as_deref()),
                player_id: player.player_id,
                name: player.name,
                world_ranking_name: player.world_ranking_name,
                representing: player.representing,
                handicap: player.handicap,
                flag: player.flag,
            })
            .collect();
        players.sort_by(|one, other| by_name(&one.name, &other.name));
        // A tournament played by teams has no players of its own, only its teams', who are
        // answered team by team.
        let teams = people
            .teams
            .into_iter()
            .filter(|team| !team.archived)
            .map(|team| {
                let mut players: Vec<TeamPlayerOfPlayers> = team
                    .players
                    .into_iter()
                    .filter(|player| !player.archived)
                    .map(|player| TeamPlayerOfPlayers {
                        address: player_page_of(address, player.slug.as_deref()),
                        player_id: player.player_id,
                        name: player.name,
                        world_ranking_name: player.world_ranking_name,
                    })
                    .collect();
                players.sort_by(|one, other| by_name(&one.name, &other.name));
                TeamOfPlayers {
                    name: team.name,
                    players,
                }
            })
            .collect();
        Ok(TournamentPlayersToRead {
            tournament: heading_of(&tournament, self.notes.as_ref(), self.commentaries.as_ref())
                .await?,
            played_by_teams: format_of_page(&tournament)?.is_team_format(),
            players,
            teams,
        })
    }
}
