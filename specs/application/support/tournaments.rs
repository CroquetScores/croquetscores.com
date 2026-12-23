//! The steps the application's features about tournaments share, over the world of its features
//! about accounts, since a tournament is run by accounts: what the scenario says the next
//! tournament is to be, tournaments made before the request the scenario is about, and what a
//! tournament is afterwards, read back from where it is kept through `KeepsTournaments`. Each
//! operation's own steps are beside this, in `support/tournaments/itself/creating_tournaments.rs`
//! and the rest. Included by the steps of every feature of the application about tournaments.
use std::sync::Arc;

use croquetscores_application::mediator::command::Command;
use croquetscores_application::operations::tournaments::its_people::add_manager::AddManager;
use croquetscores_application::operations::tournaments::its_people::add_scorer::AddScorer;
use croquetscores_application::operations::tournaments::its_people::remove_manager::RemoveManager;
use croquetscores_application::operations::tournaments::its_people::remove_scorer::RemoveScorer;
use croquetscores_application::operations::tournaments::itself::archive_tournament::ArchiveTournament;
use croquetscores_application::operations::tournaments::itself::create_tournament::CreateTournament;
use croquetscores_application::operations::tournaments::itself::tournament_operations::TournamentRequest;
use croquetscores_application::operations::tournaments::itself::update_tournament::UpdateTournament;
use croquetscores_domain::accounts::account::AccountId;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::tournaments::tournament::{Tournament, TournamentId};
use croquetscores_domain::tournaments::value_objects::website::{Site, Website};
use cucumber::{given, then};

use crate::accounts::{Accounts, KeepsTournaments, SeenEmail, TournamentSaid};

impl Accounts {
    /// What keeps the tournaments, as the scenarios ask it.
    ///
    /// # Panics
    ///
    /// Where the application's tournaments have not been stood up.
    pub fn tournaments_keeping(&self) -> Arc<dyn KeepsTournaments> {
        Arc::clone(
            &self
                .tournaments
                .keeping
                .as_ref()
                .expect(
                    "Nothing keeps tournaments: the application's tournaments are not stood up.",
                )
                .0,
        )
    }

    /// The id of the account registered at `address`, which is the one the scenario means even once
    /// it is forgotten and no longer found there.
    ///
    /// # Panics
    ///
    /// Where `address` is not an email address, or no account was registered at it.
    pub fn account_id_for(&self, address: &str) -> AccountId {
        self.registered_for(address)
            .last()
            .cloned()
            .unwrap_or_else(|| panic!("No account was registered for {address}."))
    }

    /// The id of the tournament the scenario created as `name`.
    ///
    /// # Panics
    ///
    /// Where no tournament called `name` was created.
    pub fn tournament_named(&self, name: &str) -> TournamentId {
        self.tournaments
            .by_name
            .iter()
            .find(|(called, _)| called == name)
            .unwrap_or_else(|| panic!("No tournament called {name} was created."))
            .1
            .clone()
    }

    /// The id of the tournament the scenario looks at.
    ///
    /// # Panics
    ///
    /// Where the scenario looks at no tournament.
    pub fn tournament_looked_at(&self) -> TournamentId {
        self.tournaments
            .looking
            .clone()
            .expect("The scenario looks at no tournament.")
    }

    /// The tournament the scenario looks at, read back afresh, as a command would load it.
    ///
    /// # Panics
    ///
    /// Where the scenario looks at no tournament, nothing keeps tournaments, or nothing is kept of
    /// the tournament; or where reading its events fails or they are not a tournament.
    pub async fn the_tournament(&self) -> Tournament {
        let id = self.tournament_looked_at();
        self.tournaments_keeping()
            .tournament(&id)
            .await
            .unwrap_or_else(|| panic!("Nothing is kept of {}.", id.value()))
    }

    /// Notes a tournament the scenario created as `name`, and looks at it.
    pub fn created_tournament(&mut self, id: TournamentId, name: &str) {
        let tournaments = &mut self.tournaments;
        tournaments.created.push(id.clone());
        if !tournaments.by_name.iter().any(|(called, _)| called == name) {
            tournaments.by_name.push((name.to_owned(), id.clone()));
        }
        tournaments.looking = Some(id);
    }

