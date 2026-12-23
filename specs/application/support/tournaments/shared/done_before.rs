//! The steps the application's features about tournaments share, in `support/tournaments.rs`: what
//! was done before.

use crate::accounts::{Accounts, TournamentSaid};
use croquetscores_application::operations::tournaments::its_people::add_manager::AddManager;
use croquetscores_application::operations::tournaments::its_people::add_scorer::AddScorer;
use croquetscores_application::operations::tournaments::its_people::remove_manager::RemoveManager;
use croquetscores_application::operations::tournaments::its_people::remove_scorer::RemoveScorer;
use croquetscores_application::operations::tournaments::itself::archive_tournament::ArchiveTournament;
use croquetscores_application::operations::tournaments::itself::create_tournament::CreateTournament;
use croquetscores_application::operations::tournaments::itself::tournament_operations::TournamentRequest;
use croquetscores_application::operations::tournaments::itself::update_tournament::UpdateTournament;
use croquetscores_domain::tournaments::tournament::TournamentId;
use cucumber::given;

// As the scenario has said the next tournament is to be, on the website its requests come to, and
// not refused: a scenario that says it was done is not about whether it could be.
/// Creates the tournament `name` as the account registered at `address`.
///
/// # Panics
///
/// Where creating it is refused, or `address` is not an email address or no account was registered
/// at it; or where no part of the application has been stood up, or a behaviour or the handler
/// panics on the request, as `Mediator::send` says.
#[given(expr = "{string} has created the tournament {string}")]
pub(crate) async fn has_created_the_tournament(
    world: &mut Accounts,
    address: String,
    name: String,
) {
    let account = world.account_id_for(&address);
    let request = TournamentRequest {
        name: name.clone(),
        ..world.tournament_to_create(false)
    };
    let command = CreateTournament::new(
        account.value(),
        world.website_asked_from(),
        request,
        world.moment(),
    );
    let created = world.mediator().send(command).await.expect("created");
    world.created_tournament(created.id, &name);
}

// Each called "Tournament" and its number, counting from 1, as the scenario has said the next
// tournament is to be, so that a list can be filled past the end of a page.
/// Creates `count` tournaments as the account registered at `address`.
///
/// # Panics
///
/// Where creating any of them fails, as `has_created_the_tournament` says.
#[given(expr = "{string} has created {int} tournaments")]
async fn has_created_so_many(world: &mut Accounts, address: String, count: usize) {
    for each in 1..=count {
        has_created_the_tournament(world, address.clone(), format!("Tournament {each}")).await;
    }
}

/// Renames the tournament looked at, as its first manager.
///
/// # Panics
///
/// Where the update is refused, or the tournament cannot be read back, as `ask_as_its_manager`
/// says. Where `update_as_its_manager` does, as it says.
#[given(expr = "the tournament has been renamed {string}")]
async fn renamed(world: &mut Accounts, name: String) {
    let changed = TournamentSaid {
        name: Some(name),
        ..TournamentSaid::default()
    };
    world.update_as_its_manager(&changed).await;
}

/// Moves the tournament looked at to `sport`, as its first manager.
///
/// # Panics
///
/// Where the update is refused, or the tournament cannot be read back, as `ask_as_its_manager`
/// says. Where `update_as_its_manager` does, as it says.
#[given(expr = "the tournament has been moved to the sport {string}")]
async fn moved_to_the_sport(world: &mut Accounts, sport: String) {
    let changed = TournamentSaid {
        sport: Some(sport),
        ..TournamentSaid::default()
    };
    world.update_as_its_manager(&changed).await;
}

/// Moves the start of the tournament looked at, as its first manager.
///
/// # Panics
///
/// Where the update is refused, or the tournament cannot be read back, as `ask_as_its_manager`
/// says. Where `update_as_its_manager` does, as it says.
#[given(expr = "the tournament has been moved to start at {string}")]
async fn moved_to_start_at(world: &mut Accounts, starts: String) {
    let changed = TournamentSaid {
        starts: Some(starts),
        ..TournamentSaid::default()
    };
    world.update_as_its_manager(&changed).await;
}

