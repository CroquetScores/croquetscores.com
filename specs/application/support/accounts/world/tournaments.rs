//! The world of the application's features about accounts and tournaments, in
//! `support/accounts.rs`: what the scenario says the next tournament, team, competition, test or
//! player is to be, and what the steps of the tournaments keep.

use std::sync::Arc;

use croquetscores_application::operations::tournaments::websites::tournaments_of_website::TournamentFingerprint;
use croquetscores_domain::tournaments::tournament::TournamentId;

use crate::opaque::{Behind, Opaque};

use super::Lookup;
use super::keeps::KeepsTournaments;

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
    // Counting the questions a page asks of the database, in
    // support/tournaments/public_pages/counting_questions.rs: how many the page last asked for
    // asked, and how many were counted before, to hold it to.
    pub questions_asked: Option<usize>,
    pub questions_counted: Option<usize>,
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
        croquetscores_application::operations::tournaments::itself::tournament_to_change::ChangingTournament,
    >,
    /// What the last listing of a tournament's managers answered.
    pub managers_listed: Option<
        croquetscores_application::operations::tournaments::its_people::managers_of_tournament::ManagersListed,
    >,
    /// What the last listing of a tournament's scorers answered.
    pub scorers_listed: Option<
        Vec<
            croquetscores_application::operations::tournaments::its_people::scorers_of_tournament::ListedScorer,
        >,
    >,
    // Adding players', in support/tournaments/its_players/adding_players.rs: what the next player
    // added is to be, where the scenario said, and the id the last adding answered with.
    pub player_said: croquetscores_application::operations::tournaments::its_players::add_player::PlayerRequest,
    pub player_name_said: Option<String>,
    pub player_added: Option<croquetscores_domain::tournaments::tournament_player::TournamentPlayerId>,
    /// Pairing players', in `support/tournaments/its_players/pairing_players.rs`: the name the last
    /// pairing answered with. The id it answered with is kept as an adding's is, in `player_added`,
    /// since a pair is a player.
    pub pair_named: Option<String>,
    // Adding a list of players', in support/tournaments/its_players/adding_lists_of_players.rs: the
    // list as the scenario wrote it, and the ids the last adding answered with.
    pub list_fields: Vec<String>,
    pub list_rows: Vec<Vec<String>>,
    pub players_added:
        Option<Vec<croquetscores_domain::tournaments::tournament_player::TournamentPlayerId>>,
    // Changing a player's world ranking name, in
    // support/tournaments/its_players/changing_world_ranking_names.rs: the name to change it to,
    // where the scenario said, and the player asked about, as their id is written, where it said,
    // which entering a player, in support/competitions/entering_players.rs, reads too.
    pub world_ranking_name_said: Option<String>,
    pub player_written_as: Option<String>,
    /// The world ranking player the change is to tie the player to, where the scenario said.
    pub world_ranking_player_said: Option<String>,
    // Updating players', in support/tournaments/its_players/updating_players.rs: what the next
    // update is to change, where the scenario said, and the player the last update was not refused
    // for.
    pub player_update: PlayerSaid,
    pub player_updated:
        Option<croquetscores_domain::tournaments::tournament_player::TournamentPlayerId>,
    // Finding what players represent, in
    // support/tournaments/its_players/finding_what_players_represent.rs: how many players the
    // scenario has added, which names the next, the tournament and the id of the last, which "that
    // player" is, and what the last finding answered.
    pub representing_added: usize,
    pub representing_last: Option<(
        croquetscores_domain::tournaments::tournament::TournamentId,
        croquetscores_domain::tournaments::tournament_player::TournamentPlayerId,
    )>,
    pub representing_found: Option<
        croquetscores_application::operations::tournaments::its_players::representing_matching::RepresentingFound,
    >,
    // Adding teams', in support/tournaments/its_teams/adding_teams.rs: what the next team is to be,
    // where the scenario said, and the id the last adding answered with.
    pub team_said: TeamSaid,
    pub team_added: Option<croquetscores_domain::tournaments::team::TeamId>,
    /// Every request about a team's, in `support/tournaments/its_teams/team_requests.rs`: the team
    /// asked about, as its id is written, where the scenario said.
    pub team_written_as: Option<String>,
    // Updating teams', in support/tournaments/its_teams/updating_teams.rs: what the next update is
    // to change, where the scenario said, and whether it is to take the team's flag down; and the
    // team the last update was not refused for.
    pub team_update: TeamSaid,
    pub team_update_flies_no_flag: bool,
    pub team_updated: Option<croquetscores_domain::tournaments::team::TeamId>,
    /// Moving teams', in `support/tournaments/its_teams/moving_teams.rs`: the way to move, as
    /// written, where the scenario said.
    pub direction_written_as: Option<String>,
    /// Adding team players', in `support/tournaments/its_teams/adding_team_players.rs`: the id the
    /// last adding answered with.
    pub team_player_added: Option<croquetscores_domain::tournaments::team_player::TeamPlayerId>,
    /// Every request about a team's player's, in
    /// `support/tournaments/its_teams/team_player_requests.rs`: the player asked about, as their id
    /// is written, where the scenario said.
    pub team_player_written_as: Option<String>,
    /// Archiving team players', in `support/tournaments/its_teams/archiving_team_players.rs`: how
    /// many events the competition looked at had before the last archiving, where there is one.
    pub competition_events_before: usize,
    // Updating team players', in support/tournaments/its_teams/updating_team_players.rs: what the
    // next update is to change, where the scenario said, and the player the last update was not
    // refused for.
    pub team_player_update: TeamPlayerSaid,
    pub team_player_updated: Option<croquetscores_domain::tournaments::team_player::TeamPlayerId>,
    /// Listing a tournament's players', in `support/tournaments/its_players/listing_players.rs`:
    /// what the last listing answered.
    pub players_listed: Option<
        Vec<croquetscores_application::operations::tournaments::its_players::players_of_tournament::ListedPlayer>,
    >,
    /// Listing team players', in `support/tournaments/its_teams/listing_team_players.rs`: what the
    /// last listing answered.
    pub team_players_listed: Option<
        Vec<croquetscores_application::operations::tournaments::its_teams::players_of_team::ListedTeamPlayer>,
    >,
    /// Asking for a team's page, in `support/tournaments/public_pages/asking_for_team_pages.rs`:
    /// what the last asking answered.
    pub team_page:
        Option<croquetscores_application::operations::tournaments::public_pages::team_page::TeamAsPaged>,
    /// Adding competitions': what the next competition is to be, where the scenario said, its rules
    /// in `support/competitions/adding_competitions.rs` and what a block, a Swiss or a knockout is
    /// besides in `support/tournaments/its_competitions/adding_blocks.rs`,
    /// `support/tournaments/its_competitions/adding_swisses.rs` and
    /// `support/tournaments/its_competitions/adding_knockouts.rs`; and the id the last adding
    /// answered with.
    pub competition_said: CompetitionSaid,
    /// Adding losers knockouts', in
    /// `support/tournaments/its_competitions/adding_losers_knockouts.rs`.
    pub losers_knockout_said: LosersKnockoutSaid,
    /// Adding tests', in `support/tournaments/its_competitions/adding_tests.rs`.
    pub test_said: TestSaid,
    pub competition_added: Option<croquetscores_domain::tournaments::competition::CompetitionId>,
    // Updating competitions', in support/competitions/updating_competitions.rs, and what of a block
    // alone in support/tournaments/its_competitions/updating_blocks.rs: what the next update is to
    // change, where the scenario said, and the competition asked about, as its id is written, where
    // it said.
    pub competition_update: CompetitionUpdateSaid,
    pub competition_written_as: Option<String>,
    /// Changing carry forwards', in `support/competitions/changing_carry_forwards.rs`: the counts
    /// the next changing is to give.
    pub carry_forward_said:
        croquetscores_domain::tournaments::competition::value_objects::carry_forward::CarryForwardCounts,
    // Entering lists of players', in support/competitions/entering_lists_of_players.rs: the list to
    // be entered, each as their id is written, and what the last entering answered.
    pub players_to_be_entered: Vec<String>,
    pub players_entered:
        Option<croquetscores_application::operations::competitions::enter_players::EnterPlayersAnswer>,
    /// Entering players', in `support/competitions/entering_players.rs`: the id the last entering
    /// answered with.
    pub competition_player_entered: Option<croquetscores_domain::tournaments::competition::CompetitionPlayerId>,
    /// Listing competitions', in `support/tournaments/its_competitions/listing_competitions.rs`:
    /// what the last listing answered.
    pub competitions_listed: Option<
        Vec<
            croquetscores_application::operations::tournaments::its_competitions::competitions_of_tournament::ListedCompetition,
        >,
    >,
    /// Listing a competition's players', in `support/competitions/listing_competition_players.rs`:
    /// what the last listing answered.
    pub competition_players_listed: Option<
        Vec<
            croquetscores_application::operations::competitions::players_of_competition::ListedCompetitionPlayer,
        >,
    >,
    /// Listing a competition's games', in `support/competitions/listing_games.rs`: what the last
    /// listing answered.
    pub games_listed: Option<
        Vec<croquetscores_application::operations::competitions::games_of_competition::ListedGame>,
    >,
    /// Listing a test's players', in `support/competitions/listing_test_players.rs`: what the last
    /// listing answered.
    pub test_players_listed: Option<
        Vec<croquetscores_application::operations::competitions::players_of_test::TeamInTest>,
    >,
    // Adding games', in support/competitions/adding_games.rs: the parts the next game is to leave
    // out, in the words the scenario said them in, and what the last adding answered.
    pub game_parts_left_out: Vec<String>,
    pub game_added: Option<croquetscores_domain::tournaments::competition::GameId>,
    /// Listing teams', in `support/tournaments/its_teams/listing_teams.rs`: what the last listing
    /// answered.
    pub teams_listed: Option<
        Vec<croquetscores_application::operations::tournaments::its_teams::teams_of_tournament::ListedTeam>,
    >,
    /// Listing the years', in `support/tournaments/itself/listing_tournament_years.rs`: what the
    /// last asking answered.
    pub years: Option<Vec<i32>>,
    /// Listing an account's tournaments', in
    /// `support/tournaments/itself/listing_tournaments_of_account.rs`: what the last asking
    /// answered.
    pub of_account: Option<
        Vec<croquetscores_application::operations::tournaments::itself::tournaments_of_account::TournamentOfAccount>,
    >,
    /// Asking for the addresses of a website's tournaments', in
    /// `support/tournaments/websites/listing_addresses_of_website.rs`: what the last asking
    /// answered.
    pub addresses_answered: Option<Vec<String>>,
    // Asking for the fingerprints of a website's tournaments', in
    // support/tournaments/itself/asking_for_tournament_fingerprints.rs: what the last asking
    // answered, and what the one before it did, to compare with.
    pub fingerprints_answered: Option<Vec<TournamentFingerprint>>,
    pub fingerprints_before: Option<Vec<TournamentFingerprint>>,
    /// Asking for the names of a website's tournaments', in
    /// `support/tournaments/websites/listing_tournament_names_of_website.rs`, and of its
    /// competitions', in `support/tournaments/websites/listing_competition_names_of_website.rs`:
    /// what the last asking answered.
    pub names_answered: Option<Vec<String>>,
    // Every list of a website's tournaments', in
    // support/tournaments/websites/listing_tournaments_of_website.rs: what the scenario chose to
    // narrow them by, and what the last list answered.
    pub filter_chosen:
        croquetscores_application::operations::tournaments::websites::tournaments_of_website::FilterChosen,
    pub listed_of_website: Option<
        Vec<croquetscores_application::operations::tournaments::websites::tournaments_of_website::TournamentOfWebsite>,
    >,
    /// Searching a website's, in `support/tournaments/websites/searching.rs`: what the last search
    /// found. A search for players alone, in
    /// `support/tournaments/websites/searching_players_of_websites.rs`, is kept here too, as one
    /// that found only players.
    pub search_found:
        Option<croquetscores_application::operations::tournaments::websites::searching::SearchFound>,
    /// Asking for a player of a website's, in
    /// `support/tournaments/websites/asking_for_players_of_websites.rs`: the player last answered.
    pub player_of_website: Option<
        croquetscores_application::operations::tournaments::websites::searching::PlayerOfWebsiteFound,
    >,
    /// Asking for the games of a competition for apps', in
    /// `support/tournaments/for_apps/asking_for_games_for_apps.rs`: what the last asking told.
    pub games_for_apps: Option<
        croquetscores_application::operations::tournaments::for_apps::games_for_apps::GamesToTell,
    >,
    /// Asking for the players of a competition for apps', in
    /// `support/tournaments/for_apps/asking_for_players_for_apps.rs`: what the last asking told.
    pub players_for_apps: Option<
        croquetscores_application::operations::tournaments::for_apps::players_for_apps::PlayersToTell,
    >,
    /// Asking for a tournament for an app's, in
    /// `support/tournaments/for_apps/asking_for_tournaments_for_apps.rs`: the tournament last
    /// answered.
    pub for_apps: Option<
        croquetscores_application::operations::tournaments::itself::tournament_contents::TournamentForAppsRead,
    >,
    /// Asking for the tournaments at some addresses', in
    /// `support/tournaments/websites/listing_tournaments_at_addresses.rs`: the addresses the
    /// scenario said are asked about.
    pub addresses_asked_about: Vec<String>,
    /// Asking for a competition as an app is told of it, in
    /// `support/tournaments/for_apps/asking_for_competitions_for_apps.rs`: what the last asking
    /// answered.
    pub competition_for_apps: Option<
        croquetscores_application::operations::tournaments::for_apps::competition_of_tournament_for_apps::CompetitionToTell,
    >,
    // Asking for the tournaments in some days', in
    // support/tournaments/websites/listing_tournaments_in_days.rs: the language the scenario said
    // the reader reads, the sorting and page it said are asked for, and the last page answered.
    pub language_read: Option<String>,
    pub sorting_asked: Option<
        croquetscores_application::operations::tournaments::websites::tournaments_in_days::TournamentsSorting,
    >,
    pub page_asked: Option<f64>,
    pub page_answered: Option<
        croquetscores_application::operations::tournaments::websites::tournaments_in_days::TournamentsPage,
    >,
    // Asking for a year's tournaments for an app', in
    // support/tournaments/for_apps/listing_tournaments_for_apps.rs: the moment the scenario said
    // only those changed since are asked for, the size of a page it said is asked for, and the last
    // page answered.
    pub changed_since_asked: Option<croquetscores_domain::read_only_date::ReadOnlyDate>,
    pub page_size_asked: Option<f64>,
    pub page_for_apps: Option<
        croquetscores_application::operations::tournaments::for_apps::tournaments_for_apps::TournamentsForAppsPage,
    >,
    /// Asking for the tournaments that changed year, in
    /// `support/tournaments/itself/listing_tournaments_changed_year.rs`, which is asked with the
    /// moment and the size of a page above: the last page answered.
    pub page_changed_year: Option<
        croquetscores_application::operations::tournaments::for_apps::tournaments_for_apps::TournamentsForAppsPage<
            croquetscores_application::operations::tournaments::itself::tournaments_changed_year::TournamentYearChanged,
        >,
    >,
    // Asking for the archived tournaments, in
    // support/tournaments/itself/asking_for_archived_tournaments.rs, which is asked with the size
    // of a page above: the moment the scenario said only those archived since are asked for, and
    // the last page answered.
    pub archived_since_asked: Option<croquetscores_domain::read_only_date::ReadOnlyDate>,
    pub page_archived: Option<
        croquetscores_application::operations::tournaments::for_apps::tournaments_for_apps::TournamentsForAppsPage<
            croquetscores_application::operations::tournaments::itself::tournaments_archived::TournamentArchived,
        >,
    >,
    // Asking what tournaments are called', in support/tournaments/websites/naming_tournaments.rs:
    // the ids the scenario said are asked about, and what the last asking answered.
    pub ids_asked_about: Vec<String>,
    pub named: Option<
        Vec<croquetscores_application::operations::tournaments::websites::tournaments_named::TournamentNamed>,
    >,
    /// Showing a competition's page', in
    /// `support/tournaments/public_pages/showing_competition_pages.rs`: what the last asking
    /// answered.
    pub competition_paged: Option<
        croquetscores_application::operations::tournaments::public_pages::competition_page::CompetitionAsPaged,
    >,
    /// Reading a tournament's events', in
    /// `support/tournaments/itself/reading_tournament_events.rs`: what the last reading answered.
    pub events_read: Option<
        croquetscores_application::operations::tournaments::itself::events_of_tournament::EventsOfTournamentAnswered,
    >,
    /// Asking for a tournament's page, in
    /// `support/tournaments/public_pages/asking_for_tournament_pages.rs`: what the last asking
    /// answered.
    pub page_asked_for:
        Option<croquetscores_application::operations::tournaments::public_pages::tournament_page::TournamentAsPaged>,
    // The application's games, in support/ports/tournaments/asking_games.rs: what is asked of them,
    // each asking a request of its own; the competition, the team and the game the scenario last
    // added or looked at, a team added through the application among them; what the next test is to
    // be; and what the last asking answered.
    pub games: Option<Opaque<Arc<dyn croquetscores_application::ports::tournaments::games::Games>>>,
    pub competition_looking: Option<croquetscores_domain::tournaments::competition::CompetitionId>,
    pub team_looking: Option<croquetscores_domain::tournaments::team::TeamId>,
    pub last_game: Option<croquetscores_domain::tournaments::competition::GameId>,
    pub test_best_of: Option<f64>,
    pub test_expected_matches: Option<f64>,
    pub games_said: Option<GamesSaid>,
    /// What the last asking what a key may do in a tournament answered: nothing, where the key does
    /// not work.
    pub key_may_do: Lookup<
        croquetscores_application::operations::tournaments::itself::what_a_key_may_do_in_tournament::WhatAKeyMayDo,
    >,
    // Reading a tournament's public pages', in
    // support/tournaments/public_pages/reading_tournament_pages.rs: what the last page read
    // answered, as whichever page it was.
    pub page_read: Behind,
    pub website: Option<String>,
    pub says: std::collections::BTreeMap<String, String>,
    /// What the last creating answered.
    pub answer: Option<
        croquetscores_application::operations::tournaments::itself::create_tournament::CreatedTournament,
    >,
    /// Anonymising players', in `support/tournaments/anonymising/anonymising_players.rs`: each
    /// player chosen, with what the scenario called them, since once anonymised they are no longer
    /// called it.
    pub players_chosen: Vec<(
        String,
        croquetscores_application::operations::tournaments::anonymising::anonymise_players::ChosenPlayer,
    )>,
    /// The comment the next anonymising is sent with, in
    /// `support/tournaments/anonymising/anonymising_players.rs`.
    pub comment: String,
    /// The commentaries and notes chosen to have the name taken out of them, in
    /// `support/tournaments/anonymising/anonymising_players.rs`: each as `commentary` or `note`,
    /// with the title it had and the tournament the scenario created as a name, and its id, since
    /// once the name is taken out it may no longer have that title.
    pub writing_chosen: Vec<(String, String, String, String)>,
    /// The name the next anonymising is to take out of the writing chosen.
    pub name_to_take_out: String,
    /// What the last search for players to anonymise was for.
    pub searched_for: String,
    /// Every event kept of the tournaments the scenario created, as it was noted.
    pub events_noted: Vec<serde_json::Value>,
    /// What the last search for players to anonymise answered, in
    /// `support/tournaments/anonymising/anonymising_players.rs`; nothing where it was refused or
    /// not asked.
    pub to_anonymise: Option<
        croquetscores_application::operations::tournaments::anonymising::players_to_anonymise::PlayersToAnonymiseFound,
    >,
    /// What the last reading of the anonymisings done answered, in
    /// `support/tournaments/anonymising/reading_anonymisings.rs`; nothing where it was refused or
    /// not asked.
    pub anonymisings_done: Option<
        Vec<croquetscores_application::operations::tournaments::anonymising::anonymisings_done::AnonymisingDone>,
    >,
}
