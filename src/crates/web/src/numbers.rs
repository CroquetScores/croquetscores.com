//! A whole number written as a reader's language writes it, as the TypeScript site's
//! `Intl.NumberFormat` writes one: its digits grouped as the language groups them, "1,234" in
//! English and "1.234" in German, and in the language's own digits where it has them. Both are
//! made from the same data, Unicode's CLDR, so the two sites write a number alike.

use icu_decimal::input::Decimal;
use icu_decimal::options::DecimalFormatterOptions;
use icu_decimal::{DecimalFormatter, DecimalFormatterPreferences};
use icu_locale::Locale;

/// `number` as the language written as `tag`, a language tag such as `de` or `en-NZ`, writes it.
/// A tag that is not one, or a language with no way of its own, is written as the root writes
/// numbers, as the runtime falls back to it.
#[must_use]
pub fn number_in(number: i64, tag: &str) -> String {
    let formatter = Locale::try_from_str(tag)
        .ok()
        .and_then(|language| {
            DecimalFormatter::try_new((&language).into(), DecimalFormatterOptions::default()).ok()
        })
        .or_else(|| {
            DecimalFormatter::try_new(
                DecimalFormatterPreferences::default(),
                DecimalFormatterOptions::default(),
            )
            .ok()
        });
    match formatter {
        Some(formatter) => formatter.format(&Decimal::from(number)).to_string(),
        None => number.to_string(),
    }
}
