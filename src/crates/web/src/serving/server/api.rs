//! The public API's part of the composition root: what an app reads and writes, through `/api/v1`.

use std::sync::Arc;

use croquetscores_application::operations::accounts::profile::accounts_by_address::FindsConfirmedAccountByAddress;
use croquetscores_application::operations::accounts::api_keys::change_api_key_limits::{
    ChangeApiKeyLimitsHandler, ChangeApiKeyLimitsValidator,
};
use croquetscores_application::operations::accounts::api_keys::identify_api_key::IdentifyApiKeyHandler;
use croquetscores_application::operations::competitions::add_game::{
    AddGameHandler, AddGameValidator,
};
use croquetscores_application::operations::competitions::archive_game::ArchiveGameHandler;
use croquetscores_application::operations::competitions::correct_game::{
    CorrectGameHandler, CorrectGameValidator,
};
use croquetscores_application::operations::competitions::enter_player::EnterPlayerHandler;
use croquetscores_application::operations::competitions::move_competition_player::{
    MoveCompetitionPlayerHandler, MoveCompetitionPlayerValidator,
};
use croquetscores_application::operations::competitions::move_game::{
    MoveGameHandler, MoveGameValidator,
};
use croquetscores_application::operations::competitions::remove_player::RemovePlayerHandler;
use croquetscores_application::operations::competitions::restore_game::RestoreGameHandler;
use croquetscores_application::operations::competitions::reverse_game_withdrawal::ReverseGameWithdrawalHandler;
use croquetscores_application::operations::competitions::reverse_withdrawal::ReverseWithdrawalHandler;
use croquetscores_application::operations::competitions::withdraw_game::WithdrawGameHandler;
use croquetscores_application::operations::competitions::withdraw_player::WithdrawPlayerHandler;
use croquetscores_application::operations::tournaments::its_competitions::add_block::{
    AddBlockHandler, AddBlockValidator,
};
use croquetscores_application::operations::tournaments::its_competitions::add_knockout::{
    AddKnockoutHandler, AddKnockoutValidator,
};
use croquetscores_application::operations::tournaments::its_competitions::add_losers_knockout::AddLosersKnockoutHandler;
use croquetscores_application::operations::tournaments::its_people::add_manager::{
    AddManagerHandler, AddManagerValidator,
};
use croquetscores_application::operations::tournaments::its_players::add_player::{
    AddPlayerHandler, AddPlayerValidator,
};
use croquetscores_application::operations::tournaments::its_people::add_scorer::{
    AddScorerHandler, AddScorerValidator,
};
use croquetscores_application::operations::tournaments::its_competitions::add_swiss::{
    AddSwissHandler, AddSwissValidator,
};
use croquetscores_application::operations::tournaments::its_teams::add_team::{
    AddTeamHandler, AddTeamValidator,
};
use croquetscores_application::operations::tournaments::its_teams::add_team_player::{
    AddTeamPlayerHandler, AddTeamPlayerValidator,
};
use croquetscores_application::operations::tournaments::its_competitions::add_test::{
    AddTestHandler, AddTestValidator,
};
use croquetscores_application::operations::tournaments::its_competitions::archive_competition::ArchiveCompetitionHandler;
use croquetscores_application::operations::tournaments::its_players::archive_player::ArchivePlayerHandler;
use croquetscores_application::operations::tournaments::its_teams::archive_team::ArchiveTeamHandler;
use croquetscores_application::operations::tournaments::its_teams::archive_team_player::ArchiveTeamPlayerHandler;
use croquetscores_application::operations::tournaments::itself::archive_tournament::ArchiveTournamentHandler;
use croquetscores_application::operations::tournaments::its_competitions::change_competition_kind::{
    ChangeCompetitionKindHandler, ChangeCompetitionKindValidator,
};
use croquetscores_application::operations::tournaments::for_apps::competition_of_tournament_for_apps::CompetitionOfTournamentForAppsHandler;
use croquetscores_application::operations::tournaments::for_apps::games_for_apps::GamesForAppsHandler;
use croquetscores_application::operations::tournaments::its_people::managers_of_tournament::ManagersOfTournamentHandler;
use croquetscores_application::operations::tournaments::its_competitions::move_competition::{
    MoveCompetitionHandler, MoveCompetitionValidator,
};
use croquetscores_application::operations::tournaments::its_players::move_player::{
    MovePlayerHandler, MovePlayerValidator,
};
use croquetscores_application::operations::tournaments::its_teams::move_team::{
    MoveTeamHandler, MoveTeamValidator,
};
use croquetscores_application::operations::tournaments::its_teams::move_team_player::{
    MoveTeamPlayerHandler, MoveTeamPlayerValidator,
};
use croquetscores_application::operations::tournaments::for_apps::players_for_apps::PlayersForAppsHandler;
use croquetscores_application::operations::tournaments::its_teams::players_of_team::PlayersOfTeamHandler;
use croquetscores_application::operations::tournaments::its_players::players_of_tournament::PlayersOfTournamentHandler;
use croquetscores_application::operations::tournaments::its_people::remove_manager::RemoveManagerHandler;
use croquetscores_application::operations::tournaments::its_people::remove_scorer::RemoveScorerHandler;
use croquetscores_application::operations::tournaments::its_competitions::restore_competition::RestoreCompetitionHandler;
use croquetscores_application::operations::tournaments::its_players::restore_player::RestorePlayerHandler;
use croquetscores_application::operations::tournaments::its_teams::restore_team::RestoreTeamHandler;
use croquetscores_application::operations::tournaments::its_teams::restore_team_player::RestoreTeamPlayerHandler;
use croquetscores_application::operations::tournaments::itself::restore_tournament::RestoreTournamentHandler;
use croquetscores_application::operations::tournaments::its_people::scorers_of_tournament::ScorersOfTournamentHandler;
use croquetscores_application::operations::tournaments::for_apps::standings_for_apps::StandingsForAppsHandler;
use croquetscores_application::operations::tournaments::its_teams::teams_of_tournament::TeamsOfTournamentHandler;
use croquetscores_application::operations::tournaments::itself::tournament_contents::TournamentContents as ContentsOfTournaments;
use croquetscores_application::operations::tournaments::for_apps::tournament_for_apps::TournamentForAppsHandler;
use croquetscores_application::operations::tournaments::itself::tournament_to_change::TournamentToChangeByIdHandler;
use croquetscores_application::operations::tournaments::itself::tournaments_archived::TournamentsArchivedHandler;
use croquetscores_application::operations::tournaments::itself::tournaments_changed_year::TournamentsChangedYearHandler;
use croquetscores_application::operations::tournaments::for_apps::tournaments_for_apps::TournamentsForAppsHandler;
use croquetscores_application::operations::tournaments::itself::what_a_key_may_do_in_tournament::{
    WhatAKeyMayDoInTournamentHandler, WhatAReaderMayDoInTournamentHandler,
};
use croquetscores_application::operations::world_rankings::following_renames::FollowingRenames;
use croquetscores_application::operations::world_rankings::import_world_ranking_players::ImportWorldRankingPlayersHandler;
use croquetscores_application::operations::world_rankings::importing_world_ranking_players::ImportParts;
use croquetscores_application::operations::world_rankings::refresh_world_ranking_player_names::RefreshWorldRankingPlayerNamesHandler;
use croquetscores_application::operations::world_rankings::world_ranking_player_games_for_apps::WorldRankingPlayerGamesForAppsHandler;
use croquetscores_application::operations::world_rankings::world_ranking_players_for_apps::WorldRankingPlayersForAppsHandler;
use croquetscores_application::operations::world_rankings::world_ranking_players_matching::WorldRankingPlayersMatchingHandler;
use croquetscores_application::ports::email::email_sender::EmailSender;
use croquetscores_application::ports::email::email_writer::EmailWriter;
use croquetscores_application::ports::logs::error_log::ErrorLog;
use croquetscores_application::ports::tournaments::games::{Games, GamesKeptByCompetitions};
use croquetscores_domain::refused::Refused;
use croquetscores_infrastructure::keys::crypto_api_keys::CryptoApiKeys;
use croquetscores_infrastructure::keys::keyed_email_address_hasher::KeyedEmailAddressHasher;
use croquetscores_infrastructure::postgres::email_queue::PostgresEmailQueue;
use croquetscores_infrastructure::postgres::world_ranking_players::PostgresWorldRankingPlayers;
use croquetscores_infrastructure::read_models::accounts_by_api_key::AccountsByApiKey;
use croquetscores_infrastructure::read_models::accounts_by_email_address::AccountsByEmailAddress;
use croquetscores_infrastructure::read_models::archived_tournaments::ArchivedTournaments;
use croquetscores_infrastructure::read_models::competition_games::CompetitionGames;
use croquetscores_infrastructure::read_models::competition_standings::CompetitionStandings;
use croquetscores_infrastructure::read_models::tournament_contents::TournamentContents;
use croquetscores_infrastructure::read_models::tournament_pages::TournamentPages as TournamentPagesKept;
use croquetscores_infrastructure::read_models::tournament_year_changes::TournamentYearChanges;
use croquetscores_infrastructure::read_models::tournaments_by_account::TournamentsByAccount;
use croquetscores_infrastructure::read_models::tournaments_by_website::TournamentsByWebsite;
use croquetscores_infrastructure::read_models::tournaments_tied_to::PostgresTournamentsTiedTo;
use croquetscores_infrastructure::world_rankings::player_games::WorldRankingPlayerGames;
use croquetscores_infrastructure::world_rankings::website::WorldRankingWebsite;