    /// The request to create the tournament the scenario describes, with anything it says a request
    /// says put in as typed, where `as_typed`. What it leaves unsaid is a tournament that is well
    /// made: the Spring Open, in the first sport its site offers, played Standard, from 3 to 5
    /// October 2026, in Victoria. A start said with no finish is a tournament of one day, and a
    /// country other than Australia, however it is said, is a tournament in none of its regions
    /// unless one is said, so that saying one never makes the other wrong.
    pub fn tournament_to_create(&self, as_typed: bool) -> TournamentRequest {
        let said = &self.tournaments.creating;
        let says = |field: &str| {
            as_typed
                .then(|| self.tournaments.says.get(field).cloned())
                .flatten()
        };
        let website = self.website_asked_from();
        let starts = said
            .starts
            .clone()
            .unwrap_or_else(|| "2026-10-03T00:00:00Z".to_owned());
        let first_sport = match Website::addressed_to(&website).map(Website::site) {
            Ok(Site::GateballScores) => "gb",
            _ => "ac",
        };
        let country = says("country")
            .or_else(|| said.country.clone())
            .unwrap_or_else(|| "au".to_owned());
        TournamentRequest {
            name: says("name")
                .or_else(|| said.name.clone())
                .unwrap_or_else(|| "Spring Open".to_owned()),
            starts: says("starts").unwrap_or_else(|| starts.clone()),
            finishes: says("finishes")
                .or_else(|| said.finishes.clone())
                .unwrap_or_else(|| {
                    if said.starts.is_some() {
                        starts.clone()
                    } else {
                        "2026-10-05T00:00:00Z".to_owned()
                    }
                }),
            format: says("format")
                .or_else(|| said.format.clone())
                .unwrap_or_else(|| "Standard".to_owned()),
            sport: says("sport")
                .or_else(|| said.sport.clone())
                .unwrap_or_else(|| first_sport.to_owned()),
            region: says("region")
                .or_else(|| said.region.clone())
                .or_else(|| (country == "au").then(|| "vic".to_owned())),
            country,
            subtitle: says("subtitle"),
            level_tests_drawn: said.level_tests_drawn,
            national: said.national,
            international: said.international,
        }
    }

    /// The address typed to name whoever is given a part in a tournament: somebody else's, unless
    /// the scenario said.
    pub fn address_typed(&self) -> String {
        self.tournaments
            .address_typed
            .clone()
            .unwrap_or_else(|| "someone@example.com".to_owned())
    }

    /// The account named, as its id is written, to take off a tournament's managers or scorers:
    /// somebody else's, unless the scenario said.
    ///
    /// # Panics
    ///
    /// Where the scenario named no account and none was registered at `someone@example.com`.
    pub fn account_named(&self) -> String {
        self.tournaments.account_named.clone().unwrap_or_else(|| {
            self.account_id_for("someone@example.com")
                .value()
                .to_owned()
        })
    }

    /// The website the scenario's requests come to: croquetscores.com, unless it said another.
    pub fn website_asked_from(&self) -> String {
        self.tournaments
            .website
            .clone()
            .unwrap_or_else(|| "croquetscores.com".to_owned())
    }

