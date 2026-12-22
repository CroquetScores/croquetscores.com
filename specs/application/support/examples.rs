//! The example requests, and what it takes to hand one in. They mean nothing, which is the point:
//! what they are for is exercising the things every request passes through, the mediator itself
//! and the behaviours wrapped around it. Included by the steps of every feature of the application
//! that is written with them, so that "the example command" means the same thing wherever it is
//! said.
use std::fmt;
use std::marker::PhantomData;
use std::str::FromStr;
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use croquetscores_application::mediator::broken_rule::{BrokenRule, from_broken};
use croquetscores_application::mediator::command::{Command, Stamp};
use croquetscores_application::mediator::command_handler::CommandHandler;
use croquetscores_application::mediator::command_validator::CommandValidator;
use croquetscores_application::mediator::failure::Failure;
use croquetscores_application::mediator::query::Query;
use croquetscores_application::mediator::query_handler::QueryHandler;
use croquetscores_application::mediator::query_validator::QueryValidator;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::refused::Refused;
use croquetscores_domain::validation::{Code, Field, FieldRule, SpanningRule, Validator};

/// The example range and its rules. A range exists only to exercise validation. Its rules mean
/// nothing beyond what they show: several rules on one field, a field whose rule is optional, and
/// a rule reading two fields.
#[derive(Debug, Clone, Copy, Default)]
pub struct ExampleRange {
    /// Where it starts.
    pub start: Option<i64>,
    /// Where it ends.
    pub end: Option<i64>,
    /// How far apart its steps are.
    pub step: Option<i64>,
}

/// A field of the example range, as a rule broken names it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RangeField {
    /// Where it starts.
    Start,
    /// Where it ends.
    End,
    /// How far apart its steps are.
    Step,
}

impl Field for RangeField {
    fn name(self) -> &'static str {
        match self {
            Self::Start => "start",
            Self::End => "end",
            Self::Step => "step",
        }
    }
}

/// What a rule of the example range says is wrong.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RangeCode {
    /// It has no start.
    StartMissing,
    /// It has no end.
    EndMissing,
    /// It starts below 0.
    StartNegative,
    /// Its step is not above 0.
    StepNotPositive,
    /// Its step is not a multiple of 5.
    StepNotRound,
    /// It ends before it starts, or one of the two is missing.
    EndBeforeStart,
}

impl Code for RangeCode {
    fn as_str(self) -> &'static str {
        match self {
            Self::StartMissing => "Range.StartMissing",
            Self::EndMissing => "Range.EndMissing",
            Self::StartNegative => "Range.StartNegative",
            Self::StepNotPositive => "Range.StepNotPositive",
            Self::StepNotRound => "Range.StepNotRound",
            Self::EndBeforeStart => "Range.EndBeforeStart",
        }
    }
}

const RANGES: Validator<ExampleRange, RangeField, RangeCode> = Validator::new(
    &[
        FieldRule {
            field: RangeField::Start,
            code: RangeCode::StartMissing,
            is_broken_by: |range| range.start.is_none(),
        },
        FieldRule {
            field: RangeField::End,
            code: RangeCode::EndMissing,
            is_broken_by: |range| range.end.is_none(),
        },
        FieldRule {
            field: RangeField::Start,
            code: RangeCode::StartNegative,
            is_broken_by: |range| range.start.is_some_and(|start| start < 0),
        },
        FieldRule {
            field: RangeField::Step,
            code: RangeCode::StepNotPositive,
            is_broken_by: |range| range.step.is_some_and(|step| step <= 0),
        },
        FieldRule {
            field: RangeField::Step,
            code: RangeCode::StepNotRound,
            is_broken_by: |range| range.step.is_some_and(|step| step % 5 != 0),
        },
    ],
    &[SpanningRule {
        reads: &[RangeField::Start, RangeField::End],
        code: RangeCode::EndBeforeStart,
        // Anything it cannot compare counts against it, so that when it says nothing about a
        // missing field it is the validator keeping it quiet.
        is_broken_by: |range| match (range.start, range.end) {
            (Some(start), Some(end)) => end < start,
            _ => true,
        },
    }],
);

/// A fixed moment. Nothing here reads a clock, any more than the application does.
///
/// # Panics
///
/// Where the fixed moment is not written as a moment.
pub fn asked_at() -> ReadOnlyDate {
    ReadOnlyDate::from_str("2026-09-17T09:00:00.000Z").expect("a moment")
}

/// The stamp every example request is asked with: at the fixed moment, by nobody.
///
/// # Panics
///
/// Where the fixed moment is not written as a moment.
fn asked() -> Stamp {
    Stamp::new(asked_at(), None)
}

/// The example command, carrying a range.
#[derive(Debug)]
pub struct ExampleCommand {
    stamp: Stamp,
    /// The range it carries, which its validator checks.
    pub range: ExampleRange,
}

impl ExampleCommand {
    /// The example command carrying `range`, asked with `stamp`.
    pub fn new(stamp: Stamp, range: ExampleRange) -> Self {
        Self { stamp, range }
    }

    /// The example command carrying `range`, asked at the fixed moment.
    ///
    /// # Panics
    ///
    /// Where the fixed moment is not written as a moment.
    pub fn asked_for(range: ExampleRange) -> Self {
        Self::new(asked(), range)
    }
}

impl Command for ExampleCommand {
    type Answer = String;

