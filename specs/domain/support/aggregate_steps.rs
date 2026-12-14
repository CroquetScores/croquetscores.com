//! What the steps of an aggregate kept in a stream share, where the scenario names who asks and
//! when: the stream, the aggregate rebuilt from it or asked something, and the code of what refused
//! it. Included by the commentary's steps and the manager note's, whose worlds each hold a
//! `Scenario` of their aggregate and write the steps that name who asks and when with
//! `asking_steps!`.
//!
//! The account's steps do not include it: theirs say who asks in other ways, and keep their account
//! by its own id rather than one the scenario mints.

use croquetscores_domain::accounts::account::AccountId;
use croquetscores_domain::aggregate_root::{AggregateRoot, State};
use croquetscores_domain::events::Event;
use croquetscores_domain::id::Id;
use croquetscores_domain::read_only_date::ReadOnlyDate;

/// An aggregate's state, as these steps rebuild it from its stream.
pub trait Rebuildable: State<Event = Event> + Sized {
    /// What a step's failure message calls the aggregate.
    const CALLED: &'static str;

    /// The aggregate `stream` makes, or the code of what refused it.
    ///
    /// # Errors
    ///
    /// The code of what refused it, where the stream does not make one.
    fn from_stream(id: Id<Self::Kind>, stream: &[Event]) -> Result<AggregateRoot<Self>, String>;
}

/// What a scenario says of one aggregate and its stream, and the aggregate it makes.
#[derive(Debug)]
pub struct Scenario<S: Rebuildable> {
    pub account: Option<AccountId>,
    pub moment: Option<ReadOnlyDate>,
    // The id the scenario says the aggregate is known by, or one minted where it says none: the
    // same one every time it is asked.
    pub id: Option<Id<S::Kind>>,
    /// What the aggregate's stream already holds.
    pub stream: Vec<Event>,
    made: Option<AggregateRoot<S>>,
    /// The code of what refused the last making or asking, where it was refused, which is a value
    /// object's or the aggregate's.
    pub refusal: Option<String>,
}

// Written out, since deriving it would ask the state to have a default too.
impl<S: Rebuildable> Default for Scenario<S> {
    fn default() -> Self {
        Self {
            account: None,
            moment: None,
            id: None,
            stream: Vec::new(),
            made: None,
            refusal: None,
        }
    }
}

impl<S: Rebuildable> Scenario<S> {
    /// The account the scenario named, which is the one that asks.
    ///
    /// # Panics
    ///
    /// Where the scenario named no account.
    pub fn by(&self) -> AccountId {
        self.account.clone().expect("no account has been named")
    }

    /// The moment the scenario named, which is when it is asked.
    ///
    /// # Panics
    ///
    /// Where the scenario named no moment.
    pub fn at(&self) -> ReadOnlyDate {
        self.moment.expect("no moment has been named")
    }

    /// The id the scenario named, or the one minted the first time it was asked for.
    pub fn id(&mut self) -> Id<S::Kind> {
        self.id.get_or_insert_with(Id::mint).clone()
    }

    /// The aggregate the scenario made or rebuilt.
    ///
    /// # Panics
    ///
    /// Where there is none: none was made or rebuilt, or making it was refused.
    pub fn made(&self) -> &AggregateRoot<S> {
        self.made
            .as_ref()
            .unwrap_or_else(|| panic!("there is no {}: {:?}", S::CALLED, self.refusal))
    }

    /// The aggregate the stream makes, or the code of what refused it.
    ///
    /// # Panics
    ///
    /// Where `S::from_stream` does.
    pub fn rebuilt(&mut self) -> Result<AggregateRoot<S>, String> {
        let id = self.id();
        S::from_stream(id, &self.stream)
    }