use super::Application;
use super::operations::{accounts_of, competitions_of, tournaments_of};

// What `/api/v1` reads for apps beside the year's tournaments, registered apart from what it
// changes and called first by `give_the_api_its_operations`: what a key may do in a tournament,
// over the keys that work and the part each account has in each tournament; a tournament and a
// competition of one, over the read model of what is in each; a competition's games and its
// standings, over that read model, those of the tournaments' pages, which say who played, and of
// the competitions' games and their standings; the tournaments archived, over the read model of
// those; and the tournaments that changed year, over the read model of the years each has been in.
fn give_the_api_its_reads(application: &mut Application) -> Result<(), Refused> {
    application
        .mediator
        .handle_query(TournamentsChangedYearHandler::new(Arc::new(
            TournamentYearChanges::new(Arc::clone(&application.unit_of_work)),
        )))?;
    application
        .mediator
        .handle_query(TournamentsArchivedHandler::new(Arc::new(
            ArchivedTournaments::new(Arc::clone(&application.unit_of_work)),
        )))?;
    let contents: Arc<dyn ContentsOfTournaments> = Arc::new(TournamentContents::new(Arc::clone(
        &application.unit_of_work,
    )));
    application
        .mediator
        .handle_query(TournamentForAppsHandler::new(Arc::clone(&contents)))?;
    application
        .mediator
        .handle_query(CompetitionOfTournamentForAppsHandler::new(Arc::clone(
            &contents,
        )))?;
    let pages = Arc::new(TournamentPagesKept::new(Arc::clone(
        &application.unit_of_work,
    )));
    application.mediator.handle_query(GamesForAppsHandler::new(
        Arc::clone(&contents),
        Arc::clone(&pages) as _,
        Arc::new(CompetitionGames::new(Arc::clone(&application.unit_of_work))),
    ))?;
    application
        .mediator
        .handle_query(PlayersForAppsHandler::new(
            Arc::clone(&contents),
            Arc::clone(&pages) as _,
            Arc::new(CompetitionGames::new(Arc::clone(&application.unit_of_work))),
        ))?;
    application
        .mediator
        .handle_query(StandingsForAppsHandler::new(
            contents,
            pages,
            Arc::new(CompetitionStandings::new(Arc::clone(
                &application.unit_of_work,
            ))),
        ))?;
    application
        .mediator
        .handle_query(WhatAKeyMayDoInTournamentHandler::new(
            IdentifyApiKeyHandler::new(
                Arc::new(AccountsByApiKey::new(Arc::clone(&application.unit_of_work))),
                Arc::new(CryptoApiKeys),
            ),
            Arc::new(TournamentsByAccount::new(Arc::clone(
                &application.unit_of_work,
            ))),
        ))?;
    application
        .mediator
        .handle_query(WhatAReaderMayDoInTournamentHandler::new(Arc::new(
            TournamentsByAccount::new(Arc::clone(&application.unit_of_work)),
        )))
}

