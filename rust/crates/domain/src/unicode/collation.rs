//! The order a reader looks for a name in a list in, as the old site's `Intl.Collator("en")`
//! puts it: so that the Åland Islands come among the countries beginning with A rather than
//! after Zimbabwe, as comparing the names character by character would put them.
//!
//! Done by ICU4X, whose English collation is the one the old site's runtime has: every
//! pair of the names the site holds, and 60,000 pairs of strings made to be awkward, were
//! put to both and ordered alike. A later CLDR could differ for a script no name here is
//! written in.

use std::cmp::Ordering;
use std::sync::LazyLock;

use icu_collator::options::CollatorOptions;
use icu_collator::{Collator, CollatorBorrowed, CollatorPreferences};
use icu_locale::locale;

static ENGLISH: LazyLock<CollatorBorrowed<'static>> = LazyLock::new(|| {
    Collator::try_new(
        CollatorPreferences::from(&locale!("en")),
        CollatorOptions::default(),
    )
    .expect("the data for English collation is compiled in")
});

/// How `one` is ordered against `other` in a list of names.
#[must_use]
pub(crate) fn by_name(one: &str, other: &str) -> Ordering {
    ENGLISH.compare(one, other)
}