/// Moves the finish of the tournament looked at, as its first manager.
///
/// # Panics
///
/// Where the update is refused, or the tournament cannot be read back, as `ask_as_its_manager`
/// says. Where `update_as_its_manager` does, as it says.
#[given(expr = "the tournament has been moved to finish at {string}")]
async fn moved_to_finish_at(world: &mut Accounts, finishes: String) {
    let changed = TournamentSaid {
        finishes: Some(finishes),
        ..TournamentSaid::default()
    };
    world.update_as_its_manager(&changed).await;
}

impl Accounts {
    /// The tournament `id`, updated as the account for `address` with what `changed` changes, and
    /// not refused: a scenario that says it was done is not about whether it could be. Sent by its
    /// own id, whatever the scenario says a request writes it as, and looked at afterwards.
    ///
    /// # Panics
    ///
    /// Where the update is refused, `address` is not an email address or no account was registered
    /// at it, or nothing is kept of the tournament; or where no part of the application has been
    /// stood up, or a behaviour or the handler panics on the request, as `Mediator::send` says.
    /// Otherwise never in practice: only where `update_of` does, and it says why it does not.
    async fn updated_by(&mut self, address: &str, id: TournamentId, changed: &TournamentSaid) {
        let account = self.account_id_for(address);
        self.tournaments.looking = Some(id.clone());
        let request = self.update_of(&self.the_tournament().await, changed, false);
        let command = UpdateTournament::new(account.value(), id.value(), request, self.moment());
        self.mediator().send(command).await.expect("updated");
    }
}

// Called what it is called now and nothing else about it changed, since an update says everything
// again.
/// Renames the tournament `name` as the account registered at `address`.
///
/// # Panics
///
/// Where no tournament called `name` was created, or the update fails, as `updated_by` says.
#[given(expr = "{string} has renamed the tournament {string} to {string}")]
async fn has_renamed(world: &mut Accounts, address: String, name: String, renamed: String) {
    let id = world.tournament_named(&name);
    let changed = TournamentSaid {
        name: Some(renamed),
        ..TournamentSaid::default()
    };
    world.updated_by(&address, id, &changed).await;
}

/// Moves when the tournament `name` starts and finishes, as the account registered at `address`.
///
/// # Panics
///
/// Where no tournament called `name` was created, or the update fails, as `updated_by` says.
#[given(
    expr = "{string} has moved the tournament {string} to start at {string} and finish at {string}"
)]
async fn has_moved(
    world: &mut Accounts,
    address: String,
    name: String,
    starts: String,
    finishes: String,
) {
    let id = world.tournament_named(&name);
    let changed = TournamentSaid {
        starts: Some(starts),
        finishes: Some(finishes),
        ..TournamentSaid::default()
    };
    world.updated_by(&address, id, &changed).await;
}

// One after another, in the order they were created, so that a list of them can be filled past the
// end of a page.
/// Moves when every tournament the scenario created starts and finishes, as the account registered
/// at `address`.
///
/// # Panics
///
/// Where any update fails, as `updated_by` says.
#[given(expr = "{string} has moved every tournament to start at {string} and finish at {string}")]
async fn has_moved_every(world: &mut Accounts, address: String, starts: String, finishes: String) {
    let changed = TournamentSaid {
        starts: Some(starts),
        finishes: Some(finishes),
        ..TournamentSaid::default()
    };
    for id in world.tournaments.created.clone() {
        world.updated_by(&address, id, &changed).await;
    }
}

// Everything else about it said again as it is, as the form says it.
/// Gives the tournament looked at `subtitle`, as its first manager.
///
/// # Panics
///
/// Where the update is refused, or the tournament cannot be read back, as `ask_as_its_manager`
/// says. Otherwise never in practice: only where `update_of` does, and it says why it does not.
#[given(expr = "the tournament has been given the subtitle {string}")]
async fn given_the_subtitle(world: &mut Accounts, subtitle: String) {
    let request = TournamentRequest {
        subtitle: Some(subtitle),
        ..world.update_of(
            &world.the_tournament().await,
            &TournamentSaid::default(),
            false,
        )
    };
    world
        .ask_as_its_manager(|manager, tournament, at| {
            UpdateTournament::new(manager, tournament, request, at)
        })
        .await;
}