    /// The request to update `tournament`, which says everything again: as it is, with what
    /// `changed` changes, and anything the scenario says a request says put in as typed, where
    /// `as_typed`.
    ///
    /// # Panics
    ///
    /// Never in practice: only where `Tournament::country`, `Tournament::finishes`,
    /// `Tournament::format`, `Tournament::international`, `Tournament::level_tests_drawn`,
    /// `Tournament::name`, `Tournament::national`, `Tournament::region`, `Tournament::sport`,
    /// `Tournament::starts` or `Tournament::subtitle` does, and each says why it does not.
    pub fn update_of(
        &self,
        tournament: &Tournament,
        changed: &TournamentSaid,
        as_typed: bool,
    ) -> TournamentRequest {
        let says = |field: &str| {
            as_typed
                .then(|| self.tournaments.says.get(field).cloned())
                .flatten()
        };
        TournamentRequest {
            name: says("name")
                .or_else(|| changed.name.clone())
                .unwrap_or_else(|| tournament.name().to_string()),
            starts: says("starts")
                .or_else(|| changed.starts.clone())
                .unwrap_or_else(|| tournament.starts().to_iso_string()),
            finishes: says("finishes")
                .or_else(|| changed.finishes.clone())
                .unwrap_or_else(|| tournament.finishes().to_iso_string()),
            format: says("format")
                .or_else(|| changed.format.clone())
                .unwrap_or_else(|| tournament.format().name().to_owned()),
            sport: says("sport")
                .or_else(|| changed.sport.clone())
                .unwrap_or_else(|| tournament.sport().code().to_owned()),
            country: says("country")
                .or_else(|| changed.country.clone())
                .unwrap_or_else(|| tournament.country().code().to_owned()),
            region: says("region")
                .or_else(|| changed.region.clone())
                .or_else(|| tournament.region().map(|region| region.code().to_owned())),
            subtitle: says("subtitle").or_else(|| {
                tournament
                    .subtitle()
                    .map(|subtitle| subtitle.markdown().to_owned())
            }),
            level_tests_drawn: changed
                .level_tests_drawn
                .or(Some(tournament.level_tests_drawn())),
            national: changed.national.or(Some(tournament.national())),
            international: changed.international.or(Some(tournament.international())),
        }
    }

    /// Sends what `asking` makes of the account written as `account`, the tournament the scenario
    /// asks about as a request writes it, and the scenario's moment, noting how many events the
    /// tournament had before, and what it was answered with.
    ///
    /// # Panics
    ///
    /// Where the scenario looks at no tournament, nothing keeps tournaments or reading its events
    /// fails, or no part of the application has been stood up; or where a behaviour or the handler
    /// panics on the request, as `Mediator::send` says.
    pub async fn ask_about_the_tournament<C: Command<Answer = ()>>(
        &mut self,
        account: &str,
        asking: impl FnOnce(&str, &str, ReadOnlyDate) -> C,
    ) {
        let id = self.tournament_looked_at();
        self.tournaments.events_before = self
            .tournaments_keeping()
            .tournament_events(&id)
            .await
            .len();
        let written = self
            .tournaments
            .written_as
            .clone()
            .unwrap_or_else(|| id.value().to_owned());
        let command = asking(account, &written, self.moment());
        let outcome = self.mediator().send(command).await;
        self.answered_or_refused(outcome);
    }

    /// Sends what `asking` makes of the first manager of the tournament the scenario looks at, who
    /// created it, the tournament and the scenario's moment, and expects it done. For what was done
    /// before the request the scenario is about: a scenario that says it was done is not about
    /// whether it could be. Sent as the scenario's own requests are, so that whoever is told of it
    /// is told as they would be.
    ///
    /// # Panics
    ///
    /// Where the request is refused, or the tournament has no manager; where the tournament cannot
    /// be read back, as `the_tournament` says; or where no part of the application has been stood
    /// up, or a behaviour or the handler panics on the request, as `Mediator::send` says.
    pub async fn ask_as_its_manager<C: Command<Answer = ()>>(
        &mut self,
        asking: impl FnOnce(&str, &str, ReadOnlyDate) -> C,
    ) {
        let tournament = self.the_tournament().await;
        let manager = tournament
            .managers()
            .first()
            .cloned()
            .expect("a tournament has a manager");
        let command = asking(manager.value(), tournament.id().value(), self.moment());
        self.mediator().send(command).await.expect("done");
    }

    /// The tournament the scenario looks at, updated by its first manager with what `changed`
    /// changes.
    ///
    /// # Panics
    ///
    /// Where the update is refused, or the tournament cannot be read back, as `ask_as_its_manager`
    /// says. Otherwise never in practice: only where `update_of` does, and it says why it does not.
    pub async fn update_as_its_manager(&mut self, changed: &TournamentSaid) {
        let request = self.update_of(&self.the_tournament().await, changed, false);
        self.ask_as_its_manager(|manager, tournament, at| {
            UpdateTournament::new(manager, tournament, request, at)
        })
        .await;
    }

