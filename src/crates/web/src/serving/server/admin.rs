//! The admin's part of the composition root: what each of its pages sends, from the lists of
//! tournaments to the administrator's own pages.

use std::sync::Arc;

use croquetscores_application::aggregate_repository::AggregateRepository;
use croquetscores_application::operations::accounts::profile::accounts_by_address::FindsConfirmedAccountByAddress;
use croquetscores_application::operations::accounts::roles::accounts_with_role::AccountsWithRoleHandler;
use croquetscores_application::operations::accounts::roles::add_role::{AddRoleHandler, AddRoleValidator};
use croquetscores_application::operations::accounts::api_keys::api_keys_of_every_account::ApiKeysOfEveryAccountHandler;
use croquetscores_application::operations::accounts::roles::remove_role::RemoveRoleHandler;
use croquetscores_application::operations::competitions::change_carry_forward::{
    ChangeCarryForwardHandler, ChangeCarryForwardValidator,
};
use croquetscores_application::operations::competitions::enter_players::{
    EnterPlayersHandler, EnterPlayersValidator,
};
use croquetscores_application::operations::competitions::games_of_competition::GamesOfCompetitionHandler;
use croquetscores_application::operations::competitions::players_of_competition::PlayersOfCompetitionHandler;
use croquetscores_application::operations::competitions::players_of_test::PlayersOfTestHandler;
use croquetscores_application::operations::emergency::ask_for_emergency_access::AskForEmergencyAccessHandler;
use croquetscores_application::operations::emergency::when_emergency_access_may_be_asked_again::WhenEmergencyAccessMayBeAskedAgainHandler;
use croquetscores_application::operations::logs::log_entries::LogEntriesHandler;
use croquetscores_application::operations::tournaments::its_notes::add_manager_note::{
    AddManagerNoteHandler, AddManagerNoteValidator,
};
use croquetscores_application::operations::tournaments::its_players::add_pair::{
    AddPairHandler, AddPairValidator,
};
use croquetscores_application::operations::tournaments::its_players::add_players::{
    AddPlayersHandler, AddPlayersValidator,
};
use croquetscores_application::operations::tournaments::anonymising::anonymise_players::{
    AnonymisePlayersHandler, AnonymisePlayersValidator,
};
use croquetscores_application::operations::tournaments::anonymising::anonymisings_done::AnonymisingsDoneHandler;
use croquetscores_application::operations::tournaments::its_players::change_player_world_ranking_name::{
    ChangePlayerWorldRankingNameHandler, ChangePlayerWorldRankingNameValidator,
};
use croquetscores_application::operations::tournaments::its_teams::change_team_player_world_ranking_name::{
    ChangeTeamPlayerWorldRankingNameHandler, ChangeTeamPlayerWorldRankingNameValidator,
};
use croquetscores_application::operations::tournaments::websites::competition_names_of_website::CompetitionNamesOfWebsiteHandler;
use croquetscores_application::operations::tournaments::public_pages::competition_page::CompetitionPageHandler;
use croquetscores_application::operations::tournaments::its_competitions::competitions_of_tournament::CompetitionsOfTournamentHandler;
use croquetscores_application::operations::tournaments::itself::create_tournament::{
    CreateTournamentHandler, CreateTournamentValidator,
};
use croquetscores_application::operations::tournaments::its_notes::delete_manager_note::DeleteManagerNoteHandler;
use croquetscores_application::operations::tournaments::itself::delete_tournament::DeleteTournamentHandler;
use croquetscores_application::operations::tournaments::its_notes::edit_manager_note::{
    EditManagerNoteHandler, EditManagerNoteValidator,
};
use croquetscores_application::operations::tournaments::itself::events_of_tournament::EventsOfTournamentHandler;
use croquetscores_application::operations::tournaments::its_notes::manager_note_to_edit::ManagerNoteToEditHandler;
use croquetscores_application::operations::tournaments::its_notes::manager_notes_of_tournament::ManagerNotesOfTournamentHandler;
use croquetscores_application::operations::tournaments::itself::remove_notable_status::RemoveNotableStatusHandler;
use croquetscores_application::operations::tournaments::public_pages::team_page::TeamPageHandler;
use croquetscores_application::operations::tournaments::websites::tournament_names_of_website::TournamentNamesOfWebsiteHandler;
use croquetscores_application::operations::tournaments::itself::tournament_operations::TournamentsWith;
use croquetscores_application::operations::tournaments::public_pages::tournament_page::TournamentPageHandler;
use croquetscores_application::operations::tournaments::itself::tournament_to_change::TournamentToChangeHandler;
use croquetscores_application::operations::tournaments::itself::tournament_years_of_account::TournamentYearsOfAccountHandler;
use croquetscores_application::operations::tournaments::itself::tournaments_of_account::TournamentsOfAccountHandler;
use croquetscores_application::operations::tournaments::its_competitions::update_block::{
    UpdateBlockHandler, UpdateBlockValidator,
};
use croquetscores_application::operations::tournaments::its_competitions::update_knockout::{
    UpdateKnockoutHandler, UpdateKnockoutValidator,
};
use croquetscores_application::operations::tournaments::its_players::update_player::{
    UpdatePlayerHandler, UpdatePlayerValidator,
};
use croquetscores_application::operations::tournaments::its_competitions::update_swiss::{
    UpdateSwissHandler, UpdateSwissValidator,
};
use croquetscores_application::operations::tournaments::its_teams::update_team::{
    UpdateTeamHandler, UpdateTeamValidator,
};
use croquetscores_application::operations::tournaments::its_teams::update_team_player::{
    UpdateTeamPlayerHandler, UpdateTeamPlayerValidator,
};
use croquetscores_application::operations::tournaments::its_competitions::update_test::{
    UpdateTestHandler, UpdateTestValidator,
};
use croquetscores_application::operations::tournaments::itself::update_tournament::{
    UpdateTournamentHandler, UpdateTournamentValidator,
};
use croquetscores_application::operations::world_rankings::tournaments_in_unlisted_countries::TournamentsInUnlistedCountriesHandler;
use croquetscores_application::ports::email::email_sender::EmailSender;
use croquetscores_application::ports::email::email_writer::EmailWriter;
use croquetscores_application::ports::tournaments::games::{Games, GamesKeptByCompetitions};
use croquetscores_application::ports::world_rankings::world_ranking_countries::WorldRankingCountries;
use croquetscores_domain::accounts::account::AccountState;
use croquetscores_domain::anonymisings::anonymising::{
    Anonymising, AnonymisingId, AnonymisingState,
};
use croquetscores_domain::events::Event;
use croquetscores_domain::refused::Refused;
use croquetscores_infrastructure::events::player_event_anonymising::WritingAnonymising;
use croquetscores_infrastructure::events::site_events::SiteEvents;
use croquetscores_infrastructure::keys::keyed_email_address_hasher::KeyedEmailAddressHasher;
use croquetscores_infrastructure::logs::journal_server_log::{JOURNALCTL, JournalServerLog};
use croquetscores_infrastructure::postgres::anonymisings::PostgresAnonymisings;
use croquetscores_infrastructure::postgres::email_queue::PostgresEmailQueue;
use croquetscores_infrastructure::postgres::emails_written::PostgresEmailsWritten;
use croquetscores_infrastructure::postgres::tournament_events::PostgresTournamentEvents;
use croquetscores_infrastructure::read_models::account_names::AccountNames;
use croquetscores_infrastructure::read_models::accounts_by_api_key::AccountsByApiKey;
use croquetscores_infrastructure::read_models::accounts_by_email_address::AccountsByEmailAddress;
use croquetscores_infrastructure::read_models::accounts_by_role::AccountsByRole;
use croquetscores_infrastructure::read_models::manager_notes_by_tournament::ManagerNotesByTournament;
use croquetscores_infrastructure::read_models::search_by_website::SearchByWebsite;
use croquetscores_infrastructure::read_models::tournaments_by_account::TournamentsByAccount;
use croquetscores_infrastructure::read_models::tournaments_by_address::TournamentsByAddress;
use croquetscores_infrastructure::read_models::tournaments_by_website::TournamentsByWebsite;
use croquetscores_infrastructure::world_rankings::file_countries::{
    FileWorldRankingCountries, WorldRankingCountryFiles,
};

