//! The world of the application's features about accounts, and about tournaments, which are run by
//! accounts, and the steps they share. What keeps the accounts, and what stands each part of the
//! application up over it, is for the infrastructure's steps to say
//! (`specs/infrastructure/support/postgres_accounts.rs`), since the features are written for
//! any store and these steps may name none: they keep, read back and look for accounts through
//! `KeepsAccounts`, and send what they ask through the mediator the infrastructure's steps put
//! together. Included by the steps of every feature of the application about accounts, and about
//! tournaments.
use std::fmt;
use std::str::FromStr;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use croquetscores_application::mediator::Mediator;
use croquetscores_application::mediator::failure::Failure;
use croquetscores_application::mediator::validation_behaviour::ValidationBehaviour;
use croquetscores_application::operations::tournaments::tournaments_of_website::TournamentFingerprint;
use croquetscores_application::operations::world_rankings::importing_world_ranking_players::ImportReport;
use croquetscores_application::operations::world_rankings::tournaments_in_unlisted_countries::TournamentInUnlistedCountry;
use croquetscores_application::operations::world_rankings::world_ranking_players_for_apps::WorldRankingPlayersForAppsPage;
use croquetscores_application::operations::world_rankings::world_ranking_players_matching::PlayersMatching;
use croquetscores_application::ports::breached_passwords::BreachedPasswords;
use croquetscores_application::ports::emails_written::WrittenTo;
use croquetscores_application::ports::links::Links;
use croquetscores_application::ports::password_hasher::PasswordHasher;
use croquetscores_application::ports::world_ranking_countries::WorldRankingCountries;
use croquetscores_application::ports::world_ranking_lists::{
    ListedPlayer, WorldRankingLists, WorldRankingSport,
};
use croquetscores_domain::accounts::account::{Account, AccountId};
use croquetscores_domain::accounts::value_objects::email_address::EmailAddress;
use croquetscores_domain::accounts::value_objects::person_name::PersonName;
use croquetscores_domain::accounts::value_objects::role::Role;
use croquetscores_domain::events::Event;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::refused::Refused;
use croquetscores_domain::tournaments::commentary::{CommentId, Commentary, CommentaryId};
use croquetscores_domain::tournaments::manager_note::{ManagerNote, ManagerNoteId};
use croquetscores_domain::tournaments::tournament::{Tournament, TournamentId};
use cucumber::{World, given, then, when};
use serde_json::Value;

use crate::opaque::{Behind, Opaque};

#[path = "../../domain/support/lookup.rs"]
#[allow(
    dead_code,
    reason = "each world that includes it uses only some of its methods"
)]
mod lookup;

pub use lookup::Lookup;

/// The moment a scenario that names none is at.
const THE_MOMENT: &str = "2026-09-19T10:00:00.000Z";

// The features write a moment without the milliseconds.
/// The moment `written`, as a feature writes it.
///
/// # Panics
///
/// Where `written` is not a moment, with the milliseconds or without them.
pub fn moment(written: &str) -> ReadOnlyDate {
    let written = if written.contains('.') {
        written.to_owned()
    } else {
        written.replace('Z', ".000Z")
    };
    ReadOnlyDate::from_str(&written).expect("a moment")
}

/// A key nothing else has, such as a request's id: a fresh UUID.
pub fn a_key() -> String {
    AccountId::mint().uuid().to_owned()
}

/// The code `failure` is a refusal with, or its words where it is not a refusal.
pub fn code_of(failure: &Failure) -> String {
    failure
        .downcast_ref::<Refused>()
        .map_or_else(|| format!("{failure}"), |refused| refused.code().to_owned())
}

/// An email waiting in the queue, as a scenario reads it back.
#[derive(Debug, Clone)]
pub struct SeenEmail {
    /// What kind of email it is.
    pub kind: String,
    /// The language it is to be written in.
    pub language: String,
    /// Its address, or nothing where it cannot be opened.
    pub to: Option<String>,
    /// The website it is sent for, or nothing where it cannot be opened.
    pub website: Option<String>,
    /// The link it carries, where it carries one and can be opened.
    pub link: Option<String>,
    /// Until when the link it carries works, where it carries one and can be opened.
    pub link_works_until: Option<ReadOnlyDate>,
    /// Where a reply to it goes, where it can be opened and says.
    pub reply_to: Option<String>,
    /// Whether sending it has been given up, which leaves it kept a while but not waiting to be
    /// sent.
    pub given_up: bool,
    /// What fills it, where it can be opened.
    pub fill: std::collections::BTreeMap<String, String>,
}

/// What keeps the accounts, as the scenarios ask it: each asking is a request of its own, as a
/// command's would be, and is let go of before the next.
#[async_trait]
pub trait KeepsAccounts: Send + Sync {
    /// The keyed hash of `address` an account is found by.
    ///
    /// # Panics
    ///
    /// Implementations may panic where `address` cannot be hashed; the one over Postgres never does
    /// in practice, as an HMAC takes a key of any length.
    fn hash(&self, address: &EmailAddress) -> String;

    /// Appends `events` to the account's stream, which is expected to be at `expected`, as a
    /// command would, so that what finds accounts by their address and their Google account is told
    /// of them.
    async fn append(&self, id: &AccountId, expected: u64, events: &[Event]) -> Result<(), Failure>;

    /// The account, as a command would load it.
    async fn read_back(&self, id: &AccountId) -> Result<Account, Failure>;

    /// The account found at `address`, in any case.
    ///
    /// # Panics
    ///
    /// Implementations may panic where looking for the account fails.
    async fn find(&self, address: &EmailAddress) -> Option<AccountId>;

    /// How many accounts are found at `address`, which is one at most where nothing has gone wrong.
    ///
    /// # Panics
    ///
    /// Implementations may panic where what keeps the accounts cannot be reached or does not take
    /// the query.
    async fn accounts_at(&self, address: &EmailAddress) -> usize;

    /// Every email queued, given up or not, in the order it was queued.
    ///
    /// # Panics
    ///
    /// Implementations may panic where reading the queue fails.
    async fn emails(&self) -> Vec<SeenEmail>;

    /// The name and what was kept of each of the account's events, in the order they were kept, as
    /// they are kept: what is personal is sealed.
    ///
    /// # Panics
    ///
    /// Implementations may panic where what keeps the accounts cannot be reached or does not take
    /// the query.
    async fn kept_events(&self, id: &AccountId) -> Vec<(String, Value)>;

    /// Counts an email of `kind` as written to `to` at `at`, as sending it would have.
    ///
    /// # Panics
    ///
    /// Implementations may panic where recording it fails.
    async fn record_written(&self, to: &WrittenTo, kind: &str, at: ReadOnlyDate);

    /// Whom every email counted as written was written to, as each is kept.
    ///
    /// # Panics
    ///
    /// Implementations may panic where what keeps the accounts cannot be reached or does not take
    /// the query.
    async fn written_to(&self) -> Vec<String>;

    /// How many passwords have been checked, against a hash or against none.
    ///
    /// # Panics
    ///
    /// Implementations may panic where the application's password hasher has not been stood up yet.
    fn passwords_checked(&self) -> usize;

    /// What an account brought over by the import with `password` is kept with: an imported
    /// hash of it, imported as the site imports one.
    ///
    /// # Panics
    ///
    /// Implementations may panic where importing the hash fails.
    async fn brought_over_with(&self, password: &str) -> String;

    /// Whether `hash` is still an imported one, not yet made again.
    fn is_imported(&self, hash: &str) -> bool;

    /// Takes every kept event away, as nothing on the site does, so that a scenario can show what
    /// is answered without them: what the read models keep, and nothing the events would say.
    ///
    /// # Panics
    ///
    /// Implementations may panic where what keeps the events cannot be reached or does not take the
    /// statement.
    async fn lose_the_events(&self);

    /// Keeps an entry in the server's log as the logger would have written it, `at` the moment it
    /// says it was written, and what it carried besides what it said where the scenario says.
    /// Answers the entry's id, the name it is read back by.
    ///
    /// # Panics
    ///
    /// Implementations may panic where what keeps the log cannot be reached or does not keep the
    /// entry.
    async fn keep_log_line(
        &self,
        at: ReadOnlyDate,
        message: &str,
        severity: Option<&str>,
        reference: Option<&str>,
    ) -> String;

    /// Has the server's log refuse to be read, as a journal that is not there does.
    ///
    /// # Panics
    ///
    /// Implementations may panic where what keeps the log cannot be reached.
    async fn make_the_log_unreadable(&self);
}

/// What keeps the tournaments, beside the accounts, as the scenarios ask it: each asking is a
/// request of its own, as a command's would be.
#[async_trait]
pub trait KeepsTournaments: Send + Sync {
    /// The tournament, as a command would load it, or nothing where nothing is kept of it.
    ///
    /// # Panics
    ///
    /// Implementations may panic where reading its events fails, or they are not a tournament.
    async fn tournament(&self, id: &TournamentId) -> Option<Tournament>;

    /// Every event kept of the tournament, in the order it was kept.
    ///
    /// # Panics
    ///
    /// Implementations may panic where reading its events fails.
    async fn tournament_events(&self, id: &TournamentId) -> Vec<Event>;

    /// How many tournaments are kept.
    ///
    /// # Panics
    ///
    /// Implementations may panic where what keeps the tournaments cannot be reached or does not
    /// take the query.
    async fn tournaments_kept(&self) -> usize;

    /// Every event kept in `stream`, in the order it was kept: a competition's, as well as a
    /// tournament's.
    ///
    /// # Panics
    ///
    /// Implementations may panic where reading its events fails.
    async fn stream_events(&self, stream: &str) -> Vec<Event>;