    /// The last event the tournament the scenario looks at recorded, as it was kept, which the
    /// request the scenario is about must have recorded: one recorded before it, such as its
    /// creation, is not what the scenario asks about.
    ///
    /// # Panics
    ///
    /// Where the request recorded nothing of the tournament; or where the scenario looks at no
    /// tournament, nothing keeps tournaments, or reading its events fails. Otherwise never in
    /// practice: only where `Event::data` does, and it says why it does not.
    pub async fn the_last_recorded(&self) -> serde_json::Value {
        let id = self.tournament_looked_at();
        let events = self.tournaments_keeping().tournament_events(&id).await;
        assert!(
            events.len() > self.tournaments.events_before,
            "The request recorded nothing of the tournament."
        );
        events.last().expect("an event").data()
    }

    /// The one email queued for `address`.
    ///
    /// # Panics
    ///
    /// Where no email, or more than one, is queued for `address`; or where nothing keeps accounts,
    /// or reading the queue fails.
    pub async fn the_email_to(&self, address: &str) -> SeenEmail {
        let queued: Vec<SeenEmail> = self
            .emails()
            .await
            .into_iter()
            .filter(|email| email.to.as_deref() == Some(address))
            .collect();
        assert_eq!(
            queued.len(),
            1,
            "{} emails are queued for {address}.",
            queued.len()
        );
        queued.into_iter().next().expect("an email")
    }
}

// What the next tournament is to be ---------------------------------------------------------------

#[given(expr = "the tournament name {string}")]
fn the_tournament_name(world: &mut Accounts, name: String) {
    world.tournaments.creating.name = Some(name);
}

#[given(expr = "the tournament is to start at {string}")]
fn to_start_at(world: &mut Accounts, starts: String) {
    world.tournaments.creating.starts = Some(starts);
}

#[given(expr = "the tournament is to finish at {string}")]
fn to_finish_at(world: &mut Accounts, finishes: String) {
    world.tournaments.creating.finishes = Some(finishes);
}

#[given(expr = "the tournament is to be played as {string}")]
fn to_be_played_as(world: &mut Accounts, format: String) {
    world.tournaments.creating.format = Some(format);
}

#[given(expr = "the tournament is to draw level tests")]
fn to_draw_level_tests(world: &mut Accounts) {
    world.tournaments.creating.level_tests_drawn = Some(true);
}

#[given(expr = "the tournament is to be played in the country {string}")]
fn to_be_played_in_the_country(world: &mut Accounts, country: String) {
    world.tournaments.creating.country = Some(country);
}

#[given(expr = "the tournament is to be played in the region {string}")]
fn to_be_played_in_the_region(world: &mut Accounts, region: String) {
    world.tournaments.creating.region = Some(region);
}

#[given(expr = "the sport {string}")]
fn the_sport(world: &mut Accounts, sport: String) {
    world.tournaments.creating.sport = Some(sport);
}

// Never both, as the form never lets a reader tick both.
#[given(expr = "the tournament is to be national")]
fn to_be_national(world: &mut Accounts) {
    world.tournaments.creating.national = Some(true);
    world.tournaments.creating.international = Some(false);
}

#[given(expr = "the tournament is to be international")]
fn to_be_international(world: &mut Accounts) {
    world.tournaments.creating.national = Some(false);
    world.tournaments.creating.international = Some(true);
}

#[given(expr = "the request came to {string}")]
fn the_request_came_to(world: &mut Accounts, website: String) {
    world.tournaments.website = Some(website);
}

#[given(expr = "the address typed is {string}")]
fn the_address_typed(world: &mut Accounts, address: String) {
    world.tournaments.address_typed = Some(address);
}

/// Names the account registered at `address`, to take off a tournament's managers or scorers.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the account named is the one for {string}")]
fn the_account_named(world: &mut Accounts, address: String) {
    let account = world.account_id_for(&address);
    world.tournaments.account_named = Some(account.value().to_owned());
}

#[given(expr = "the account named is written as {string}")]
fn the_account_named_written_as(world: &mut Accounts, written: String) {
    world.tournaments.account_named = Some(written);
}

