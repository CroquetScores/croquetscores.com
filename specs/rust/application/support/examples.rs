// The example requests, and what it takes to hand one in. They mean nothing, which is the point:
// what they are for is exercising the things every request passes through, the mediator itself
// and the behaviours wrapped around it. Included by the steps of every feature of the application
// that is written with them, so that "the example command" means the same thing wherever it is
// said.
use std::fmt;
use std::marker::PhantomData;
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use croquetscores_application::broken_rule::{BrokenRule, from_broken};
use croquetscores_application::command::{Command, Stamp};
use croquetscores_application::command_handler::CommandHandler;
use croquetscores_application::command_validator::CommandValidator;
use croquetscores_application::failure::Failure;
use croquetscores_application::query::Query;
use croquetscores_application::query_handler::QueryHandler;
use croquetscores_application::query_validator::QueryValidator;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::refused::Refused;
use croquetscores_domain::validation::{Code, Field, FieldRule, SpanningRule, Validator};

// The example range and its rules. A range exists only to exercise validation. Its rules mean
// nothing beyond what they show: several rules on one field, a field whose rule is optional, and
// a rule reading two fields.
#[derive(Debug, Clone, Copy, Default)]
pub struct ExampleRange {
    pub start: Option<i64>,
    pub end: Option<i64>,
    pub step: Option<i64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RangeField {
    Start,
    End,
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RangeCode {
    StartMissing,
    EndMissing,
    StartNegative,
    StepNotPositive,
    StepNotRound,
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
pub fn asked_at() -> ReadOnlyDate {
    ReadOnlyDate::from_iso_string("2026-09-17T09:00:00.000Z").expect("a moment")
}

fn asked() -> Stamp {
    Stamp::new(Some(asked_at()), None).expect("a stamp")
}

#[derive(Debug)]
pub struct ExampleCommand {
    stamp: Stamp,
    pub range: ExampleRange,
}

impl ExampleCommand {
    pub fn new(stamp: Stamp, range: ExampleRange) -> Self {
        Self { stamp, range }
    }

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

#[derive(Debug)]
pub struct OtherCommand {
    stamp: Stamp,
}

impl OtherCommand {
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

#[derive(Debug)]
pub struct ExampleQuery {
    pub range: ExampleRange,
}

impl Query for ExampleQuery {
    type Answer = String;
}

#[derive(Debug)]
pub struct OtherQuery;

impl Query for OtherQuery {
    type Answer = String;
}

// Their validators: the example range's rules, since each request carries a range.
pub struct ExampleCommandValidator;

impl CommandValidator for ExampleCommandValidator {
    type Command = ExampleCommand;

    fn validate(&self, command: &ExampleCommand) -> Vec<BrokenRule> {
        from_broken(RANGES.check(&command.range))
    }
}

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
    pub handled: Vec<String>,
    pub happened: Vec<String>,
    pub planted: Option<String>,
}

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
    pub fn new(name: &'static str, answer: &str, trace: &SharedTrace) -> Self {
        Self {
            name,
            answer: answer.to_owned(),
            fails: false,
            trace: Arc::clone(trace),
            request: PhantomData,
        }
    }

    pub fn answering(mut self, answer: &str) -> Self {
        answer.clone_into(&mut self.answer);
        self
    }

    pub fn failing(mut self) -> Self {
        self.fails = true;
        self
    }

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

    async fn handle(&self, _command: &C) -> Result<String, Failure> {
        self.called()
    }
}

#[async_trait]
impl<Q: Query<Answer = String>> QueryHandler for ExampleHandler<Q> {
    type Query = Q;

    async fn handle(&self, _query: &Q) -> Result<String, Failure> {
        self.called()
    }
}

/// The code a refusal gives.
pub fn code_of(failure: &Failure) -> Option<&'static str> {
    failure.downcast_ref::<Refused>().map(Refused::code)
}