    /// The streams of every anonymising kept, in the order they were first kept.
    ///
    /// # Panics
    ///
    /// Implementations may panic where what keeps the tournaments cannot be reached or does not
    /// take the query.
    async fn anonymisings_kept(&self) -> Vec<String>;

    /// Appends `events` to `stream`, which is at `expected`, through the projecting store in a
    /// request of its own, as a command would, so that the read models are told.
    ///
    /// # Panics
    ///
    /// Implementations may panic where appending fails, as it does where `stream` is not at
    /// `expected`.
    async fn append(&self, stream: &str, expected: u64, events: &[Event]);
}

/// What keeps the commentaries, and what finds them, as the scenarios ask it: each asking is a
/// request of its own, as a command's would be.
#[async_trait]
pub trait KeepsCommentaries: Send + Sync {
    /// The tournament's commentaries as its read model lists them, the most recently started first.
    ///
    /// # Panics
    ///
    /// Implementations may panic where reading them fails.
    async fn commentaries_of(
        &self,
        tournament: &TournamentId,
    ) -> Vec<croquetscores_application::operations::tournaments::tournament_for_readers::CommentaryListed>;

    /// The commentary, as a command would load it, or nothing where nothing is kept of it.
    ///
    /// # Panics
    ///
    /// Implementations may panic where reading its events fails, or they are not a commentary.
    async fn commentary(&self, id: &CommentaryId) -> Option<Commentary>;

    /// Every event kept of the commentary, in the order it was kept.
    ///
    /// # Panics
    ///
    /// Implementations may panic where reading its events fails.
    async fn commentary_events(&self, id: &CommentaryId) -> Vec<Event>;
}

/// Commentaries', in `support/commentaries.rs` and beside it.
#[derive(Debug, Default)]
pub struct Commentaries {
    /// What keeps them.
    pub keeping: Option<Opaque<Arc<dyn KeepsCommentaries>>>,
    /// What the last starting answered.
    pub started: Option<CommentaryId>,
    // What the last adding of a comment answered, and every comment the scenario has had added, by
    // what it said, so that one edited or deleted is still found by what it said.
    pub commented: Option<CommentId>,
    pub comments: Vec<(String, CommentId)>,
    /// The startings waiting to be sent at once.
    pub starting:
        Vec<croquetscores_application::operations::tournaments::start_commentary::StartCommentary>,
    /// The changings of titles waiting to be sent at once, with them.
    pub changing: Vec<croquetscores_application::operations::tournaments::change_commentary_title::ChangeCommentaryTitle>,
    /// Waited at, once, by each of two requests sent at once, just after each has read what it
    /// decides by: set while they are sent and nowhere else, so that the two are underway at the
    /// same moment and not one done before the other begins.
    pub holding: Arc<Mutex<Option<Arc<tokio::sync::Barrier>>>>,
}

/// What keeps the manager notes, and what lists them, as the scenarios ask it: each asking is a
/// request of its own, as a command's would be.
#[async_trait]
pub trait KeepsManagerNotes: Send + Sync {
    /// The tournament's notes as its read model lists them, the most recently written first.
    ///
    /// # Panics
    ///
    /// Implementations may panic where reading them fails.
    async fn manager_notes_of(
        &self,
        tournament: &TournamentId,
    ) -> Vec<croquetscores_application::operations::tournaments::manager_note_operations::ManagerNoteHeading>;

    /// The note, as a command would load it, or nothing where nothing is kept of it.
    ///
    /// # Panics
    ///
    /// Implementations may panic where reading its events fails, or they are not a manager note.
    async fn manager_note(&self, id: &ManagerNoteId) -> Option<ManagerNote>;

    /// Every event kept of the note, in the order it was kept.
    ///
    /// # Panics
    ///
    /// Implementations may panic where reading its events fails.
    async fn manager_note_events(&self, id: &ManagerNoteId) -> Vec<Event>;
}

/// Manager notes', in `support/manager_notes.rs` and beside it.
#[derive(Debug, Default)]
pub struct ManagerNotes {
    /// What keeps them.
    pub keeping: Option<Opaque<Arc<dyn KeepsManagerNotes>>>,
    /// What the next adding or editing of a note says beneath its title, which is nothing until the
    /// scenario says.
    pub saying: String,
    /// What the last adding answered.
    pub added: Option<ManagerNoteId>,
    /// What the last asking for a note to edit answered.
    pub to_edit: Option<
        croquetscores_application::operations::tournaments::manager_note_to_edit::ManagerNoteAsItIs,
    >,
    /// What the last listing of a tournament's notes answered.
    pub listed: Option<
        Vec<
            croquetscores_application::operations::tournaments::manager_note_operations::ManagerNoteHeading,
        >,
    >,
    /// Every note the scenario has had added, by the title it was added with, so that one deleted,
    /// which the list no longer has, is still found.
    pub known: Vec<(String, ManagerNoteId)>,
    /// The addings waiting to be sent at once.
    pub adding:
        Vec<croquetscores_application::operations::tournaments::add_manager_note::AddManagerNote>,
    /// Waited at, once, by each of two requests sent at once, just after each has read what it
    /// decides by: set while they are sent and nowhere else, so that the two are underway at the
    /// same moment and not one done before the other begins.
    pub holding: Arc<Mutex<Option<Arc<tokio::sync::Barrier>>>>,
}

/// What the scenario says the next tournament is to be, or an update is to make it, where it said.
/// What it leaves unsaid is a tournament that is well made (`support/tournaments.rs`).
#[derive(Debug, Default, Clone)]
pub struct TournamentSaid {
    pub name: Option<String>,
    pub starts: Option<String>,
    pub finishes: Option<String>,
    pub format: Option<String>,
    pub sport: Option<String>,
    pub country: Option<String>,
    pub region: Option<String>,
    pub level_tests_drawn: Option<bool>,
    pub national: Option<bool>,
    pub international: Option<bool>,
}

/// What the games said when they were asked: yes or no, a count, or the players in teams who have
/// played.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GamesSaid {
    YesOrNo(bool),
    Count(u64),
    /// The players named, a tournament's or its teams', each as their id is written.
    Players(std::collections::HashSet<String>),
    Rounds(Vec<u64>),
}

/// What the next team added is to be, where the scenario said: its name, its short name and the
/// flag it flies, each as typed.
#[derive(Debug, Default)]
pub struct TeamSaid {
    pub name: Option<String>,
    pub short_name: Option<String>,
    pub flag: Option<String>,
}

/// What the next competition added is to be, where the scenario said, each as typed; taken by the
/// adding, so that it is said of that one alone. Not every kind of competition has every one.
#[derive(Debug, Default)]
pub struct CompetitionSaid {
    pub best_of: Option<f64>,
    pub rounds: Option<f64>,
    pub tie_break: Option<String>,
    pub rules: Option<croquetscores_domain::tournaments::tournament::CompetitionRulesSaid>,
    // A knockout's rounds are kept by index, since a scenario says some rounds and not others,
    // and the draw is filled in around them.
    pub places: Option<f64>,
    pub round_best_of: std::collections::BTreeMap<usize, f64>,
    pub losers: Vec<(String, f64)>,
}

/// What the next losers knockout added is to take the losers of, where the scenario said: the
/// knockout, as its id is written, and the round, the first being 0.
#[derive(Debug, Default)]
pub struct LosersKnockoutSaid {
    pub from: Option<String>,
    pub round: Option<f64>,
}

/// What a scenario said of something it may leave as it is or as a step would have it, say there
/// is none of, or give: three answers, which an `Option<Option<T>>` would leave to be told apart
/// by which `None` is which.
#[derive(Debug, Default, Clone, PartialEq)]
pub enum Said<T> {
    /// The scenario said nothing of it.
    #[default]
    Unsaid,
    /// The scenario said there is none.
    Nothing,
    /// The scenario said it is this.
    Value(T),
}

impl<T> Said<T> {
    /// What the scenario said, or what `unsaid` answers where it said nothing.
    pub fn or_if_unsaid(self, unsaid: impl FnOnce() -> Option<T>) -> Option<T> {
        match self {
            Self::Unsaid => unsaid(),
            Self::Nothing => None,
            Self::Value(value) => Some(value),
        }
    }
}

/// What the next test added is to be, where the scenario said: each team as its id is written,
/// where it said one, or no team at all; and the rest as typed.
#[derive(Debug, Default)]
pub struct TestSaid {
    pub first_team: Said<String>,
    pub second_team: Said<String>,
    pub starts: Option<String>,
    pub finishes: Option<String>,
    pub group: Option<String>,
}

/// What the next update of a competition is to change, where the scenario said, each as typed;
/// taken by the update, so that it is said of that one alone. Not every kind of competition has
/// every one.
#[derive(Debug, Default)]
pub struct CompetitionUpdateSaid {
    pub name: Option<String>,
    pub best_of: Option<f64>,
    pub rounds: Option<f64>,
    pub tie_break: Option<String>,
    pub rules: Option<croquetscores_domain::tournaments::tournament::CompetitionRulesSaid>,
    // A knockout's rounds by index, as an adding's are, since an update says some rounds and not
    // others, and the draw is filled in around them.
    pub places: Option<f64>,
    pub round_best_of: std::collections::BTreeMap<usize, f64>,
    // A test's teams, days and group, as an adding's are, and how many matches it is expected to
    // have.
    pub test: TestSaid,
    pub expected_matches: Option<f64>,
    // The kind a change of kind makes the competition: block, knockout or Swiss, as typed.
    pub kind: Option<String>,
}