// A value as typed, where the scenario says something none of the other steps could make.
#[given(expr = "the request says the {word} is {string}")]
fn the_request_says(world: &mut Accounts, field: String, value: String) {
    world.tournaments.says.insert(field, value);
}

#[given(expr = "the request says the subtitle is {int} characters long")]
fn the_subtitle_is_long(world: &mut Accounts, length: usize) {
    world
        .tournaments
        .says
        .insert("subtitle".to_owned(), "n".repeat(length));
}

// What was done before -------------------------------------------------------------------------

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
async fn archived(world: &mut Accounts) {
    world
        .ask_as_its_manager(|account, tournament, at| {
            ArchiveTournament::new(account, tournament, at)
        })
        .await;
}

// Which tournament a request is about ----------------------------------------------------------

/// Where two tournaments have the one name, the one found at `address` now.
///
/// # Panics
///
/// Where no tournament the scenario created is found at `address`; or where nothing keeps
/// tournaments, or reading one's events fails or they are not a tournament.
#[given(expr = "the tournament asked about is the one found at {string}")]
async fn asked_about_found_at(world: &mut Accounts, address: String) {
    let keeping = world.tournaments_keeping();
    for id in world.tournaments.created.clone() {
        let found = keeping.tournament(&id).await;
        if found.is_some_and(|tournament| tournament.address().to_string() == address) {
            world.tournaments.looking = Some(id);
            return;
        }
    }
    panic!("No tournament created is found at {address}.");
}

#[given(expr = "the tournament asked about is one there is not")]
fn asked_about_none(world: &mut Accounts) {
    world.tournaments.looking = Some(TournamentId::mint());
}

#[given(expr = "the tournament asked about is written as {string}")]
fn asked_about_written_as(world: &mut Accounts, written: String) {
    world.tournaments.written_as = Some(written);
}

// What a tournament is afterwards -----------------------------------------------------------------

/// Checks what the tournament looked at is called.
///
/// # Panics
///
/// Where it is called something else; or where the scenario looks at no tournament, nothing keeps
/// tournaments, or nothing is kept of the tournament. Otherwise never in practice: only where
/// `Tournament::name` does, and it says why it does not.
#[then(expr = "the tournament is called {string}")]
async fn is_called(world: &mut Accounts, name: String) {
    assert_eq!(world.the_tournament().await.name().as_str(), name);
}

/// Checks when the tournament looked at starts.
///
/// # Panics
///
/// Where it starts at another moment; or where the scenario looks at no tournament, nothing keeps
/// tournaments, or nothing is kept of the tournament. Otherwise never in practice: only where
/// `Tournament::starts` does, and it says why it does not.
#[then(expr = "the tournament starts at {string}")]
async fn starts_at(world: &mut Accounts, moment: String) {
    assert_eq!(
        world.the_tournament().await.starts().to_iso_string(),
        moment
    );
}

/// Checks when the tournament looked at finishes.
///
/// # Panics
///
/// Where it finishes at another moment; or where the scenario looks at no tournament, nothing keeps
/// tournaments, or nothing is kept of the tournament. Otherwise never in practice: only where
/// `Tournament::finishes` does, and it says why it does not.
#[then(expr = "the tournament finishes at {string}")]
async fn finishes_at(world: &mut Accounts, moment: String) {
    assert_eq!(
        world.the_tournament().await.finishes().to_iso_string(),
        moment
    );
}

/// Checks how the tournament looked at is played.
///
/// # Panics
///
/// Where it is played as something else; or where the scenario looks at no tournament, nothing
/// keeps tournaments, or nothing is kept of the tournament. Otherwise never in practice: only where
/// `Tournament::format` does, and it says why it does not.
#[then(expr = "the tournament is played as {string}")]
async fn played_as(world: &mut Accounts, format: String) {
    assert_eq!(world.the_tournament().await.format().name(), format);
}

/// Checks the tournament looked at draws level tests.
///
/// # Panics
///
/// Where it does not; or where the scenario looks at no tournament, nothing keeps tournaments, or
/// nothing is kept of the tournament. Otherwise never in practice: only where
/// `Tournament::level_tests_drawn` does, and it says why it does not.
#[then(expr = "the tournament draws level tests")]
async fn draws_level_tests(world: &mut Accounts) {
    assert!(world.the_tournament().await.level_tests_drawn());
}