/// Gives the routes of `/api/site` (api/site.rs) and `/api/v1` (api/v1.rs) what they send: changing
/// a key's limits, registered with the application's mediator over its event store and the keys
/// that work, with its validator; knowing who a key an app sends belongs to, over the keys that
/// work, by the hash the site makes of a key; and a year's tournaments for an app, over the
/// tournaments of each website; a tournament archived and restored, and its competitions added,
/// moved, archived and restored, with the validators of adding a block, a Swiss and a knockout and
/// of moving one; its scorers and managers made, taken off and listed, with the validators of the
/// two that are made; its players, its teams and their players added, moved, archived, restored and
/// listed, with the validators of adding and moving each; its tests added, with the validator of
/// adding one; its competitions' players entered, moved, withdrawn, taken back and removed, with
/// the validator of moving one; and their games added, corrected, moved, archived, restored,
/// withdrawn and taken back, with the validators of adding, correcting and moving one. On every
/// site, since the routes are on every site.
///
/// # Errors
///
/// When an operation already has a handler or a validator, or the mediator has been shared and
/// takes no more.
///
/// # Panics
///
/// Never in practice, as `ValidationBehaviour::register_command` says.
pub fn give_the_api_its_operations(application: &mut Application) -> Result<(), Refused> {
    give_the_api_its_reads(application)?;
    application
        .mediator
        .handle_command(ChangeApiKeyLimitsHandler::new(
            accounts_of(&application.event_store),
            Arc::new(AccountsByApiKey::new(Arc::clone(&application.unit_of_work))),
        ))?;
    application
        .validation
        .register_command(ChangeApiKeyLimitsValidator)?;
    application
        .mediator
        .handle_query(IdentifyApiKeyHandler::new(
            Arc::new(AccountsByApiKey::new(Arc::clone(&application.unit_of_work))),
            Arc::new(CryptoApiKeys),
        ))?;
    application
        .mediator
        .handle_query(TournamentsForAppsHandler::new(Arc::new(
            TournamentsByWebsite::new(Arc::clone(&application.unit_of_work)),
        )))?;
    give_the_api_its_tournaments(application)?;
    give_the_api_its_competitions(application)?;
    give_the_api_its_people(application)?;
    give_the_api_its_players(application)?;
    give_the_api_its_teams(application)?;
    give_the_api_its_entrants(application)?;
    give_the_api_its_games(application)
}