/// What the next update of a team's player is to say of them, where the scenario said: their name,
/// and their world ranking name, as typed, or none at all.
#[derive(Debug, Default)]
pub struct TeamPlayerSaid {
    pub name: Option<String>,
    pub world_ranking_name: Said<String>,
    pub world_ranking_player_id: Option<String>,
}

/// What the next update of a tournament's player is to say of them, where the scenario said: their
/// name, what they represent, their handicap and the flag they fly, as typed, and their world
/// ranking name, as typed or none at all.
#[derive(Debug, Default)]
pub struct PlayerSaid {
    pub name: Option<String>,
    pub representing: Option<String>,
    pub handicap: Option<String>,
    pub flag: Option<String>,
    pub world_ranking_name: Said<String>,
    pub world_ranking_player_id: Option<String>,
}

/// Tournaments', in `support/tournaments.rs` and beside it.
#[derive(Debug, Default)]
pub struct Tournaments {
    /// What keeps them.
    pub keeping: Option<Opaque<Arc<dyn KeepsTournaments>>>,
    // Every tournament the scenario has created, in order, and the first by each name, since a
    // scenario names a tournament by what it is called.
    pub created: Vec<TournamentId>,
    pub by_name: Vec<(String, TournamentId)>,
    // The tournament the scenario is looking at: the last one created or asked about, and how it is
    // written in a request, where the scenario says it is written as something no tournament's id
    // could be.
    pub looking: Option<TournamentId>,
    pub written_as: Option<String>,
    /// How many events the tournament looked at had before the request the scenario is about.
    pub events_before: usize,
    /// What the next tournament created is to be, where the scenario said; the website the request
    /// came to; and what it says of a value, as typed, where the scenario says something no other
    /// step could make.
    pub creating: TournamentSaid,
    /// What the next update is to change, where the scenario said.
    pub updating: TournamentSaid,
    // What the administrator says to a tournament's managers, where the scenario said, and whether
    // the tournament is to be archived as well.
    pub message: Option<String>,
    pub archiving_too: bool,
    /// The address typed to name whoever is given a part in a tournament, where the scenario said.
    pub address_typed: Option<String>,
    /// The account named, as its id is written, to take off a tournament's managers or scorers,
    /// where the scenario said.
    pub account_named: Option<String>,
    /// What the last asking for a tournament to change answered.
    pub to_change: Option<
        croquetscores_application::operations::tournaments::tournament_to_change::ChangingTournament,
    >,
    /// What the last listing of a tournament's managers answered.
    pub managers_listed: Option<
        croquetscores_application::operations::tournaments::managers_of_tournament::ManagersListed,
    >,
    /// What the last listing of a tournament's scorers answered.
    pub scorers_listed: Option<
        Vec<
            croquetscores_application::operations::tournaments::scorers_of_tournament::ListedScorer,
        >,
    >,
    // Adding players', in support/adding_players.rs: what the next player added is to be, where the
    // scenario said, and the id the last adding answered with.
    pub player_said: croquetscores_application::operations::tournaments::add_player::PlayerRequest,
    pub player_name_said: Option<String>,
    pub player_added: Option<croquetscores_domain::tournaments::tournament_player::TournamentPlayerId>,
    /// Pairing players', in `support/pairing_players.rs`: the name the last pairing answered with.
    /// The id it answered with is kept as an adding's is, in `player_added`, since a pair is a
    /// player.
    pub pair_named: Option<String>,
    // Adding a list of players', in support/adding_lists_of_players.rs: the list as the scenario
    // wrote it, and the ids the last adding answered with.
    pub list_fields: Vec<String>,
    pub list_rows: Vec<Vec<String>>,
    pub players_added:
        Option<Vec<croquetscores_domain::tournaments::tournament_player::TournamentPlayerId>>,
    // Changing a player's world ranking name, in support/changing_world_ranking_names.rs: the
    // name to change it to, where the scenario said, and the player asked about, as their id is
    // written, where it said, which entering a player, in support/entering_players.rs, reads too.
    pub world_ranking_name_said: Option<String>,
    pub player_written_as: Option<String>,
    /// The world ranking player the change is to tie the player to, where the scenario said.
    pub world_ranking_player_said: Option<String>,
    // Updating players', in support/updating_players.rs: what the next update is to change, where
    // the scenario said, and the player the last update was not refused for.
    pub player_update: PlayerSaid,
    pub player_updated:
        Option<croquetscores_domain::tournaments::tournament_player::TournamentPlayerId>,
    // Finding what players represent, in support/finding_what_players_represent.rs: how many
    // players the scenario has added, which names the next, the tournament and the id of the last,
    // which "that player" is, and what the last finding answered.
    pub representing_added: usize,
    pub representing_last: Option<(
        croquetscores_domain::tournaments::tournament::TournamentId,
        croquetscores_domain::tournaments::tournament_player::TournamentPlayerId,
    )>,
    pub representing_found: Option<
        croquetscores_application::operations::tournaments::representing_matching::RepresentingFound,
    >,
    // Adding teams', in support/adding_teams.rs: what the next team is to be, where the scenario
    // said, and the id the last adding answered with.
    pub team_said: TeamSaid,
    pub team_added: Option<croquetscores_domain::tournaments::team::TeamId>,
    /// Every request about a team's, in `support/team_requests.rs`: the team asked about, as its id
    /// is written, where the scenario said.
    pub team_written_as: Option<String>,
    // Updating teams', in support/updating_teams.rs: what the next update is to change, where the
    // scenario said, and whether it is to take the team's flag down; and the team the last update
    // was not refused for.
    pub team_update: TeamSaid,
    pub team_update_flies_no_flag: bool,
    pub team_updated: Option<croquetscores_domain::tournaments::team::TeamId>,
    /// Moving teams', in `support/moving_teams.rs`: the way to move, as written, where the scenario
    /// said.
    pub direction_written_as: Option<String>,
    /// Adding team players', in `support/adding_team_players.rs`: the id the last adding answered
    /// with.
    pub team_player_added: Option<croquetscores_domain::tournaments::team_player::TeamPlayerId>,
    /// Every request about a team's player's, in `support/team_player_requests.rs`: the player
    /// asked about, as their id is written, where the scenario said.
    pub team_player_written_as: Option<String>,
    /// Archiving team players', in `support/archiving_team_players.rs`: how many events the
    /// competition looked at had before the last archiving, where there is one.
    pub competition_events_before: usize,
    // Updating team players', in support/updating_team_players.rs: what the next update is to
    // change, where the scenario said, and the player the last update was not refused for.
    pub team_player_update: TeamPlayerSaid,
    pub team_player_updated: Option<croquetscores_domain::tournaments::team_player::TeamPlayerId>,
    /// Listing a tournament's players', in `support/listing_players.rs`: what the last listing
    /// answered.
    pub players_listed: Option<
        Vec<croquetscores_application::operations::tournaments::players_of_tournament::ListedPlayer>,
    >,
    /// Listing team players', in `support/listing_team_players.rs`: what the last listing answered.
    pub team_players_listed: Option<
        Vec<croquetscores_application::operations::tournaments::players_of_team::ListedTeamPlayer>,
    >,
    /// Asking for a team's page, in `support/asking_for_team_pages.rs`: what the last asking
    /// answered.
    pub team_page:
        Option<croquetscores_application::operations::tournaments::team_page::TeamAsPaged>,
    /// Adding competitions': what the next competition is to be, where the scenario said, its rules
    /// in `support/adding_competitions.rs` and what a block, a Swiss or a knockout is besides in
    /// `support/adding_blocks.rs`, `support/adding_swisses.rs` and `support/adding_knockouts.rs`;
    /// and the id the last adding answered with.
    pub competition_said: CompetitionSaid,
    /// Adding losers knockouts', in `support/adding_losers_knockouts.rs`.
    pub losers_knockout_said: LosersKnockoutSaid,
    /// Adding tests', in `support/adding_tests.rs`.
    pub test_said: TestSaid,
    pub competition_added: Option<croquetscores_domain::tournaments::competition::CompetitionId>,
    // Updating competitions', in support/updating_competitions.rs, and what of a block alone in
    // support/updating_blocks.rs: what the next update is to change, where the scenario said, and
    // the competition asked about, as its id is written, where it said.
    pub competition_update: CompetitionUpdateSaid,
    pub competition_written_as: Option<String>,
    /// Changing carry forwards', in `support/changing_carry_forwards.rs`: the counts the next
    /// changing is to give.
    pub carry_forward_said:
        croquetscores_domain::tournaments::competition::value_objects::carry_forward::CarryForwardCounts,
    // Entering lists of players', in support/entering_lists_of_players.rs: the list to be
    // entered, each as their id is written, and what the last entering answered.
    pub players_to_be_entered: Vec<String>,
    pub players_entered:
        Option<croquetscores_application::operations::competitions::enter_players::EnterPlayersAnswer>,
    /// Entering players', in `support/entering_players.rs`: the id the last entering answered with.
    pub competition_player_entered: Option<croquetscores_domain::tournaments::competition::CompetitionPlayerId>,
    /// Listing competitions', in `support/listing_competitions.rs`: what the last listing answered.
    pub competitions_listed: Option<
        Vec<
            croquetscores_application::operations::tournaments::competitions_of_tournament::ListedCompetition,
        >,
    >,
    /// Listing a competition's players', in `support/listing_competition_players.rs`: what the last
    /// listing answered.
    pub competition_players_listed: Option<
        Vec<
            croquetscores_application::operations::competitions::players_of_competition::ListedCompetitionPlayer,
        >,
    >,
    /// Listing a competition's games', in `support/listing_games.rs`: what the last listing
    /// answered.
    pub games_listed: Option<
        Vec<croquetscores_application::operations::competitions::games_of_competition::ListedGame>,
    >,
    /// Listing a test's players', in `support/listing_test_players.rs`: what the last listing
    /// answered.
    pub test_players_listed: Option<
        Vec<croquetscores_application::operations::competitions::players_of_test::TeamInTest>,
    >,
    // Adding games', in support/adding_games.rs: the parts the next game is to leave out, in the
    // words the scenario said them in, and what the last adding answered.
    pub game_parts_left_out: Vec<String>,
    pub game_added: Option<croquetscores_domain::tournaments::competition::GameId>,
    /// Listing teams', in `support/listing_teams.rs`: what the last listing answered.
    pub teams_listed: Option<
        Vec<croquetscores_application::operations::tournaments::teams_of_tournament::ListedTeam>,
    >,
    /// Listing the years', in `support/listing_tournament_years.rs`: what the last asking answered.
    pub years: Option<Vec<i32>>,
    /// Listing an account's tournaments', in `support/listing_tournaments_of_account.rs`: what the
    /// last asking answered.
    pub of_account: Option<
        Vec<croquetscores_application::operations::tournaments::tournaments_of_account::TournamentOfAccount>,
    >,
    /// Asking for the addresses of a website's tournaments', in
    /// `support/listing_addresses_of_website.rs`: what the last asking answered.
    pub addresses_answered: Option<Vec<String>>,
    // Asking for the fingerprints of a website's tournaments', in
    // support/asking_for_tournament_fingerprints.rs: what the last asking answered, and what the
    // one before it did, to compare with.
    pub fingerprints_answered: Option<Vec<TournamentFingerprint>>,
    pub fingerprints_before: Option<Vec<TournamentFingerprint>>,
    /// Asking for the names of a website's tournaments', in
    /// `support/listing_tournament_names_of_website.rs`, and of its competitions', in
    /// `support/listing_competition_names_of_website.rs`: what the last asking answered.
    pub names_answered: Option<Vec<String>>,
    // Every list of a website's tournaments', in support/listing_tournaments_of_website.rs: what
    // the scenario chose to narrow them by, and what the last list answered.
    pub filter_chosen:
        croquetscores_application::operations::tournaments::tournaments_of_website::FilterChosen,
    pub listed_of_website: Option<
        Vec<croquetscores_application::operations::tournaments::tournaments_of_website::TournamentOfWebsite>,
    >,
    /// Searching a website's, in `support/searching.rs`: what the last search found. A search for
    /// players alone, in `support/searching_players_of_websites.rs`, is kept here too, as one that
    /// found only players.
    pub search_found:
        Option<croquetscores_application::operations::tournaments::searching::SearchFound>,
    /// Asking for a player of a website's, in `support/asking_for_players_of_websites.rs`: the
    /// player last answered.
    pub player_of_website: Option<
        croquetscores_application::operations::tournaments::searching::PlayerOfWebsiteFound,
    >,
    /// Asking for the games of a competition for apps', in `support/asking_for_games_for_apps.rs`:
    /// what the last asking told.
    pub games_for_apps: Option<
        croquetscores_application::operations::tournaments::games_for_apps::GamesToTell,
    >,
    /// Asking for the players of a competition for apps', in
    /// `support/asking_for_players_for_apps.rs`: what the last asking told.
    pub players_for_apps: Option<
        croquetscores_application::operations::tournaments::players_for_apps::PlayersToTell,
    >,
    /// Asking for a tournament for an app's, in `support/asking_for_tournaments_for_apps.rs`: the
    /// tournament last answered.
    pub for_apps: Option<
        croquetscores_application::operations::tournaments::tournament_contents::TournamentForAppsRead,
    >,
    /// Asking for the tournaments at some addresses', in
    /// `support/listing_tournaments_at_addresses.rs`: the addresses the scenario said are asked
    /// about.
    pub addresses_asked_about: Vec<String>,
    /// Asking for a competition as an app is told of it, in
    /// `support/asking_for_competitions_for_apps.rs`: what the last asking answered.
    pub competition_for_apps: Option<
        croquetscores_application::operations::tournaments::competition_of_tournament_for_apps::CompetitionToTell,
    >,
    // Asking for the tournaments in some days', in support/listing_tournaments_in_days.rs: the
    // language the scenario said the reader reads, the sorting and page it said are asked for, and
    // the last page answered.
    pub language_read: Option<String>,
    pub sorting_asked: Option<
        croquetscores_application::operations::tournaments::tournaments_in_days::TournamentsSorting,
    >,
    pub page_asked: Option<f64>,
    pub page_answered: Option<
        croquetscores_application::operations::tournaments::tournaments_in_days::TournamentsPage,
    >,
    // Asking for a year's tournaments for an app', in support/listing_tournaments_for_apps.rs: the
    // moment the scenario said only those changed since are asked for, the size of a page it said
    // is asked for, and the last page answered.
    pub changed_since_asked: Option<croquetscores_domain::read_only_date::ReadOnlyDate>,
    pub page_size_asked: Option<f64>,
    pub page_for_apps: Option<
        croquetscores_application::operations::tournaments::tournaments_for_apps::TournamentsForAppsPage,
    >,
    /// Asking for the tournaments that changed year, in
    /// `support/listing_tournaments_changed_year.rs`, which is asked with the moment and the size
    /// of a page above: the last page answered.
    pub page_changed_year: Option<
        croquetscores_application::operations::tournaments::tournaments_for_apps::TournamentsForAppsPage<
            croquetscores_application::operations::tournaments::tournaments_changed_year::TournamentYearChanged,
        >,
    >,
    // Asking for the archived tournaments, in support/asking_for_archived_tournaments.rs, which is
    // asked with the size of a page above: the moment the scenario said only those archived since
    // are asked for, and the last page answered.
    pub archived_since_asked: Option<croquetscores_domain::read_only_date::ReadOnlyDate>,
    pub page_archived: Option<
        croquetscores_application::operations::tournaments::tournaments_for_apps::TournamentsForAppsPage<
            croquetscores_application::operations::tournaments::tournaments_archived::TournamentArchived,
        >,
    >,
    // Asking what tournaments are called', in support/naming_tournaments.rs: the ids the scenario
    // said are asked about, and what the last asking answered.
    pub ids_asked_about: Vec<String>,
    pub named: Option<
        Vec<croquetscores_application::operations::tournaments::tournaments_named::TournamentNamed>,
    >,
    /// Showing a competition's page', in `support/showing_competition_pages.rs`: what the last
    /// asking answered.
    pub competition_paged: Option<
        croquetscores_application::operations::tournaments::competition_page::CompetitionAsPaged,
    >,
    /// Reading a tournament's events', in `support/reading_tournament_events.rs`: what the last
    /// reading answered.
    pub events_read: Option<
        croquetscores_application::operations::tournaments::events_of_tournament::EventsOfTournamentAnswered,
    >,
    /// Asking for a tournament's page, in `support/asking_for_tournament_pages.rs`: what the last
    /// asking answered.
    pub page_asked_for:
        Option<croquetscores_application::operations::tournaments::tournament_page::TournamentAsPaged>,
    // The application's games, in support/asking_games.rs: what is asked of them, each asking a
    // request of its own; the competition, the team and the game the scenario last added or looked
    // at, a team added through the application among them; what the next test is to be; and what
    // the last asking answered.
    pub games: Option<Opaque<Arc<dyn croquetscores_application::ports::games::Games>>>,
    pub competition_looking: Option<croquetscores_domain::tournaments::competition::CompetitionId>,
    pub team_looking: Option<croquetscores_domain::tournaments::team::TeamId>,
    pub last_game: Option<croquetscores_domain::tournaments::competition::GameId>,
    pub test_best_of: Option<f64>,
    pub test_expected_matches: Option<f64>,
    pub games_said: Option<GamesSaid>,
    /// What the last asking what a key may do in a tournament answered: nothing, where the key does
    /// not work.
    pub key_may_do: Lookup<
        croquetscores_application::operations::tournaments::what_a_key_may_do_in_tournament::WhatAKeyMayDo,
    >,
    // Reading a tournament's public pages', in support/reading_tournament_pages.rs: what the last
    // page read answered, as whichever page it was.
    pub page_read: Behind,
    pub website: Option<String>,
    pub says: std::collections::BTreeMap<String, String>,
    /// What the last creating answered.
    pub answer: Option<
        croquetscores_application::operations::tournaments::create_tournament::CreatedTournament,
    >,
    /// Anonymising players', in `support/anonymising_players.rs`: each player chosen, with what the
    /// scenario called them, since once anonymised they are no longer called it.
    pub players_chosen: Vec<(
        String,
        croquetscores_application::operations::tournaments::anonymise_players::ChosenPlayer,
    )>,
    /// The comment the next anonymising is sent with, in `support/anonymising_players.rs`.
    pub comment: String,
    /// The commentaries and notes chosen to have the name taken out of them, in
    /// `support/anonymising_players.rs`: each as `commentary` or `note`, with the title it had and
    /// the tournament the scenario created as a name, and its id, since once the name is taken out
    /// it may no longer have that title.
    pub writing_chosen: Vec<(String, String, String, String)>,
    /// The name the next anonymising is to take out of the writing chosen.
    pub name_to_take_out: String,
    /// What the last search for players to anonymise was for.
    pub searched_for: String,
    /// Every event kept of the tournaments the scenario created, as it was noted.
    pub events_noted: Vec<serde_json::Value>,
    /// What the last search for players to anonymise answered, in
    /// `support/anonymising_players.rs`; nothing where it was refused or not asked.
    pub to_anonymise: Option<
        croquetscores_application::operations::tournaments::players_to_anonymise::PlayersToAnonymiseFound,
    >,
    /// What the last reading of the anonymisings done answered, in
    /// `support/reading_anonymisings.rs`; nothing where it was refused or not asked.
    pub anonymisings_done: Option<
        Vec<croquetscores_application::operations::tournaments::anonymisings_done::AnonymisingDone>,
    >,
}