use super::operations::{accounts_of, competitions_of, notes_of, tournaments_of};
use super::{Application, ApplicationEventStore, repository_root};
use crate::test_control::world_ranking_countries::ListedCountries;

/// Gives the admin's first page what it asks of `/api/site` (api/site.rs): the tournaments and the
/// years of the account the reader is signed in to, registered with the application's mediator over
/// the read model of the tournaments of each account, as that account loaded from the event store
/// asks them, and the names of a website's tournaments, over the read model of the tournaments of
/// each website (`my_tournaments.feature`). On every site, since the routes are on every site.
///
/// # Errors
///
/// When any of the three queries already has a handler, or the mediator has been shared and takes
/// no more.
pub fn give_the_admin_its_lists(application: &mut Application) -> Result<(), Refused> {
    let by_account = Arc::new(TournamentsByAccount::new(Arc::clone(
        &application.unit_of_work,
    )));
    let accounts = accounts_of(&application.event_store);
    application
        .mediator
        .handle_query(TournamentsOfAccountHandler::new(
            Arc::clone(&by_account) as _,
            Arc::clone(&accounts),
        ))?;
    application
        .mediator
        .handle_query(TournamentYearsOfAccountHandler::new(by_account, accounts))?;
    application
        .mediator
        .handle_query(TournamentNamesOfWebsiteHandler::new(Arc::new(
            TournamentsByWebsite::new(Arc::clone(&application.unit_of_work)),
        )))
}

