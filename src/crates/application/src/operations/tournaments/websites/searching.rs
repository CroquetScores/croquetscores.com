//! What a search of a website finds, and what it is searched by (`search.feature`). The
//! application names what it asks; the infrastructure keeps the answer.

use async_trait::async_trait;
use croquetscores_domain::text::folded_for_search;
use croquetscores_domain::tournaments::value_objects::website::Website;

use crate::mediator::failure::Failure;

/// How many of each kind a search answers at most, so that a single letter typed is answered with
/// a page and not with the whole of the website.
pub const MOST_FOUND: usize = 100;

/// The words of `text`, each folded as a name is kept to be looked in, each once and in the order
/// they were typed, which a name is found by when every one is somewhere in it. None where there
/// is nothing but what separates words, which is no search at all.
#[must_use]
pub fn words_of_search(text: &str) -> Vec<String> {
    let mut words: Vec<String> = Vec::new();
    for word in folded_for_search(text).split(' ') {
        if !word.is_empty() && !words.iter().any(|kept| kept == word) {
            words.push(word.to_owned());
        }
    }
    words
}

/// A tournament a competition found is in, and where its page is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TournamentFound {
    /// What it is called.
    pub name: String,
    /// Where its page is, as `2026/ac/spring-open`.
    pub address: String,
    /// The day it starts, as `2026-10-03`.
    pub starts: String,
    /// The day it finishes, written the same way.
    pub finishes: String,
    /// The code of the sport it is for.
    pub sport: String,
    /// The code of the country it is played in.
    pub country: String,
}

/// A tournament found by its name, which says as well whether its organiser ticked national or
/// international, for the page of results to set its row in bold. A competition's tournament does
/// not, since a competition's row is not.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TournamentFoundByName {
    /// The tournament, as a competition's is answered.
    pub tournament: TournamentFound,
    /// Whether its organiser ticked national. Never both this and `international`.
    pub national: bool,
    /// Whether its organiser ticked international.
    pub international: bool,
}

/// A player found, once however many tournaments they have played in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlayerFound {
    /// Their world ranking name, as the tournament that started most recently wrote it.
    pub name: String,
    /// Where their page is, as `players/sam-someone`.
    pub address: String,
}

/// A tournament a player of the website is in, and where their page in it is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TournamentOfPlayer {
    /// What it is called.
    pub name: String,
    /// The day it starts, as `2026-10-03`.
    pub starts: String,
    /// The day it finishes, written the same way.
    pub finishes: String,
    /// Where its page is, as `2026/ac/spring-open`.
    pub address: String,
    /// Where the player's page in it is, as `2026/ac/spring-open/players/sam-someone`.
    pub player_address: String,
    /// Whether its organiser ticked national. Never both this and `international`.
    pub national: bool,
    /// Whether its organiser ticked international.
    pub international: bool,
}

/// A player of the website, with the tournaments they are in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlayerOfWebsiteFound {
    /// Their world ranking name, as the tournament that started most recently wrote it.
    pub name: String,
    /// The tournaments they are in, each once, the one that started most recently first.
    pub tournaments: Vec<TournamentOfPlayer>,
}

/// A competition found, with the tournament it is in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompetitionFound {
    /// What it is called.
    pub name: String,
    /// Where it is, as `2026/ac/spring-open/competitions/block-a`.
    pub address: String,
    /// The tournament it is in.
    pub tournament: TournamentFound,
}

/// The most that was asked for of a kind, and whether there were more than that, so that a hundred
/// is not taken for all there is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Limited<T> {
    /// Those found, no more than were asked for.
    pub found: Vec<T>,
    /// Whether there were more.
    pub more: bool,
}

/// What a search of a website found, each kind with the names that begin with what was typed
/// first, and then in alphabetical order.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SearchFound {
    /// The tournaments found.
    pub tournaments: Vec<TournamentFoundByName>,
    /// The players found.
    pub players: Vec<PlayerFound>,
    /// The competitions found.
    pub competitions: Vec<CompetitionFound>,
    /// Whether there were more tournaments than were answered.
    pub more_tournaments: bool,
    /// Whether there were more players than were answered.
    pub more_players: bool,
    /// Whether there were more competitions than were answered.
    pub more_competitions: bool,
}

/// What a search of a website for players alone found, in the order a search of everything
/// answers its players in.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct PlayersFound {
    /// The players found.
    pub players: Vec<PlayerFound>,
    /// Whether there were more players than were answered.
    pub more: bool,
}

/// What a website is searched by, read from the read model that keeps every name there folded.
/// Each is given the words of what was typed, of which every one is to be in a name, and answers
/// the first `most`, those whose names begin with the words as they were typed first and each
/// group in alphabetical order of their names, archived ones and those of archived tournaments
/// left out.
#[async_trait]
pub trait SearchByWebsite: Send + Sync + 'static {
    /// The tournaments of `website` found by their names.
    ///
    /// # Errors
    ///
    /// The store's own failure.
    async fn tournaments(
        &self,
        website: Website,
        words: &[String],
        most: usize,
    ) -> Result<Limited<TournamentFoundByName>, Failure>;

    /// The players of `website` found by their world ranking names, each person once.
    ///
    /// # Errors
    ///
    /// The store's own failure.
    async fn players(
        &self,
        website: Website,
        words: &[String],
        most: usize,
    ) -> Result<Limited<PlayerFound>, Failure>;

    /// The competitions of `website` found by their names.
    ///
    /// # Errors
    ///
    /// The store's own failure.
    async fn competitions(
        &self,
        website: Website,
        words: &[String],
        most: usize,
    ) -> Result<Limited<CompetitionFound>, Failure>;

    /// What the competitions in use on `website` are called, each name once, the one most
    /// competitions have first and those had as often in alphabetical order, leaving out any name
    /// the tournament whose id is `tournament` already has. Names that differ only in capitals are
    /// one name, as the tournament takes them to be, and are answered in the capitals most of them
    /// are written in. Not limited as a search is: the dialog matches what is typed to them itself.
    ///
    /// # Errors
    ///
    /// The store's own failure.
    async fn competition_names_of(
        &self,
        website: Website,
        tournament: &str,
    ) -> Result<Vec<String>, Failure>;

    /// The person of `website` whose page is at `slug`, with each tournament that has them in
    /// use, or none where no tournament there does. Not limited as a search is: it is one
    /// person's tournaments, and a page of them has to show them all.
    ///
    /// # Errors
    ///
    /// The store's own failure.
    async fn player(
        &self,
        website: Website,
        slug: &str,
    ) -> Result<Option<PlayerOfWebsiteFound>, Failure>;
}