/// How the stand-in for the world rankings' site answers a sport's list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ListAnswer {
    /// With the list, as the scenario has written it.
    List,
    /// With a failure.
    Failure,
    /// With the list, after the reading has stopped waiting for it.
    Late,
}

/// What stands in for the world rankings' site, as the scenarios tell it: what each sport's list
/// holds and how it answers. What it is, a site on a port of its own or anything else that answers
/// as the site does, is for the infrastructure's steps to say (`support/world_rankings.rs`).
pub trait Rankings: Send + Sync {
    /// Adds a line naming `full_name` to `sport`'s list, with the country a golf croquet line says,
    /// as the three letters that sport writes it in, which an association croquet line does not.
    ///
    /// # Panics
    ///
    /// Implementations may panic where a lock on what they were told has been poisoned by a panic
    /// while it was held.
    fn names(&self, sport: WorldRankingSport, full_name: &str, country: Option<&str>);

    /// Takes every line naming `full_name` off `sport`'s list.
    ///
    /// # Panics
    ///
    /// Implementations may panic where a lock on what they were told has been poisoned by a panic
    /// while it was held.
    fn no_longer_names(&self, sport: WorldRankingSport, full_name: &str);

    /// Gives the player named `was` the name `now`, as the rankings do when a player's name is
    /// corrected: the line keeps its number, so it is still the same player.
    ///
    /// # Panics
    ///
    /// Implementations may panic where a lock on what they were told has been poisoned by a panic
    /// while it was held.
    fn renames(&self, sport: WorldRankingSport, was: &str, now: &str);