/// Gives the API and the admin what they change of a tournament's teams and tests
/// (`api/v1/tournaments/teams_corrected.rs` and api/site/teams.rs) and the list of its
/// competitions (api/site/competitions.rs): a team, a team's player and the name the
/// world rankings know that player by, each with its validator, and a test, with its validator,
/// whose teams are not changed once it has games, which are asked of the games its competitions
/// keep, as is whether a test listed has any (`tournament_teams.feature`). On every site, since the
/// routes are on every site.
///
/// # Errors
///
/// When any of the five operations already has a handler, or any of the four commands a validator,
/// or the mediator has been shared and takes no more.
///
/// # Panics
///
/// Never in practice, as `ValidationBehaviour::register_command` says.
pub fn give_the_admin_its_teams(application: &mut Application) -> Result<(), Refused> {
    let tournaments = tournaments_of(&application.event_store);
    let accounts = accounts_of(&application.event_store);
    let games: Arc<dyn Games> = Arc::new(GamesKeptByCompetitions::new(
        Arc::clone(&tournaments),
        competitions_of(&application.event_store),
    ));
    application.mediator.handle_command(UpdateTeamHandler::new(
        Arc::clone(&tournaments),
        Arc::clone(&accounts),
    ))?;
    application
        .validation
        .register_command(UpdateTeamValidator)?;
    application
        .mediator
        .handle_command(UpdateTeamPlayerHandler::new(
            Arc::clone(&tournaments),
            Arc::clone(&accounts),
        ))?;
    application
        .validation
        .register_command(UpdateTeamPlayerValidator)?;
    application
        .mediator
        .handle_command(ChangeTeamPlayerWorldRankingNameHandler::new(
            Arc::clone(&tournaments),
            Arc::clone(&accounts),
        ))?;
    application
        .validation
        .register_command(ChangeTeamPlayerWorldRankingNameValidator)?;
    application.mediator.handle_command(UpdateTestHandler::new(
        Arc::clone(&tournaments),
        Arc::clone(&accounts),
        Arc::clone(&games),
    ))?;
    application
        .validation
        .register_command(UpdateTestValidator)?;
    application
        .mediator
        .handle_query(CompetitionsOfTournamentHandler::new(
            tournaments,
            accounts,
            games,
        ))
}

