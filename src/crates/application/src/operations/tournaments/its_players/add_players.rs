//! Adding several players to a tournament at once, all of them or none. It is answered with the new
//! players' ids, in the order the players were given.

use std::borrow::Cow;
use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::accounts::account::AccountState;
use croquetscores_domain::events::Event;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::tournaments::tournament::{TournamentError, TournamentState};
use croquetscores_domain::tournaments::tournament_player::{TournamentPlayer, TournamentPlayerId};

use crate::aggregate_repository::AggregateRepository;
use crate::mediator::broken_rule::BrokenRule;
use crate::mediator::command::{Command, Stamp};
use crate::mediator::command_handler::CommandHandler;
use crate::mediator::command_validator::CommandValidator;
use crate::mediator::failure::{Failure, as_refusal};
use crate::mediator::validation_behaviour::request_invalid;
use crate::operations::tournaments::its_players::add_player::PlayerRequest;
use crate::operations::tournaments::itself::tournament_operations::{asked_by, tournament_for};
use crate::ports::events::event_store::EventStore;

/// What a field of a list can be of a player.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PlayerField {
    Name,
    Representing,
    Flag,
    Handicap,
    WorldRankingName,
}

/// What a field written in a list is of a player, in any case and with any spaces around it, or
/// nothing where it is no field there is. The names are the ones a manager sees in the players
/// dialog, written as one word, as they have always been read.
fn player_field_of(written: &str) -> Option<PlayerField> {
    match written.trim().to_lowercase().as_str() {
        "name" => Some(PlayerField::Name),
        "representing" => Some(PlayerField::Representing),
        "flag" => Some(PlayerField::Flag),
        "handicap" => Some(PlayerField::Handicap),
        "worldrankingplayername" => Some(PlayerField::WorldRankingName),
        _ => None,
    }
}

/// The most players one list may hold. A list is added in one save, and each player is asked
/// about against every player already there, so a list that had no end would make the work grow
/// with the square of its length.
pub const MOST_PLAYERS_AT_ONCE: usize = 500;

/// Adding several players to a tournament at once.
///
/// The players come as they were written: the names of the fields, and for each player a value for
/// each of them, in the same order. Whether the fields are ones there are and every player has a
/// value for each is the validator's to say, so that a list is refused in one place however it
/// arrives.
#[derive(Debug)]
pub struct AddPlayers {
    stamp: Stamp,
    /// The account the reader is signed in to, from the session, as its id is written.
    pub account: String,
    /// The tournament, as its id is written.
    pub tournament: String,
    /// The field each value is of, as it was written.
    pub fields: Vec<String>,
    /// The values of each player to be added, in the order they are to come.
    pub rows: Vec<Vec<String>>,
}

impl AddPlayers {
    /// An adding of the players in `rows`, each value of the field in `fields` at its place, asked
    /// for at `requested_at`.
    #[must_use]
    pub fn new(
        account: impl Into<String>,
        tournament: impl Into<String>,
        fields: Vec<String>,
        rows: Vec<Vec<String>>,
        requested_at: ReadOnlyDate,
    ) -> Self {
        Self {
            stamp: Stamp::new(requested_at, None),
            account: account.into(),
            tournament: tournament.into(),
            fields,
            rows,
        }
    }

    /// What each row says a player is, every value trimmed, and a value that is nothing once it is
    /// trimmed taken as none: a cell of a pasted list with only spaces in it was left blank. A field
    /// there is not is passed over: the validator has refused the list by then.
    #[must_use]
    pub fn players(&self) -> Vec<PlayerRequest> {
        let kinds: Vec<Option<PlayerField>> = self
            .fields
            .iter()
            .map(|field| player_field_of(field))
            .collect();
        self.rows
            .iter()
            .map(|row| {
                let mut player = PlayerRequest::default();
                for (place, kind) in kinds.iter().enumerate() {
                    let value = row.get(place).map_or("", |value| value.trim());
                    let some = (!value.is_empty()).then(|| value.to_owned());
                    match kind {
                        Some(PlayerField::Name) => value.clone_into(&mut player.name),
                        Some(PlayerField::Representing) => player.representing = some,
                        Some(PlayerField::Flag) => player.flag = some,
                        Some(PlayerField::Handicap) => player.handicap = some,
                        Some(PlayerField::WorldRankingName) => player.world_ranking_name = some,
                        None => {}
                    }
                }
                player
            })
            .collect()
    }
}