/// Gives `/api/v1` its world ranking players and their games
/// (`api/v1/world_rankings/world_ranking_players.rs`,
/// `api/v1/world_rankings/world_ranking_player_games.rs`), and the admin the import of both sports'
/// players an administrator asks for (`api/site/world_ranking_import.rs`): the import, over the
/// same lists and tables as the refresh, emailing the administrator of a list refused for its
/// names; a sport's players for an app, over the tables the rankings' players are kept in;
/// refreshing a sport's names before the list is read from the start, over the rankings' own site
/// where the settings say it is, with a list refused for its names said to the server's log; and a
/// player's games for an app, over the read models of the competitions and the tournaments; and the
/// players of a sport a name typed may be, as the admin's player dialogs offer them as it is typed
/// (api/site/offered.rs). On every site, since the routes are on every site.
/// Given the email writer and sender for the email queue, which the refresh never writes to: only
/// the administrator's import emails.
///
/// # Errors
///
/// When any of the five operations already has a handler, or the mediator has been shared and
/// takes no more, and `WorldRankingLists.Unmade` where what reads the rankings' site cannot be
/// made.
pub fn give_the_api_its_world_rankings(
    application: &mut Application,
    writer: Arc<dyn EmailWriter>,
    sender: Arc<dyn EmailSender>,
) -> Result<(), Refused> {
    let unit_of_work = &application.unit_of_work;
    let config = &application.config;
    let players = Arc::new(PostgresWorldRankingPlayers::new(Arc::clone(unit_of_work)));
    let lists = WorldRankingWebsite::new(
        &config.world_ranking_addresses.association_croquet,
        &config.world_ranking_addresses.golf_croquet,
        config.world_ranking_wait,
    )
    .map_err(|failure| Refused::new("WorldRankingLists.Unmade", failure.to_string()))?;
    let parts = ImportParts {
        lists: Arc::new(lists),
        players: Arc::clone(&players) as _,
        transactions: Arc::clone(unit_of_work) as _,
        renames: Arc::new(FollowingRenames::new(
            tournaments_of(&application.event_store),
            Arc::new(PostgresTournamentsTiedTo::new(Arc::clone(unit_of_work))),
            Arc::new(ServerErrorLog),
        )),
        errors: Arc::new(ServerErrorLog),
        queue: Arc::new(PostgresEmailQueue::new(
            Arc::clone(unit_of_work),
            Arc::clone(&application.account_keys),
            writer,
            sender,
            &config.administrator_email_address,
        )),
        administrator: config.administrator_email_address.clone(),
    };
    let games = Arc::new(WorldRankingPlayerGames::new(Arc::clone(unit_of_work)));
    application
        .mediator
        .handle_command(ImportWorldRankingPlayersHandler::new(
            accounts_of(&application.event_store),
            parts.clone(),
        ))?;
    application
        .mediator
        .handle_command(RefreshWorldRankingPlayerNamesHandler::new(parts))?;
    application
        .mediator
        .handle_query(WorldRankingPlayersForAppsHandler::new(
            Arc::clone(&players) as _
        ))?;
    application
        .mediator
        .handle_query(WorldRankingPlayersMatchingHandler::new(players))?;
    application
        .mediator
        .handle_query(WorldRankingPlayerGamesForAppsHandler::new(games))
}

