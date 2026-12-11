// The world and the steps of the aggregate repository's feature, about an example thing that
// exists only to exercise what every repository of things shares. What stands behind "an aggregate
// repository of example things", the store the repository keeps things in, is for the
// infrastructure's steps to say (specs/rust/infrastructure/support/postgres_things.rs), since the
// feature is written for any store and these steps may name none. Included by the steps of the
// feature.
use std::collections::HashMap;
use std::fmt;
use std::str::FromStr;
use std::sync::Arc;

use croquetscores_application::aggregate_repository::AggregateRepository;
use croquetscores_application::event_store::EventStore;
use croquetscores_application::failure::Failure;
use croquetscores_application::transactions::Transactions;
use croquetscores_domain::accounts::account::AccountId;
use croquetscores_domain::aggregate_root::{AggregateRoot, State};
use croquetscores_domain::id::{Id, IdKind};
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::refused::Refused;
use cucumber::{World, given, then, when};

use crate::opaque::{Behind, Opaque};

// A thing that exists only to exercise what every repository of things shares. It can be opened
// with a name and renamed, and that is all.
#[derive(Debug)]
pub struct Example;

impl IdKind for Example {
    const KIND: &'static str = "thing";
}

#[derive(Debug, Clone)]
pub enum ThingEvent {
    Opened {
        name: String,
        by: AccountId,
        at: ReadOnlyDate,
    },
    Renamed {
        name: String,
        by: AccountId,
        at: ReadOnlyDate,
    },
}

#[derive(Debug, Default)]
pub struct ThingState {
    name: String,
}

impl State for ThingState {
    type Event = ThingEvent;
    type Kind = Example;
    type Error = std::convert::Infallible;

    fn apply(&mut self, event: &ThingEvent) -> Result<(), Self::Error> {
        let (ThingEvent::Opened { name, .. } | ThingEvent::Renamed { name, .. }) = event;
        name.clone_into(&mut self.name);
        Ok(())
    }
}

type Thing = AggregateRoot<ThingState>;

#[derive(Debug)]
struct RebuildFailed(String);

impl fmt::Display for RebuildFailed {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "A thing could not be rebuilt: {}", self.0)
    }
}

impl std::error::Error for RebuildFailed {}

pub type Store = Arc<dyn EventStore<Event = ThingEvent>>;

type Repository = AggregateRepository<ThingState, Store>;

#[derive(Debug, Default, World)]
pub struct Things {
    // Where the transaction a load or a save is made in is begun, as a request's would be.
    transactions: Option<Opaque<Arc<dyn Transactions>>>,
    repository: Option<Opaque<Repository>>,
    reader: Option<Opaque<Store>>,
    pub behind: Behind,
    account: Option<AccountId>,
    moment: Option<ReadOnlyDate>,
    id: Option<Id<Example>>,
    thing: Option<Thing>,
    copies: HashMap<String, Thing>,
    looked: bool,
    failure: Option<Failure>,
}

impl Things {
    // The repository of things kept in `store`, and a reader of the same store, beside it, for the
    // scenarios that ask what the store holds.
    pub fn stand_on(&mut self, store: Store, transactions: Arc<dyn Transactions>) {
        let rebuild = |id: Id<Example>, events: &[ThingEvent]| {
            Thing::rebuilt_from(id, ThingState::default(), events)
                .map_err(|failure| Box::new(RebuildFailed(format!("{failure:?}"))) as Failure)
        };
        self.repository = Some(Opaque(AggregateRepository::new(
            Arc::clone(&store),
            rebuild,
        )));
        self.reader = Some(Opaque(store));
        self.transactions = Some(Opaque(transactions));
    }

    fn who(&self) -> AccountId {
        self.account.clone().expect("No account has been named.")
    }

    fn when(&self) -> ReadOnlyDate {
        self.moment.expect("No moment has been named.")
    }

    fn transactions(&self) -> Arc<dyn Transactions> {
        Arc::clone(
            &self
                .transactions
                .as_ref()
                .expect("There is no repository.")
                .0,
        )
    }

    fn repository(&self) -> &Repository {
        &self.repository.as_ref().expect("There is no repository.").0
    }

    // The example thing's id is the id of the first thing the scenario opened: every scenario here
    // is about one thing, and loading it again is loading that.
    fn id(&self) -> Id<Example> {
        self.id.clone().expect("No example thing has been opened.")
    }

    fn thing(&self) -> &Thing {
        self.thing.as_ref().expect("There is no example thing.")
    }

    async fn load(&self, id: &Id<Example>) -> Option<Thing> {
        let repository = self.repository();
        let mut loaded = None;
        self.transactions()
            .in_transaction(Box::pin(async {
                loaded = repository.load(id).await?;
                Ok(())
            }))
            .await
            .expect("loaded");
        loaded
    }
}

#[given(expr = "the account {string}")]
fn the_account(world: &mut Things, written: String) {
    world.account = Some(AccountId::from_str(&written).expect("an account"));
}

#[given(expr = "the moment {string}")]
fn the_moment(world: &mut Things, written: String) {
    // The feature writes a moment as the old site's tests do, without the milliseconds.
    let written = written.replace('Z', ".000Z");
    world.moment = Some(ReadOnlyDate::from_iso_string(&written).expect("a moment"));
}