impl Command for AddPlayers {
    type Answer = Vec<TournamentPlayerId>;

    fn stamp(&self) -> &Stamp {
        &self.stamp
    }
}

// A player's place in the list, as a rule broken for them names it: counted from 0, as the list
// sent was, so that a page can put the rule beside the row.
fn row_field(place: usize) -> Cow<'static, str> {
    Cow::Owned(format!("rows.{place}"))
}

fn about_the_fields(code: &'static str) -> BrokenRule {
    BrokenRule {
        code,
        fields: vec!["fields".into()],
    }
}

fn about_the_rows(code: &'static str) -> BrokenRule {
    BrokenRule {
        code,
        fields: vec!["rows".into()],
    }
}

/// What a list of players to be added must be, asked on the way in.
///
/// Its shape first: that it names fields, at least one that there is, only ones there are, each
/// once and Name among them; that there are players but not too many; and that every player has as
/// many values as there are fields. A list whose shape is wrong is not asked what its players are,
/// since what a value is of depends on its field. Then each player is asked what adding one asks
/// of them. Every player who breaks a rule is named, not only the first, since a list sent once for
/// each fault in it would be a poor way to be told.
#[derive(Debug, Default)]
pub struct AddPlayersValidator;

impl AddPlayersValidator {
    fn shape_broken_by(command: &AddPlayers) -> Vec<BrokenRule> {
        if command.fields.is_empty() {
            return vec![about_the_fields("AddPlayers.FieldsMissing")];
        }
        let named: Vec<Option<PlayerField>> = command
            .fields
            .iter()
            .map(|field| player_field_of(field))
            .collect();
        // A first row with no field in it at all is most often a player, from a list pasted
        // without its row of fields. Saying that its one value is not a field, and that Name is
        // missing, would be true and no help; saying what the row is meant to be is.
        if named.iter().all(Option::is_none) {
            return vec![about_the_fields("AddPlayers.FirstRowNotFields")];
        }
        let mut broken: Vec<BrokenRule> = Vec::new();
        // Each fault of the first row is said once, however many of its fields have it: they are
        // all on the one row, which is all that is said of them.
        let mut say = |code: &'static str| {
            if !broken.iter().any(|rule| rule.code == code) {
                broken.push(about_the_fields(code));
            }
        };
        // Held as the kinds seen, of which there are five, so that a list naming a great many
        // fields is asked about in a time that grows with their number and no faster.
        let mut seen: Vec<PlayerField> = Vec::new();
        for field in &named {
            match field {
                None => say("AddPlayers.FieldNotAllowed"),
                Some(kind) if seen.contains(kind) => say("AddPlayers.FieldRepeated"),
                Some(kind) => seen.push(*kind),
            }
        }
        if !named.contains(&Some(PlayerField::Name)) {
            broken.push(about_the_fields("AddPlayers.NameMissing"));
        }
        if !broken.is_empty() {
            return broken;
        }
        if command.rows.is_empty() {
            return vec![about_the_rows("AddPlayers.PlayersMissing")];
        }
        if command.rows.len() > MOST_PLAYERS_AT_ONCE {
            return vec![about_the_rows("AddPlayers.TooManyPlayers")];
        }
        command
            .rows
            .iter()
            .enumerate()
            .filter(|(_, row)| row.len() != named.len())
            .map(|(place, _)| BrokenRule {
                code: "AddPlayers.ValuesMismatched",
                fields: vec![row_field(place)],
            })
            .collect()
    }
}

