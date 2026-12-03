// The world of the part each account has in each tournament, and its steps: a tournament's events
// made as a feature names them, projected on a database of the scenario's own into the read model
// and into the tournaments read model it is asked beside, each append in a request of its own, as
// the projecting store makes one; and what it answers and keeps read back. Included by the steps of
// the read model's feature.
use std::collections::HashMap;
use std::sync::Arc;

use croquetscores_application::operations::tournaments::tournaments_of_account::{
    PartInTournamentOfAccount, TournamentsByAccount as _,
};
use croquetscores_application::projection::Projection;
use croquetscores_domain::accounts::account::AccountId;
use croquetscores_domain::events::Event;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::tournaments::tournament::TournamentId;
use croquetscores_infrastructure::tournaments::Tournaments;
use croquetscores_infrastructure::tournaments_by_account::TournamentsByAccount;
use croquetscores_infrastructure::unit_of_work::UnitOfWork;
use cucumber::{World, given, then, when};
use serde_json::{Value, json};

use crate::database::ScenarioDatabase;

// The read models, on the scenario's own database.
pub struct Standing {
    pub database: ScenarioDatabase,
    unit_of_work: Arc<UnitOfWork>,
    read_model: Arc<TournamentsByAccount>,
    tournaments: Arc<Tournaments>,
}

// A tournament the scenario made, by the name it calls it, and every event it has recorded.
#[derive(Debug)]
struct Made {
    called: String,
    id: TournamentId,
    events: Vec<Event>,
}

#[derive(Default, World)]
pub struct PartsInTournaments {
    pub standing: Option<Standing>,
    // The moment the next event says it happened at.
    now: Option<String>,
    // The account for each address the scenario names, made the first time it is named.
    accounts: HashMap<String, AccountId>,
    // Every tournament made, in the order it was made: "its events" are the last one's.
    made: Vec<Made>,
    // What the last looking for answered, and what the last rebuild came to.
    found: Option<Option<PartInTournamentOfAccount>>,
    rebuilt: Option<Result<(), String>>,
}

impl std::fmt::Debug for PartsInTournaments {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("PartsInTournaments")
            .field("made", &self.made)
            .field("found", &self.found)
            .finish_non_exhaustive()
    }
}

impl PartsInTournaments {
    async fn standing(&mut self) -> &Standing {
        if self.standing.is_none() {
            let database = ScenarioDatabase::create().await;
            let unit_of_work = Arc::new(UnitOfWork::new(database.pool()));
            self.standing = Some(Standing {
                read_model: Arc::new(TournamentsByAccount::new(Arc::clone(&unit_of_work))),
                tournaments: Arc::new(Tournaments::new(Arc::clone(&unit_of_work))),
                unit_of_work,
                database,
            });
        }
        self.standing.as_ref().expect("stood up")
    }

    fn account_for(&mut self, address: &str) -> AccountId {
        self.accounts
            .entry(address.to_owned())
            .or_insert_with(AccountId::mint)
            .clone()
    }

    fn the_made(&self, called: &str) -> &Made {
        self.made
            .iter()
            .find(|made| made.called == called)
            .unwrap_or_else(|| panic!("No tournament called {called} was created."))
    }

    // An event of `name` as a tournament keeps one, caused by `by` at the scenario's moment.
    fn event(&self, name: &str, by: &AccountId, more: &Value) -> Event {
        let mut data = json!({
            "createdBy": by.value(),
            "occurredAt": self.now.clone().expect("The scenario has said no moment."),
        });
        data.as_object_mut()
            .expect("an object")
            .extend(more.as_object().expect("an object").clone());
        Event::from_stored(name, &data).expect("an event")
    }

    // Projects `events`, the stream's from `first` on, into both read models in a request of its
    // own, as an append would.
    async fn project(&mut self, stream: String, first: u64, events: Vec<Event>) {
        let standing = self.standing().await;
        let (read_model, tournaments) = (
            Arc::clone(&standing.read_model),
            Arc::clone(&standing.tournaments),
        );
        standing
            .unit_of_work
            .in_transaction(|| async {
                tournaments.project(&stream, first, &events).await?;
                read_model.project(&stream, first, &events).await
            })
            .await
            .expect("projected");
    }

    async fn record(&mut self, called: &str, event: Event) {
        let made = self
            .made
            .iter_mut()
            .find(|made| made.called == called)
            .unwrap_or_else(|| panic!("No tournament called {called} was created."));
        let first = u64::try_from(made.events.len()).expect("a count");
        made.events.push(event.clone());
        let stream = made.id.value().to_owned();
        self.project(stream, first, vec![event]).await;
    }