// Where the world rankings' refresh says what somebody has to put right: the server's log, at
// error, where the administrator who reads it will look.
struct ServerErrorLog;

impl ErrorLog for ServerErrorLog {
    fn error(&self, message: &str, details: &serde_json::Value) {
        tracing::error!(details = %details, "{message}");
    }
}

// The games of a tournament's competitions, added, corrected, moved, archived, restored, withdrawn
// and taken back through `/api/v1`, over the tournaments, the accounts and the competitions of the
// event store. They are listed by the admin's routes
// ([`super::admin::give_the_admin_its_competitions`]). Adding, archiving and withdrawing one are
// here and not with the control, which does all three through them, since every site answers the
// routes that send them. Adding and correcting one have validators, of the scores and the players,
// and moving one, of its direction: what the other four carry is read where they are handled.
fn give_the_api_its_games(application: &mut Application) -> Result<(), Refused> {
    let tournaments = tournaments_of(&application.event_store);
    let accounts = accounts_of(&application.event_store);
    let competitions = competitions_of(&application.event_store);
    application.mediator.handle_command(AddGameHandler::new(
        Arc::clone(&tournaments),
        Arc::clone(&accounts),
        Arc::clone(&competitions),
    ))?;
    application.validation.register_command(AddGameValidator)?;
    application
        .mediator
        .handle_command(CorrectGameHandler::new(
            Arc::clone(&tournaments),
            Arc::clone(&accounts),
            Arc::clone(&competitions),
        ))?;
    application
        .validation
        .register_command(CorrectGameValidator)?;
    application.mediator.handle_command(MoveGameHandler::new(
        Arc::clone(&tournaments),
        Arc::clone(&accounts),
        Arc::clone(&competitions),
    ))?;
    application.validation.register_command(MoveGameValidator)?;
    application
        .mediator
        .handle_command(ArchiveGameHandler::new(
            Arc::clone(&tournaments),
            Arc::clone(&accounts),
            Arc::clone(&competitions),
        ))?;
    application
        .mediator
        .handle_command(RestoreGameHandler::new(
            Arc::clone(&tournaments),
            Arc::clone(&accounts),
            Arc::clone(&competitions),
        ))?;
    application
        .mediator
        .handle_command(WithdrawGameHandler::new(
            Arc::clone(&tournaments),
            Arc::clone(&accounts),
            Arc::clone(&competitions),
        ))?;
    application
        .mediator
        .handle_command(ReverseGameWithdrawalHandler::new(
            tournaments,
            accounts,
            competitions,
        ))
}