/// Checks the country the tournament looked at is played in.
///
/// # Panics
///
/// Where it is played in another; or where the scenario looks at no tournament, nothing keeps
/// tournaments, or nothing is kept of the tournament. Otherwise never in practice: only where
/// `Tournament::country` does, and it says why it does not.
#[then(expr = "the tournament is played in the country {string}")]
async fn played_in_the_country(world: &mut Accounts, country: String) {
    assert_eq!(world.the_tournament().await.country().code(), country);
}

/// Checks the region the tournament looked at is played in.
///
/// # Panics
///
/// Where it is played in another, or in none; or where the scenario looks at no tournament, nothing
/// keeps tournaments, or nothing is kept of the tournament. Otherwise never in practice: only where
/// `Tournament::region` does, and it says why it does not.
#[then(expr = "the tournament is played in the region {string}")]
async fn played_in_the_region(world: &mut Accounts, region: String) {
    assert_eq!(
        world
            .the_tournament()
            .await
            .region()
            .map(|region| region.code().to_owned()),
        Some(region)
    );
}

/// Checks the subtitle of the tournament looked at.
///
/// # Panics
///
/// Where it has another, or none; or where the scenario looks at no tournament, nothing keeps
/// tournaments, or nothing is kept of the tournament. Otherwise never in practice: only where
/// `Tournament::subtitle` does, and it says why it does not.
#[then(expr = "the tournament's subtitle is {string}")]
async fn subtitle_is(world: &mut Accounts, subtitle: String) {
    assert_eq!(
        world
            .the_tournament()
            .await
            .subtitle()
            .map(|subtitle| subtitle.markdown().to_owned()),
        Some(subtitle)
    );
}

/// Checks the website the tournament looked at is on.
///
/// # Panics
///
/// Where it is on another; or where the scenario looks at no tournament, nothing keeps tournaments,
/// or nothing is kept of the tournament. Otherwise never in practice: only where
/// `Tournament::website` does, and it says why it does not.
#[then(expr = "the tournament is on the website {string}")]
async fn is_on_the_website(world: &mut Accounts, website: String) {
    assert_eq!(world.the_tournament().await.website().host(), website);
}

/// Checks the account registered at `address` manages the tournament looked at.
///
/// # Panics
///
/// Where it does not, or `address` is not an email address or no account was registered at it; or
/// where the scenario looks at no tournament, nothing keeps tournaments, or nothing is kept of the
/// tournament.
#[then(expr = "the account for {string} manages the tournament")]
async fn manages(world: &mut Accounts, address: String) {
    let account = world.account_id_for(&address);
    assert!(world.the_tournament().await.manages(&account));
}

/// Checks whether the tournament looked at is national, or international.
///
/// # Panics
///
/// Where it is not as the step says; or where the scenario looks at no tournament, nothing keeps
/// tournaments, or nothing is kept of the tournament. Otherwise never in practice: only where
/// `Tournament::international` or `Tournament::national` does, and each says why it does not.
#[then(regex = r"^the tournament is (not )?(national|international)$")]
async fn is_notable(world: &mut Accounts, not: String, level: String) {
    let tournament = world.the_tournament().await;
    let is = if level == "national" {
        tournament.national()
    } else {
        tournament.international()
    };
    assert_eq!(is, not.is_empty());
}

/// Checks the tournament looked at is archived.
///
/// # Panics
///
/// Where it is not; or where the scenario looks at no tournament, nothing keeps tournaments, or
/// nothing is kept of the tournament.
#[then(expr = "the tournament is archived")]
async fn is_archived(world: &mut Accounts) {
    assert!(world.the_tournament().await.archived());
}

/// Checks the tournament looked at is not archived.
///
/// # Panics
///
/// Where it is; or where the scenario looks at no tournament, nothing keeps tournaments, or nothing
/// is kept of the tournament.
#[then(expr = "the tournament is not archived")]
async fn is_not_archived(world: &mut Accounts) {
    assert!(!world.the_tournament().await.archived());
}

