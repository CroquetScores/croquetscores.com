//! The order a reader looks for a name in a list in, as an English collation puts it: so
//! that the Åland Islands come among the countries beginning with A rather than after
//! Zimbabwe, as comparing the names character by character would put them.
//!
//! Done by ICU4X's English collation, which was checked against JavaScript's
//! `Intl.Collator("en")`, the order the names were first listed in: every pair of the
//! names the site holds, and 60,000 pairs of strings made to be awkward, were put to both
//! and ordered alike. A later CLDR could differ for a script no name here is written in.

use std::cmp::Ordering;
use std::sync::LazyLock;

use icu_collator::options::CollatorOptions;
use icu_collator::{Collator, CollatorBorrowed, CollatorPreferences};
use icu_locale::{Locale, locale};

static ENGLISH: LazyLock<CollatorBorrowed<'static>> = LazyLock::new(|| {
    Collator::try_new(
        CollatorPreferences::from(&locale!("en")),
        CollatorOptions::default(),
    )
    .expect("the data for English collation is compiled in")
});

/// How `one` is ordered against `other` in a list of names.
///
/// # Panics
///
/// Never in practice: the data for English collation is compiled in.
#[must_use]
pub fn by_name(one: &str, other: &str) -> Ordering {
    ENGLISH.compare(one, other)
}

/// The order names are put in in the language written as `tag`, a language tag such as `sv` or
/// `en-NZ`, as `Intl.Collator(tag)` puts them: "Östersund" after "Zebra" in Swedish and before it
/// in English. A language ICU has no collation of its own for is ordered as the root collation
/// orders it, as the runtime's is.
///
/// # Errors
///
/// Where `tag` is not a language tag, such as `en_NZ`.
pub fn by_name_in(
    tag: &str,
) -> Result<impl Fn(&str, &str) -> Ordering + Send + use<>, NotALanguage> {
    let language = Locale::try_from_str(tag).map_err(|_| NotALanguage)?;
    let collator = Collator::try_new(
        CollatorPreferences::from(&language),
        CollatorOptions::default(),
    )
    .map_err(|_| NotALanguage)?;
    Ok(move |one: &str, other: &str| collator.compare(one, other))
}

/// Why a language tag could not be ordered by: it is not one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NotALanguage;

impl std::fmt::Display for NotALanguage {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("The tag is not one of a language.")
    }
}

impl std::error::Error for NotALanguage {}
