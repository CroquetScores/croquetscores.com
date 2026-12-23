//! The public pages' part of the composition root: what the home page, the search, a tournament's
//! pages, its notes and commentaries, the sitemap and the help send.

use std::path::PathBuf;
use std::sync::Arc;

use croquetscores_application::aggregate_repository::AggregateRepository;
use croquetscores_application::mediator::failure::Failure;
use croquetscores_application::operations::commentaries::add_comment::{
    AddCommentHandler, AddCommentValidator,
};
use croquetscores_application::operations::commentaries::delete_comment::DeleteCommentHandler;
use croquetscores_application::operations::commentaries::edit_comment::{
    EditCommentHandler, EditCommentValidator,
};
use croquetscores_application::operations::help::make_help_search_index::make_help_search_index;
use croquetscores_application::operations::help::search_help::SearchHelpHandler;
use croquetscores_application::operations::tournaments::websites::addresses_of_website::AddressesOfWebsiteHandler;
use croquetscores_application::operations::tournaments::its_commentaries::change_commentary_title::{
    ChangeCommentaryTitleHandler, ChangeCommentaryTitleValidator,
};
use croquetscores_application::operations::tournaments::its_competitions::games_of_tournament::GamesOfTournamentHandler;
use croquetscores_application::operations::tournaments::websites::player_of_website::PlayerOfWebsiteHandler;
use croquetscores_application::operations::tournaments::anonymising::players_to_anonymise::PlayersToAnonymiseHandler;
use croquetscores_application::operations::tournaments::public_pages::public_block_of_tournament::PublicBlockOfTournamentHandler;
use croquetscores_application::operations::tournaments::public_pages::public_commentaries_of_tournament::PublicCommentariesOfTournamentHandler;
use croquetscores_application::operations::tournaments::public_pages::public_commentary_of_tournament::PublicCommentaryOfTournamentHandler;
use croquetscores_application::operations::tournaments::public_pages::public_group_of_tournament::PublicGroupOfTournamentHandler;
use croquetscores_application::operations::tournaments::public_pages::public_knockout_of_tournament::PublicKnockoutOfTournamentHandler;
use croquetscores_application::operations::tournaments::public_pages::public_manager_note_of_tournament::PublicManagerNoteOfTournamentHandler;
use croquetscores_application::operations::tournaments::public_pages::public_manager_notes_of_tournament::PublicManagerNotesOfTournamentHandler;
use croquetscores_application::operations::tournaments::public_pages::public_player_of_tournament::PublicPlayerOfTournamentHandler;
use croquetscores_application::operations::tournaments::public_pages::public_players_of_tournament::PublicPlayersOfTournamentHandler;
use croquetscores_application::operations::tournaments::public_pages::public_rankings_of_tournament::PublicRankingsOfTournamentHandler;
use croquetscores_application::operations::tournaments::public_pages::public_swiss_of_tournament::PublicSwissOfTournamentHandler;
use croquetscores_application::operations::tournaments::public_pages::public_team_summary_of_tournament::PublicTeamSummaryOfTournamentHandler;
use croquetscores_application::operations::tournaments::public_pages::public_test_of_tournament::PublicTestOfTournamentHandler;
use croquetscores_application::operations::tournaments::websites::recent_results::RecentResultsHandler;
use croquetscores_application::operations::tournaments::its_players::representing_matching::RepresentingMatchingHandler;
use croquetscores_application::operations::tournaments::websites::search::SearchHandler;
use croquetscores_application::operations::tournaments::websites::search_players_of_website::SearchPlayersOfWebsiteHandler;
use croquetscores_application::operations::tournaments::its_commentaries::start_commentary::{
    StartCommentaryHandler, StartCommentaryValidator,
};
use croquetscores_application::operations::tournaments::websites::tournaments_at_addresses::TournamentsAtAddressesHandler;
use croquetscores_application::operations::tournaments::websites::tournaments_in_days::TournamentsInDaysHandler;
use croquetscores_application::operations::tournaments::websites::upcoming_tournaments::UpcomingTournamentsHandler;
use croquetscores_domain::events::Event;
use croquetscores_domain::refused::Refused;
use croquetscores_domain::tournaments::commentary::{Commentary, CommentaryId};
use croquetscores_infrastructure::database::unit_of_work::UnitOfWork;
use croquetscores_infrastructure::keys::sha256_help_fingerprinter::Sha256HelpFingerprinter;
use croquetscores_infrastructure::postgres::help_search_index::PostgresHelpSearchIndex;
use croquetscores_infrastructure::read_models::account_names::AccountNames;
use croquetscores_infrastructure::read_models::commentaries_by_tournament::CommentariesByTournament;
use croquetscores_infrastructure::read_models::competition_games::CompetitionGames;
use croquetscores_infrastructure::read_models::manager_notes_by_tournament::ManagerNotesByTournament;
use croquetscores_infrastructure::read_models::search_by_website::SearchByWebsite;
use croquetscores_infrastructure::read_models::tournament_pages::TournamentPages as TournamentPagesKept;
use croquetscores_infrastructure::read_models::tournament_rankings::TournamentRankings as TournamentRankingsKept;
use croquetscores_infrastructure::read_models::tournaments_by_address::TournamentsByAddress;
use croquetscores_infrastructure::read_models::tournaments_by_website::TournamentsByWebsite;