/// Gives the API and the admin what they ask and change of a tournament's competitions
/// (`api/v1/competitions/competition_changes.rs` and api/site/competitions.rs): the names the
/// website's competitions go by, over the read model the website is searched by; a block, a
/// knockout and a Swiss changed, each with its validator, over the games their competitions keep,
/// since whether one may stop or start being Advantage turns on whether it has any; a competition's
/// players and its games listed, several players entered at once and what a player carries forward
/// changed, each with its validator, over the competitions of the event store
/// (competitions.feature, `competition_players.feature`); and a test's teams with their players. On
/// every site, since the routes are on every site.
///
/// # Errors
///
/// When any of the nine operations already has a handler, or any of the five commands a
/// validator, or the mediator has been shared and takes no more.
///
/// # Panics
///
/// Never in practice, as `ValidationBehaviour::register_command` says.
pub fn give_the_admin_its_competitions(application: &mut Application) -> Result<(), Refused> {
    let tournaments = tournaments_of(&application.event_store);
    let accounts = accounts_of(&application.event_store);
    let competitions = competitions_of(&application.event_store);
    let games: Arc<dyn Games> = Arc::new(GamesKeptByCompetitions::new(
        Arc::clone(&tournaments),
        Arc::clone(&competitions),
    ));
    application
        .mediator
        .handle_query(CompetitionNamesOfWebsiteHandler::new(Arc::new(
            SearchByWebsite::new(Arc::clone(&application.unit_of_work)),
        )))?;
    application
        .mediator
        .handle_command(UpdateBlockHandler::new(
            Arc::clone(&tournaments),
            Arc::clone(&accounts),
            Arc::clone(&games),
        ))?;
    application
        .validation
        .register_command(UpdateBlockValidator)?;
    application
        .mediator
        .handle_command(UpdateKnockoutHandler::new(
            Arc::clone(&tournaments),
            Arc::clone(&accounts),
            Arc::clone(&games),
        ))?;
    application
        .validation
        .register_command(UpdateKnockoutValidator)?;
    application
        .mediator
        .handle_command(UpdateSwissHandler::new(
            Arc::clone(&tournaments),
            Arc::clone(&accounts),
            games,
        ))?;
    application
        .validation
        .register_command(UpdateSwissValidator)?;
    application
        .mediator
        .handle_query(PlayersOfCompetitionHandler::new(
            Arc::clone(&tournaments),
            Arc::clone(&accounts),
            Arc::clone(&competitions),
        ))?;
    application
        .mediator
        .handle_command(EnterPlayersHandler::new(
            Arc::clone(&tournaments),
            Arc::clone(&accounts),
            Arc::clone(&competitions),
        ))?;
    application
        .validation
        .register_command(EnterPlayersValidator)?;
    application
        .mediator
        .handle_command(ChangeCarryForwardHandler::new(
            Arc::clone(&tournaments),
            Arc::clone(&accounts),
            Arc::clone(&competitions),
        ))?;
    application
        .validation
        .register_command(ChangeCarryForwardValidator)?;
    application
        .mediator
        .handle_query(GamesOfCompetitionHandler::new(
            Arc::clone(&tournaments),
            Arc::clone(&accounts),
            competitions,
        ))?;
    application
        .mediator
        .handle_query(PlayersOfTestHandler::new(tournaments, accounts))
}

