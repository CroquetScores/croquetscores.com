// The steps of reading a tournament's events, over the world of the application's features about
// accounts and tournaments: readings asked through the mediator the application's tournaments are
// stood up in, of a tournament found where the scenario says or where the tournament it names is
// found now, and what they answered. Included by the steps of reading a tournament's events.
use croquetscores_application::operations::tournaments::events_of_tournament::{
    EventsOfTournament, EventsOfTournamentAnswered, KeptTournamentEvent,
};
use cucumber::{then, when};

use crate::accounts::{Accounts, moment};

impl Accounts {
    async fn read_the_events(&mut self, address: &str, at: String) {
        let account = self.account_id_for(address);
        let outcome = self
            .mediator()
            .query(EventsOfTournament {
                account: account.value().to_owned(),
                address: at,
            })
            .await;
        self.tournaments.events_read = self.answered_or_refused(outcome);
    }

    // The events answered, once reading was not refused: a step reading them from a refused
    // request would say there are none when the truth is that nobody was told.
    fn the_events_read(&self) -> &EventsOfTournamentAnswered {
        self.tournaments
            .events_read
            .as_ref()
            .unwrap_or_else(|| panic!("Reading was refused: {:?}", self.failure))
    }

    fn the_events_answered(&self) -> &[KeptTournamentEvent] {
        &self.the_events_read().events
    }

    fn kinds_answered(&self) -> Vec<&str> {
        self.the_events_answered()
            .iter()
            .map(|event| event.kind.as_str())
            .collect()
    }

    fn the_first_event_answered(&self) -> &KeptTournamentEvent {
        self.the_events_answered()
            .first()
            .expect("No event is answered.")
    }

    fn the_event_answered_of_kind(&self, kind: &str) -> &KeptTournamentEvent {
        self.the_events_answered()
            .iter()
            .find(|event| event.kind == kind)
            .unwrap_or_else(|| panic!("The events answered are {:?}.", self.kinds_answered()))
    }

    // Where in the events answered the first of `kind` is.
    fn place_of(&self, kind: &str) -> usize {
        self.kinds_answered()
            .iter()
            .position(|each| *each == kind)
            .unwrap_or_else(|| panic!("The events answered are {:?}.", self.kinds_answered()))
    }
}

// Where the tournament called `name` is found now, as its page is asked for it.
#[when(expr = "the reader signed in to the account for {string} reads the events of {string}")]
async fn reads(world: &mut Accounts, address: String, name: String) {
    let id = world.tournament_named(&name);
    let found = world
        .tournaments_keeping()
        .tournament(&id)
        .await
        .unwrap_or_else(|| panic!("Nothing is kept of {name}."));
    world
        .read_the_events(&address, found.address().to_string())
        .await;
}

#[when(
    expr = "the reader signed in to the account for {string} reads the events of the tournament found at {string}"
)]
async fn reads_found_at(world: &mut Accounts, address: String, at: String) {
    world.read_the_events(&address, at).await;
}

#[then(regex = r"^(\d+) events? (?:is|are) answered$")]
fn so_many_answered(world: &mut Accounts, count: usize) {
    assert_eq!(world.the_events_answered().len(), count);
}

#[then(expr = "the first event answered is a {string}")]
fn the_first_is_a(world: &mut Accounts, kind: String) {
    assert_eq!(world.the_first_event_answered().kind, kind);
}

#[then(expr = "the last event answered is a {string}")]
fn the_last_is_a(world: &mut Accounts, kind: String) {
    let last = world
        .the_events_answered()
        .last()
        .expect("No event is answered.");
    assert_eq!(last.kind, kind);
}

#[then(expr = "an event answered is a {string}")]
fn one_is_a(world: &mut Accounts, kind: String) {
    world.the_event_answered_of_kind(&kind);
}

#[then(expr = "no event answered is a {string}")]
fn none_is_a(world: &mut Accounts, kind: String) {
    assert!(
        !world.kinds_answered().contains(&kind.as_str()),
        "The events answered are {:?}.",
        world.kinds_answered()
    );
}

#[then(expr = "the first event answered happened at {string}")]
fn the_first_happened_at(world: &mut Accounts, at: String) {
    assert_eq!(
        world.the_first_event_answered().happened_at,
        moment(&at).to_iso_string()
    );
}

#[then(expr = "the first event answered carried the name {string}")]
fn the_first_carried_the_name(world: &mut Accounts, name: String) {
    assert_eq!(
        world.the_first_event_answered().carried.get("name"),
        Some(&serde_json::Value::String(name))
    );
}

#[then(expr = "the first event answered was kept in the tournament's stream")]
fn the_first_kept_in_the_tournaments_stream(world: &mut Accounts) {
    let looking = world.tournament_looked_at();
    assert_eq!(world.the_first_event_answered().stream, looking.value());
}

// A stream is named for what it holds, before the id that tells one from another:
// "commentary/0d1e2f3a-…".
fn kept_in_a(world: &Accounts, kind: &str, stream: &str) {
    let kept = &world.the_event_answered_of_kind(kind).stream;
    assert!(
        kept.starts_with(&format!("{stream}/")),
        "The {kind} event was kept in {kept}."
    );
}

#[then(expr = "the event answered that is a {string} was kept in the competition's stream")]
fn kept_in_the_competitions_stream(world: &mut Accounts, kind: String) {
    kept_in_a(world, &kind, "competition");
}

#[then(expr = "the event answered that is a {string} was kept in the commentary's stream")]
fn kept_in_the_commentarys_stream(world: &mut Accounts, kind: String) {
    kept_in_a(world, &kind, "commentary");
}

#[then(expr = "the event answered that is a {string} was kept in the manager note's stream")]
fn kept_in_the_manager_notes_stream(world: &mut Accounts, kind: String) {
    kept_in_a(world, &kind, "manager-note");
}

// Said of two events there are: a step before it says so, so that this is only about their order.
#[then(
    expr = "the event answered that is a {string} comes before the event answered that is a {string}"
)]
fn comes_before(world: &mut Accounts, sooner: String, later: String) {
    assert!(
        world.place_of(&sooner) < world.place_of(&later),
        "The events answered are {:?}.",
        world.kinds_answered()
    );
}

#[then(expr = "the events answered are of the tournament called {string}")]
fn of_the_tournament_called(world: &mut Accounts, name: String) {
    assert_eq!(world.the_events_read().name, name);
}