    /// Adds `line` to `sport`'s list exactly as it is written.
    ///
    /// # Panics
    ///
    /// Implementations may panic where a lock on what they were told has been poisoned by a panic
    /// while it was held.
    fn has(&self, sport: WorldRankingSport, line: &[u8]);

    /// Empties `sport`'s list.
    ///
    /// # Panics
    ///
    /// Implementations may panic where a lock on what they were told has been poisoned by a panic
    /// while it was held.
    fn empties(&self, sport: WorldRankingSport);

    /// Answers `sport`'s list as `how` says.
    ///
    /// # Panics
    ///
    /// Implementations may panic where a lock on what they were told has been poisoned by a panic
    /// while it was held.
    fn answers(&self, sport: WorldRankingSport, how: ListAnswer);

    /// Nothing listening is as unreachable as a site gets.
    fn cannot_be_reached(&self);

    /// The path of every request made of it, in order.
    ///
    /// # Panics
    ///
    /// Implementations may panic where a lock on what they were told has been poisoned by a panic
    /// while it was held.
    fn asked(&self) -> Vec<String>;

    /// The path `sport`'s list is served at.
    fn path_of(&self, sport: WorldRankingSport) -> String;
}

/// What keeps the world ranking players, as the scenarios read them back: from where anybody would
/// read them, and not through what keeps them.
#[async_trait]
pub trait KeepsWorldRankings: Send + Sync {
    /// Every name kept for `sport`, archived or not.
    ///
    /// # Panics
    ///
    /// Implementations may panic where the database cannot be reached or does not take the query.
    async fn names_kept(&self, sport: WorldRankingSport) -> Vec<String>;

    /// Whether the player of `sport` called `name` is archived, or nothing where nobody is kept by
    /// it.
    ///
    /// # Panics
    ///
    /// Implementations may panic where the database cannot be reached or does not take the query.
    async fn archived(&self, sport: WorldRankingSport, name: &str) -> Option<bool>;

    /// Puts a player called `name` straight into `sport`'s table, as an import would have left
    /// them, with the next world ranking number and, where the sport has countries, from England.
    /// Nothing where a player of that name is already there.
    ///
    /// # Panics
    ///
    /// Implementations may panic where the database cannot be reached or does not take the player.
    async fn put_in(&self, sport: WorldRankingSport, name: &str);

    /// Puts a golf croquet player called `name` from `country` straight into its table, with the
    /// next world ranking number, whether or not a player of that name is there already: a name and
    /// a country are what tell two golf croquet players apart.
    ///
    /// # Panics
    ///
    /// Implementations may panic where the database cannot be reached or does not take the player.
    async fn put_in_from(&self, name: &str, country: &str);

    // Changes one thing of the player of `sport` called `name` straight in the table, as an import
    // would have left it: when they last changed, when they were archived, where they are from, or
    // their world ranking number.
    /// Changes when the player of `sport` called `name` last changed.
    ///
    /// # Panics
    ///
    /// Implementations may panic where the database cannot be reached or does not take the change,
    /// or where `name` is not kept just once.
    async fn last_changed_at(&self, sport: WorldRankingSport, name: &str, at: &str);

    /// Changes when the player of `sport` called `name` was archived.
    ///
    /// # Panics
    ///
    /// Implementations may panic where the database cannot be reached or does not take the change,
    /// or where `name` is not kept just once.
    async fn archived_at(&self, sport: WorldRankingSport, name: &str, at: &str);

    /// Changes where the player of `sport` called `name` is from.
    ///
    /// # Panics
    ///
    /// Implementations may panic where the database cannot be reached or does not take the change,
    /// or where `name` is not kept just once.
    async fn is_from(&self, sport: WorldRankingSport, name: &str, country: &str);

    /// Changes the world ranking number of the player of `sport` called `name`.
    ///
    /// # Panics
    ///
    /// Implementations may panic where the database cannot be reached or does not take the change,
    /// or where `name` is not kept just once.
    async fn numbered(&self, sport: WorldRankingSport, name: &str, number: i64);

    /// The site's own identifier for each player of `sport` called `name`.
    ///
    /// # Panics
    ///
    /// Implementations may panic where the database cannot be reached or does not take the query.
    async fn identifiers(&self, sport: WorldRankingSport, name: &str) -> Vec<String>;

    /// The site's own identifier for each golf croquet player called `name` from `country`.
    ///
    /// # Panics
    ///
    /// Implementations may panic where the database cannot be reached or does not take the query.
    async fn identifiers_from(&self, name: &str, country: &str) -> Vec<String>;

    /// Ties a tournament that cannot be read to the association croquet player called `name`, in
    /// the read models of the tournaments' players, as a copy of a player tied to them that names
    /// no tournament.
    ///
    /// # Panics
    ///
    /// Implementations may panic where the database cannot be reached or does not take the change,
    /// or where no tournament's player is tied to them.
    async fn tie_an_unreadable_tournament_to(&self, name: &str);

    /// The name of the world ranking player, of either sport, that the tournament player whose id
    /// is `player` is kept with in the read models of the tournaments' players, or nothing where
    /// they are kept with none.
    ///
    /// # Panics
    ///
    /// Implementations may panic where the database cannot be reached or does not take the query,
    /// or where no tournament player has that id.
    async fn known_as(&self, player: &str) -> Option<String>;
}

/// The world rankings', in `support/world_rankings.rs` and beside it.
#[derive(Debug, Default)]
pub struct WorldRankings {
    // What reads the lists, the stand-in for the site it reads them from, and what keeps the
    // players.
    pub lists: Option<Opaque<Arc<dyn WorldRankingLists>>>,
    pub rankings: Option<Opaque<Arc<dyn Rankings>>>,
    pub keeping: Option<Opaque<Arc<dyn KeepsWorldRankings>>>,
    /// What the last reading of a list answered, or refused with.
    pub read: Option<Result<Vec<ListedPlayer>, Failure>>,
    // Everything the last import reported, in order, and every error said, with its details, in
    // the words a log would have them in.
    pub reports: Arc<Mutex<Vec<ImportReport>>>,
    pub errors: Arc<Mutex<Vec<String>>>,
    /// Whether the queue refuses what the import gives it, as an administrator who cannot be
    /// reached would.
    pub queue_refusing: Arc<AtomicBool>,
    /// Whether the reading of the lists fails as the site itself fails, which is not a list
    /// refused: what a broken connection to the database or a mistake in the code would do.
    pub reading_broken: Arc<AtomicBool>,
    /// What the last finding of the players a name may be answered.
    pub matched: Option<PlayersMatching>,
    // What the next asking for a sport's players for an app asks, and what the last answered.
    pub players_changed_since_asked: Option<ReadOnlyDate>,
    pub players_page_size_asked: Option<f64>,
    pub players_for_apps: Option<WorldRankingPlayersForAppsPage>,
    // The countries the lists of events name, as the scenario says they do, and what the last
    // listing of the tournaments in countries they do not name answered.
    pub listed_countries: Arc<ListedCountries>,
    pub unlisted: Option<Vec<TournamentInUnlistedCountry>>,
}

/// The countries each sport's list of events names, which is nothing until a scenario says
/// otherwise. The reading of the files they come from is the infrastructure's
/// (`world_rankings/file_countries.feature`).
#[derive(Debug, Default)]
pub struct ListedCountries {
    /// The countries named, by sport.
    pub named:
        Mutex<std::collections::HashMap<WorldRankingSport, std::collections::HashSet<String>>>,
}

