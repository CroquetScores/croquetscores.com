//! Names as the world rankings' own list writes them, for both of the files the site sends the
//! rankings officers, as `plainRankings.ts` writes them for the TypeScript site
//! (rankingsTextFile.feature, rankingsWorkbook.feature). It is shared so that what is fixed for one
//! is fixed for the other.

use std::sync::LazyLock;

use croquetscores_application::operations::tournaments::public_rankings_of_tournament::{
    Rankings, RankingsToRead, WinnerOfRanking,
};
use regex::Regex;
use unicode_normalization::UnicodeNormalization;
use unicode_properties::{GeneralCategoryGroup, UnicodeGeneralCategory};

// A picture, as a flag or a ball a manager puts in a name, and what joins or dresses one.
static PICTURES: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\p{Extended_Pictographic}|\p{Regional_Indicator}|\u{200d}|\u{fe0f}|\u{20e3}")
        .expect("The pattern of pictures is a pattern.")
});

static SPACES: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(" {2,}").expect("The pattern of spaces is a pattern."));

// Letters that carry no accent to take off, with the plain letters the world rankings' own names
// for them use.
fn plain_letter(letter: char) -> Option<&'static str> {
    Some(match letter {
        'ø' => "o",
        'Ø' => "O",
        'ł' => "l",
        'Ł' => "L",
        'đ' | 'ð' => "d",
        'Đ' | 'Ð' => "D",
        'ß' => "ss",
        'æ' => "ae",
        'Æ' => "AE",
        'œ' => "oe",
        'Œ' => "OE",
        _ => return None,
    })
}

/// `text` as the world rankings' software reads it: what it cannot read is written as the plain
/// letter where there is one, as "é" is "e", and as "?" where there is not. Marks people type for
/// an apostrophe are one, since a "?" in "O?Byrne" matches nobody in the rankings' own list. A
/// picture, as a flag or a ball a manager puts in a name, is left out rather than written as "?",
/// with the space beside it where it leaves two, since it is no part of the name the rankings would
/// look for.
///
/// # Panics
///
/// Never in practice: only where the fixed patterns it is read with are not patterns.
#[must_use]
pub fn ascii_of(text: &str) -> String {
    let apostrophes: String = text
        .chars()
        .map(|letter| match letter {
            '\u{2018}' | '\u{2019}' | '\u{02bc}' | '\u{2032}' | '\u{00b4}' | '`' => '\'',
            other => other,
        })
        .collect();
    let without_pictures = PICTURES.replace_all(&apostrophes, "");
    let mut plain = String::new();
    for letter in without_pictures.chars() {
        match plain_letter(letter) {
            Some(letters) => plain.push_str(letters),
            None => plain.push(letter),
        }
    }
    let written: String = plain
        .nfd()
        .filter(|letter| letter.general_category_group() != GeneralCategoryGroup::Mark)
        .map(|letter| {
            if letter.is_ascii() {
                letter.to_string()
            } else {
                // A "?" for each half of a letter written as two, as the TypeScript site, which
                // counts by those halves, writes it.
                "?".repeat(letter.len_utf16())
            }
        })
        .collect();
    SPACES.replace_all(&written, " ").trim().to_owned()
}

/// `rankings` with each name made plain, before the lines are laid out, so that the padding that
/// lines the results up is of the names as they are written.
///
/// # Panics
///
/// Never in practice: only where the fixed patterns it is read with are not patterns.
#[must_use]
pub fn plain_of(rankings: &RankingsToRead) -> RankingsToRead {
    let mut plain = rankings.clone();
    plain.name = ascii_of(&rankings.name);
    plain.country = ascii_of(&rankings.country);
    if let Rankings::Available { competitions, .. } = &mut plain.rankings {
        for competition in competitions {
            competition.name = ascii_of(&competition.name);
            if let WinnerOfRanking::Player(winner) = &mut competition.winner {
                *winner = ascii_of(winner);
            }
            for result in &mut competition.results {
                result.winner = ascii_of(&result.winner);
                result.loser = ascii_of(&result.loser);
            }
        }
    }
    plain
}