use super::Application;
use super::operations::{accounts_of, tournaments_of};
use crate::help::pages_to_search::help_pages_to_search_in;

/// Gives the sitemap (sitemap.rs) what it asks: the addresses of a website's tournaments,
/// registered with the application's mediator over the read model of the tournaments of each
/// website. On every site, since the sitemap is on every site that serves it.
///
/// # Errors
///
/// When the query already has a handler, or the mediator has been shared and takes no more.
pub fn give_the_sitemap_its_operations(application: &mut Application) -> Result<(), Refused> {
    application
        .mediator
        .handle_query(AddressesOfWebsiteHandler::new(Arc::new(
            TournamentsByWebsite::new(Arc::clone(&application.unit_of_work)),
        )))
}

/// Gives the home page (public/lists/home.rs) what it asks: the recent results and the upcoming
/// tournaments, the tournaments at the addresses the reader's device visited lately, and the
/// tournaments from one day to another that its filter's days lead to
/// (`public/lists/tournaments_in_days.rs`), registered with the application's mediator over the
/// read model of the tournaments of each website. On every site, since the home page is on every
/// site. The years there are tournaments in, which the home page asks too, and the tournaments of a
/// year's month, which a year's page asks (public/lists/year.rs), are registered once, with the API
/// keys page's operations, since a query takes one handler and the API keys page asks them as
/// well.
///
/// # Errors
///
/// When any of the four queries already has a handler, or the mediator has been shared and takes
/// no more.
pub fn give_the_home_page_its_operations(application: &mut Application) -> Result<(), Refused> {
    let by_website = Arc::new(TournamentsByWebsite::new(Arc::clone(
        &application.unit_of_work,
    )));
    application
        .mediator
        .handle_query(RecentResultsHandler::new(Arc::clone(&by_website) as _))?;
    application
        .mediator
        .handle_query(UpcomingTournamentsHandler::new(Arc::clone(&by_website) as _))?;
    application
        .mediator
        .handle_query(TournamentsAtAddressesHandler::new(
            Arc::clone(&by_website) as _
        ))?;
    application
        .mediator
        .handle_query(TournamentsInDaysHandler::new(by_website))
}