impl WorldRankingCountries for ListedCountries {
    /// The countries `sport`'s list of events names, as the scenario says it does.
    ///
    /// # Panics
    ///
    /// Where a lock on the countries named has been poisoned by a panic while it was held.
    fn countries_of(&self, sport: WorldRankingSport) -> std::collections::HashSet<String> {
        self.named
            .lock()
            .expect("the countries named")
            .get(&sport)
            .cloned()
            .unwrap_or_default()
    }
}

/// A breached password check that knows what the scenario tells it, and remembers what it was
/// asked, for confirming's scenarios. Of its own rather than Have I Been Pwned's fake: what is
/// asked of the service is specified with the service, and what confirming's scenarios ask is only
/// whether it was asked and about what.
#[derive(Debug, Default)]
pub struct KnownBreaches {
    /// The passwords the scenario says are breached.
    pub known: Mutex<Vec<String>>,
    /// Every password it was asked about, in the order it was asked.
    pub asked: Mutex<Vec<String>>,
    /// Where the scenario says so, what every asking waits at until the others have asked, so that
    /// confirmations sent at once have all read before any of them writes.
    pub held: Mutex<Option<Arc<tokio::sync::Barrier>>>,
    /// Where the scenario says so, what is done to an account, in a request of its own, while the
    /// next password is asked about.
    pub meanwhile: Opaque<Mutex<Option<WhileChecking>>>,
}

#[async_trait]
impl BreachedPasswords for KnownBreaches {
    /// Whether `password` is one the scenario says is breached, once it has waited for the others
    /// and had done what the scenario says is done meanwhile.
    ///
    /// # Panics
    ///
    /// Where a lock on what it was asked, what holds it, what is done meanwhile or what it knows
    /// has been poisoned by a panic while it was held.
    async fn is_breached(&self, password: &str) -> Result<bool, Failure> {
        self.asked
            .lock()
            .expect("what it was asked")
            .push(password.to_owned());
        let held = self.held.lock().expect("what holds it").clone();
        if let Some(held) = held {
            wait_for_the_other(&held).await?;
        }
        let meanwhile = self.meanwhile.0.lock().expect("what is done").take();
        if let Some(done) = meanwhile {
            done_meanwhile(done).await?;
        }
        Ok(self
            .known
            .lock()
            .expect("what it knows")
            .iter()
            .any(|known| known == password))
    }
}

/// Waits at `barrier` until the other has come to it, or fails where it has not in ten seconds, so
/// that a scenario whose other half never comes fails rather than hanging.
pub async fn wait_for_the_other(barrier: &tokio::sync::Barrier) -> Result<(), Failure> {
    tokio::time::timeout(std::time::Duration::from_secs(10), barrier.wait())
        .await
        .map(|_| ())
        .map_err(|_| "The other never came.".into())
}

/// The first loads of the account confirming makes, taken in pairs, so that two confirmations sent
/// at once have both read the account before either goes on, in the reading and again in the
/// writing. Only the first four: a load after those, judging the link again, has no other to wait
/// for.
#[derive(Debug)]
pub struct Pairing {
    pub barrier: tokio::sync::Barrier,
    pub left: std::sync::atomic::AtomicUsize,
}

/// What Google says about the reader, as the scenario has told it.
#[derive(Debug, Default, Clone)]
pub struct Google {
    pub subject: String,
    pub email_address: String,
    pub verified: bool,
    pub name: Option<String>,
}

/// What the next finding of a Google account does besides finding it.
pub enum GoogleFinding {
    /// Finds nothing, as a finding that looked before another signing in had linked it would.
    TooEarly,
    /// Finds the account, then has this done to it before the signing in goes on.
    ThenMeanwhile(WhileChecking),
}

impl fmt::Debug for GoogleFinding {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::TooEarly => "TooEarly",
            Self::ThenMeanwhile(_) => "ThenMeanwhile",
        })
    }
}

/// Something done to an account while a password is checked, in a request of its own.
pub type WhileChecking = std::pin::Pin<Box<dyn std::future::Future<Output = ()> + Send + 'static>>;

/// Does `done` in a task of its own and waits for it, but no more than ten seconds. What it does
/// may wait on a lock the request it is done during holds, while that request waits for it, and
/// nothing would ever end that: so a scenario fails rather than hangs.
pub async fn done_meanwhile(done: WhileChecking) -> Result<(), Failure> {
    tokio::time::timeout(std::time::Duration::from_secs(10), tokio::spawn(done))
        .await
        .map_err(|_| "What was done meanwhile waited on the request it was done during.")?
        .map_err(|failure| format!("What was done meanwhile failed: {failure}"))?;
    Ok(())
}

/// A setting of a new password, as it was sent, so that the same setting can be sent again.
#[derive(Debug, Clone)]
pub struct Setting {
    pub request_id: String,
    pub link: String,
    pub password: String,
    pub confirmation: String,
}

/// The passwords a change of password is given.
#[derive(Debug, Default, Clone)]
pub struct Changing {
    pub current: Option<String>,
    pub new: Option<String>,
    pub confirmed: Option<String>,
}

/// A confirmation a scenario is building, before it is submitted. The request id is minted once, so
/// that submitting the same confirmation again submits the same id, which is the whole of what
/// "again" means.
#[derive(Debug, Clone)]
pub struct Building {
    pub request_id: String,
    pub link: String,
    pub name: String,
    pub password: String,
    pub password_confirmation: String,
}

/// Confirming's, in `support/confirming.rs`: the address whose emails "that email" means, the link
/// the scenario has hold of, the confirmation it is building, how each submission was answered, and
/// what each asking what a link is worth answered, a link to confirm and a link to set a new
/// password apart.
#[derive(Debug, Default)]
pub struct Confirmations {
    pub address_in_hand: Option<String>,
    pub link_in_hand: Option<String>,
    pub building: Option<Building>,
    pub built: Vec<Building>,
    pub outcomes: Vec<Option<String>>,
    pub worths: Vec<String>,
    /// What asking what a link to set a new password is worth answered, as codes, kept apart from
    /// confirming's so that a scenario asking both cannot compare one with the other.
    pub set_new_password_worths: Vec<String>,
    // The askings', in support/sending_again.rs and beside it: the account taken hold of before it
    // was forgotten, since it is no longer found by its address after; the website an asking is
    // from; and the last asking, its request id and what it asked about, an account or an
    // address, for the asking sent again.
    pub held: Option<String>,
    pub asking_from: Option<String>,
    pub asking: Option<(String, String)>,
    /// What the next finding of an account by its address does to it once it is found.
    pub address_finding: Opaque<Arc<Mutex<Option<WhileChecking>>>>,
    pub pairing: Arc<Mutex<Option<Arc<Pairing>>>>,
}

