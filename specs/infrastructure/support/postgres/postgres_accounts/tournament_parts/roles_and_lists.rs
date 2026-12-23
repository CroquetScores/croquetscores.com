//! The parts of the application's tournaments, in `postgres_accounts/tournament_parts.rs`: roles and
//! events, a tournament's managers and page, the lists of tournaments and of a website, and the
//! anonymisings done.

use std::sync::Arc;
use croquetscores_application::mediator::Mediator;
use croquetscores_application::operations::tournaments::its_competitions::add_block::AddBlockHandler;
use croquetscores_application::operations::tournaments::its_competitions::add_knockout::AddKnockoutHandler;
use croquetscores_application::operations::tournaments::its_people::add_manager::AddManagerHandler;
use croquetscores_application::operations::tournaments::its_people::add_scorer::AddScorerHandler;
use croquetscores_application::operations::tournaments::its_competitions::add_swiss::AddSwissHandler;
use croquetscores_application::operations::tournaments::websites::addresses_of_website::AddressesOfWebsiteHandler;
use croquetscores_application::operations::tournaments::anonymising::anonymise_players::AnonymisePlayersHandler;
use croquetscores_application::operations::tournaments::anonymising::anonymisings_done::AnonymisingsDoneHandler;
use croquetscores_application::operations::tournaments::itself::archive_tournament::ArchiveTournamentHandler;
use croquetscores_application::operations::tournaments::websites::competition_names_of_website::CompetitionNamesOfWebsiteHandler;
use croquetscores_application::operations::tournaments::for_apps::competition_of_tournament_for_apps::CompetitionOfTournamentForAppsHandler;
use croquetscores_application::operations::tournaments::itself::delete_tournament::DeleteTournamentHandler;
use croquetscores_application::operations::tournaments::itself::events_of_tournament::EventsOfTournamentHandler;
use croquetscores_application::operations::tournaments::its_people::managers_of_tournament::ManagersOfTournamentHandler;
use croquetscores_application::operations::tournaments::websites::player_of_website::PlayerOfWebsiteHandler;
use croquetscores_application::operations::tournaments::anonymising::players_to_anonymise::PlayersToAnonymiseHandler;
use croquetscores_application::operations::tournaments::websites::recent_results::RecentResultsHandler;
use croquetscores_application::operations::tournaments::its_people::remove_manager::RemoveManagerHandler;
use croquetscores_application::operations::tournaments::itself::remove_notable_status::RemoveNotableStatusHandler;
use croquetscores_application::operations::tournaments::its_people::remove_scorer::RemoveScorerHandler;
use croquetscores_application::operations::tournaments::itself::restore_tournament::RestoreTournamentHandler;
use croquetscores_application::operations::tournaments::websites::search::SearchHandler;
use croquetscores_application::operations::tournaments::websites::search_players_of_website::SearchPlayersOfWebsiteHandler;
use croquetscores_application::operations::tournaments::itself::tournament_fingerprints::TournamentFingerprintsHandler;
use croquetscores_application::operations::tournaments::for_apps::tournament_for_apps::TournamentForAppsHandler;
use croquetscores_application::operations::tournaments::websites::tournament_names_of_website::TournamentNamesOfWebsiteHandler;
use croquetscores_application::operations::tournaments::public_pages::tournament_page::TournamentPageHandler;
use croquetscores_application::operations::tournaments::itself::tournament_years::TournamentYearsHandler;
use croquetscores_application::operations::tournaments::itself::tournament_years_of_account::TournamentYearsOfAccountHandler;
use croquetscores_application::operations::tournaments::itself::tournaments_archived::TournamentsArchivedHandler;
use croquetscores_application::operations::tournaments::websites::tournaments_at_addresses::TournamentsAtAddressesHandler;
use croquetscores_application::operations::tournaments::itself::tournaments_changed_year::TournamentsChangedYearHandler;
use croquetscores_application::operations::tournaments::for_apps::tournaments_for_apps::TournamentsForAppsHandler;
use croquetscores_application::operations::tournaments::websites::tournaments_in_days::TournamentsInDaysHandler;
use croquetscores_application::operations::tournaments::websites::tournaments_in_year::TournamentsInYearHandler;
use croquetscores_application::operations::tournaments::websites::tournaments_named::TournamentsNamedHandler;
use croquetscores_application::operations::tournaments::itself::tournaments_of_account::TournamentsOfAccountHandler;
use croquetscores_application::operations::tournaments::websites::upcoming_tournaments::UpcomingTournamentsHandler;
use croquetscores_infrastructure::events::player_event_anonymising::WritingAnonymising;
use croquetscores_infrastructure::postgres::anonymisings::PostgresAnonymisings;
use croquetscores_infrastructure::postgres::tournament_events::PostgresTournamentEvents;
use croquetscores_infrastructure::read_models::archived_tournaments::ArchivedTournaments;
use croquetscores_infrastructure::read_models::tournament_year_changes::TournamentYearChanges;
use croquetscores_infrastructure::read_models::tournaments_by_website::TournamentsByWebsite;
use super::super::PostgresAccounts;