// A tournament archived and restored through `/api/v1`, and asked for as it is now by its id, so
// that a change sent there fills in what it leaves out, over the tournaments and the accounts of
// the event store. Here and not with the control, which archives and restores one through them,
// since every site answers the routes that send them. Neither command has a validator, since what
// each carries is read where it is handled; the change itself is the Edit page's, registered with
// the admin's tournaments.
fn give_the_api_its_tournaments(application: &mut Application) -> Result<(), Refused> {
    let tournaments = tournaments_of(&application.event_store);
    let accounts = accounts_of(&application.event_store);
    application
        .mediator
        .handle_query(TournamentToChangeByIdHandler::new(
            Arc::clone(&tournaments),
            Arc::clone(&accounts),
        ))?;
    application
        .mediator
        .handle_command(ArchiveTournamentHandler::new(
            Arc::clone(&tournaments),
            Arc::clone(&accounts),
        ))?;
    application
        .mediator
        .handle_command(RestoreTournamentHandler::new(tournaments, accounts))
}

// A tournament's competitions added, moved, archived and restored through `/api/v1`: a block, a
// Swiss, a knockout with its losers knockouts, and a losers knockout of a knockout there already,
// over the tournaments, the accounts and the competitions of the event store, and whether a
// competition has games asked of the games its competitions keep. Here and not with the control,
// which adds the first three and archives and restores one through them, since every site answers
// the routes that send them. Adding a block, a Swiss and a knockout have validators of what they
// were sent, and moving one of its direction; what the others carry is read where they are handled.
fn give_the_api_its_competitions(application: &mut Application) -> Result<(), Refused> {
    let tournaments = tournaments_of(&application.event_store);
    let accounts = accounts_of(&application.event_store);
    application.mediator.handle_command(AddBlockHandler::new(
        Arc::clone(&tournaments),
        Arc::clone(&accounts),
    ))?;
    application.validation.register_command(AddBlockValidator)?;
    application.mediator.handle_command(AddSwissHandler::new(
        Arc::clone(&tournaments),
        Arc::clone(&accounts),
    ))?;
    application.validation.register_command(AddSwissValidator)?;
    application
        .mediator
        .handle_command(AddKnockoutHandler::new(
            Arc::clone(&tournaments),
            Arc::clone(&accounts),
        ))?;
    application
        .validation
        .register_command(AddKnockoutValidator)?;
    let competitions = competitions_of(&application.event_store);
    application
        .mediator
        .handle_command(AddLosersKnockoutHandler::new(
            Arc::clone(&tournaments),
            Arc::clone(&accounts),
            Arc::clone(&competitions),
        ))?;
    application
        .mediator
        .handle_command(MoveCompetitionHandler::new(
            Arc::clone(&tournaments),
            Arc::clone(&accounts),
        ))?;
    application
        .validation
        .register_command(MoveCompetitionValidator)?;
    application
        .mediator
        .handle_command(ArchiveCompetitionHandler::new(
            Arc::clone(&tournaments),
            Arc::clone(&accounts),
            Arc::new(GamesKeptByCompetitions::new(
                Arc::clone(&tournaments),
                Arc::clone(&competitions),
            )),
        ))?;
    application
        .mediator
        .handle_command(RestoreCompetitionHandler::new(
            tournaments,
            accounts,
            competitions,
        ))
}