// Never both, as the form never lets a reader tick both.
/// Makes the tournament looked at national, as its first manager.
///
/// # Panics
///
/// Where the update is refused, or the tournament cannot be read back, as `ask_as_its_manager`
/// says. Where `update_as_its_manager` does, as it says.
#[given(expr = "the tournament has been made national")]
async fn made_national(world: &mut Accounts) {
    let changed = TournamentSaid {
        national: Some(true),
        international: Some(false),
        ..TournamentSaid::default()
    };
    world.update_as_its_manager(&changed).await;
}

// Never both, as the form never lets a reader tick both.
/// Makes the tournament looked at international, as its first manager.
///
/// # Panics
///
/// Where the update is refused, or the tournament cannot be read back, as `ask_as_its_manager`
/// says. Where `update_as_its_manager` does, as it says.
#[given(expr = "the tournament has been made international")]
async fn made_international(world: &mut Accounts) {
    let changed = TournamentSaid {
        national: Some(false),
        international: Some(true),
        ..TournamentSaid::default()
    };
    world.update_as_its_manager(&changed).await;
}

// Sent as its first manager asks, so it needs what making a manager needs: an address with an
// account in use, and the tournament not archived, or it is refused and the scenario stops.
/// Makes the account at `address` a manager of the tournament looked at.
///
/// # Panics
///
/// Where it is refused, or the tournament cannot be read back, as `ask_as_its_manager` says.
#[given(expr = "{string} has been made a manager of the tournament")]
async fn made_a_manager(world: &mut Accounts, address: String) {
    world
        .ask_as_its_manager(|manager, tournament, at| {
            AddManager::new(manager, tournament, &address, at)
        })
        .await;
}

// Sent as its first manager asks, so that the tournament records it as the site would. It needs
// what taking a manager off needs: the tournament not archived, and a manager left once it is done,
// or it is refused and the scenario stops.
/// Takes the account registered at `address` off the managers of the tournament looked at.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, or it is refused, or
/// the tournament cannot be read back, as `ask_as_its_manager` says.
#[given(expr = "{string} has been taken off the managers of the tournament")]
async fn taken_off_the_managers(world: &mut Accounts, address: String) {
    let account = world.account_id_for(&address);
    world
        .ask_as_its_manager(|manager, tournament, at| {
            RemoveManager::new(manager, tournament, account.value(), at)
        })
        .await;
}

// Sent as its first manager asks, so it needs what making a scorer needs: an address with an
// account in use that does not manage the tournament, and the tournament not archived, or it is
// refused and the scenario stops.
/// Makes the account at `address` a scorer of the tournament looked at.
///
/// # Panics
///
/// Where it is refused, or the tournament cannot be read back, as `ask_as_its_manager` says.
#[given(expr = "{string} has been made a scorer of the tournament")]
async fn made_a_scorer(world: &mut Accounts, address: String) {
    world
        .ask_as_its_manager(|manager, tournament, at| {
            AddScorer::new(manager, tournament, &address, at)
        })
        .await;
}

// Sent as its first manager asks, so it needs what taking a scorer off needs: the tournament not
// archived, or it is refused and the scenario stops.
/// Takes the account registered at `address` off the scorers of the tournament looked at.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, or it is refused, or
/// the tournament cannot be read back, as `ask_as_its_manager` says.
#[given(expr = "{string} has been taken off the scorers of the tournament")]
async fn taken_off_the_scorers(world: &mut Accounts, address: String) {
    let account = world.account_id_for(&address);
    world
        .ask_as_its_manager(|manager, tournament, at| {
            RemoveScorer::new(manager, tournament, account.value(), at)
        })
        .await;
}

/// Archives the tournament looked at, as its first manager.
///
/// # Panics
///
/// Where it is refused, or the tournament cannot be read back, as `ask_as_its_manager` says.
#[given(expr = "the tournament has been archived")]
pub(super) async fn archived(world: &mut Accounts) {
    world
        .ask_as_its_manager(|account, tournament, at| {
            ArchiveTournament::new(account, tournament, at)
        })
        .await;
}
