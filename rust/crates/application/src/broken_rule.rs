//! A rule a request broke, as whoever shows it to somebody needs it: its code and the fields it
//! reads, named as the request names them.

use std::borrow::Cow;

use croquetscores_domain::validation::{Broken, Code, Field};

/// A rule broken, by its code, with the names of the fields it reads.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BrokenRule {
    /// The code of the rule.
    pub code: &'static str,
    /// The names of the fields it reads. Most are names a request always has; one that says where
    /// in a list the rule was broken, `rows.3`, say, is made as the list is asked about.
    pub fields: Vec<Cow<'static, str>>,
}

/// The rules a validator of the domain found broken, as the application holds them: the domain's
/// codes and fields are written down as the names they are.
#[must_use]
pub fn from_broken<F: Field, C: Code>(broken: Vec<Broken<F, C>>) -> Vec<BrokenRule> {
    broken
        .into_iter()
        .map(|rule| BrokenRule {
            code: rule.code.as_str(),
            fields: rule
                .fields
                .into_iter()
                .map(|field| Cow::Borrowed(field.name()))
                .collect(),
        })
        .collect()
}