/// Gives the API what it asks and changes of a tournament's notes
/// (`api/v1/tournaments/manager_notes.rs`), which the admin asks and changes them through too:
/// the notes listed, over the read model of each tournament's notes; one added, with its validator,
/// over the notes of the event store and that read model, which says the titles taken; and one
/// opened to edit it, edited, with its validator, and deleted, over the notes of the event store
/// (`manager_notes.feature`). On every site, since the routes are on every site; the test control
/// of a site given a token adds, edits and deletes notes through them too.
///
/// # Errors
///
/// When any of the five operations already has a handler, or the addition or the edit a validator,
/// or the mediator has been shared and takes no more.
///
/// # Panics
///
/// Never in practice, as `ValidationBehaviour::register_command` says.
pub fn give_the_admin_its_notes(application: &mut Application) -> Result<(), Refused> {
    let tournaments = tournaments_of(&application.event_store);
    let accounts = accounts_of(&application.event_store);
    let notes = notes_of(&application.event_store);
    application
        .mediator
        .handle_command(AddManagerNoteHandler::new(
            Arc::clone(&tournaments),
            Arc::clone(&accounts),
            Arc::clone(&notes),
            Arc::new(ManagerNotesByTournament::new(Arc::clone(
                &application.unit_of_work,
            ))),
        ))?;
    application
        .validation
        .register_command(AddManagerNoteValidator)?;
    application
        .mediator
        .handle_query(ManagerNotesOfTournamentHandler::new(
            Arc::clone(&tournaments),
            Arc::clone(&accounts),
            Arc::new(ManagerNotesByTournament::new(Arc::clone(
                &application.unit_of_work,
            ))),
        ))?;
    application
        .mediator
        .handle_query(ManagerNoteToEditHandler::new(
            Arc::clone(&tournaments),
            Arc::clone(&accounts),
            Arc::clone(&notes),
        ))?;
    application
        .mediator
        .handle_command(EditManagerNoteHandler::new(
            Arc::clone(&tournaments),
            Arc::clone(&accounts),
            Arc::clone(&notes),
        ))?;
    application
        .validation
        .register_command(EditManagerNoteValidator)?;
    application
        .mediator
        .handle_command(DeleteManagerNoteHandler::new(tournaments, accounts, notes))
}

/// Gives the admin what an administrator reads (api/site/administrator.rs): every key that works,
/// over the keys of the read model; the server's log, read from the site's journal with the program
/// the settings name, or `journalctl`; and the tournaments played in countries the world rankings'
/// lists do not name (administrator.feature). The lists are the test control's on a site given a
/// token, which name none until a scenario says which, and on any other those the repository keeps,
/// read once as the site starts. On every site, since the routes are on every site.
///
/// # Errors
///
/// When any of the three operations already has a handler, or the mediator has been shared and
/// takes no more, and `WorldRankingCountries.UnreadableRow` or `WorldRankingCountries.Unreadable`
/// where the repository's lists cannot be read.
///
/// # Panics
///
/// Never in practice: only where the domain's tables of countries make no countries, as
/// `FileWorldRankingCountries::parse` says.
pub fn give_the_admin_its_administration(application: &mut Application) -> Result<(), Refused> {
    let accounts = accounts_of(&application.event_store);
    let lists: Arc<dyn WorldRankingCountries> = match application.test_control.as_mut() {
        Some(control) => {
            let listed = Arc::new(ListedCountries::default());
            control.list_countries_with(Arc::clone(&listed));
            listed
        }
        None => Arc::new(world_ranking_countries_kept()?),
    };
    let log = Arc::new(JournalServerLog::new(
        application
            .config
            .journalctl
            .clone()
            .unwrap_or_else(|| JOURNALCTL.to_owned()),
    ));
    application
        .mediator
        .handle_query(ApiKeysOfEveryAccountHandler::new(
            Arc::clone(&accounts),
            Arc::new(AccountsByApiKey::new(Arc::clone(&application.unit_of_work))),
        ))?;
    application
        .mediator
        .handle_query(LogEntriesHandler::new(Arc::clone(&accounts), log))?;
    application
        .mediator
        .handle_query(TournamentsInUnlistedCountriesHandler::new(
            accounts,
            Arc::new(TournamentsByWebsite::new(Arc::clone(
                &application.unit_of_work,
            ))),
            lists,
        ))
}

