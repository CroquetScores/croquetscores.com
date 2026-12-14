//! Golf Croquet's and American 6 Wicket's rankings as a spreadsheet of who beat whom, laid out as
//! the old site laid it out and `rankingsWorkbook.ts` lays it out for the TypeScript site, since
//! the rankings officers' own software reads it by position (rankingsWorkbook.feature). It is in
//! English whatever language the reader chose, since the people who read it do not choose it.

use croquetscores_application::operations::tournaments::public_rankings_of_tournament::{
    Rankings, RankingsToRead,
};
use croquetscores_domain::text::Slug;

use crate::numbers::number_in;
use crate::public::plain_rankings::plain_of;
use crate::xlsx::{Cell, xlsx_of};

const MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

#[derive(Clone, Copy, PartialEq, Eq)]
struct Date {
    year: i64,
    month: i64,
    day: i64,
}

fn day_of(written: &str) -> Date {
    let mut parts = written.split('-').map(|part| part.parse().unwrap_or(0));
    Date {
        year: parts.next().unwrap_or(0),
        month: parts.next().unwrap_or(0),
        day: parts.next().unwrap_or(0),
    }
}

fn month_of(day: Date) -> &'static str {
    usize::try_from(day.month - 1)
        .ok()
        .and_then(|at| MONTHS.get(at))
        .copied()
        .unwrap_or("")
}

// "3 October 2026", "3-5 October 2026", "30 September-2 October 2026", or
// "30 December 2026 - 2 January 2027".
fn dates_of(starts: &str, finishes: &str) -> String {
    let (start, finish) = (day_of(starts), day_of(finishes));
    let full = |day: Date| format!("{} {} {}", day.day, month_of(day), day.year);
    if start == finish {
        full(start)
    } else if start.year == finish.year && start.month == finish.month {
        format!("{}-{}", start.day, full(finish))
    } else if start.year == finish.year {
        format!("{} {}-{}", start.day, month_of(start), full(finish))
    } else {
        format!("{} - {}", full(start), full(finish))
    }
}

// A name is cut at its first space: before it the first name, and after it, in capitals, the
// family name, as the old site cut it. A name of one word is a family name with no first name to
// give.
fn names_of(name: &str) -> (String, String) {
    match name.split_once(' ') {
        None => ("Unknown".to_owned(), name.to_uppercase()),
        Some((first, last)) => (first.trim().to_owned(), last.trim().to_uppercase()),
    }
}

// The sheet is named by a slug of the tournament's name, no longer than a sheet may be called.
fn sheet_name_of(name: &str) -> String {
    let cut: String = name.chars().take(31).collect();
    Slug::from_name(&cut).map_or_else(|_| "rankings".to_owned(), |slug| slug.to_string())
}

// The days from the first of March of the year 0 to `day`, by the proleptic Gregorian calendar,
// from which the days between two days are worked out.
fn days_from_civil(day: Date) -> i64 {
    let year = if day.month <= 2 {
        day.year - 1
    } else {
        day.year
    };
    let era = year.div_euclid(400);
    let of_era = year - era * 400;
    let month = (day.month + 9) % 12;
    let of_year = (153 * month + 2) / 5 + day.day - 1;
    let of_era_days = of_era * 365 + of_era / 4 - of_era / 100 + of_year;
    era * 146_097 + of_era_days
}

// A spreadsheet counts a day as the days since 30 December 1899.
fn day_cell(day: &str) -> Cell {
    let since = days_from_civil(day_of(day))
        - days_from_civil(Date {
            year: 1899,
            month: 12,
            day: 30,
        });
    Cell::day(since)
}

/// The spreadsheet of `given`, or nothing where it has no rankings to write. With `with_days` each
/// game's line ends with the day it was added, in column I, which the address "rankings2" asks
/// for; "rankings" never has it, since the officers' software reads that by position.
///
/// # Panics
///
/// Never in practice: only where the fixed patterns it is read with are not patterns.
#[must_use]
pub fn rankings_workbook(given: &RankingsToRead, with_days: bool) -> Option<Vec<u8>> {
    let rankings = plain_of(given);
    let Rankings::Available {
        competitions,
        competition_count,
    } = &rankings.rankings
    else {
        return None;
    };
    let game_count: usize = competitions
        .iter()
        .flat_map(|competition| &competition.results)
        .map(|result| result.games.len())
        .sum();
    let mut rows: Vec<Vec<Cell>> = vec![
        vec![Cell::bold(&rankings.name)],
        vec![Cell::bold(&dates_of(&rankings.starts, &rankings.finishes))],
        vec![Cell::bold(&format!(
            "{} Games",
            number_in(i64::try_from(game_count).unwrap_or(i64::MAX), "en-US")
        ))],
    ];
    let mut number = 0;
    for competition in competitions {
        // Named only where there is more than one to tell apart.
        if *competition_count > 1 {
            rows.push(vec![Cell::bold(&competition.name)]);
        }
        for result in &competition.results {
            let one = names_of(&result.winner);
            let other = names_of(&result.loser);
            for game in &result.games {
                number += 1;
                // A line is the game's own winner and loser, which are not always the match's,
                // and their scores in that order.
                let (winner, loser, winner_score, loser_score) = if game.won_by_winner {
                    (&one, &other, &game.winner_score, &game.loser_score)
                } else {
                    (&other, &one, &game.loser_score, &game.winner_score)
                };
                let mut row = vec![
                    Cell::number(number),
                    Cell::text(&winner.1),
                    Cell::text(&winner.0),
                    Cell::text("beat"),
                    Cell::text(&loser.1),
                    Cell::text(&loser.0),
                    Cell::text(winner_score),
                    Cell::text(loser_score),
                ];
                if with_days {
                    row.push(day_cell(&game.day));
                }
                rows.push(row);
            }
        }
    }
    rows.push(Vec::new());
    rows.push(vec![Cell::text("Tournament winner:")]);
    Some(xlsx_of(&sheet_name_of(&rankings.name), &rows))
}