#[given(expr = "a new example thing is opened as {string}")]
fn a_new_example_thing(world: &mut Things, name: String) {
    let mut thing = Thing::new(Id::mint(), ThingState::default());
    thing.record(ThingEvent::Opened {
        name,
        by: world.who(),
        at: world.when(),
    });
    world.thing = Some(thing);
}

#[given(expr = "it is renamed {string}")]
fn it_is_renamed(world: &mut Things, name: String) {
    let (by, at) = (world.who(), world.when());
    world
        .thing
        .as_mut()
        .expect("There is no example thing.")
        .record(ThingEvent::Renamed { name, by, at });
}

#[given(expr = "the {word} copy is renamed {string}")]
fn a_copy_is_renamed(world: &mut Things, which: String, name: String) {
    let (by, at) = (world.who(), world.when());
    world
        .copies
        .get_mut(&which)
        .unwrap_or_else(|| panic!("There is no {which} copy."))
        .record(ThingEvent::Renamed { name, by, at });
}

// The thing a scenario is about is never expected to be refused, so a refusal fails the step rather
// than being kept for later: only the copies' saves are ever refused.
#[given(expr = "it is saved")]
#[when(expr = "it is saved")]
async fn it_is_saved(world: &mut Things) {
    let transactions = world.transactions();
    let repository = &world
        .repository
        .as_ref()
        .expect("There is no repository.")
        .0;
    let thing = world.thing.as_mut().expect("There is no example thing.");
    world.id.get_or_insert_with(|| thing.id().clone());
    transactions
        .in_transaction(Box::pin(repository.save(thing)))
        .await
        .expect("saved");
}

// A save that is refused is kept to be asked about. Only a refusal, though, one the store names by
// code: anything else that goes wrong saving is a fault in the code or the scenario, and fails the
// step rather than being kept and mistaken for the refusal a later step is looking for.
#[given(expr = "the {word} copy is saved")]
#[when(expr = "the {word} copy is saved")]
async fn a_copy_is_saved(world: &mut Things, which: String) {
    let transactions = world.transactions();
    let repository = &world
        .repository
        .as_ref()
        .expect("There is no repository.")
        .0;
    let copy = world
        .copies
        .get_mut(&which)
        .unwrap_or_else(|| panic!("There is no {which} copy."));
    if let Err(failure) = transactions
        .in_transaction(Box::pin(repository.save(copy)))
        .await
    {
        assert!(
            failure.downcast_ref::<Refused>().is_some(),
            "Saving failed rather than being refused: {failure:?}"
        );
        world.failure = Some(failure);
    }
}

#[given(expr = "the example thing is loaded")]
#[when(expr = "the example thing is loaded")]
async fn the_example_thing_is_loaded(world: &mut Things) {
    let loaded = world
        .load(&world.id())
        .await
        .expect("The example thing was not found.");
    world.thing = Some(loaded);
}

#[given(expr = "the example thing is loaded as the {word} copy")]
#[when(expr = "the example thing is loaded as the {word} copy")]
async fn loaded_as_a_copy(world: &mut Things, which: String) {
    let loaded = world
        .load(&world.id())
        .await
        .expect("The example thing was not found.");
    world.copies.insert(which, loaded);
}

#[when(expr = "an example thing nobody saved is loaded")]
async fn a_thing_nobody_saved(world: &mut Things) {
    world.looked = true;
    world.thing = world.load(&Id::mint()).await;
}

#[then(expr = "it is called {string}")]
fn it_is_called(world: &mut Things, name: String) {
    assert_eq!(world.thing().state().name, name);
}

#[then(expr = "nothing is found")]
fn nothing_is_found(world: &mut Things) {
    // Not found is only meaningful once something was looked for: a scenario that never loaded has
    // nothing, and should not pass for it.
    assert!(world.looked, "Nothing was loaded.");
    assert!(world.thing.is_none(), "Something was found.");
}

#[then(expr = "it is known by the example thing's id")]
fn it_is_known_by_the_id(world: &mut Things) {
    assert_eq!(world.thing().id(), &world.id());
}

#[then(expr = "it expects its stream to be at version {int}")]
fn it_expects_its_stream_at(world: &mut Things, version: u64) {
    assert_eq!(world.thing().expected_version(), version);
}

#[then(expr = "it has recorded nothing")]
fn it_has_recorded_nothing(world: &mut Things) {
    assert!(world.thing().recorded().is_empty());
}

#[then(expr = "the example thing's stream holds {int} event(s)")]
async fn the_stream_holds(world: &mut Things, count: usize) {
    let reader = &world.reader.as_ref().expect("There is no event store.").0;
    let id = world.id();
    let mut events = Vec::new();
    world
        .transactions()
        .in_transaction(Box::pin(async {
            events = reader.events(id.value()).await?;
            Ok(())
        }))
        .await
        .expect("read");
    assert_eq!(events.len(), count);
}

#[then(expr = "saving is refused with {string}")]
fn saving_is_refused_with(world: &mut Things, code: String) {
    let failure = world.failure.as_ref().expect("Saving was not refused.");
    let refused = failure.downcast_ref::<Refused>();
    assert_eq!(
        refused.map(Refused::code),
        Some(code.as_str()),
        "It failed with {failure:?}"
    );
}

#[then(expr = "the {word} copy has recorded {int} event(s)")]
fn a_copy_has_recorded(world: &mut Things, which: String, count: usize) {
    let copy = world
        .copies
        .get(&which)
        .unwrap_or_else(|| panic!("There is no {which} copy."));
    assert_eq!(copy.recorded().len(), count);
}