use super::TournamentParts;

/// Registers, for the application's tournaments, blocks, swisses and knockouts added, managers and
/// scorers given and taken off, tournaments archived, deleted and restored, and a tournament's
/// events.
///
/// # Panics
///
/// Where the mediator already has a handler for one of them.
pub(crate) fn register_roles_and_events(mediator: &mut Mediator, parts: &TournamentParts<'_>) {
    mediator
        .handle_command(AddBlockHandler::new(
            Arc::clone(&parts.with.tournaments),
            Arc::clone(&parts.with.accounts),
        ))
        .expect("registered");
    mediator
        .handle_command(AddSwissHandler::new(
            Arc::clone(&parts.with.tournaments),
            Arc::clone(&parts.with.accounts),
        ))
        .expect("registered");
    mediator
        .handle_command(AddKnockoutHandler::new(
            Arc::clone(&parts.with.tournaments),
            Arc::clone(&parts.with.accounts),
        ))
        .expect("registered");
    mediator
        .handle_command(AddManagerHandler::new(
            Arc::clone(&parts.with.tournaments),
            Arc::clone(&parts.with.accounts),
            Arc::clone(parts.watched) as _,
        ))
        .expect("registered");
    mediator
        .handle_command(AddScorerHandler::new(
            Arc::clone(&parts.with.tournaments),
            Arc::clone(&parts.with.accounts),
            Arc::clone(parts.watched) as _,
        ))
        .expect("registered");
    mediator
        .handle_command(ArchiveTournamentHandler::new(
            Arc::clone(&parts.with.tournaments),
            Arc::clone(&parts.with.accounts),
        ))
        .expect("registered");
    mediator
        .handle_command(DeleteTournamentHandler::new(
            Arc::clone(&parts.with.tournaments),
            Arc::clone(&parts.with.accounts),
            Arc::clone(&parts.with.queue),
        ))
        .expect("registered");
    mediator
        .handle_command(AnonymisePlayersHandler::new(
            Arc::clone(&parts.with.tournaments),
            Arc::clone(&parts.with.accounts),
            PostgresAccounts::anonymisings(parts.postgres.projecting()),
            Arc::new(WritingAnonymising::new(Arc::clone(
                &parts.postgres.kept.unit_of_work,
            ))),
        ))
        .expect("registered");
    mediator
        .handle_command(RemoveNotableStatusHandler::new(
            Arc::clone(&parts.with.tournaments),
            Arc::clone(&parts.with.accounts),
            Arc::clone(&parts.with.addresses),
            Arc::clone(&parts.with.queue),
        ))
        .expect("registered");
    mediator
        .handle_command(RemoveManagerHandler::new(
            Arc::clone(&parts.with.tournaments),
            Arc::clone(&parts.with.accounts),
        ))
        .expect("registered");
    mediator
        .handle_command(RemoveScorerHandler::new(
            Arc::clone(&parts.with.tournaments),
            Arc::clone(&parts.with.accounts),
        ))
        .expect("registered");
    mediator
        .handle_command(RestoreTournamentHandler::new(
            Arc::clone(&parts.with.tournaments),
            Arc::clone(&parts.with.accounts),
        ))
        .expect("registered");
    mediator
        .handle_query(EventsOfTournamentHandler::new(
            Arc::clone(&parts.with.tournaments),
            Arc::clone(&parts.with.addresses),
            Arc::clone(&parts.with.accounts),
            Arc::new(PostgresTournamentEvents::new(Arc::clone(
                &parts.postgres.kept.unit_of_work,
            ))),
        ))
        .expect("registered");
}

