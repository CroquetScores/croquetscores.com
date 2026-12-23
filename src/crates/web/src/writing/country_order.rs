//! Where a list of countries to choose from puts each, in the public filter, the admin's
//! filter and the form that makes a tournament, so that the three agree. Most tournaments are
//! played in a few countries, and a list that began at Afghanistan made nearly every reader
//! scroll past a hundred to find theirs.

use std::cmp::Ordering;

/// In this order and not alphabetically, as the countries were asked for.
pub const MOST_PLAYED_IN: [&str; 6] = ["au", "eg", "england", "nz", "es", "us"];

/// The other countries tournaments had been played in as of 2025. Fixed rather than found from
/// the tournaments there are: a list that moved as tournaments were added would put a country
/// in a different place from one visit to the next, and a reader finds a place by remembering
/// where it was.
pub const PLAYED_IN_SINCE_2025: [&str; 17] = [
    "at", "ca", "ch", "cz", "de", "gr", "ie", "lv", "mu", "mx", "nf", "no", "pt", "scotland", "se",
    "wales", "za",
];

/// A country in a list to choose from. Each list holds something of its own beside these, how
/// many tournaments a country has or whether it is the one chosen, so the groups are made of
/// whatever a list holds and it gets back what it gave.
pub trait CountryToChoose {
    /// What the country is found by, the same in every language.
    fn code(&self) -> &str;
    /// What the reader is shown, in the reader's language.
    fn name(&self) -> &str;
}

/// `countries` in up to three groups: the most played in, in their own order; the others played
/// in since 2025; and the rest, the last two in alphabetical order of their names as `by_name`
/// has it, which is the order of the reader's language. A group with no country is left out.
/// Whoever draws the list draws a line between the groups.
///
/// The order is taken and not the language it is of, so that nothing here can fail: what is
/// not a language is refused where the reader's language is read, once, and not by every list
/// of countries a page holds.
pub fn in_country_groups<T: CountryToChoose>(
    countries: Vec<T>,
    by_name: impl Fn(&str, &str) -> Ordering,
) -> Vec<Vec<T>> {
    let place_among =
        |codes: &[&str], country: &T| codes.iter().position(|code| *code == country.code());
    let mut first = Vec::new();
    let mut second = Vec::new();
    let mut third = Vec::new();
    for country in countries {
        if place_among(&MOST_PLAYED_IN, &country).is_some() {
            first.push(country);
        } else if place_among(&PLAYED_IN_SINCE_2025, &country).is_some() {
            second.push(country);
        } else {
            third.push(country);
        }
    }
    first.sort_by_key(|country| place_among(&MOST_PLAYED_IN, country));
    second.sort_by(|one, other| by_name(one.name(), other.name()));
    third.sort_by(|one, other| by_name(one.name(), other.name()));
    [first, second, third]
        .into_iter()
        .filter(|group| !group.is_empty())
        .collect()
}