    fn stamp(&self) -> &Stamp {
        &self.stamp
    }
}

/// Another command, carrying nothing, which nothing validates.
#[derive(Debug)]
pub struct OtherCommand {
    stamp: Stamp,
}

impl OtherCommand {
    /// The other command, asked at the fixed moment.
    ///
    /// # Panics
    ///
    /// Where the fixed moment is not written as a moment.
    pub fn asked_for() -> Self {
        Self { stamp: asked() }
    }
}

impl Command for OtherCommand {
    type Answer = String;

    fn stamp(&self) -> &Stamp {
        &self.stamp
    }
}

/// The example query, carrying a range.
#[derive(Debug)]
pub struct ExampleQuery {
    /// The range it carries, which its validator checks.
    pub range: ExampleRange,
}

impl Query for ExampleQuery {
    type Answer = String;
}

/// Another query, carrying nothing, which nothing validates.
#[derive(Debug)]
pub struct OtherQuery;

impl Query for OtherQuery {
    type Answer = String;
}

/// Their validators: the example range's rules, since each request carries a range.
pub struct ExampleCommandValidator;

impl CommandValidator for ExampleCommandValidator {
    type Command = ExampleCommand;

    fn validate(&self, command: &ExampleCommand) -> Vec<BrokenRule> {
        from_broken(RANGES.check(&command.range))
    }
}

/// A validator of the example command with a mistake in it, which panics whatever it is asked about.
pub struct PanickingCommandValidator;

impl CommandValidator for PanickingCommandValidator {
    type Command = ExampleCommand;

    /// # Panics
    ///
    /// Always, since a validator that panics is what it is for.
    fn validate(&self, _command: &ExampleCommand) -> Vec<BrokenRule> {
        panic!("The example command's validator has a mistake in it.")
    }
}

/// The example query's validator: the example range's rules.
pub struct ExampleQueryValidator;

impl QueryValidator for ExampleQueryValidator {
    type Query = ExampleQuery;

    fn validate(&self, query: &ExampleQuery) -> Vec<BrokenRule> {
        from_broken(RANGES.check(&query.range))
    }
}

/// What happened in a scenario: which handlers were called, and everything that passed through,
/// in order, so that a scenario can say what happened first and what next.
#[derive(Debug, Default)]
pub struct Trace {
    /// The handlers called, by name, in the order they were called.
    pub handled: Vec<String>,
    /// Everything that passed through, in the order it did.
    pub happened: Vec<String>,
    /// The failure a handler was made to give, where one was.
    pub planted: Option<String>,
}

/// The trace, shared by everything that records in it.
pub type SharedTrace = Arc<Mutex<Trace>>;

/// The failure a handler is made to give, which a scenario recognises as its own.
#[derive(Debug)]
pub struct PlantedFailure(pub String);

impl fmt::Display for PlantedFailure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl std::error::Error for PlantedFailure {}

/// A handler that records it was called, and then answers or fails as told. It is a command's or a
/// query's handler according to the request it is made for.
#[derive(Debug)]
pub struct ExampleHandler<R> {
    name: &'static str,
    answer: String,
    fails: bool,
    trace: SharedTrace,
    request: PhantomData<fn() -> R>,
}

impl<R> ExampleHandler<R> {
    /// A handler called `name`, answering `answer` and recording in `trace`.
    pub fn new(name: &'static str, answer: &str, trace: &SharedTrace) -> Self {
        Self {
            name,
            answer: answer.to_owned(),
            fails: false,
            trace: Arc::clone(trace),
            request: PhantomData,
        }
    }

    /// The handler, answering `answer` instead.
    pub fn answering(mut self, answer: &str) -> Self {
        answer.clone_into(&mut self.answer);
        self
    }

    /// The handler, failing instead of answering.
    pub fn failing(mut self) -> Self {
        self.fails = true;
        self
    }

    /// Records the handler was called, then answers or fails as told.
    ///
    /// # Panics
    ///
    /// Where the trace's lock is poisoned, something having panicked while it held it.
    fn called(&self) -> Result<String, Failure> {
        let mut trace = self.trace.lock().expect("the trace");
        trace.handled.push(self.name.to_owned());
        trace.happened.push("the handler".to_owned());
        if self.fails {
            let failure = PlantedFailure(format!("{} failed", self.name));
            trace.planted = Some(failure.0.clone());
            return Err(Box::new(failure));
        }
        Ok(self.answer.clone())
    }
}

#[async_trait]
impl<C: Command<Answer = String>> CommandHandler for ExampleHandler<C> {
    type Command = C;

    /// Records the handler was called, then answers or fails as told.
    ///
    /// # Panics
    ///
    /// Where the trace's lock is poisoned, something having panicked while it held it.
    async fn handle(&self, _command: &C) -> Result<String, Failure> {
        self.called()
    }
}

#[async_trait]
impl<Q: Query<Answer = String>> QueryHandler for ExampleHandler<Q> {
    type Query = Q;

    /// Records the handler was called, then answers or fails as told.
    ///
    /// # Panics
    ///
    /// Where the trace's lock is poisoned, something having panicked while it held it.
    async fn handle(&self, _query: &Q) -> Result<String, Failure> {
        self.called()
    }
}

/// The code a refusal gives.
pub fn code_of(failure: &Failure) -> Option<&'static str> {
    failure.downcast_ref::<Refused>().map(Refused::code)
}