/// Checks where the tournament looked at is found.
///
/// # Panics
///
/// Where it is found at another address; or where the scenario looks at no tournament, nothing
/// keeps tournaments, or nothing is kept of the tournament. Otherwise never in practice: only where
/// `Tournament::address` does, and it says why it does not.
#[then(expr = "the tournament is found at {string}")]
async fn is_found_at(world: &mut Accounts, address: String) {
    assert_eq!(world.the_tournament().await.address().to_string(), address);
}

/// Checks nothing is kept of the tournament asked about.
///
/// # Panics
///
/// Where something is; or where the scenario looks at no tournament, nothing keeps tournaments, or
/// reading its events fails.
#[expect(
    clippy::assert_is_empty,
    reason = "assert_eq! would print another message when the step fails, which is behaviour"
)]
#[then(expr = "nothing is kept of the tournament asked about")]
async fn nothing_kept_of_asked_about(world: &mut Accounts) {
    let id = world.tournament_looked_at();
    assert!(
        world
            .tournaments_keeping()
            .tournament_events(&id)
            .await
            .is_empty()
    );
}

/// Checks the request recorded nothing of the tournament looked at.
///
/// # Panics
///
/// Where it recorded something; or where the scenario looks at no tournament, nothing keeps
/// tournaments, or reading its events fails.
#[then(expr = "nothing more is recorded of the tournament")]
async fn nothing_more_recorded(world: &mut Accounts) {
    let id = world.tournament_looked_at();
    let events = world.tournaments_keeping().tournament_events(&id).await;
    assert_eq!(events.len(), world.tournaments.events_before);
}

/// Checks the request recorded one thing of the tournament looked at.
///
/// # Panics
///
/// Where it recorded another number; or where the scenario looks at no tournament, nothing keeps
/// tournaments, or reading its events fails.
#[then(expr = "one thing more is recorded of the tournament")]
async fn one_more_recorded(world: &mut Accounts) {
    let id = world.tournament_looked_at();
    let events = world.tournaments_keeping().tournament_events(&id).await;
    assert_eq!(events.len(), world.tournaments.events_before + 1);
}

/// Checks the request recorded `count` things of the tournament looked at.
///
/// # Panics
///
/// Where it recorded another number; or where the scenario looks at no tournament, nothing keeps
/// tournaments, or reading its events fails.
#[then(expr = "{int} things more are recorded of the tournament")]
async fn more_recorded(world: &mut Accounts, count: usize) {
    let id = world.tournament_looked_at();
    let events = world.tournaments_keeping().tournament_events(&id).await;
    assert_eq!(events.len(), world.tournaments.events_before + count);
}

/// Checks who caused the last thing the tournament looked at recorded.
///
/// # Panics
///
/// Where another account caused it, or `address` is not an email address or no account was
/// registered at it; or where the request recorded nothing, as `the_last_recorded` says.
#[then(expr = "the last thing the tournament recorded was caused by the account for {string}")]
async fn last_caused_by(world: &mut Accounts, address: String) {
    let account = world.account_id_for(&address);
    assert_eq!(
        world.the_last_recorded().await["createdBy"].as_str(),
        Some(account.value())
    );
}

/// Checks the last thing the tournament looked at recorded was caused by no account, which is
/// said by leaving who caused it out.
///
/// # Panics
///
/// Where it says who caused it; or where the request recorded nothing, as `the_last_recorded`
/// says.
#[then(expr = "the last thing the tournament recorded was caused by no account")]
async fn last_caused_by_no_account(world: &mut Accounts) {
    let recorded = world.the_last_recorded().await;
    assert_eq!(recorded.get("createdBy"), None, "Recorded {recorded}.");
}

/// Checks when the last thing the tournament looked at recorded happened.
///
/// # Panics
///
/// Where it happened at another moment; or where the request recorded nothing, as
/// `the_last_recorded` says.
#[then(expr = "the last thing the tournament recorded happened at {string}")]
async fn last_happened_at(world: &mut Accounts, moment: String) {
    assert_eq!(
        world.the_last_recorded().await["occurredAt"].as_str(),
        Some(moment.as_str())
    );
}

