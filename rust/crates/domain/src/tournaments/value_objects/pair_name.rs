//! What a doubles pair is called.

use unicode_normalization::UnicodeNormalization;

use crate::common::trim::{is_whitespace, trim};
use crate::common::unicode::case::lowercase;

// The small words that belong to a last name when they come before it, as in "van der
// Berg" and "de la Cruz", so that what is left is the first names.
const PARTICLES: [&str; 14] = [
    "van", "von", "der", "den", "de", "del", "della", "di", "da", "du", "la", "le", "ter", "ten",
];

// A generation said after a last name, which is part of it: "Smith Jr" is not "Smith",
// and two people who are both "Jr" do not share a last name by it.
const GENERATIONS: [&str; 7] = ["jr", "jr.", "sr", "sr.", "ii", "iii", "iv"];

fn is_generation(word: &str) -> bool {
    GENERATIONS.contains(&lowercase(word).as_str())
}

fn is_particle(word: &str) -> bool {
    PARTICLES.contains(&lowercase(word).as_str())
}

// Where the last name begins in the words of a name: the last word, with a generation
// after it and the small words before it, and always after the first word, which is a
// first name however small a word it is.
fn last_name_start(words: &[&str]) -> usize {
    let mut at = words.len() - 1;
    if at > 1 && is_generation(words[at]) {
        at -= 1;
    }
    while at > 1 && is_particle(words[at - 1]) {
        at -= 1;
    }
    at
}

// The words of a name, which is split where whitespace is, as the old site's `\s+` has it.
fn words_of(name: &str) -> Vec<&str> {
    if name.is_empty() {
        return vec![name];
    }
    name.split(is_whitespace)
        .filter(|word| !word.is_empty())
        .collect()
}

struct Parts<'a> {
    name: &'a str,
    first: String,
    last: Option<String>,
}

// A name is split into its first names and its last name. A name of one word has no last
// name, which is not the same as an empty one, so that two such names are never taken to
// share it.
fn parts(written: &str) -> Parts<'_> {
    let name = trim(written);
    let words = words_of(name);
    if words.len() == 1 {
        return Parts {
            name,
            first: name.to_owned(),
            last: None,
        };
    }
    let at = last_name_start(&words);
    // A generation alone is no last name: it says whose son, and not whose family.
    if at == words.len() - 1 && is_generation(words[at]) {
        return Parts {
            name,
            first: name.to_owned(),
            last: None,
        };
    }
    Parts {
        name,
        first: words[..at].join(" "),
        last: Some(words[at..].join(" ")),
    }
}

// Lowered without regard to the host's locale, which would make one name two in Turkish,
// and composed so that an accent typed either way is the same letter.
fn comparable(name: &str) -> String {
    lowercase(name).nfc().collect()
}

fn same_last_name(one: &str, other: &str) -> bool {
    comparable(one) == comparable(other)
}

// Where a delimiter between the two sides of a pair's name begins at `at`, the place it
// ends. People write a pair with "&", with "/", with "+" and with the word "and", and mean
// the same pair by each, with any spaces about it. "and" must stand alone between spaces,
// so that it is not found inside a name such as "Anderson". The first way of writing it
// that fits is the one taken, as the old site's pattern takes it.
fn delimiter_at(text: &str, at: usize) -> Option<usize> {
    let after_spaces = |from: usize| {
        from + text[from..]
            .chars()
            .take_while(|character| is_whitespace(*character))
            .map(char::len_utf8)
            .sum::<usize>()
    };
    let spaced = after_spaces(at);
    for mark in ['&', '/', '+'] {
        if text[spaced..].starts_with(mark) {
            return Some(after_spaces(spaced + mark.len_utf8()));
        }
    }
    // "and", in any case, between spaces that are at least one on either side.
    let word = text.get(spaced..spaced + 3)?;
    let ends = after_spaces(spaced + 3);
    (spaced > at && word.eq_ignore_ascii_case("and") && ends > spaced + 3).then_some(ends)
}

fn split_pair(name: &str) -> Vec<&str> {
    let mut sides = Vec::new();
    let mut start = 0;
    let mut at = 0;
    while at < name.len() {
        if let Some(end) = delimiter_at(name, at) {
            sides.push(&name[start..at]);
            start = end;
            at = end;
        } else {
            at += name[at..].chars().next().map_or(1, char::len_utf8);
        }
    }
    sides.push(&name[start..]);
    sides
}

// Spaces about and within a side, tidied: the ends taken off, and every run in it one space.
fn tidied(side: &str) -> String {
    let mut tidy = String::new();
    let mut in_space = false;
    for character in trim(side).chars() {
        if is_whitespace(character) {
            if !in_space {
                tidy.push(' ');
            }
            in_space = true;
        } else {
            tidy.push(character);
            in_space = false;
        }
    }
    tidy
}

/// The two sides of a pair's name as they were written, with the spaces around and within
/// them tidied, or nothing where the name is not a pair's: no delimiter, or more than one,
/// or nothing on a side of it. A first side of one word with a second side that has a last
/// name is a pair that said its last name once, which is how a reader of the sides tells
/// it.
#[must_use]
pub fn pair_sides(name: &str) -> Option<(String, String)> {
    let mut sides = split_pair(name).into_iter().map(tidied);
    let (first, second) = (sides.next()?, sides.next()?);
    (sides.next().is_none() && !first.is_empty() && !second.is_empty()).then_some((first, second))
}

/// Whether a pair's name, as [`pair_sides`] gave it, says its last name once, after both
/// first names, as "Rosie & Pete Landrebe" does: the first side is one word and the second
/// has a last name, which is then the first's too.
#[must_use]
pub fn shares_last_name(sides: &(String, String)) -> bool {
    !sides.0.contains(' ') && parts(&sides.1).last.is_some()
}

/// The two players a pair's name was made from, as [`pair_name`] made it, or nothing where
/// the name is not a pair's: no delimiter, or more than one, or nothing on a side of it.
///
/// A first of one word is given the last name of the second, since that is what
/// [`pair_name`] leaves off when both have the same one. A first of several words is left
/// as it is: "Mary Jane & Tom Smith" might be Mary Jane Smith and Tom Smith, or Mary Jane
/// and Tom Smith, and nothing in the name says which, where guessing wrong would join two
/// pairs that are not one.
#[must_use]
pub fn pair_members(name: &str) -> Option<(String, String)> {
    let sides = pair_sides(name)?;
    if shares_last_name(&sides) {
        let last = parts(&sides.1).last?;
        Some((format!("{} {last}", sides.0), sides.1))
    } else {
        Some(sides)
    }
}

/// The name of the pair made of the players called `first` and `second`, in that order:
/// "Sam Someone & Alex Another", or where both have the same last name, "Peter & Rosie
/// Landrebe", with the last name of the second, as it was written there.
#[must_use]
pub fn pair_name(first: &str, second: &str) -> String {
    let one = parts(first);
    let other = parts(second);
    match (&one.last, &other.last) {
        (Some(one_last), Some(other_last)) if same_last_name(one_last, other_last) => {
            format!("{} & {} {other_last}", one.first, other.first)
        }
        _ => format!("{} & {}", one.name, other.name),
    }
}