// The players of a tournament's competitions, entered, moved, withdrawn, taken back and removed
// through `/api/v1`, over the tournaments, the accounts and the competitions of the event store.
// They are listed by the admin's routes ([`super::admin::give_the_admin_its_competitions`]).
// Entering and withdrawing one are here and not with the control, which enters and withdraws a
// player through them, since every site answers the routes that send them. Entering one has no
// validator, since what it carries is read where it is handled.
fn give_the_api_its_entrants(application: &mut Application) -> Result<(), Refused> {
    let tournaments = tournaments_of(&application.event_store);
    let accounts = accounts_of(&application.event_store);
    let competitions = competitions_of(&application.event_store);
    application
        .mediator
        .handle_command(EnterPlayerHandler::new(
            Arc::clone(&tournaments),
            Arc::clone(&accounts),
            Arc::clone(&competitions),
        ))?;
    application
        .mediator
        .handle_command(MoveCompetitionPlayerHandler::new(
            Arc::clone(&tournaments),
            Arc::clone(&accounts),
            Arc::clone(&competitions),
        ))?;
    application
        .validation
        .register_command(MoveCompetitionPlayerValidator)?;
    application
        .mediator
        .handle_command(WithdrawPlayerHandler::new(
            Arc::clone(&tournaments),
            Arc::clone(&accounts),
            Arc::clone(&competitions),
        ))?;
    application
        .mediator
        .handle_command(ReverseWithdrawalHandler::new(
            Arc::clone(&tournaments),
            Arc::clone(&accounts),
            Arc::clone(&competitions),
        ))?;
    application
        .mediator
        .handle_command(RemovePlayerHandler::new(
            tournaments,
            accounts,
            competitions,
        ))
}

// A tournament's players, added, moved, archived and restored through `/api/v1` and listed through
// `/api/site`, over the tournaments, the accounts and the competitions of the event store, and
// whether a player has played asked of the games its competitions keep.
fn give_the_api_its_players(application: &mut Application) -> Result<(), Refused> {
    let tournaments = tournaments_of(&application.event_store);
    let accounts = accounts_of(&application.event_store);
    let competitions = competitions_of(&application.event_store);
    let games: Arc<dyn Games> = Arc::new(GamesKeptByCompetitions::new(
        Arc::clone(&tournaments),
        Arc::clone(&competitions),
    ));
    application.mediator.handle_command(AddPlayerHandler::new(
        Arc::clone(&tournaments),
        Arc::clone(&accounts),
    ))?;
    application
        .validation
        .register_command(AddPlayerValidator)?;
    application.mediator.handle_command(MovePlayerHandler::new(
        Arc::clone(&tournaments),
        Arc::clone(&accounts),
    ))?;
    application
        .validation
        .register_command(MovePlayerValidator)?;
    application
        .mediator
        .handle_command(ChangeCompetitionKindHandler::new(
            Arc::clone(&tournaments),
            Arc::clone(&accounts),
            Arc::clone(&competitions),
            Arc::clone(&games),
        ))?;
    application
        .validation
        .register_command(ChangeCompetitionKindValidator)?;
    application
        .mediator
        .handle_command(ArchivePlayerHandler::new(
            Arc::clone(&tournaments),
            Arc::clone(&accounts),
            Arc::clone(&competitions),
            Arc::clone(&games),
        ))?;
    application
        .mediator
        .handle_command(RestorePlayerHandler::new(
            Arc::clone(&tournaments),
            Arc::clone(&accounts),
        ))?;
    application
        .mediator
        .handle_query(PlayersOfTournamentHandler::new(
            tournaments,
            accounts,
            competitions,
            games,
        ))
}

