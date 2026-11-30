//! The group a test is played in, as "Group A", as it was typed, trimmed.
//!
//! A group is named by what the manager types, and is often a letter alone, so it is as
//! long as a competition's name may be. A field left blank says the test is in none.

use crate::common::characters_in::characters_in;
use crate::common::slug::Slug;
use crate::common::trim::trim;
use crate::common::validation::{Code, Field, FieldRule, ValidationError, Validator};

const MOST_CHARACTERS: usize = 254;

/// The one thing a group is made of, which its rules read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TestGroupField {
    /// The group.
    Group,
}

impl Field for TestGroupField {
    fn name(self) -> &'static str {
        "group"
    }
}

/// Every rule a test's group can break.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TestGroupCode {
    /// It is longer than 254 characters.
    TooLong,
}

impl Code for TestGroupCode {
    fn as_str(self) -> &'static str {
        match self {
            Self::TooLong => "TestGroup.TooLong",
        }
    }
}

type GroupRule = FieldRule<String, TestGroupField, TestGroupCode>;

static GROUPS: Validator<String, TestGroupField, TestGroupCode> = Validator::new(
    &[GroupRule {
        field: TestGroupField::Group,
        code: TestGroupCode::TooLong,
        is_broken_by: |given| characters_in(given) > MOST_CHARACTERS,
    }],
    &[],
);

/// The group a test is played in.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct TestGroup {
    given: String,
}

impl TestGroup {
    /// `given` with its ends trimmed, or no group where nothing is left: a field left
    /// blank says the test is in none.
    ///
    /// # Errors
    ///
    /// `TestGroup.TooLong` where it is more than 254 characters.
    pub fn from(given: &str) -> Result<Option<Self>, ValidationError<TestGroupCode>> {
        let given = trim(given).to_owned();
        if given.is_empty() {
            return Ok(None);
        }
        GROUPS.ensure_valid(&given)?;
        Ok(Some(Self { given }))
    }

    /// The slug the group's page is found at, made from its name, or nothing where its
    /// name has no letter or digit in it to make one from.
    ///
    /// Asked of the slug itself, so that what has no slug is what a slug says it cannot
    /// be made from, and nothing here can come to disagree with it.
    #[must_use]
    pub fn slug(&self) -> Option<Slug> {
        Slug::from_name(&self.given).ok()
    }

    /// As it was typed, less the whitespace at its ends.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.given
    }
}