    /// Keeps the aggregate `made`, or the code of what refused it.
    ///
    /// What refused an earlier attempt is forgotten when this one succeeds, so that a step that
    /// asks whether the last attempt was refused is not answered by one before it.
    pub fn keep(&mut self, made: Result<AggregateRoot<S>, String>) {
        match made {
            Ok(aggregate) => {
                self.made = Some(aggregate);
                self.refusal = None;
            }
            Err(code) => self.refusal = Some(code),
        }
    }

    /// What happened to the aggregate after everything its stream holds already: done to the
    /// aggregate the stream leaves, so that it records what one would have, and kept in the stream.
    ///
    /// # Panics
    ///
    /// Where the stream does not make the aggregate, or the scenario named no account or no moment,
    /// or `happening` panics; or as `rebuilt` says.
    pub fn happened(
        &mut self,
        happening: impl FnOnce(&mut AggregateRoot<S>, &AccountId, ReadOnlyDate),
    ) {
        let mut aggregate = self
            .rebuilt()
            .unwrap_or_else(|code| panic!("a stream that makes a {}: {code:?}", S::CALLED));
        let (by, at) = (self.by(), self.at());
        happening(&mut aggregate, &by, at);
        self.stream.extend(aggregate.hand_over());
    }

    // Asking an aggregate something may be refused, and the scenario says whether it expects
    // that, so a refusal is kept rather than raised, and forgotten when a later asking succeeds.
    /// Asks the aggregate what `asking` does, as the account named at the moment named.
    ///
    /// # Panics
    ///
    /// Where the scenario named no account or no moment, or there is no aggregate, or `asking`
    /// panics.
    pub fn ask(
        &mut self,
        asking: impl FnOnce(&mut AggregateRoot<S>, &AccountId, ReadOnlyDate) -> Result<(), String>,
    ) {
        let (by, at) = (self.by(), self.at());
        let aggregate = self
            .made
            .as_mut()
            .unwrap_or_else(|| panic!("there is no {}", S::CALLED));
        self.refusal = asking(aggregate, &by, at).err();
    }

    // What was kept, written over after the fact, so that a stream is one the site would
    // have refused to keep. Said of the last thing kept, which is what the scenario has just
    // made.
    /// The last thing kept in the stream.
    ///
    /// # Panics
    ///
    /// Where nothing has been kept.
    pub fn last_kept(&mut self) -> &mut Event {
        self.stream.last_mut().expect("nothing has been kept")
    }

    /// Checks the first thing the aggregate recorded is what `is` says it is.
    ///
    /// # Panics
    ///
    /// Where there is no aggregate, or it has recorded nothing, or the first thing it recorded is
    /// not what `is` says, or `is` panics.
    pub fn first_recorded_is(&self, is: impl FnOnce(&Event) -> bool) {
        let recorded = self.made().recorded();
        assert!(recorded.first().is_some_and(is), "{recorded:?}");
    }
}

/// Writes, for the world `$world`, the steps that name who asks and when, into its `scenario`.
macro_rules! asking_steps {
    ($world:ident) => {
        /// Names the account that asks.
        ///
        /// # Panics
        ///
        /// Where `written` is not an account's id.
        #[::cucumber::given(expr = "the account {string}")]
        fn the_account(world: &mut $world, written: String) {
            world.scenario.account = Some(
                written
                    .parse::<::croquetscores_domain::accounts::account::AccountId>()
                    .expect("an account"),
            );
        }

        // Said again in the middle of a scenario, to move the clock on: what is asked afterwards
        // is asked at the later moment.
        /// Names the moment it is asked at.
        ///
        /// # Panics
        ///
        /// Where `count` milliseconds is further from the start of 1970 than a moment can be.
        #[::cucumber::given(expr = "the moment {int} milliseconds after the start of 1970")]
        fn the_moment(world: &mut $world, count: i64) {
            world.scenario.moment = Some(
                ::croquetscores_domain::read_only_date::ReadOnlyDate::from_millis(count)
                    .expect("a moment"),
            );
        }
    };
}

pub(crate) use asking_steps;