/// The world of the application's features about accounts, and about tournaments.
#[derive(Debug, Default, World)]
pub struct Accounts {
    // What keeps the accounts, and what the infrastructure's steps stood up behind it.
    pub keeping: Option<Opaque<Arc<dyn KeepsAccounts>>>,
    pub behind: Behind,
    /// What the steps of a script an administrator runs keep of its run, which only they look into.
    pub script: Behind,
    /// What the scenario said the moment is, if it said.
    pub now: Option<ReadOnlyDate>,
    // Every account kept, in the order it was first kept, and by the address it was registered at.
    pub kept: Vec<AccountId>,
    pub registered_at: Vec<(String, Vec<AccountId>)>,
    /// The account the scenario is doing things to.
    pub account: Option<Account>,
    /// The code of the last refusal, or the words of the last failure.
    pub failure: Option<String>,
    // The application's mediator, which the infrastructure's steps put together; the registrations
    // a scenario has written and how each sending of one was answered, the rules the last refusal
    // named, and whether recording an account will fail.
    pub mediator: Option<Mediator>,
    pub registrations: Vec<(String, String)>,
    pub outcomes: Vec<Option<String>>,
    pub broken: Vec<croquetscores_application::mediator::broken_rule::BrokenRule>,
    pub rules_checked: usize,
    pub refusing: Arc<AtomicBool>,
    // What the parts of the application stood up share: the site's links, which one makes and
    // another reads, the validation they are asked through, and the password hasher.
    pub links: Option<Opaque<Arc<dyn Links>>>,
    pub validation: Option<ValidationBehaviour>,
    pub passwords: Option<Opaque<Arc<dyn PasswordHasher>>>,
    pub breaches: Arc<KnownBreaches>,
    pub confirmations: Confirmations,
    // Signing in's, in support/signing_in.rs: what is done while the next password is checked; the
    // signings in waiting to be sent at once; and the account each signing in was answered with, or
    // nothing where it was refused.
    pub while_checking: Opaque<Arc<Mutex<Option<WhileChecking>>>>,
    pub waiting: Vec<(String, String)>,
    pub answers: Vec<Option<AccountId>>,
    pub passwords_imported: Vec<(String, String)>,
    /// Setting a new password's, in `support/setting_new_password.rs`: the last setting sent, for
    /// the same setting sent again.
    pub setting: Option<Setting>,
    // What the next setting carries besides its password, where the scenario said.
    pub next_confirmation: Option<String>,
    pub next_request_id: Option<String>,
    /// Changing a password's, in `support/changing_password.rs`: the passwords the scenario gave.
    pub changing: Changing,
    // Changing a name's, in support/changing_name.rs: the name the scenario gave, and how many
    // events the account had before it was changed.
    pub new_name: Option<String>,
    pub events_before: usize,
    // Moving an account's, in support/changing_email_address.rs: the address the scenario gave,
    // and what asking what a link is worth answered.
    pub new_address: Option<String>,
    pub moving_worth: Option<croquetscores_application::operations::accounts::what_a_moving_link_is_worth::MovingLinkWorth>,
    // Giving and taking roles', in support/giving_roles.rs: the address to give a role to, the
    // role, and the account to take one from, as the scenario gave them; the takings waiting to be
    // sent at once; and the accounts the last listing answered with.
    pub role_to: Option<String>,
    pub role: Option<String>,
    pub role_from: Option<String>,
    pub takings: Opaque<Vec<croquetscores_application::operations::accounts::remove_role::RemoveRole>>,
    pub listed: Option<Vec<croquetscores_application::operations::accounts::accounts_with_role::AccountWithRole>>,
    // Making API keys', in support/making_api_keys.rs: what the next key is given, the keys made,
    // by their ids, and the keys the last listing of an account's, or of every account's, answered
    // with.
    pub key_label: Option<String>,
    pub key_scope: Option<String>,
    pub key_tournament: Option<String>,
    // Not shown when the world is, since a key is a way in.
    pub keys_made: Opaque<Vec<(String, String)>>,
    pub every_key: Option<
        Vec<croquetscores_application::operations::accounts::api_keys_of_every_account::ApiKeyOfAnAccount>,
    >,
    pub keys_listed: Option<Vec<croquetscores_application::operations::accounts::api_keys_of_account::ApiKeyShown>>,
    /// Reading the log's, in `support/reading_the_log.rs`: the page the last reading answered, who
    /// read it, and the id of each entry kept, by what it says, from `support/kept_log.rs`.
    pub log_read: Option<croquetscores_application::operations::logs::log_entries::LogPage>,
    pub log_reader: Option<String>,
    /// The range the log is to be read in, as an administrator enters it.
    pub log_from: Option<String>,
    pub log_to: Option<String>,
    pub log_kept: std::collections::HashMap<String, String>,
    // Knowing who a key belongs to's, in support/identifying_api_keys.rs: what presenting the
    // last key answered, and the limits that key is to be changed to.
    pub identified:
        Lookup<croquetscores_application::operations::accounts::identify_api_key::ApiKeyIdentified>,
    pub new_per_minute: Option<f64>,
    pub new_per_day: Option<f64>,
    /// Forgetting's, in `support/forgetting.rs`: the forgettings waiting to be sent at once.
    pub forgettings: Opaque<Vec<croquetscores_application::operations::accounts::forget_account::ForgetAccount>>,
    /// Finding a profile's, in `support/finding_profiles.rs`: what the last asking answered.
    pub profile: Lookup<croquetscores_application::operations::accounts::account_profile::Profile>,
    /// Finding a signed in account's, in `support/finding_signed_in_accounts.rs`: what the last
    /// asking answered.
    pub signed_in_account:
        Lookup<croquetscores_application::operations::accounts::signed_in_account::AccountSignedInTo>,
    // Signing in with Google's, in support/signing_in_with_google.rs: what Google says about the
    // reader, how many signings in with Google wait to be sent at once, and what the next finding of
    // a Google account does besides.
    pub google: Google,
    pub google_waiting: usize,
    pub google_finding: Arc<Mutex<Option<GoogleFinding>>>,
    // Asking for emergency access's, in support/asking_for_emergency_access.rs: the address each
    // person the scenario named is reached at, what the next asking says, and what asking when the
    // person may ask again answered.
    pub people: Vec<(String, String)>,
    pub emergency_message: String,
    /// Nothing until it was asked; then the moment the account may ask again, or nothing again
    /// where it may ask now.
    pub may_ask_again: Lookup<ReadOnlyDate>,
    /// Tournaments', in `support/tournaments.rs` and beside it.
    pub tournaments: Tournaments,
    /// Commentaries', in `support/commentaries.rs` and beside it.
    pub commentaries: Commentaries,
    /// Manager notes', in `support/manager_notes.rs` and beside it.
    pub manager_notes: ManagerNotes,
    /// World rankings', in `support/world_rankings.rs` and beside it.
    pub world_rankings: WorldRankings,
}

impl Accounts {
    /// The account the scenario took hold of.
    ///
    /// # Panics
    ///
    /// Where no account has been taken hold of.
    pub fn account_held(&self) -> String {
        self.confirmations
            .held
            .clone()
            .expect("No account has been taken hold of.")
    }

    /// The moment the scenario said it is, or the moment a scenario that names none is at.
    pub fn moment(&self) -> ReadOnlyDate {
        self.now.unwrap_or_else(|| moment(THE_MOMENT))
    }

    /// What keeps the accounts.
    ///
    /// # Panics
    ///
    /// Where no part of the application has been stood up.
    pub fn keeping(&self) -> Arc<dyn KeepsAccounts> {
        Arc::clone(
            &self
                .keeping
                .as_ref()
                .expect("Nothing keeps accounts: no part of the application has been stood up.")
                .0,
        )
    }

    /// The application's mediator, which the infrastructure's steps put together.
    ///
    /// # Panics
    ///
    /// Where no part of the application has been stood up.
    pub fn mediator(&self) -> &Mediator {
        self.mediator
            .as_ref()
            .expect("No part of the application has been stood up.")
    }

    /// The site's links, which one part of the application makes and another reads.
    ///
    /// # Panics
    ///
    /// Where no part of the application that makes links has been stood up.
    pub fn links(&self) -> Arc<dyn Links> {
        Arc::clone(
            &self
                .links
                .as_ref()
                .expect("No part of the application that makes links has been stood up.")
                .0,
        )
    }

    /// The application's password hasher, which checks today's hashes and imported ones.
    ///
    /// # Panics
    ///
    /// Where no part of the application that hashes passwords has been stood up.
    pub fn passwords(&self) -> Arc<dyn PasswordHasher> {
        Arc::clone(
            &self
                .passwords
                .as_ref()
                .expect("No part of the application that hashes passwords has been stood up.")
                .0,
        )
    }

    /// The keyed hash of `address` an account is found by.
    ///
    /// # Panics
    ///
    /// Where `address` is not an email address, or no part of the application has been stood up.
    pub fn hash(&self, address: &str) -> String {
        self.keeping()
            .hash(&EmailAddress::new(address).expect("an email address"))
    }

    /// Keeps what `account` recorded, as a command would, and notes it among the accounts kept. A
    /// refusal is kept for the scenario rather than failing the step.
    ///
    /// # Panics
    ///
    /// Where no part of the application has been stood up, or `registered_at` is not an email
    /// address.
    pub async fn keep(&mut self, mut account: Account, registered_at: Option<&str>) {
        let id = account.id().clone();
        let outcome = self
            .keeping()
            .append(&id, account.expected_version(), account.recorded())
            .await;
        match outcome {
            Ok(()) => {
                let _kept = account.hand_over();
                self.failure = None;
                if !self.kept.contains(&id) {
                    self.kept.push(id.clone());
                    if let Some(address) = registered_at {
                        let comparable = EmailAddress::new(address)
                            .expect("an email address")
                            .comparable();
                        match self
                            .registered_at
                            .iter_mut()
                            .find(|(at, _)| *at == comparable)
                        {
                            Some((_, ids)) => ids.push(id.clone()),
                            None => self.registered_at.push((comparable, vec![id.clone()])),
                        }
                    }
                }
            }
            Err(failure) => self.failure = Some(code_of(&failure)),
        }
        self.account = Some(account);
    }

    /// Keeps what `account` recorded, leaving the account the scenario is doing things to as it
    /// was.
    ///
    /// # Panics
    ///
    /// Where no part of the application has been stood up.
    pub async fn keep_aside(&mut self, account: Account) {
        let in_hand = self.account.take();
        self.keep(account, None).await;
        self.account = in_hand;
    }

    /// Registers the account `id` at `address`, at the scenario's moment, and keeps it.
    ///
    /// # Panics
    ///
    /// Where `address` is not an email address, or no part of the application has been stood up.
    /// Otherwise never in practice: only where `Account::register` does, and it says why it does
    /// not.
    pub async fn register(&mut self, address: &str, id: AccountId) {
        let at = self.moment();
        let account = Account::register(
            id,
            &EmailAddress::new(address).expect("an email address"),
            &self.hash(address),
            at,
        );
        self.keep(account, Some(address)).await;
    }

    /// The account the scenario is doing things to, read back afresh, as a command would load it.
    ///
    /// # Panics
    ///
    /// Where no account has been registered, no part of the application has been stood up, or the
    /// account cannot be read back.
    pub async fn the_account(&mut self) -> Account {
        let id = self
            .account
            .as_ref()
            .expect("No account has been registered.")
            .id()
            .clone();
        self.read_back(&id).await.expect("read back")
    }

    /// The account `id`, as a command would load it.
    ///
    /// # Panics
    ///
    /// Where no part of the application has been stood up.
    pub async fn read_back(&self, id: &AccountId) -> Result<Account, Failure> {
        self.keeping().read_back(id).await
    }

    /// The account the scenario is doing things to, changed by `change`, and kept.
    ///
    /// # Panics
    ///
    /// As `the_account` does: where no account has been registered, no part of the application has
    /// been stood up, or the account cannot be read back.
    pub async fn change(&mut self, change: impl FnOnce(&mut Account, ReadOnlyDate)) {
        let mut account = self.the_account().await;
        change(&mut account, self.moment());
        self.keep(account, None).await;
    }