/// Gives the admin what its pages of accounts send: the accounts holding a role listed, a role
/// given by an email address with its validator, and a role taken away (accounts.feature), over the
/// accounts of the event store and the read models that find them by role and by address; and when
/// an account may next ask for emergency access, and the asking itself
/// (`in_case_of_emergency.feature`), over what the site has written and the email queue, which
/// seals with the accounts' keys and would write with `writer` and send with `sender`, to the
/// emergency contacts the settings name. On every site, since the routes are on every site.
///
/// # Errors
///
/// When any of the five operations already has a handler, giving a role a validator, or the
/// mediator has been shared and takes no more.
///
/// # Panics
///
/// Never in practice, as `ValidationBehaviour::register_command` says.
pub fn give_the_admin_its_accounts(
    application: &mut Application,
    writer: Arc<dyn EmailWriter>,
    sender: Arc<dyn EmailSender>,
) -> Result<(), Refused> {
    let unit_of_work = &application.unit_of_work;
    let config = &application.config;
    let accounts = accounts_of(&application.event_store);
    let by_role = Arc::new(AccountsByRole::new(Arc::clone(unit_of_work)));
    let by_address = Arc::new(AccountsByEmailAddress::new(
        Arc::clone(unit_of_work),
        Arc::new(KeyedEmailAddressHasher::new(
            &config.account_email_address_hash_key,
        )),
    ));
    let queue = Arc::new(PostgresEmailQueue::new(
        Arc::clone(unit_of_work),
        Arc::clone(&application.account_keys),
        writer,
        sender,
        &config.administrator_email_address,
    ));
    let written = Arc::new(PostgresEmailsWritten::new(Arc::clone(unit_of_work)));
    let contacts = config.emergency_contact_email_addresses.clone();
    application
        .mediator
        .handle_query(AccountsWithRoleHandler::new(
            Arc::clone(&accounts),
            Arc::clone(&by_role) as _,
        ))?;
    application.mediator.handle_command(AddRoleHandler::new(
        Arc::clone(&accounts),
        by_address as Arc<dyn FindsConfirmedAccountByAddress>,
    ))?;
    application.validation.register_command(AddRoleValidator)?;
    application
        .mediator
        .handle_command(RemoveRoleHandler::new(Arc::clone(&accounts), by_role))?;
    application
        .mediator
        .handle_query(WhenEmergencyAccessMayBeAskedAgainHandler::new(
            Arc::clone(&written) as _,
        ))?;
    application
        .mediator
        .handle_command(AskForEmergencyAccessHandler::new(
            accounts, queue, written, contacts,
        ))
}

// The code the repository's lists of countries are refused with where a file of them cannot be
// read at all, as against a row of one that cannot (`UNREADABLE_ROW`).
const UNREADABLE_LISTS: &str = "WorldRankingCountries.Unreadable";

// The countries the world rankings' lists name, read from where the repository keeps the lists,
// since a deploy builds in the repository.
fn world_ranking_countries_kept() -> Result<FileWorldRankingCountries, Refused> {
    let folder = repository_root().join("data").join("world-rankings");
    let read = |file: &str| {
        std::fs::read_to_string(folder.join(file)).map_err(|failure| {
            Refused::new(
                UNREADABLE_LISTS,
                format!("{file} could not be read: {failure}"),
            )
        })
    };
    FileWorldRankingCountries::parse(WorldRankingCountryFiles {
        ac_countries: &read("ac-world-ranking-countries.csv")?,
        gc_events: &read("gc-world-ranking-events.csv")?,
    })
}