/// Checks the account registered at `address` does not manage the tournament looked at.
///
/// # Panics
///
/// Where it does, or `address` is not an email address or no account was registered at it; or where
/// the scenario looks at no tournament, nothing keeps tournaments, or nothing is kept of the
/// tournament.
#[then(expr = "the account for {string} does not manage the tournament")]
async fn does_not_manage(world: &mut Accounts, address: String) {
    let account = world.account_id_for(&address);
    assert!(!world.the_tournament().await.manages(&account));
}

/// Checks the account registered at `address` scores the tournament looked at.
///
/// # Panics
///
/// Where it does not, or `address` is not an email address or no account was registered at it; or
/// where the scenario looks at no tournament, nothing keeps tournaments, or nothing is kept of the
/// tournament.
#[then(expr = "the account for {string} scores the tournament")]
async fn scores(world: &mut Accounts, address: String) {
    let account = world.account_id_for(&address);
    assert!(world.the_tournament().await.scores(&account));
}

/// Checks the account registered at `address` does not score the tournament looked at.
///
/// # Panics
///
/// Where it does, or `address` is not an email address or no account was registered at it; or where
/// the scenario looks at no tournament, nothing keeps tournaments, or nothing is kept of the
/// tournament.
#[then(expr = "the account for {string} does not score the tournament")]
async fn does_not_score(world: &mut Accounts, address: String) {
    let account = world.account_id_for(&address);
    assert!(!world.the_tournament().await.scores(&account));
}

/// Checks no tournament is kept.
///
/// # Panics
///
/// Where one is; or where nothing keeps tournaments, or the scenario's database cannot be counted.
#[then(expr = "no tournament is kept")]
async fn no_tournament_is_kept(world: &mut Accounts) {
    assert_eq!(world.tournaments_keeping().tournaments_kept().await, 0);
}

// What the administrator was told -------------------------------------------------------------------
//
// Read from what the email is filled with, since how it is worded and what it links to are the
// writer's.

/// Checks the one email queued for `address` is written in English.
///
/// # Panics
///
/// Where it is written in another language, or there is not one email, as `the_email_to` says.
#[then(expr = "the email queued for {string} is written in English")]
async fn written_in_english(world: &mut Accounts, address: String) {
    assert_eq!(world.the_email_to(&address).await.language, "en");
}

/// Checks the one email queued for `address` names the tournament `name`.
///
/// # Panics
///
/// Where it names another, or none, or there is not one email, as `the_email_to` says.
#[then(expr = "the email queued for {string} names the tournament {string}")]
async fn names_the_tournament(world: &mut Accounts, address: String, name: String) {
    let email = world.the_email_to(&address).await;
    assert_eq!(email.fill.get("tournament"), Some(&name));
}

/// Checks the one email queued for `address` is about the tournament found at `found`.
///
/// # Panics
///
/// Where it is about another, or none, or there is not one email, as `the_email_to` says.
#[then(expr = "the email queued for {string} is about the tournament at {string}")]
async fn about_the_tournament_at(world: &mut Accounts, address: String, found: String) {
    let email = world.the_email_to(&address).await;
    assert_eq!(email.fill.get("address"), Some(&found));
}

/// Checks the one email queued for `address` says how the tournament was changed.
///
/// # Panics
///
/// Where it says another change, or none, or there is not one email, as `the_email_to` says.
#[then(expr = "the email queued for {string} says the tournament was {word}")]
async fn says_the_tournament_was(world: &mut Accounts, address: String, change: String) {
    let email = world.the_email_to(&address).await;
    assert_eq!(email.fill.get("change"), Some(&change));
}

/// Checks the one email queued for `address` says what level the tournament is.
///
/// # Panics
///
/// Where it says another level, or none, or there is not one email, as `the_email_to` says.
#[then(expr = "the email queued for {string} says the tournament is {word}")]
async fn says_the_tournament_is(world: &mut Accounts, address: String, level: String) {
    let email = world.the_email_to(&address).await;
    assert_eq!(email.fill.get("level"), Some(&level));
}