    /// Every account registered at `address`, in the order they were kept.
    ///
    /// # Panics
    ///
    /// Where `address` is not an email address.
    pub fn registered_for(&self, address: &str) -> Vec<AccountId> {
        let comparable = EmailAddress::new(address)
            .expect("an email address")
            .comparable();
        self.registered_at
            .iter()
            .find(|(at, _)| *at == comparable)
            .map_or_else(Vec::new, |(_, ids)| ids.clone())
    }

    /// Makes the account last registered at `address`, read back afresh, the one the scenario is
    /// doing things to.
    ///
    /// # Panics
    ///
    /// Where `address` is not an email address, no account was registered at it, no part of the
    /// application has been stood up, or the account cannot be read back.
    pub async fn the_account_for(&mut self, address: &str) {
        let id = self
            .registered_for(address)
            .last()
            .cloned()
            .unwrap_or_else(|| panic!("No account was registered for {address}."));
        let account = self.read_back(&id).await.expect("read back");
        self.account = Some(account);
    }

    /// The account found at `address`, in any case, read back.
    ///
    /// # Panics
    ///
    /// Where `address` is not an email address, no part of the application has been stood up,
    /// looking for the account fails, or the account found cannot be read back.
    pub async fn account_at(&self, address: &str) -> Option<Account> {
        let address = EmailAddress::new(address).expect("an email address");
        let id = self.keeping().find(&address).await?;
        Some(self.read_back(&id).await.expect("read back"))
    }

    /// The account found at `address`, in any case, read back.
    ///
    /// # Panics
    ///
    /// Where there is no account at `address`, or as `account_at` does: where `address` is not an
    /// email address, no part of the application has been stood up, looking fails, or the account
    /// cannot be read back.
    pub async fn the_account_at(&self, address: &str) -> Account {
        self.account_at(address)
            .await
            .unwrap_or_else(|| panic!("There is no account for {address}."))
    }

    /// Kept for the scenario to look at: the answer, or the code it was refused with and the rules
    /// it broke.
    pub fn answered_or_refused<T>(&mut self, outcome: Result<T, Failure>) -> Option<T> {
        self.broken = Vec::new();
        self.rules_checked = 0;
        match outcome {
            Ok(answer) => {
                self.failure = None;
                Some(answer)
            }
            Err(failure) => {
                if let Some(broken) =
                    croquetscores_application::mediator::validation_behaviour::broken_by(&failure)
                {
                    self.broken = broken.to_vec();
                }
                self.failure = Some(code_of(&failure));
                None
            }
        }
    }

    /// Every email queued, given up or not, in the order it was queued.
    ///
    /// # Panics
    ///
    /// Where no part of the application has been stood up, or reading the queue fails.
    pub async fn emails(&self) -> Vec<SeenEmail> {
        self.keeping().emails().await
    }

    /// The name and what was kept of each of the account's events, as they are kept.
    ///
    /// # Panics
    ///
    /// Where no part of the application has been stood up, or reading the events fails.
    pub async fn events_of(&self, id: &AccountId) -> Vec<(String, Value)> {
        self.keeping().kept_events(id).await
    }
}

// What every feature says ----------------------------------------------------

/// Sets the moment the scenario is at.
///
/// # Panics
///
/// Where the moment written cannot be read.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the moment {string}")]
fn the_moment(world: &mut Accounts, written: String) {
    world.now = Some(moment(&written));
}

/// Moves the scenario's moment on by `hours` hours. Here, with the world's moment, and not with
/// any one feature's steps, since features of several kinds wait on a clock.
///
/// # Panics
///
/// Where the time moved by is more milliseconds than an `i64` holds, or the moment moved to is
/// further from the start of 1970 than a moment can be, as `shifted_by` says: no number a feature
/// gives comes near either.
#[given(expr = "{int} hours have passed")]
fn hours_have_passed(world: &mut Accounts, hours: i64) {
    world.now = Some(croquetscores_application::moments::shifted_by(
        world.moment(),
        hours * croquetscores_application::moments::AN_HOUR,
    ));
}

/// Moves the account registered at `from` to `to`, confirming it first where it is not.
///
/// # Panics
///
/// Where no account was registered at `from`, either address is not an email address, no part of
/// the application has been stood up, the account cannot be read back, or confirming or moving it
/// is refused. Otherwise never in practice: only where `Account::change_email_address` or
/// `Account::confirm` does, and each says why it does not.
#[given(expr = "the account for {string} is moved to {string}")]
#[when(expr = "the account for {string} is moved to {string}")]
async fn the_account_for_is_moved(world: &mut Accounts, from: String, to: String) {
    world.the_account_for(&from).await;
    let hash = world.hash(&to);
    let address = EmailAddress::new(&to).expect("an email address");
    let name = PersonName::new("Sam Someone").expect("a name");
    // Only a confirmed account is moved, so one that is not is confirmed first.
    world
        .change(|account, at| {
            if !account.confirmed() {
                account
                    .confirm(&name, Some("a password hash"), at)
                    .expect("confirmed");
            }
            account
                .change_email_address(&address, &hash, at)
                .expect("moved");
        })
        .await;
}

/// A role as a feature names it, "Administrator" or "AC World Ranking Officer", written as a
/// request carries it. Not checked against the roles there are, since some scenarios name one there
/// is not, to see it refused.
pub fn role_written(name: &str) -> String {
    name.to_lowercase().replace(' ', "-")
}

/// A role, as a scenario names it, which has to be one there is.
///
/// # Panics
///
/// Where there is no role called `name`.
pub fn role_called(name: &str) -> Role {
    Role::from_str(&role_written(name))
        .unwrap_or_else(|_| panic!("There is no role called {name}."))
}

// Given and taken away by somebody the scenario does not name, since who may give one is for
// add_role.feature and remove_role.feature to say, and a scenario elsewhere only needs the role
// held.
/// Gives the account at `address` the role `role`.
///
/// # Panics
///
/// Where there is no role called `role`, no account at `address`, no part of the application has
/// been stood up, or giving the role is refused. Otherwise never in practice: only where
/// `Account::add_role` does, and it says why it does not.
#[given(expr = "{string} has been given the role {string}")]
async fn has_been_given_the_role(world: &mut Accounts, address: String, role: String) {
    let role = role_called(&role);
    let mut account = world.the_account_at(&address).await;
    account
        .add_role(role, &AccountId::mint(), world.moment())
        .expect("given");
    world.keep_aside(account).await;
}

/// Takes the role `role` away from the account at `address`.
///
/// # Panics
///
/// Where there is no role called `role`, no account at `address`, no part of the application has
/// been stood up, or taking the role away is refused. Otherwise never in practice: only where
/// `Account::remove_role` does, and it says why it does not.
#[given(expr = "{string} has had the role {string} taken away")]
async fn has_had_the_role_taken_away(world: &mut Accounts, address: String, role: String) {
    let role = role_called(&role);
    let mut account = world.the_account_at(&address).await;
    account
        .remove_role(role, &AccountId::mint(), world.moment())
        .expect("taken away");
    world.keep_aside(account).await;
}

/// Checks the last request was refused with `code`.
///
/// # Panics
///
/// Where it was not refused, or was refused with another code.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "it is refused with {string}")]
fn it_is_refused_with(world: &mut Accounts, code: String) {
    assert_eq!(
        world.failure.as_deref(),
        Some(code.as_str()),
        "It was not refused with it."
    );
}

/// Checks the last request was not refused.
///
/// # Panics
///
/// Where it was refused.
#[then(expr = "it is not refused")]
fn it_is_not_refused(world: &mut Accounts) {
    assert_eq!(world.failure, None, "It was refused.");
}

/// Checks an email of `kind` is queued for `to`.
///
/// # Panics
///
/// Where none is, no part of the application has been stood up, or reading the queue fails.
#[then(expr = "the email {string} is queued for {string}")]
async fn the_email_is_queued(world: &mut Accounts, kind: String, to: String) {
    let emails = world.emails().await;
    assert!(
        emails
            .iter()
            .any(|email| email.kind == kind && email.to.as_deref() == Some(to.as_str())),
        "It is not queued: {emails:?}"
    );
}

/// Checks no email of `kind` is queued for `to`.
///
/// # Panics
///
/// Where one is, no part of the application has been stood up, or reading the queue fails.
#[then(expr = "the email {string} is not queued for {string}")]
async fn is_not_queued_for(world: &mut Accounts, kind: String, to: String) {
    let emails = world.emails().await;
    assert!(
        !emails
            .iter()
            .any(|email| email.kind == kind && email.to.as_deref() == Some(to.as_str())),
        "It is queued: {emails:?}"
    );
}

// An email given up is kept a while, to be looked into, and is not waiting to be sent.
/// Checks no email is waiting to be sent.
///
/// # Panics
///
/// Where one is, no part of the application has been stood up, or reading the queue fails.
#[then(expr = "nothing is queued to be sent")]
async fn nothing_is_queued(world: &mut Accounts) {
    let waiting: Vec<SeenEmail> = world
        .emails()
        .await
        .into_iter()
        .filter(|email| !email.given_up)
        .collect();
    assert!(
        waiting.is_empty(),
        "Something is queued to be sent: {waiting:?}"
    );
}

/// Checks exactly one of the requests sent at once was refused, with `code`.
///
/// # Panics
///
/// Where none was, more than one was, or it was refused with another code.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "one of them is refused with {string}")]
fn one_is_refused_with(world: &mut Accounts, code: String) {
    let refused: Vec<&String> = world.outcomes.iter().flatten().collect();
    assert_eq!(refused, [&code], "They were answered {:?}.", world.outcomes);
}