/// Gives the admin what it asks of a tournament found by its address (`api/site/at_address.rs`),
/// and the API the tournament it creates (`api/v1/tournaments/create_tournament.rs`): a
/// tournament created, with its validator; the tournament to change and changing it, with the
/// update's validator; the tournament, a competition of it and a team of it as their pages show
/// them; and every event kept of it, registered with the application's mediator over its event
/// store and the read model of addresses (`tournament_at_address.feature`,
/// `create_tournament.feature`). A tournament is created at the first address nobody has had, and
/// an update moves one there when it changes its year or its sport; the administrator is told of
/// one that is notable or looks like a test, in the email queue, which seals with the accounts'
/// keys and would write with `writer` and send with `sender`, as for the accounts. An
/// administrator's judgements of a tournament are given here too, since they change it and email
/// its managers through the same queue: its notable status removed, and a test tournament deleted
/// (`administrator_actions.feature`). So is anonymising the players a person asked to have their
/// name taken off (`anonymise_players.feature`). On every site, since the routes are on every site;
/// the test control of a site given a token creates and updates tournaments through them too.
///
/// # Errors
///
/// When any of the ten operations already has a handler, the creation, the update or the
/// anonymising a validator, or the mediator has been shared and takes no more.
///
/// # Panics
///
/// Never in practice, as `ValidationBehaviour::register_command` says.
pub fn give_the_admin_its_tournaments(
    application: &mut Application,
    writer: Arc<dyn EmailWriter>,
    sender: Arc<dyn EmailSender>,
) -> Result<(), Refused> {
    let unit_of_work = &application.unit_of_work;
    let accounts = accounts_of(&application.event_store);
    let tournaments = tournaments_of(&application.event_store);
    let addresses = Arc::new(TournamentsByAddress::new(Arc::clone(unit_of_work)));
    let competitions = competitions_of(&application.event_store);
    let queue = Arc::new(PostgresEmailQueue::new(
        Arc::clone(unit_of_work),
        Arc::clone(&application.account_keys),
        writer,
        sender,
        &application.config.administrator_email_address,
    ));
    application
        .mediator
        .handle_command(CreateTournamentHandler::new(TournamentsWith {
            tournaments: Arc::clone(&tournaments),
            accounts: Arc::clone(&accounts),
            addresses: Arc::clone(&addresses) as _,
            queue: Arc::clone(&queue) as _,
            administrator_email_address: application.config.administrator_email_address.clone(),
        }))?;
    application
        .validation
        .register_command(CreateTournamentValidator)?;
    application
        .mediator
        .handle_command(UpdateTournamentHandler::new(TournamentsWith {
            tournaments: Arc::clone(&tournaments),
            accounts: Arc::clone(&accounts),
            addresses: Arc::clone(&addresses) as _,
            queue: Arc::clone(&queue) as _,
            administrator_email_address: application.config.administrator_email_address.clone(),
        }))?;
    application
        .validation
        .register_command(UpdateTournamentValidator)?;
    application
        .mediator
        .handle_query(TournamentToChangeHandler::new(
            Arc::clone(&tournaments),
            Arc::clone(&addresses) as _,
            Arc::clone(&accounts),
        ))?;
    application
        .mediator
        .handle_query(TournamentPageHandler::new(
            Arc::clone(&tournaments),
            Arc::clone(&addresses) as _,
            Arc::clone(&accounts),
        ))?;
    application
        .mediator
        .handle_query(EventsOfTournamentHandler::new(
            Arc::clone(&tournaments),
            Arc::clone(&addresses) as _,
            Arc::clone(&accounts),
            Arc::new(PostgresTournamentEvents::new(Arc::clone(unit_of_work))),
        ))?;
    application
        .mediator
        .handle_query(CompetitionPageHandler::new(
            Arc::clone(&tournaments),
            Arc::clone(&addresses) as _,
            Arc::clone(&accounts),
            Arc::new(GamesKeptByCompetitions::new(
                Arc::clone(&tournaments),
                competitions,
            )),
        ))?;
    application
        .mediator
        .handle_command(AnonymisePlayersHandler::new(
            Arc::clone(&tournaments),
            Arc::clone(&accounts),
            anonymisings_of(&application.event_store),
            Arc::new(WritingAnonymising::new(Arc::clone(unit_of_work))),
        ))?;
    application
        .validation
        .register_command(AnonymisePlayersValidator)?;
    give_the_admin_its_anonymisings(application, &accounts)?;
    application
        .mediator
        .handle_command(RemoveNotableStatusHandler::new(
            Arc::clone(&tournaments),
            Arc::clone(&accounts),
            Arc::clone(&addresses) as _,
            Arc::clone(&queue) as _,
        ))?;
    application
        .mediator
        .handle_command(DeleteTournamentHandler::new(
            Arc::clone(&tournaments),
            Arc::clone(&accounts),
            queue,
        ))?;
    application
        .mediator
        .handle_query(TeamPageHandler::new(tournaments, addresses, accounts))
}

