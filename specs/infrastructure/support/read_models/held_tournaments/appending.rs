//! How the tournaments read models' world, in `support/read_models/held_tournaments.rs`, gives the
//! read models a tournament's events: appended to its stream, or to a competition's, and projected
//! into every read model the scenario keeps.

use std::str::FromStr;
use std::sync::Arc;

use croquetscores_application::mediator::failure::Failure;
use croquetscores_application::ports::events::projection::Projection;
use croquetscores_domain::accounts::account::AccountId;
use croquetscores_domain::accounts::asker::Asker;
use croquetscores_domain::events::Event;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::tournaments::tournament::{Tournament, TournamentError};
use serde_json::Value;

use super::made_and_held::ToBe;
use super::{AT, HeldTournaments, MANAGER, millis_of};

impl HeldTournaments {
    /// Into the tournaments first and then what is in them, as the projecting store has them,
    /// since what is in a tournament is kept with its sport and country as the tournaments hold
    /// them.
    ///
    /// # Panics
    ///
    /// Where the database cannot be reached, as `standing` says, or a read model the scenario keeps
    /// fails to project the events.
    pub async fn project(&mut self, stream: String, first: u64, events: Vec<Event>) {
        self.try_project(stream, first, events)
            .await
            .expect("projected");
    }

    /// Projects `events`, the stream's from `first`, with every read model the scenario keeps, and
    /// says whether they took them.
    ///
    /// # Errors
    ///
    /// Whatever a read model the scenario keeps fails to project the events with.
    ///
    /// # Panics
    ///
    /// Where the database cannot be reached, as `standing` says.
    pub async fn try_project(
        &mut self,
        stream: String,
        first: u64,
        events: Vec<Event>,
    ) -> Result<(), Failure> {
        let keeping_contents = self.keeping_contents;
        let keeping_search = self.keeping_search;
        let keeping_games = self.games.keeping;
        let keeping_parts = self.of_accounts.keeping;
        let keeping_addresses = self.keeping_addresses;
        let standing = self.standing().await;
        let read_model = Arc::clone(&standing.read_model);
        let contents = Arc::clone(&standing.contents);
        let search = Arc::clone(&standing.search);
        let games = Arc::clone(&standing.games);
        let by_account = Arc::clone(&standing.by_account);
        let by_address = Arc::clone(&standing.by_address);
        standing
            .unit_of_work
            .in_transaction(|| async {
                read_model.project(&stream, first, &events).await?;
                if keeping_parts {
                    by_account.project(&stream, first, &events).await?;
                }
                if keeping_addresses {
                    by_address.project(&stream, first, &events).await?;
                }
                if keeping_contents {
                    contents.project(&stream, first, &events).await?;
                }
                if keeping_search {
                    search.project(&stream, first, &events).await?;
                }
                if keeping_games {
                    games.project(&stream, first, &events).await?;
                }
                Ok(())
            })
            .await
    }

    /// The tournament the scenario calls `called`, as its events so far say it is.
    ///
    /// # Panics
    ///
    /// Where no tournament called `called` was created, or its events cannot be read back as a
    /// tournament. Otherwise never in practice: only where `Tournament::from_stream` does, and it
    /// says why it does not.
    pub fn the_tournament(&self, called: &str) -> Tournament {
        let (_, id, events) = self
            .made
            .iter()
            .find(|(each, _, _)| each == called)
            .unwrap_or_else(|| panic!("No tournament called {called} was created."));
        Tournament::from_stream(id.clone(), events)
            .unwrap_or_else(|failure| panic!("{called} cannot be read: {}", failure.code()))
    }

    /// Whoever manages, where nothing turns on it.
    ///
    /// # Panics
    ///
    /// Never in practice: the manager is written as an account's id.
    #[allow(dead_code)]
    pub fn manager() -> AccountId {
        AccountId::from_str(MANAGER).expect("an account")
    }

    /// The account for `address`, made the first time it is named.
    pub fn account_for(&mut self, address: &str) -> AccountId {
        self.of_accounts
            .accounts
            .entry(address.to_owned())
            .or_insert_with(AccountId::mint)
            .clone()
    }

    /// Whoever created the tournament the scenario calls `called`, who manages it.
    ///
    /// # Panics
    ///
    /// Where no tournament called `called` was created, or the first of its events names no account
    /// as its creator. Otherwise never in practice: only where `Event::data` does, and it says why
    /// it does not.
    pub fn creator_of(&self, called: &str) -> AccountId {
        let (_, _, events) = self
            .made
            .iter()
            .find(|(each, _, _)| each == called)
            .unwrap_or_else(|| panic!("No tournament called {called} was created."));
        AccountId::from_str(
            events[0]
                .data()
                .get("createdBy")
                .and_then(Value::as_str)
                .expect("a creator"),
        )
        .expect("an account")
    }

    /// The moment every change is made at.
    ///
    /// # Panics
    ///
    /// Never in practice: the moment is written as a moment is.
    pub fn moment() -> ReadOnlyDate {
        ReadOnlyDate::from_str(AT).expect("a moment")
    }