impl CommandValidator for AddPlayersValidator {
    type Command = AddPlayers;

    /// The rules the command breaks.
    ///
    /// # Panics
    ///
    /// Never in practice: only where `TournamentPlayer::ensure_valid` does, and it says why it does
    /// not.
    fn validate(&self, command: &AddPlayers) -> Vec<BrokenRule> {
        let shape = Self::shape_broken_by(command);
        if !shape.is_empty() {
            return shape;
        }
        command
            .players()
            .iter()
            .enumerate()
            .filter_map(|(place, player)| {
                TournamentPlayer::ensure_valid(&player.details())
                    .err()
                    .map(|broken| BrokenRule {
                        code: broken.code(),
                        fields: vec![row_field(place)],
                    })
            })
            .collect()
    }
}

/// What adding a list of players is done by.
pub struct AddPlayersHandler<E: EventStore<Event = Event>> {
    tournaments: Arc<AggregateRepository<TournamentState, E>>,
    accounts: Arc<AggregateRepository<AccountState, E>>,
}

impl<E: EventStore<Event = Event>> std::fmt::Debug for AddPlayersHandler<E> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("AddPlayersHandler")
            .finish_non_exhaustive()
    }
}

impl<E: EventStore<Event = Event>> AddPlayersHandler<E> {
    /// Adding players to the tournaments kept in `tournaments`, as the accounts kept in `accounts`
    /// ask.
    #[must_use]
    pub fn new(
        tournaments: Arc<AggregateRepository<TournamentState, E>>,
        accounts: Arc<AggregateRepository<AccountState, E>>,
    ) -> Self {
        Self {
            tournaments,
            accounts,
        }
    }
}

/// Every player added to the one tournament as it stands in memory, in the order they were given,
/// and the tournament saved once, so that a player who is refused leaves nobody added: nothing was
/// kept before them. Each is added after the ones before, so a name an earlier player in the list
/// has is taken, as one the tournament had is.
///
/// Every name that is taken is reported, not only the first, which is why a refusal for it is
/// caught here and the rest still asked. It is refused as the validator's rules are, so that the
/// caller reads them the same way. Any other refusal, that the reader does not manage the
/// tournament or that it is archived, holds for every player alike and ends the asking. A player
/// refused for what they are has been refused already, by the validator, which asks what the
/// tournament asks of them.
#[async_trait]
impl<E: EventStore<Event = Event>> CommandHandler for AddPlayersHandler<E> {
    type Command = AddPlayers;

    /// Carries out the command.
    ///
    /// # Panics
    ///
    /// Where `EventStore::append_events` does, as it says an implementation may. Otherwise never in
    /// practice: only where `Tournament::add_player` does, and it says why it does not.
    async fn handle(&self, command: &AddPlayers) -> Result<Vec<TournamentPlayerId>, Failure> {
        let by = asked_by(&self.accounts, &command.account).await?;
        let mut tournament = tournament_for(
            &self.tournaments,
            &command.tournament,
            "AddPlayers.NoSuchTournament",
        )
        .await?;
        let mut ids = Vec::new();
        let mut taken = Vec::new();
        for (place, player) in command.players().iter().enumerate() {
            let id = TournamentPlayerId::mint();
            match tournament.add_player(
                id.clone(),
                &player.details(),
                &by,
                command.stamp().requested_at(),
            ) {
                Ok(()) => ids.push(id),
                Err(TournamentError::PlayerNameTaken) => taken.push(BrokenRule {
                    code: TournamentError::PlayerNameTaken.code(),
                    fields: vec![row_field(place)],
                }),
                Err(failure) => return Err(as_refusal(failure).into()),
            }
        }
        if !taken.is_empty() {
            return Err(Box::new(request_invalid(taken)));
        }
        self.tournaments.save(&mut tournament).await?;
        Ok(ids)
    }
}
