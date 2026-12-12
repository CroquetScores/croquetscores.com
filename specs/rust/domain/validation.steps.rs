//! The steps of `validation.feature`, carried out against
//! `rust/crates/domain/src/validation.rs`. Not a harness of cargo's: cucumber reads the feature
//! and calls these, and there are no tests besides (`AI.md` section 1).
#![warn(clippy::pedantic)]
use std::error::Error;

use croquetscores_domain::validation::{
    Broken, Code, Field, FieldRule, SpanningRule, ValidationError, Validator,
};
use cucumber::{World, given, then, when};

/// The example range and its rules. A range exists only to exercise validation. Its rules mean
/// nothing beyond what they show: several rules on one field, a field whose rule is optional, and
/// a rule reading two fields.
#[derive(Debug, Clone, Copy, Default)]
struct Range {
    start: Option<i64>,
    end: Option<i64>,
    step: Option<i64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum RangeField {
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
enum RangeCode {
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

type RangeFieldRule = FieldRule<Range, RangeField, RangeCode>;
type RangeSpanningRule = SpanningRule<Range, RangeField, RangeCode>;

static RANGES: Validator<Range, RangeField, RangeCode> = Validator::new(
    &[
        RangeFieldRule {
            field: RangeField::Start,
            code: RangeCode::StartMissing,
            is_broken_by: |range| range.start.is_none(),
        },
        RangeFieldRule {
            field: RangeField::End,
            code: RangeCode::EndMissing,
            is_broken_by: |range| range.end.is_none(),
        },
        RangeFieldRule {
            field: RangeField::Start,
            code: RangeCode::StartNegative,
            is_broken_by: |range| range.start.is_some_and(|start| start < 0),
        },
        RangeFieldRule {
            field: RangeField::Step,
            code: RangeCode::StepNotPositive,
            is_broken_by: |range| range.step.is_some_and(|step| step <= 0),
        },
        RangeFieldRule {
            field: RangeField::Step,
            code: RangeCode::StepNotRound,
            is_broken_by: |range| range.step.is_some_and(|step| step % 5 != 0),
        },
    ],
    &[RangeSpanningRule {
        reads: &[RangeField::Start, RangeField::End],
        code: RangeCode::EndBeforeStart,
        // Anything it cannot compare counts against it, so that when it says
        // nothing about a missing field it is the validator keeping it quiet.
        is_broken_by: |range| match (range.start, range.end) {
            (Some(start), Some(end)) => end < start,
            _ => true,
        },
    }],
);

/// A range, and what it was told by checking and by requiring it to be valid.
type Answered = (
    Range,
    Vec<Broken<RangeField, RangeCode>>,
    Result<(), ValidationError<RangeCode>>,
);

/// The example range the scenario gave, and what the validator answered of it.
#[derive(Debug, Default, World)]
struct Validation {
    range: Option<Range>,
    broken: Option<Vec<Broken<RangeField, RangeCode>>>,
    // How many of the rules broken the scenario has named so far, and which of
    // the fields of the one it named last it has named.
    named: usize,
    fields_named: Vec<String>,
    required: Option<Result<(), ValidationError<RangeCode>>>,
    /// Every example range, with both answers.
    both: Vec<Answered>,
}

impl Validation {
    /// The example range the scenario gave, to say more of.
    ///
    /// # Panics
    ///
    /// Where no example range has been given.
    fn range(&mut self) -> &mut Range {
        self.range
            .as_mut()
            .expect("no example range has been given")
    }

    /// The rules the example range broke, as checking it reported them.
    ///
    /// # Panics
    ///
    /// Where the example range has not been checked.
    fn broken(&self) -> &[Broken<RangeField, RangeCode>] {
        self.broken
            .as_deref()
            .expect("the example range has not been checked")
    }

    /// "It" is the rule the scenario named last, first or next.
    ///
    /// # Panics
    ///
    /// Where the example range has not been checked, or no rule broken has been named yet.
    fn last_named(&self) -> &Broken<RangeField, RangeCode> {
        let broken = self.broken();
        self.named
            .checked_sub(1)
            .and_then(|last| broken.get(last))
            .expect("no rule broken has been named yet")
    }

    /// The refusal the example range was given when it was required to be valid.
    ///
    /// # Panics
    ///
    /// Where the example range was not required to be valid, or it was not refused.
    fn refusal(&self) -> &ValidationError<RangeCode> {
        match self
            .required
            .as_ref()
            .expect("the example range was not required to be valid")
        {
            Ok(()) => panic!("expected a refusal, and got none"),
            Err(refusal) => refusal,
        }
    }
}

// The candidate ---------------------------------------------------------

#[given("an example range")]
fn an_example_range(world: &mut Validation) {
    world.range = Some(Range::default());
}

/// Starts the example range at `start`.
///
/// # Panics
///
/// Where no example range has been given.
#[given(expr = "it starts at {int}")]
fn it_starts_at(world: &mut Validation, start: i64) {
    world.range().start = Some(start);
}

/// Ends the example range at `end`.
///
/// # Panics
///
/// Where no example range has been given.
#[given(expr = "it ends at {int}")]
fn it_ends_at(world: &mut Validation, end: i64) {
    world.range().end = Some(end);
}

/// Has the example range step by `size`, which is not called `step`: cucumber takes an argument of
/// that name to mean the step of the scenario.
///
/// # Panics
///
/// Where no example range has been given.
#[given(expr = "it steps by {int}")]
fn it_steps_by(world: &mut Validation, size: i64) {
    world.range().step = Some(size);
}

// Asking the validator --------------------------------------------------

/// Checks the example range against the rules.
///
/// # Panics
///
/// Where no example range has been given.
#[when("the example range is checked")]
fn the_example_range_is_checked(world: &mut Validation) {
    let range = *world.range();
    world.broken = Some(RANGES.check(&range));
}

/// Requires the example range to be valid.
///
/// # Panics
///
/// Where no example range has been given.
#[when("the example range is required to be valid")]
fn the_example_range_is_required_to_be_valid(world: &mut Validation) {
    let range = *world.range();
    world.required = Some(RANGES.ensure_valid(&range));
}

/// Both questions, asked of every combination of a few values of each field, among them missing
/// ones, ones below zero, ones that break a rule of a step and ones that break none, so that every
/// rule is broken in some and every pair of rules in others.
fn every_example_range() -> Vec<Range> {
    let starts = [
        None,
        Some(-7),
        Some(-1),
        Some(0),
        Some(1),
        Some(5),
        Some(12),
    ];
    let ends = [
        None,
        Some(-9),
        Some(-1),
        Some(0),
        Some(3),
        Some(5),
        Some(6),
        Some(20),
    ];
    let steps = [
        None,
        Some(-5),
        Some(-1),
        Some(0),
        Some(1),
        Some(4),
        Some(5),
        Some(10),
        Some(22),
    ];
    let mut ranges = Vec::new();
    for start in starts {
        for end in ends {
            for step in steps {
                ranges.push(Range { start, end, step });
            }
        }
    }
    ranges
}

/// Checks every example range, and requires each to be valid.
///
/// # Panics
///
/// Where there is no example range.
#[when("every example range is checked and required to be valid")]
fn every_example_range_is_checked_and_required_to_be_valid(world: &mut Validation) {
    world.both = every_example_range()
        .into_iter()
        .map(|range| (range, RANGES.check(&range), RANGES.ensure_valid(&range)))
        .collect();
    assert!(!world.both.is_empty(), "there is no example range");
}

/// Checks that each example range that breaks a rule is refused for the first rule checking
/// reports.
///
/// # Panics
///
/// Where an example range that breaks a rule is not refused, or is refused for another rule than
/// the first checking reports, or no example range breaks a rule.
#[then("each is refused for the first rule checking reports")]
fn each_is_refused_for_the_first_rule_checking_reports(world: &mut Validation) {
    let mut refused = 0;
    for (range, broken, required) in &world.both {
        if let Some(first) = broken.first() {
            refused += 1;
            let code = required.as_ref().err().map(ValidationError::code);
            assert_eq!(code, Some(first.code), "{range:?}");
        }
    }
    assert!(refused > 0, "no example range breaks a rule");
}

/// Checks that each example range that breaks no rule is not refused.
///
/// # Panics
///
/// Where an example range that breaks no rule is refused, or every example range breaks a rule.
#[then("each that checking reports no rule for is not refused")]
fn each_that_checking_reports_no_rule_for_is_not_refused(world: &mut Validation) {
    let mut kept = 0;
    for (range, broken, required) in &world.both {
        if broken.is_empty() {
            kept += 1;
            assert!(required.is_ok(), "{range:?} was refused");
        }
    }
    assert!(kept > 0, "every example range breaks a rule");
}

// What it answered ------------------------------------------------------

/// Checks that the example range broke no rule.
///
/// # Panics
///
/// Where the example range has not been checked, or it broke a rule.
#[then("no rule is broken")]
fn no_rule_is_broken(world: &mut Validation) {
    assert!(world.broken().is_empty(), "{:?}", world.broken());
}

/// Checks the first rule the example range broke, and names it.
///
/// # Panics
///
/// Where the example range has not been checked, or it broke no rule, or the first it broke is not
/// `code`.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the first rule broken is {string}")]
fn the_first_rule_broken_is(world: &mut Validation, code: String) {
    assert_eq!(
        world.broken().first().map(|rule| rule.code.as_str()),
        Some(code.as_str())
    );
    world.named = 1;
    world.fields_named.clear();
}

/// Checks the rule the example range broke after the one named last, and names it.
///
/// # Panics
///
/// Where the example range has not been checked, or it broke no other rule, or the next it broke is
/// not `code`.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the next rule broken is {string}")]
fn the_next_rule_broken_is(world: &mut Validation, code: String) {
    assert_eq!(
        world
            .broken()
            .get(world.named)
            .map(|rule| rule.code.as_str()),
        Some(code.as_str())
    );
    world.named += 1;
    world.fields_named.clear();
}

/// Checks that the example range broke no rule besides those named.
///
/// # Panics
///
/// Where the example range has not been checked, or it broke a rule that has not been named.
#[then("no other rule is broken")]
fn no_other_rule_is_broken(world: &mut Validation) {
    let others: Vec<&str> = world.broken()[world.named..]
        .iter()
        .map(|rule| rule.code.as_str())
        .collect();
    assert!(others.is_empty(), "{others:?}");
}

/// Checks that the rule named last reads `field`, and names the field.
///
/// # Panics
///
/// Where the example range has not been checked, or no rule broken has been named yet, or the rule
/// named last does not read `field`.
#[then(expr = "it reads the field {string}")]
fn it_reads_the_field(world: &mut Validation, field: String) {
    let rule = world.last_named();
    let reads: Vec<&str> = rule.fields.iter().map(|field| field.name()).collect();
    assert!(
        reads.contains(&field.as_str()),
        "{} reads {reads:?}",
        rule.code.as_str()
    );
    world.fields_named.push(field);
}

/// Checks that the rule named last reads no field besides those named.
///
/// # Panics
///
/// Where the example range has not been checked, or no rule broken has been named yet, or the rule
/// named last reads a field that has not been named.
#[then("it reads no other field")]
fn it_reads_no_other_field(world: &mut Validation) {
    let rule = world.last_named();
    let others: Vec<&str> = rule
        .fields
        .iter()
        .map(|field| field.name())
        .filter(|name| !world.fields_named.iter().any(|named| named == name))
        .collect();
    assert!(
        others.is_empty(),
        "{} also reads {others:?}",
        rule.code.as_str()
    );
}

/// Checks that the example range was not refused when it was required to be valid.
///
/// # Panics
///
/// Where the example range was not required to be valid, or it was refused.
#[then("it is not refused")]
fn it_is_not_refused(world: &mut Validation) {
    let required = world
        .required
        .as_ref()
        .expect("the example range was not required to be valid");
    assert!(
        required.is_ok(),
        "expected no refusal, and got {required:?}"
    );
}

/// Checks that the example range was refused, and for breaking which rule.
///
/// # Panics
///
/// Where the example range was not required to be valid, or it was not refused, or it was refused
/// for breaking another rule than `code`.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "it is refused for breaking {string}")]
fn it_is_refused_for_breaking(world: &mut Validation, code: String) {
    assert_eq!(world.refusal().code().as_str(), code);
}

/// Checks that the refusal's message is its code and nothing else.
///
/// # Panics
///
/// Where the example range was not required to be valid, or it was not refused, or its message is
/// not `code`.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the refusal's message is only {string}")]
fn the_refusals_message_is_only(world: &mut Validation, code: String) {
    assert_eq!(world.refusal().to_string(), code);
}

/// Checks that the refusal is still found to be a validation refusal when it is reported as any
/// error, and that another failure is not. In Rust a refusal is a value of a type of its own, which
/// is what tells it apart from any other failure. Reported as any error, which is how it travels
/// past whatever does not know of validation, it is still found to be one, with its code, and no
/// other failure is behind it.
///
/// # Panics
///
/// Where the example range was not required to be valid, or it was not refused, or the refusal
/// reported as any error has a cause, or is not found to be a validation refusal, or is found with
/// another code, or another failure is mistaken for one.
#[then("the refusal is a validation refusal, even when it is reported as any error")]
fn the_refusal_is_a_validation_refusal(world: &mut Validation) {
    let expected = world.refusal().code();
    let reported: Box<dyn Error> = Box::new(*world.refusal());
    assert!(reported.source().is_none(), "it has a cause: {reported:?}");
    let found = reported
        .downcast_ref::<ValidationError<RangeCode>>()
        .expect("it is not a validation refusal");
    assert_eq!(found.code(), expected);
    // Another failure is not mistaken for one.
    let other: Box<dyn Error> = "not a refusal".into();
    assert!(other.downcast_ref::<ValidationError<RangeCode>>().is_none());
}

fn main() {
    // Run to the end and say what happened, and fail when a step has no
    // definition, since a scenario that quietly did nothing would read as one
    // that passed.
    futures::executor::block_on(
        Validation::cucumber()
            .fail_on_skipped()
            .run_and_exit(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../../specs/rust/domain/validation.feature"
            )),
    );
}