    // An event of `name` about the account at `address`, caused by whoever created `called`.
    async fn about_an_account(&mut self, called: &str, name: &str, address: &str) {
        let account = self.account_for(address);
        let by = AccountId::read(
            self.the_made(called).events[0]
                .data()
                .get("createdBy")
                .and_then(Value::as_str)
                .expect("a creator"),
        )
        .expect("an account");
        let event = self.event(name, &by, &json!({ "account": account.value() }));
        self.record(called, event).await;
    }

    async fn look_for(&mut self, tournament: &str, address: &str) {
        let account = self.account_for(address);
        let standing = self.standing().await;
        let read_model = Arc::clone(&standing.read_model);
        let found = standing
            .unit_of_work
            .in_transaction(|| async { read_model.part_in(tournament, &account).await })
            .await
            .expect("looked for");
        self.found = Some(found);
    }

    fn the_found(&self) -> PartInTournamentOfAccount {
        self.found
            .expect("Nothing has been looked for.")
            .expect("No part was found.")
    }

    async fn changed_at(&mut self, address: &str, called: &str) -> ReadOnlyDate {
        let account = self.account_for(address);
        let tournament = self.the_made(called).id.value().to_owned();
        let standing = self.standing().await;
        let millis: i64 = sqlx::query_scalar(
            "select round(extract(epoch from changed_at) * 1000)::bigint
               from tournaments_by_account where tournament_id = $1 and account_id = $2",
        )
        .bind(tournament)
        .bind(account.value())
        .fetch_one(&mut standing.database.connect().await)
        .await
        .expect("its moment");
        ReadOnlyDate::from_millis(millis).expect("a moment")
    }
}

// What was done ----------------------------------------------------------------------------------

#[given(expr = "the tournaments by account read model")]
async fn the_read_model(world: &mut PartsInTournaments) {
    world.standing().await;
}

#[given(expr = "the moment {string}")]
fn the_moment(world: &mut PartsInTournaments, moment: String) {
    world.now = Some(moment);
}

// A tournament of one day in 2026, on Croquet Scores, played in the region "vic" of the country
// "au", since what it is is not what these scenarios are about.
#[given(expr = "{string} is created by the account for {string}")]
async fn created(world: &mut PartsInTournaments, called: String, address: String) {
    let by = world.account_for(&address);
    let created = world.event(
        "tournament-created",
        &by,
        &json!({
            "website": "croquetscores.com",
            "name": called,
            "starts": "2026-10-03T00:00:00.000Z",
            "finishes": "2026-10-03T00:00:00.000Z",
            "format": "Standard",
            "sport": "ac",
            "country": "au",
            "region": "vic",
            "national": false,
            "international": false,
            "address": format!("2026/ac/{}", called.to_lowercase().replace(' ', "-")),
        }),
    );
    world.made.push(Made {
        called: called.clone(),
        id: TournamentId::mint(),
        events: Vec::new(),
    });
    world.record(&called, created).await;
}

#[given(expr = "the account for {string} is made a manager of {string}")]
async fn made_a_manager(world: &mut PartsInTournaments, address: String, called: String) {
    world
        .about_an_account(&called, "tournament-manager-added", &address)
        .await;
}

#[given(expr = "the account for {string} is made a scorer of {string}")]
async fn made_a_scorer(world: &mut PartsInTournaments, address: String, called: String) {
    world
        .about_an_account(&called, "tournament-scorer-added", &address)
        .await;
}

#[given(expr = "the account for {string} is taken off the managers of {string}")]
async fn taken_off_the_managers(world: &mut PartsInTournaments, address: String, called: String) {
    world
        .about_an_account(&called, "tournament-manager-removed", &address)
        .await;
}

#[given(expr = "the account for {string} is taken off the scorers of {string}")]
async fn taken_off_the_scorers(world: &mut PartsInTournaments, address: String, called: String) {
    world
        .about_an_account(&called, "tournament-scorer-removed", &address)
        .await;
}

#[given(expr = "{string} is archived")]
async fn archived(world: &mut PartsInTournaments, called: String) {
    let by = world.account_for("organiser@example.com");
    let event = world.event("tournament-archived", &by, &json!({}));
    world.record(&called, event).await;
}

#[given(expr = "{string} is restored")]
async fn restored(world: &mut PartsInTournaments, called: String) {
    let by = world.account_for("organiser@example.com");
    let event = world.event("tournament-restored", &by, &json!({}));
    world.record(&called, event).await;
}