    /// `events` appended to the stream of the competition whose id is written `id`, which is its
    /// own and not its tournament's.
    ///
    /// # Panics
    ///
    /// Where the competition's stream holds more events than can be counted, which it never does in
    /// practice, or where `project` does: the database cannot be reached, or a read model fails to
    /// project the events.
    #[allow(dead_code)]
    pub async fn append_to_competition(&mut self, id: &str, events: Vec<Event>) {
        if !self.games.streams.iter().any(|(each, _)| each == id) {
            self.games.streams.push((id.to_owned(), Vec::new()));
        }
        let (_, kept) = self
            .games
            .streams
            .iter_mut()
            .find(|(each, _)| each == id)
            .expect("just made");
        let first = u64::try_from(kept.len()).expect("a count") + 1;
        kept.extend(events.iter().cloned());
        self.project(id.to_owned(), first, events).await;
    }

    /// `change` made to the tournament the scenario calls `called` by the tournament itself, as
    /// whoever created it at the moment every change is made, so that what the read models are
    /// given is what the application would give them: the order a thing is moved to, the number an
    /// archived competition's name is given, the slug a test is found by. Each event it records is
    /// appended.
    ///
    /// # Panics
    ///
    /// As `done_to_at` does: where no tournament called `called` was created, it cannot be read
    /// back, or it refuses `change`; or where the events it records cannot be projected.
    #[allow(dead_code)]
    pub async fn done_to(
        &mut self,
        called: &str,
        change: impl FnOnce(&mut Tournament, &Asker, ReadOnlyDate) -> Result<(), TournamentError>,
    ) {
        self.done_to_at(called, Self::moment(), change).await;
    }

    /// The same, done at `at`, where when it was done is what a scenario is about.
    ///
    /// # Panics
    ///
    /// Where no tournament called `called` was created, it cannot be read back or names no creator,
    /// or it refuses `change`; or where the events it records cannot be projected, as `project`
    /// says. Where `HeldTournaments::creator_of` or `HeldTournaments::the_tournament` does, as each
    /// says.
    #[allow(dead_code)]
    pub async fn done_to_at(
        &mut self,
        called: &str,
        at: ReadOnlyDate,
        change: impl FnOnce(&mut Tournament, &Asker, ReadOnlyDate) -> Result<(), TournamentError>,
    ) {
        let mut tournament = self.the_tournament(called);
        let by = Asker::Account(self.creator_of(called));
        change(&mut tournament, &by, at)
            .unwrap_or_else(|failure| panic!("{called} refused it: {}", failure.code()));
        for event in tournament.hand_over() {
            self.append_event_to(called, event).await;
        }
    }

    /// Appends an event of `name`, saying `data`, to the tournament the scenario calls `called`.
    ///
    /// # Panics
    ///
    /// Where an event of `name` cannot be read from `data`, which is a fault in the steps, no
    /// tournament called `called` was created, or the event cannot be projected, as `project` says.
    /// Otherwise never in practice: only where `Event::from_stored` does, and it says why it does
    /// not.
    pub async fn append_to(&mut self, called: &str, name: &str, data: &Value) {
        let event = Event::from_stored(name, data).expect("an event");
        self.append_event_to(called, event).await;
    }

    /// Appends `event` to the tournament the scenario calls `called`, and projects it.
    ///
    /// # Panics
    ///
    /// Where no tournament called `called` was created, or the event cannot be projected, as
    /// `project` says.
    async fn append_event_to(&mut self, called: &str, event: Event) {
        self.try_append_event_to(called, event)
            .await
            .expect("projected");
    }

    /// Appends `event` to the tournament the scenario calls `called`, and projects it, saying
    /// whether the read models took it. An event they refuse is not kept in its stream.
    ///
    /// # Errors
    ///
    /// Whatever a read model the scenario keeps fails to project the event with.
    ///
    /// # Panics
    ///
    /// Where no tournament called `called` was created, or the database cannot be reached, as
    /// `try_project` says.
    pub async fn try_append_event_to(&mut self, called: &str, event: Event) -> Result<(), Failure> {
        let at = self
            .made
            .iter()
            .position(|(each, _, _)| each == called)
            .unwrap_or_else(|| panic!("No tournament called {called} was created."));
        let (_, id, events) = &mut self.made[at];
        events.push(event.clone());
        let (stream, first) = (
            id.value().to_owned(),
            u64::try_from(events.len()).expect("a count"),
        );
        let projected = self.try_project(stream, first, vec![event]).await;
        // An event the read models refuse is not kept in the stream either, as the append and the
        // projection are one transaction where the site makes them, so that nothing after it in
        // the scenario replays it.
        if projected.is_err() {
            self.made[at].2.pop();
        }
        projected
    }

    /// The tournament `called` updated to be as `change` leaves what it is to be, at `at`, which is
    /// written to the millisecond, as events keep a moment, whether or not the scenario wrote it
    /// so.
    ///
    /// # Panics
    ///
    /// Where `at` is not a moment, nothing says what `called` is to be, what it is to be has no
    /// year to start in, or the update cannot be appended, as `append_to` says.
    pub async fn updated(&mut self, called: &str, at: &str, change: impl FnOnce(&mut ToBe)) {
        let at = ReadOnlyDate::from_millis(millis_of(at))
            .expect("a moment")
            .to_iso_string();
        let at = at.as_str();
        let mut now = self.the_to_be_of(called).clone();
        change(&mut now);
        // What it is now is what it is to be from here on, under the name it has.
        *self.the_to_be_of(called) = now.clone();
        self.append_to(called, "tournament-updated", &now.says(at))
            .await;
    }
}
