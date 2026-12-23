//! Finding the players to anonymise, for an administrator, by the names the world rankings know
//! them by, and the commentaries and notes that say the name, to have it taken out of them
//! (`players_to_anonymise.feature`).

use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::accounts::account::AccountState;
use croquetscores_domain::events::Event;
use croquetscores_domain::text::folded_for_search;
use croquetscores_domain::tournaments::anonymised_player::PairSide;
use croquetscores_domain::tournaments::value_objects::pair_name::pair_members;

use crate::aggregate_repository::AggregateRepository;
use crate::mediator::failure::Failure;
use crate::mediator::query::Query;
use crate::mediator::query_handler::QueryHandler;
use crate::operations::accounts::roles::role_operations::administrator_asking;
use crate::operations::tournaments::websites::searching::{Limited, MOST_FOUND, words_of_search};
use crate::ports::events::event_store::EventStore;

/// The players of every tournament whose world ranking names the words of `text` are found in, as
/// the account `account` asks for them to choose whom to anonymise.
#[derive(Debug)]
pub struct PlayersToAnonymise {
    /// The account the reader is signed in to, from the session, as its id is written.
    pub account: String,
    /// What was typed.
    pub text: String,
}

/// A tournament's player found, with what tells them from another to an administrator and what
/// names them to be anonymised (`anonymise_players.feature`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlayerToAnonymise {
    /// The tournament they played in, as its id is written.
    pub tournament_id: String,
    /// The team they played for, as its id is written, where they played for one.
    pub team_id: Option<String>,
    /// The player, as their id is written.
    pub player_id: String,
    /// Their name, as the tournament has it.
    pub name: String,
    /// The name the world rankings know them by.
    pub world_ranking_name: String,
    /// What the tournament is called.
    pub tournament: String,
    /// The website the tournament is on, by its host.
    pub website: String,
    /// The day the tournament starts, as `2026-10-03`.
    pub starts: String,
    /// What the team is called, where they played for one.
    pub team: Option<String>,
    /// Whether they, their team or their tournament is archived.
    pub archived: bool,
    /// The side of a pair the words found, where they are all in one side's name and not all in
    /// the other's; nothing for a pair they found by both sides, or by the two together, and for a
    /// player who is not a pair.
    pub side: Option<PairSide>,
}

/// What a piece of writing found is: a commentary or a manager note.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WritingKind {
    /// A commentary, by its title and its comments.
    Commentary,
    /// A manager note, by its title and what it says.
    Note,
}

impl WritingKind {
    /// The kind as it is written in a request and an answer: `commentary` or `note`.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Commentary => "commentary",
            Self::Note => "note",
        }
    }
}

/// A commentary or a note found that says the name, with what tells it from another to an
/// administrator and what names it to have the name taken out (`anonymise_players.feature`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WritingToAnonymise {
    /// What it is.
    pub kind: WritingKind,
    /// Its own id, as it is written.
    pub id: String,
    /// Its tournament, as its id is written.
    pub tournament_id: String,
    /// Its title now.
    pub title: String,
    /// What its tournament is called.
    pub tournament: String,
    /// The website its tournament is on, by its host.
    pub website: String,
    /// The day its tournament starts, as `2026-10-03`.
    pub starts: String,
}

/// The players found, the commentaries and notes found, and whether there were more of each than
/// were answered.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct PlayersToAnonymiseFound {
    /// The players found.
    pub players: Vec<PlayerToAnonymise>,
    /// Whether there were more players than were answered.
    pub more: bool,
    /// The commentaries and notes found.
    pub writing: Vec<WritingToAnonymise>,
    /// Whether there were more commentaries and notes than were answered.
    pub more_writing: bool,
}

impl Query for PlayersToAnonymise {
    type Answer = PlayersToAnonymiseFound;
}

/// What the players to anonymise are found in: given the words of what was typed, of which every
/// one is to be in a world ranking name, it answers the first `most` of every website, archived or
/// not, in the order of their world ranking names, a person's latest tournament first.
#[async_trait]
pub trait FindsPlayersToAnonymise: Send + Sync + 'static {
    /// The players found by `words`.
    ///
    /// # Errors
    ///
    /// The store's own failure.
    async fn players_to_anonymise(
        &self,
        words: &[String],
        most: usize,
    ) -> Result<Limited<PlayerToAnonymise>, Failure>;

    /// The first `most` commentaries and notes of every website, archived or not, that say `name`
    /// written out whole in anything they ever said (`anonymised_player::writes_out` in the
    /// domain), each once, in the order of their tournaments, the latest first, then their titles.
    ///
    /// # Errors
    ///
    /// The store's own failure.
    async fn writing_to_anonymise(
        &self,
        name: &str,
        most: usize,
    ) -> Result<Limited<WritingToAnonymise>, Failure>;
}

/// What finding the players to anonymise is done by.
pub struct PlayersToAnonymiseHandler<E: EventStore<Event = Event>> {
    accounts: Arc<AggregateRepository<AccountState, E>>,
    found: Arc<dyn FindsPlayersToAnonymise>,
}

impl<E: EventStore<Event = Event>> std::fmt::Debug for PlayersToAnonymiseHandler<E> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("PlayersToAnonymiseHandler")
            .finish_non_exhaustive()
    }
}

impl<E: EventStore<Event = Event>> PlayersToAnonymiseHandler<E> {
    /// Finding in `found` the players the administrators among `accounts` ask for.
    #[must_use]
    pub fn new(
        accounts: Arc<AggregateRepository<AccountState, E>>,
        found: Arc<dyn FindsPlayersToAnonymise>,
    ) -> Self {
        Self { accounts, found }
    }
}

/// Only an administrator can ask, since what is found names players the public site no longer
/// shows: whoever else asks is refused before anything is looked for.
#[async_trait]
impl<E: EventStore<Event = Event>> QueryHandler for PlayersToAnonymiseHandler<E> {
    type Query = PlayersToAnonymise;

    async fn handle(&self, query: &PlayersToAnonymise) -> Result<PlayersToAnonymiseFound, Failure> {
        administrator_asking(&self.accounts, &query.account).await?;
        let words = words_of_search(&query.text);
        // Nothing to find by is nobody, rather than everybody, as a search of a website answers it.
        if words.is_empty() {
            return Ok(PlayersToAnonymiseFound::default());
        }
        let found = self.found.players_to_anonymise(&words, MOST_FOUND).await?;
        // What was typed is the name, as it is to be taken out, and not its words folded.
        let writing = self
            .found
            .writing_to_anonymise(query.text.trim(), MOST_FOUND)
            .await?;
        Ok(PlayersToAnonymiseFound {
            players: found
                .found
                .into_iter()
                .map(|player| PlayerToAnonymise {
                    side: side_found(&player, &words),
                    ..player
                })
                .collect(),
            more: found.more,
            writing: writing.found,
            more_writing: writing.more,
        })
    }
}

// The side of the pair `player` that `words` found, so that only that side need be anonymised
// and the partner keeps their name. A team's players are never pairs.
fn side_found(player: &PlayerToAnonymise, words: &[String]) -> Option<PairSide> {
    if player.team_id.is_some() {
        return None;
    }
    let (first, second) = pair_members(&player.name)?;
    let all_in = |side: &str| {
        let folded = folded_for_search(side);
        words.iter().all(|word| folded.contains(word.as_str()))
    };
    match (all_in(&first), all_in(&second)) {
        (true, false) => Some(PairSide::First),
        (false, true) => Some(PairSide::Second),
        _ => None,
    }
}