/// Gives the searches of the website what they ask: the tournaments, players and competitions
/// found by their names (public/lists/search.rs), the players alone
/// (`public/lists/website_players.rs`), and a player with the tournaments they are in
/// (`public/lists/website_player.rs`), and what players already added represent, as the admin's
/// player dialog offers it as it is typed (api/site/offered.rs), registered with the application's
/// mediator over the read model kept for searching. On every site, since the search box is in the
/// header of every page and the navigation leads to the players on every site.
///
/// # Errors
///
/// When any of the four queries already has a handler, or the mediator has been shared and takes
/// no more.
pub fn give_the_search_its_operations(application: &mut Application) -> Result<(), Refused> {
    let searched = Arc::new(SearchByWebsite::new(Arc::clone(&application.unit_of_work)));
    application
        .mediator
        .handle_query(SearchHandler::new(Arc::clone(&searched) as _))?;
    application
        .mediator
        .handle_query(SearchPlayersOfWebsiteHandler::new(
            Arc::clone(&searched) as _
        ))?;
    application
        .mediator
        .handle_query(PlayerOfWebsiteHandler::new(Arc::clone(&searched) as _))?;
    // Found in what the search keeps, which is every website's, as an administrator looks for
    // whom to anonymise (`players_to_anonymise.feature`).
    application
        .mediator
        .handle_query(PlayersToAnonymiseHandler::new(
            accounts_of(&application.event_store),
            Arc::clone(&searched) as _,
        ))?;
    application
        .mediator
        .handle_query(RepresentingMatchingHandler::new(searched))
}

/// Gives the pages of a tournament a reader follows (public/tournaments/tournament.rs,
/// public/tournaments/players.rs, public/tournaments/player.rs,
/// `public/tournaments/competition_pages.rs`) what they ask: a tournament's games, its players,
/// each player's own page, each block's, knockout's, Swiss's and test's, its teams' summary and
/// each group's, registered with the application's mediator over the read models of the tournaments
/// by address, of their pages, of their competitions' games, and of their notes and commentaries,
/// which the section bar is drawn from. On every site, since a tournament's pages are on every
/// site. The other sections' pages add theirs here as they arrive.
///
/// # Errors
///
/// When a query already has a handler, or the mediator has been shared and takes no more.
pub fn give_the_tournament_pages_their_operations(
    application: &mut Application,
) -> Result<(), Refused> {
    let unit_of_work = &application.unit_of_work;
    let addresses = Arc::new(TournamentsByAddress::new(Arc::clone(unit_of_work)));
    let pages = Arc::new(TournamentPagesKept::new(Arc::clone(unit_of_work)));
    let notes = Arc::new(ManagerNotesByTournament::new(Arc::clone(unit_of_work)));
    let commentaries = Arc::new(CommentariesByTournament::new(Arc::clone(unit_of_work)));
    let games = Arc::new(CompetitionGames::new(Arc::clone(unit_of_work)));
    application
        .mediator
        .handle_query(GamesOfTournamentHandler::new(
            Arc::clone(&addresses) as _,
            Arc::clone(&pages) as _,
            Arc::clone(&games) as _,
            Arc::clone(&notes) as _,
            Arc::clone(&commentaries) as _,
        ))?;
    application
        .mediator
        .handle_query(PublicPlayerOfTournamentHandler::new(
            Arc::clone(&addresses) as _,
            Arc::clone(&pages) as _,
            Arc::clone(&games) as _,
            Arc::clone(&notes) as _,
            Arc::clone(&commentaries) as _,
        ))?;
    application
        .mediator
        .handle_query(PublicBlockOfTournamentHandler::new(
            Arc::clone(&addresses) as _,
            Arc::clone(&pages) as _,
            Arc::clone(&games) as _,
            Arc::clone(&notes) as _,
            Arc::clone(&commentaries) as _,
        ))?;
    application
        .mediator
        .handle_query(PublicSwissOfTournamentHandler::new(
            Arc::clone(&addresses) as _,
            Arc::clone(&pages) as _,
            Arc::clone(&games) as _,
            Arc::clone(&notes) as _,
            Arc::clone(&commentaries) as _,
        ))?;
    application
        .mediator
        .handle_query(PublicKnockoutOfTournamentHandler::new(
            Arc::clone(&addresses) as _,
            Arc::clone(&pages) as _,
            Arc::clone(&games) as _,
            Arc::clone(&notes) as _,
            Arc::clone(&commentaries) as _,
        ))?;
    application
        .mediator
        .handle_query(PublicTestOfTournamentHandler::new(
            Arc::clone(&addresses) as _,
            Arc::clone(&pages) as _,
            Arc::clone(&games) as _,
            Arc::clone(&notes) as _,
            Arc::clone(&commentaries) as _,
        ))?;
    application
        .mediator
        .handle_query(PublicTeamSummaryOfTournamentHandler::new(
            Arc::clone(&addresses) as _,
            Arc::clone(&pages) as _,
            Arc::clone(&games) as _,
            Arc::clone(&notes) as _,
            Arc::clone(&commentaries) as _,
        ))?;
    application
        .mediator
        .handle_query(PublicRankingsOfTournamentHandler::new(
            Arc::clone(&addresses) as _,
            Arc::clone(&pages) as _,
            Arc::new(TournamentRankingsKept::new(Arc::clone(unit_of_work))) as _,
            Arc::clone(&games) as _,
        ))?;
    application
        .mediator
        .handle_query(PublicGroupOfTournamentHandler::new(
            Arc::clone(&addresses) as _,
            Arc::clone(&pages) as _,
            games,
            Arc::clone(&notes) as _,
            Arc::clone(&commentaries) as _,
        ))?;
    application
        .mediator
        .handle_query(PublicPlayersOfTournamentHandler::new(
            addresses,
            pages,
            notes,
            commentaries,
        ))
}

