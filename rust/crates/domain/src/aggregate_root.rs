//! Rebuilding a thing from everything that happened to it.
//!
//! A thing that lasts, an account or a tournament, is not kept as it is now. It is
//! kept as everything that happened to it, a stream of events in the order they
//! happened, and when it is needed it is rebuilt by applying each in turn. What
//! happens to it next is recorded the same way: as new events, which change it as
//! they are recorded and are kept once the command that caused them is done.
//!
//! This is what every such thing shares: being known by an id, which is also the name
//! of its stream, being made new, being rebuilt, recording what happens next, handing
//! over what it recorded to be kept, and knowing which version of its stream it
//! expects to add to. What each thing can have done to it, and the events that
//! records, are the thing's own, and it says them by being a [`State`].
//!
//! The old site does this by a class that each thing extends. A thing here is a
//! [`State`] held by an [`AggregateRoot`], which is generic over the kind of event so
//! that what it does is specified without a real kind of event: a real thing's events
//! are the `Event` of `events.rs`, and an example's are its own.

use std::fmt::Debug;

use crate::id::{Id, IdKind};

/// What a thing is, as its events leave it: the part of an aggregate that is its own.
pub trait State {
    /// The kind of event this thing is rebuilt from and records.
    type Event;
    /// What its id is the id of, which is also what its stream is named for.
    type Kind: IdKind;
    /// Why an event cannot be applied: it says something this thing cannot be made
    /// from, as a kept event can when something other than the site wrote it.
    type Error: Debug;

    /// How `event` changes this. Every kind of event it records needs a case.
    ///
    /// # Errors
    ///
    /// Where the event says something this cannot be made from. It then leaves this as
    /// it was: a thing recording an event it could not apply would otherwise be
    /// half changed by it, with nothing recorded to say so.
    ///
    /// # Panics
    ///
    /// An implementation may panic where what it reads an event by is at fault rather than
    /// the event, such as a table the site holds or a pattern it is written with. Each says
    /// when.
    fn apply(&mut self, event: &Self::Event) -> Result<(), Self::Error>;
}

/// A thing that lasts, known by its id and kept as what happened to it.
pub struct AggregateRoot<S: State> {
    id: Id<S::Kind>,
    state: S,
    // How many events of its stream this has taken account of: those it was rebuilt
    // from, and those it has handed over to be kept since.
    version: u64,
    recorded: Vec<S::Event>,
}

// Written out so that a thing can be shown when its state and its events can, which
// is what a failure of a scenario about it needs, and nothing more is asked of them.
impl<S: State + Debug> Debug for AggregateRoot<S>
where
    S::Event: Debug,
{
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("AggregateRoot")
            .field("id", &self.id)
            .field("state", &self.state)
            .field("version", &self.version)
            .field("recorded", &self.recorded)
            .finish()
    }
}

impl<S: State> AggregateRoot<S> {
    /// A thing `id` begun as `state`, with nothing recorded yet, expecting its stream
    /// to be empty. Whatever begins it records its opening.
    #[must_use]
    pub fn new(id: Id<S::Kind>, state: S) -> Self {
        Self {
            id,
            state,
            version: 0,
            recorded: Vec::new(),
        }
    }

    /// The thing `id` names, as `events`, its stream, leave it, starting from `state`.
    ///
    /// They are applied and not recorded: they are already kept, and recording them
    /// again would hand them over to be kept a second time. It expects its stream to
    /// be after the last of them.
    ///
    /// # Errors
    ///
    /// The first event that cannot be applied. A stream that cannot be applied is
    /// refused whole, and not made into half of a thing.
    ///
    /// # Panics
    ///
    /// Where applying an event panics, as [`State::apply`] says an implementation may.
    pub fn rebuilt_from(
        id: Id<S::Kind>,
        mut state: S,
        events: &[S::Event],
    ) -> Result<Self, S::Error> {
        for event in events {
            state.apply(event)?;
        }
        Ok(Self {
            id,
            state,
            version: events.len() as u64,
            recorded: Vec::new(),
        })
    }

    /// What it is known by, and what its stream is named.
    #[must_use]
    pub fn id(&self) -> &Id<S::Kind> {
        &self.id
    }

    /// What it is, as what has happened to it leaves it.
    #[must_use]
    pub fn state(&self) -> &S {
        &self.state
    }

    /// Where this expects its stream to be when what it recorded is appended.
    ///
    /// Recording does not move it. An append has to expect the stream as it was when
    /// this was rebuilt, so that the store can refuse it if somebody else has added to
    /// the stream since, which is the whole of what stops two commands that each
    /// decided from the same history both being recorded. Handing over what was
    /// recorded moves it, because by then those events are on their way to being kept.
    #[must_use]
    pub fn expected_version(&self) -> u64 {
        self.version
    }

    /// What has happened to it since it was rebuilt, or last handed over.
    #[must_use]
    pub fn recorded(&self) -> &[S::Event] {
        &self.recorded
    }

    /// That `event` has happened to this: it changes it, and is held to be kept.
    ///
    /// # Panics
    ///
    /// Where the event cannot be applied. What a thing records is made by the thing, from what it
    /// has decided, so one it cannot apply is a mistake in the thing and not something to answer; a
    /// kept event it cannot apply is [`Self::rebuilt_from`]'s. And where applying it panics, as
    /// [`State::apply`] says an implementation may.
    pub fn record(&mut self, event: S::Event) {
        self.state
            .apply(&event)
            .expect("an event a thing records is one it can apply");
        self.recorded.push(event);
    }

    /// What it recorded, to be appended to its stream. It holds none of it afterwards:
    /// anything still held would be handed over again the next time it was asked, and
    /// kept twice. What it hands over is to be appended: dropped, it is lost, and the
    /// version has moved on without it.
    #[must_use]
    pub fn hand_over(&mut self) -> Vec<S::Event> {
        let handed = std::mem::take(&mut self.recorded);
        self.version += handed.len() as u64;
        handed
    }
}