/// Registers, for the application's tournaments, a tournament's managers and page, and the lists of
/// tournaments by year, account, day, name, address and website, and the search.
///
/// # Panics
///
/// Where the mediator already has a handler for one of them.
pub(crate) fn register_tournament_lists(mediator: &mut Mediator, parts: &TournamentParts<'_>) {
    mediator
        .handle_query(ManagersOfTournamentHandler::new(
            Arc::clone(&parts.with.tournaments),
            Arc::clone(&parts.with.accounts),
        ))
        .expect("registered");
    mediator
        .handle_query(TournamentPageHandler::new(
            Arc::clone(&parts.with.tournaments),
            Arc::clone(&parts.with.addresses),
            Arc::clone(&parts.with.accounts),
        ))
        .expect("registered");
    mediator
        .handle_query(TournamentFingerprintsHandler::new(Arc::new(
            TournamentsByWebsite::new(Arc::clone(&parts.postgres.kept.unit_of_work)),
        )))
        .expect("registered");
    mediator
        .handle_query(TournamentYearsHandler::new(Arc::new(
            TournamentsByWebsite::new(Arc::clone(&parts.postgres.kept.unit_of_work)),
        )))
        .expect("registered");
    mediator
        .handle_query(TournamentYearsOfAccountHandler::new(
            Arc::clone(&parts.postgres.kept.tournaments_by_account) as _,
            Arc::clone(&parts.with.accounts),
        ))
        .expect("registered");
    mediator
        .handle_query(TournamentsOfAccountHandler::new(
            Arc::clone(&parts.postgres.kept.tournaments_by_account) as _,
            Arc::clone(&parts.with.accounts),
        ))
        .expect("registered");
    mediator
        .handle_query(TournamentsInDaysHandler::new(Arc::new(
            TournamentsByWebsite::new(Arc::clone(&parts.postgres.kept.unit_of_work)),
        )))
        .expect("registered");
    mediator
        .handle_query(TournamentsNamedHandler::new(Arc::clone(
            &parts.with.tournaments,
        )))
        .expect("registered");
    mediator
        .handle_query(TournamentsAtAddressesHandler::new(Arc::new(
            TournamentsByWebsite::new(Arc::clone(&parts.postgres.kept.unit_of_work)),
        )))
        .expect("registered");
    mediator
        .handle_query(CompetitionOfTournamentForAppsHandler::new(Arc::clone(
            &parts.postgres.kept.tournament_contents,
        ) as _))
        .expect("registered");
    mediator
        .handle_query(AddressesOfWebsiteHandler::new(Arc::new(
            TournamentsByWebsite::new(Arc::clone(&parts.postgres.kept.unit_of_work)),
        )))
        .expect("registered");
    mediator
        .handle_query(TournamentNamesOfWebsiteHandler::new(Arc::new(
            TournamentsByWebsite::new(Arc::clone(&parts.postgres.kept.unit_of_work)),
        )))
        .expect("registered");
    mediator
        .handle_query(TournamentForAppsHandler::new(Arc::clone(
            &parts.postgres.kept.tournament_contents,
        ) as _))
        .expect("registered");
    mediator
        .handle_query(RecentResultsHandler::new(Arc::new(
            TournamentsByWebsite::new(Arc::clone(&parts.postgres.kept.unit_of_work)),
        )))
        .expect("registered");
    mediator
        .handle_query(PlayerOfWebsiteHandler::new(
            Arc::clone(&parts.postgres.kept.search_by_website) as _,
        ))
        .expect("registered");
    mediator
        .handle_query(SearchPlayersOfWebsiteHandler::new(Arc::clone(
            &parts.postgres.kept.search_by_website,
        ) as _))
        .expect("registered");
    mediator
        .handle_query(PlayersToAnonymiseHandler::new(
            Arc::clone(&parts.with.accounts),
            Arc::clone(&parts.postgres.kept.search_by_website) as _,
        ))
        .expect("registered");
    register_anonymisings_done(mediator, parts);
    mediator
        .handle_query(SearchHandler::new(
            Arc::clone(&parts.postgres.kept.search_by_website) as _,
        ))
        .expect("registered");
}

/// Registers, for the application's tournaments, the anonymisings done before, read back from the
/// events kept of them, with the names of the administrators who did them.
///
/// # Panics
///
/// Where the mediator already has a handler for it.
fn register_anonymisings_done(mediator: &mut Mediator, parts: &TournamentParts<'_>) {
    mediator
        .handle_query(AnonymisingsDoneHandler::new(
            Arc::clone(&parts.with.accounts),
            PostgresAccounts::anonymisings(parts.postgres.projecting()),
            Arc::new(PostgresAnonymisings::new(Arc::clone(
                &parts.postgres.kept.unit_of_work,
            ))),
            Arc::clone(&parts.postgres.kept.names) as _,
        ))
        .expect("registered");
}

/// Registers, for the application's tournaments, the competitions named on a website, and the
/// tournaments upcoming, in a year, for apps, archived, and whose year changed.
///
/// # Panics
///
/// Where the mediator already has a handler for one of them.
pub(crate) fn register_website_lists(mediator: &mut Mediator, parts: &TournamentParts<'_>) {
    mediator
        .handle_query(CompetitionNamesOfWebsiteHandler::new(Arc::clone(
            &parts.postgres.kept.search_by_website,
        ) as _))
        .expect("registered");
    mediator
        .handle_query(UpcomingTournamentsHandler::new(Arc::new(
            TournamentsByWebsite::new(Arc::clone(&parts.postgres.kept.unit_of_work)),
        )))
        .expect("registered");
    mediator
        .handle_query(TournamentsInYearHandler::new(Arc::new(
            TournamentsByWebsite::new(Arc::clone(&parts.postgres.kept.unit_of_work)),
        )))
        .expect("registered");
    mediator
        .handle_query(TournamentsForAppsHandler::new(Arc::new(
            TournamentsByWebsite::new(Arc::clone(&parts.postgres.kept.unit_of_work)),
        )))
        .expect("registered");
    mediator
        .handle_query(TournamentsArchivedHandler::new(Arc::new(
            ArchivedTournaments::new(Arc::clone(&parts.postgres.kept.unit_of_work)),
        )))
        .expect("registered");
    mediator
        .handle_query(TournamentsChangedYearHandler::new(Arc::new(
            TournamentYearChanges::new(Arc::clone(&parts.postgres.kept.unit_of_work)),
        )))
        .expect("registered");
}