/// Gives a tournament's pages of its notes and commentaries what they read
/// (public/tournaments/notes.rs, public/tournaments/note.rs, public/tournaments/commentaries.rs): a
/// tournament's notes, one of them, its commentaries and one of them, by the names of their
/// writers, for a reader, registered with the application's mediator over the read models of the
/// tournaments by address, of what each tournament's pages show, of its notes and commentaries, and
/// of the accounts' names; and starting a commentary, changing its title, and adding, editing and
/// deleting a comment, with their validators. On every site, since the pages are on every site.
///
/// # Errors
///
/// When an operation already has a handler, or the mediator has been shared and takes no more.
///
/// # Panics
///
/// Never in practice, as `ValidationBehaviour::register_command` says.
pub fn give_the_notes_and_commentaries_their_operations(
    application: &mut Application,
) -> Result<(), Refused> {
    let unit_of_work = &application.unit_of_work;
    let addresses = Arc::new(TournamentsByAddress::new(Arc::clone(unit_of_work)));
    let pages = Arc::new(TournamentPagesKept::new(Arc::clone(unit_of_work)));
    let notes = Arc::new(ManagerNotesByTournament::new(Arc::clone(unit_of_work)));
    let commentaries = Arc::new(CommentariesByTournament::new(Arc::clone(unit_of_work)));
    application
        .mediator
        .handle_query(PublicManagerNotesOfTournamentHandler::new(
            Arc::clone(&addresses) as _,
            Arc::clone(&pages) as _,
            Arc::clone(&notes) as _,
            Arc::clone(&commentaries) as _,
        ))?;
    application
        .mediator
        .handle_query(PublicManagerNoteOfTournamentHandler::new(
            Arc::clone(&addresses) as _,
            Arc::clone(&pages) as _,
            Arc::clone(&notes) as _,
            Arc::clone(&commentaries) as _,
        ))?;
    application
        .mediator
        .handle_query(PublicCommentariesOfTournamentHandler::new(
            Arc::new(AccountNames::new(Arc::clone(unit_of_work))),
            Arc::clone(&addresses) as _,
            Arc::clone(&pages) as _,
            Arc::clone(&notes) as _,
            Arc::clone(&commentaries) as _,
        ))?;
    application
        .mediator
        .handle_query(PublicCommentaryOfTournamentHandler::new(
            Arc::new(AccountNames::new(Arc::clone(unit_of_work))),
            addresses,
            pages,
            notes,
            Arc::clone(&commentaries) as _,
        ))?;
    give_the_commentaries_their_commands(application, commentaries)
}