// Written straight into the table, as nothing on the site writes it, for a row the events never
// said.
#[given(expr = "the account for {string} is held as a manager of {string} though no event said so")]
async fn held_with_no_event(world: &mut PartsInTournaments, address: String, called: String) {
    let account = world.account_for(&address);
    let tournament = world.the_made(&called).id.value().to_owned();
    let standing = world.standing().await;
    sqlx::query(
        "insert into tournaments_by_account (tournament_id, account_id, part, changed_at)
         values ($1, $2, 'manager', now())",
    )
    .bind(tournament)
    .bind(account.value())
    .execute(&mut standing.database.connect().await)
    .await
    .expect("held");
}

#[when(expr = "its events are projected again")]
async fn projected_again(world: &mut PartsInTournaments) {
    let made = world.made.last().expect("No tournament has been made.");
    let (stream, events) = (made.id.value().to_owned(), made.events.clone());
    world.project(stream, 0, events).await;
}

// The table alone is made again, as the tournaments read model it is asked beside is made again by
// its own rebuild.
#[when(expr = "the read model is rebuilt from the events")]
async fn rebuilt(world: &mut PartsInTournaments) {
    let made: Vec<(String, Vec<Event>)> = world
        .made
        .iter()
        .map(|made| (made.id.value().to_owned(), made.events.clone()))
        .collect();
    let standing = world.standing().await;
    let read_model = Arc::clone(&standing.read_model);
    let outcome = standing
        .unit_of_work
        .in_transaction(|| async {
            read_model.clear().await?;
            for (stream, events) in &made {
                read_model.rebuild_from_stream(stream, events).await?;
            }
            Ok(())
        })
        .await;
    world.rebuilt = Some(outcome.map_err(|failure| failure.to_string()));
}

// What it answers -------------------------------------------------------------------------------

#[when(expr = "the part of the account for {string} in {string} is looked for")]
async fn looked_for(world: &mut PartsInTournaments, address: String, called: String) {
    let tournament = world.the_made(&called).id.value().to_owned();
    world.look_for(&tournament, &address).await;
}

#[when(expr = "the part of the account for {string} in a tournament there is not is looked for")]
async fn looked_for_in_none(world: &mut PartsInTournaments, address: String) {
    let tournament = TournamentId::mint().value().to_owned();
    world.look_for(&tournament, &address).await;
}

#[when(
    expr = "the part of the account for {string} in the tournament written as {string} is looked for"
)]
async fn looked_for_in_written(world: &mut PartsInTournaments, address: String, written: String) {
    world.look_for(&written, &address).await;
}

#[then(expr = "the part found is {string}")]
fn the_part_found(world: &mut PartsInTournaments, part: String) {
    assert_eq!(world.the_found().part.code(), part);
}

#[then(expr = "no part is found")]
fn no_part_found(world: &mut PartsInTournaments) {
    assert_eq!(world.found, Some(None));
}

#[then(expr = "the tournament of the part found is archived")]
fn found_archived(world: &mut PartsInTournaments) {
    assert!(world.the_found().archived);
}

#[then(expr = "the tournament of the part found is not archived")]
fn found_not_archived(world: &mut PartsInTournaments) {
    assert!(!world.the_found().archived);
}

#[then(expr = "it is rebuilt without failing")]
fn rebuilt_without_failing(world: &mut PartsInTournaments) {
    assert_eq!(world.rebuilt, Some(Ok(())));
}

// What it keeps ----------------------------------------------------------------------------------

#[then(expr = "the row of the account for {string} in {string} last changed at {string}")]
async fn last_changed_at(
    world: &mut PartsInTournaments,
    address: String,
    called: String,
    moment: String,
) {
    assert_eq!(
        world.changed_at(&address, &called).await.to_iso_string(),
        moment
    );
}

#[then(expr = "the row of the account for {string} in {string} last changed no later than now")]
async fn last_changed_no_later_than_now(
    world: &mut PartsInTournaments,
    address: String,
    called: String,
) {
    let at = world.changed_at(&address, &called).await;
    let standing = world.standing().await;
    let now: i64 = sqlx::query_scalar("select round(extract(epoch from now()) * 1000)::bigint")
        .fetch_one(&mut standing.database.connect().await)
        .await
        .expect("now");
    assert!(at.to_millis() <= now, "{at:?}");
}

#[then(expr = "{int} account(s) has/have a part in {string}")]
async fn accounts_with_a_part(world: &mut PartsInTournaments, count: i64, called: String) {
    let tournament = world.the_made(&called).id.value().to_owned();
    let standing = world.standing().await;
    let held: i64 =
        sqlx::query_scalar("select count(*) from tournaments_by_account where tournament_id = $1")
            .bind(tournament)
            .fetch_one(&mut standing.database.connect().await)
            .await
            .expect("counted");
    assert_eq!(held, count);
}