// A tournament's teams, their players and their tests, added, moved, archived and restored through
// `/api/v1` and listed through `/api/site`, over the tournaments and the accounts of the event
// store, and whether a team's player has played asked of the games its tests keep.
fn give_the_api_its_teams(application: &mut Application) -> Result<(), Refused> {
    let tournaments = tournaments_of(&application.event_store);
    let accounts = accounts_of(&application.event_store);
    let games: Arc<dyn Games> = Arc::new(GamesKeptByCompetitions::new(
        Arc::clone(&tournaments),
        competitions_of(&application.event_store),
    ));
    application.mediator.handle_command(AddTestHandler::new(
        Arc::clone(&tournaments),
        Arc::clone(&accounts),
    ))?;
    application.validation.register_command(AddTestValidator)?;
    application.mediator.handle_command(AddTeamHandler::new(
        Arc::clone(&tournaments),
        Arc::clone(&accounts),
    ))?;
    application.validation.register_command(AddTeamValidator)?;
    application
        .mediator
        .handle_command(AddTeamPlayerHandler::new(
            Arc::clone(&tournaments),
            Arc::clone(&accounts),
        ))?;
    application
        .validation
        .register_command(AddTeamPlayerValidator)?;
    application.mediator.handle_command(MoveTeamHandler::new(
        Arc::clone(&tournaments),
        Arc::clone(&accounts),
    ))?;
    application.validation.register_command(MoveTeamValidator)?;
    application
        .mediator
        .handle_command(ArchiveTeamHandler::new(
            Arc::clone(&tournaments),
            Arc::clone(&accounts),
        ))?;
    application
        .mediator
        .handle_command(RestoreTeamHandler::new(
            Arc::clone(&tournaments),
            Arc::clone(&accounts),
        ))?;
    application
        .mediator
        .handle_query(TeamsOfTournamentHandler::new(
            Arc::clone(&tournaments),
            Arc::clone(&accounts),
        ))?;
    application
        .mediator
        .handle_command(MoveTeamPlayerHandler::new(
            Arc::clone(&tournaments),
            Arc::clone(&accounts),
        ))?;
    application
        .validation
        .register_command(MoveTeamPlayerValidator)?;
    application
        .mediator
        .handle_command(ArchiveTeamPlayerHandler::new(
            Arc::clone(&tournaments),
            Arc::clone(&accounts),
            Arc::clone(&games),
        ))?;
    application
        .mediator
        .handle_command(RestoreTeamPlayerHandler::new(
            Arc::clone(&tournaments),
            Arc::clone(&accounts),
        ))?;
    application
        .mediator
        .handle_query(PlayersOfTeamHandler::new(tournaments, accounts, games))
}

// A tournament's scorers and managers, made and taken off through `/api/v1` and listed through
// `/api/site`, over the tournaments and the accounts of the event store, and an account to make one
// of found by its email address as signing in finds it, by the hash the site makes of an address.
fn give_the_api_its_people(application: &mut Application) -> Result<(), Refused> {
    let tournaments = tournaments_of(&application.event_store);
    let accounts = accounts_of(&application.event_store);
    let by_address = Arc::new(AccountsByEmailAddress::new(
        Arc::clone(&application.unit_of_work),
        Arc::new(KeyedEmailAddressHasher::new(
            &application.config.account_email_address_hash_key,
        )),
    ));
    application.mediator.handle_command(AddScorerHandler::new(
        Arc::clone(&tournaments),
        Arc::clone(&accounts),
        Arc::clone(&by_address) as Arc<dyn FindsConfirmedAccountByAddress>,
    ))?;
    application
        .validation
        .register_command(AddScorerValidator)?;
    application
        .mediator
        .handle_command(RemoveScorerHandler::new(
            Arc::clone(&tournaments),
            Arc::clone(&accounts),
        ))?;
    application.mediator.handle_command(AddManagerHandler::new(
        Arc::clone(&tournaments),
        Arc::clone(&accounts),
        by_address,
    ))?;
    application
        .validation
        .register_command(AddManagerValidator)?;
    application
        .mediator
        .handle_command(RemoveManagerHandler::new(
            Arc::clone(&tournaments),
            Arc::clone(&accounts),
        ))?;
    application
        .mediator
        .handle_query(ScorersOfTournamentHandler::new(
            Arc::clone(&tournaments),
            Arc::clone(&accounts),
        ))?;
    application
        .mediator
        .handle_query(ManagersOfTournamentHandler::new(tournaments, accounts))
}
