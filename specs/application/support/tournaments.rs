//! The steps the application's features about tournaments share, over the world of its features
//! about accounts, since a tournament is run by accounts: what the scenario says the next
//! tournament is to be, tournaments made before the request the scenario is about, and what a
//! tournament is afterwards, read back from where it is kept through `KeepsTournaments`. Each
//! operation's own steps are beside this, in `support/tournaments/itself/creating_tournaments.rs`
//! and the rest. Included by the steps of every feature of the application about tournaments.

// The steps, a module for each part of what the features share.
#[path = "tournaments/shared/afterwards.rs"]
mod afterwards;
#[path = "tournaments/shared/asked_about.rs"]
mod asked_about;
#[path = "tournaments/shared/done_before.rs"]
pub(crate) mod done_before;
#[path = "tournaments/shared/next_tournament.rs"]
mod next_tournament;
#[path = "tournaments/shared/told.rs"]
mod told;

use std::sync::Arc;

use croquetscores_application::mediator::command::Command;
use croquetscores_application::operations::tournaments::itself::tournament_operations::TournamentRequest;
use croquetscores_application::operations::tournaments::itself::update_tournament::UpdateTournament;
use croquetscores_domain::accounts::account::AccountId;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::tournaments::tournament::{Tournament, TournamentId};
use croquetscores_domain::tournaments::value_objects::website::{Site, Website};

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

// What was done before -------------------------------------------------------------------------

// Which tournament a request is about ----------------------------------------------------------

// What a tournament is afterwards -----------------------------------------------------------------

// What the administrator was told
// -------------------------------------------------------------------
//
// Read from what the email is filled with, since how it is worded and what it links to are the
// writer's.
