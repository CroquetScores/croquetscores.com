//! Holding the rules for a kind of value in one place.
//!
//! The rules for a kind of value are asked two different questions. Somebody who
//! typed a candidate is owed everything wrong with it at once, rather than one
//! fault per attempt (`Validator::check`). A value about to be made from a
//! candidate needs only to know whether it may be, and a candidate that breaks a
//! rule by then is a mistake in the code that got it there, so the first rule
//! broken is reason enough to refuse (`Validator::ensure_valid`). A validator
//! holds the rules once and answers both, so the two cannot disagree.
//!
//! Rules are reported as codes, and which codes there are belongs to whoever
//! declares the rules. The order they are declared in is the order the codes come
//! back in, and so which code a refusal names: that order is part of the contract.
//!
//! A field is one of an enum the kind of candidate declares, and not a name
//! written as text, so that a rule naming a field its candidate does not have
//! does not compile. That matters because nothing else would notice: a rule
//! reading several fields that misspells one would simply never hear it is broken.

mod numbers;

pub(crate) use numbers::is_safe_integer;

use std::fmt;

/// A code a rule reports, which is the contract: what whoever asked decides by.
pub trait Code: Copy {
    /// The code as it is written, such as `Range.StartMissing`.
    fn as_str(self) -> &'static str;
}

/// A field of a candidate, which a rule can say it reads.
pub trait Field: Copy + PartialEq {
    /// The field's name, for whoever shows a rule broken beside it.
    fn name(self) -> &'static str;
}

/// A rule that reads a single field of a candidate.
///
/// `Validator::check` asks every rule about every candidate, including one that
/// has already broken an earlier rule on the same field, so a rule must answer for
/// anything the candidate might hold: a missing field included. `ensure_valid`
/// stops at the first rule broken and asks no more, so a rule has no effect but
/// its answer, and does not depend on another having been asked.
#[derive(Debug)]
pub struct FieldRule<T, F, C> {
    /// The field it reads, so that rules reading several fields know it is broken.
    pub field: F,
    /// What it reports when it is broken.
    pub code: C,
    /// Whether the candidate breaks it.
    pub is_broken_by: fn(&T) -> bool,
}

/// A rule that reads several fields, and so needs each of them to be valid.
#[derive(Debug)]
pub struct SpanningRule<T, F: 'static, C> {
    /// The fields it reads.
    pub reads: &'static [F],
    /// What it reports when it is broken.
    pub code: C,
    /// Whether the candidate breaks it.
    pub is_broken_by: fn(&T) -> bool,
}

/// A rule a candidate broke: its code, and the fields it reads. Which field a
/// rule is about is part of the rule, so it is said here, with the rule, and
/// whoever shows it to somebody takes it from here rather than writing it down a
/// second time where it could come to disagree.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Broken<F, C> {
    /// The code of the rule.
    pub code: C,
    /// The fields it reads.
    pub fields: Vec<F>,
}

/// Why a candidate was required to be valid and is not.
///
/// By then an invalid candidate is a mistake in the calling code and not in
/// anything somebody typed, since what they typed was checked first and they were
/// told everything wrong with it. So this names the first rule broken and nothing
/// else: it is likely to be logged, and the candidate may be exactly what
/// somebody typed. Its message is the code.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ValidationError<C> {
    code: C,
}

impl<C: Code> ValidationError<C> {
    /// A refusal for the rule `code`, made where the rule is not a test of the value
    /// but of a lookup: a code that is none of the ones there are.
    #[must_use]
    pub(crate) fn of(code: C) -> Self {
        Self { code }
    }

    /// The code of the first rule the candidate broke.
    #[must_use]
    pub fn code(&self) -> C {
        self.code
    }
}

impl<C: Code> fmt::Display for ValidationError<C> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.code.as_str())
    }
}

impl<C: Code + fmt::Debug> std::error::Error for ValidationError<C> {}

/// The rules for one kind of value, held once.
#[derive(Debug)]
pub struct Validator<T: 'static, F: 'static, C: 'static> {
    fields: &'static [FieldRule<T, F, C>],
    spanning: &'static [SpanningRule<T, F, C>],
}

impl<T: 'static, F: Field + 'static, C: Code + 'static> Validator<T, F, C> {
    /// A validator of these rules, in the order they are declared.
    #[must_use]
    pub const fn new(
        fields: &'static [FieldRule<T, F, C>],
        spanning: &'static [SpanningRule<T, F, C>],
    ) -> Self {
        Self { fields, spanning }
    }

    /// Every rule the candidate breaks, in rule order, each with the fields it
    /// reads. Empty means it is valid.
    ///
    /// Rules that read one field come first, then those that read several, and
    /// one of those is not asked while any field it reads has broken a rule:
    /// comparing a field that is already wrong can only complain a second time
    /// about the same mistake, and point whoever reads it at the wrong field.
    #[must_use]
    pub fn check(&self, candidate: &T) -> Vec<Broken<F, C>> {
        let mut broken = Vec::new();
        let mut broken_fields: Vec<F> = Vec::new();

        for rule in self.fields {
            if (rule.is_broken_by)(candidate) {
                broken.push(Broken {
                    code: rule.code,
                    fields: vec![rule.field],
                });
                broken_fields.push(rule.field);
            }
        }

        for rule in self.spanning {
            if rule.reads.iter().any(|field| broken_fields.contains(field)) {
                continue;
            }
            if (rule.is_broken_by)(candidate) {
                broken.push(Broken {
                    code: rule.code,
                    fields: rule.reads.to_vec(),
                });
            }
        }

        broken
    }

    /// Nothing, or the first rule the candidate breaks.
    ///
    /// It stops at that rule rather than asking `check` for the whole list and
    /// keeping one of it, since this is what every value made from a candidate
    /// goes through, almost always with a candidate that breaks nothing. The
    /// answer is the same: the first rule `check` reports is the first rule on one
    /// field that is broken, and when none is, nothing keeps a rule reading
    /// several fields quiet, so the first of those broken is next.
    ///
    /// # Errors
    ///
    /// The code of the first rule broken.
    pub fn ensure_valid(&self, candidate: &T) -> Result<(), ValidationError<C>> {
        let first_broken = self
            .fields
            .iter()
            .find(|rule| (rule.is_broken_by)(candidate))
            .map(|rule| rule.code)
            .or_else(|| {
                self.spanning
                    .iter()
                    .find(|rule| (rule.is_broken_by)(candidate))
                    .map(|rule| rule.code)
            });
        first_broken.map_or(Ok(()), |code| Err(ValidationError { code }))
    }
}