/// Gives the admin and the API what they ask to change of a tournament's players
/// (api/site/players.rs and `api/v1/tournaments/tournament_players.rs`): adding
/// several at once, pairing two, correcting one and changing their world ranking name alone, each
/// with its validator, registered with the application's mediator over its event store
/// (`tournament_players.feature`). Listing them, and archiving one, which the test control sends,
/// are the API's ([`super::api::give_the_api_its_operations`]). On every site, since the routes are
/// on every site.
///
/// # Errors
///
/// When any of the four commands already has a handler or a validator, or the mediator has been
/// shared and takes no more.
///
/// # Panics
///
/// Never in practice, as `ValidationBehaviour::register_command` says.
pub fn give_the_admin_its_players(application: &mut Application) -> Result<(), Refused> {
    let tournaments = tournaments_of(&application.event_store);
    let accounts = accounts_of(&application.event_store);
    application.mediator.handle_command(AddPlayersHandler::new(
        Arc::clone(&tournaments),
        Arc::clone(&accounts),
    ))?;
    application
        .validation
        .register_command(AddPlayersValidator)?;
    application.mediator.handle_command(AddPairHandler::new(
        Arc::clone(&tournaments),
        Arc::clone(&accounts),
    ))?;
    application.validation.register_command(AddPairValidator)?;
    application
        .mediator
        .handle_command(UpdatePlayerHandler::new(
            Arc::clone(&tournaments),
            Arc::clone(&accounts),
        ))?;
    application
        .validation
        .register_command(UpdatePlayerValidator)?;
    application
        .mediator
        .handle_command(ChangePlayerWorldRankingNameHandler::new(
            tournaments,
            accounts,
        ))?;
    application
        .validation
        .register_command(ChangePlayerWorldRankingNameValidator)
}

// The anonymisings done before, as an administrator reads them back (`anonymisings_done.feature`):
// read from the events kept of them, with the names of the administrators who did them.
fn give_the_admin_its_anonymisings(
    application: &mut Application,
    accounts: &Arc<AggregateRepository<AccountState, Arc<ApplicationEventStore<SiteEvents>>>>,
) -> Result<(), Refused> {
    let unit_of_work = &application.unit_of_work;
    application
        .mediator
        .handle_query(AnonymisingsDoneHandler::new(
            Arc::clone(accounts),
            anonymisings_of(&application.event_store),
            Arc::new(PostgresAnonymisings::new(Arc::clone(unit_of_work))),
            Arc::new(AccountNames::new(Arc::clone(unit_of_work))),
        ))
}

// Each anonymising, as the event store keeps it, apart from every tournament.
fn anonymisings_of(
    event_store: &Arc<ApplicationEventStore<SiteEvents>>,
) -> Arc<AggregateRepository<AnonymisingState, Arc<ApplicationEventStore<SiteEvents>>>> {
    Arc::new(AggregateRepository::new(
        Arc::clone(event_store),
        |id: AnonymisingId, events: &[Event]| {
            Anonymising::from_stream(id, events).map_err(|failure| failure.code().into())
        },
    ))
}