// Starting a commentary, changing its title, and adding, editing and deleting a comment, as the
// pages of the commentaries send them, registered with the application's mediator over its event
// store, with their validators. A commentary is started, or given a title, that none of the
// tournament's others has, as `listed`, the read model of commentaries, says. The test control
// sends the same, as the account a scenario names.
fn give_the_commentaries_their_commands(
    application: &mut Application,
    listed: Arc<CommentariesByTournament>,
) -> Result<(), Refused> {
    let accounts = accounts_of(&application.event_store);
    let tournaments = tournaments_of(&application.event_store);
    let commentaries = Arc::new(AggregateRepository::new(
        Arc::clone(&application.event_store),
        |id: CommentaryId, events: &[Event]| {
            Commentary::from_stream(id, events).map_err(|failure| failure.code().into())
        },
    ));
    application
        .mediator
        .handle_command(StartCommentaryHandler::new(
            Arc::clone(&tournaments),
            Arc::clone(&accounts),
            Arc::clone(&commentaries),
            Arc::clone(&listed) as _,
        ))?;
    application
        .validation
        .register_command(StartCommentaryValidator)?;
    application
        .mediator
        .handle_command(ChangeCommentaryTitleHandler::new(
            Arc::clone(&tournaments),
            Arc::clone(&accounts),
            Arc::clone(&commentaries),
            listed,
        ))?;
    application
        .validation
        .register_command(ChangeCommentaryTitleValidator)?;
    application.mediator.handle_command(AddCommentHandler::new(
        Arc::clone(&tournaments),
        Arc::clone(&accounts),
        Arc::clone(&commentaries),
    ))?;
    application
        .validation
        .register_command(AddCommentValidator)?;
    application
        .mediator
        .handle_command(EditCommentHandler::new(
            Arc::clone(&tournaments),
            Arc::clone(&accounts),
            Arc::clone(&commentaries),
        ))?;
    application
        .validation
        .register_command(EditCommentValidator)?;
    // No validator, since the command has none: what it carries is read where it is handled.
    application
        .mediator
        .handle_command(DeleteCommentHandler::new(
            tournaments,
            accounts,
            commentaries,
        ))
}

/// Gives the help its search: searching the help, registered with the application's mediator over
/// the index kept in Postgres, which the panel at the top of the help asks by the API and by its
/// form (`help_search.feature`). On every site, since the help is on every site.
///
/// # Errors
///
/// When the query already has a handler, or the mediator has been shared and takes no more.
pub fn give_the_help_its_search(application: &mut Application) -> Result<(), Refused> {
    application
        .mediator
        .handle_query(SearchHelpHandler::new(Arc::new(
            PostgresHelpSearchIndex::new(Arc::clone(&application.unit_of_work)),
        )))
}

/// Makes the help searchable from the pages of the languages `tags` that the build wrote under
/// `directory`, as the site starts: again only where the help is not the one it was last made
/// from, and in a transaction, so that a reader searching meanwhile finds the old pages or the new
/// ones and never some of each. Answers whether it was made again.
///
/// A failure is the caller's to tell and to go no further with: the help is read from its files,
/// and the site works without being able to search it.
///
/// # Errors
///
/// `HelpSearchIndex.Unreadable` where the help cannot be read, and the index's own failure.
pub async fn make_the_help_searchable(
    unit_of_work: &Arc<UnitOfWork>,
    directory: PathBuf,
    tags: Vec<String>,
) -> Result<bool, Failure> {
    let pages = help_pages_to_search_in(directory, move || tags.clone());
    let index = PostgresHelpSearchIndex::new(Arc::clone(unit_of_work));
    unit_of_work
        .in_transaction(|| async {
            make_help_search_index(&pages, &index, &Sha256HelpFingerprinter).await
        })
        .await
}
