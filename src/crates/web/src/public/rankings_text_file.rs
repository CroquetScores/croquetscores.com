//! Association Croquet's rankings as a text file of who beat whom, in the format the world
//! rankings' software reads, as the old site wrote it and `rankingsTextFile.ts` writes it for the
//! TypeScript site (rankingsTextFile.feature). It is in English whatever language the reader
//! chose, and plain ASCII, since that is all the software reads.

use std::collections::HashMap;
use std::fmt::Write as _;

use croquetscores_application::operations::tournaments::public_rankings_of_tournament::{
    CompetitionOfRanking, Rankings, RankingsToRead, ResultOfRanking, WinnerOfRanking,
};

use crate::public::plain_rankings::plain_of;

// A day written as "2026-10-03", as its year, month and day.
fn day_of(written: &str) -> (i64, i64, i64) {
    let mut parts = written.split('-').map(|part| part.parse().unwrap_or(0));
    (
        parts.next().unwrap_or(0),
        parts.next().unwrap_or(0),
        parts.next().unwrap_or(0),
    )
}

// "3.10.26", "3-5.10.26", "30.9-2.10.26" or "30.12.26-2.1.27": the days, said as short as is
// clear. A tournament of one day is dated by that day, as the world rankings' own lists date one,
// and not as a range of "3-3".
fn when_of(starts: &str, finishes: &str) -> String {
    let (start_year, start_month, start_day) = day_of(starts);
    let (year, month, day) = day_of(finishes);
    let short = |value: i64| format!("{:02}", value % 100);
    let finish = format!("{day}.{month}.{}", short(year));
    if starts == finishes {
        finish
    } else if start_year == year && start_month == month {
        format!("{start_day}-{finish}")
    } else if start_year == year {
        format!("{start_day}.{start_month}-{finish}")
    } else {
        format!("{start_day}.{start_month}.{}-{finish}", short(start_year))
    }
}

// A score's hoops are the number it begins with, and its peeling is whatever follows, as "tp" in
// "26tp".
fn parts_of(score: &str) -> (i64, &str) {
    let trimmed = score.trim_start();
    let digits = trimmed
        .find(|letter: char| !letter.is_ascii_digit())
        .unwrap_or(trimmed.len());
    if digits == 0 {
        return (0, score.trim());
    }
    (
        trimmed[..digits].parse().unwrap_or(0),
        trimmed[digits..].trim(),
    )
}

// The winner's hoops less the loser's, with a plus where the winner scored more, then the
// winner's peeling and the loser's.
fn score_of(winner_score: &str, loser_score: &str) -> String {
    let (winner, winner_peeling) = parts_of(winner_score);
    let (loser, loser_peeling) = parts_of(loser_score);
    let plus = if winner > loser { "+" } else { "" };
    format!("{plus}{}{winner_peeling}{loser_peeling}", winner - loser)
}

// Matches where any of its results is of more than one game, which only a knockout's are, and
// single games otherwise.
fn type_of(results: &[ResultOfRanking]) -> &'static str {
    if results.iter().any(|result| result.games.len() > 1) {
        "match"
    } else {
        "single"
    }
}

// A guess, as the old site's own code said, which the manager corrects: in a competition of
// matches the winner of the last, in a block the player it places first, which its competition
// says, and in any other of single games whoever has won strictly more than anybody else. Nobody
// in a tournament played by teams, where a test is won by a team and the best of its players is
// no winner of it (rankingsTextFile.feature).
fn winner_of(competition: &CompetitionOfRanking, kind: &str, played_by_teams: bool) -> String {
    if played_by_teams {
        return String::new();
    }
    match &competition.winner {
        WinnerOfRanking::Player(winner) => return winner.clone(),
        WinnerOfRanking::Nobody => return String::new(),
        WinnerOfRanking::NotPlaced => {}
    }
    let results = &competition.results;
    if kind == "match" {
        return results
            .last()
            .map_or_default(|result| result.winner.clone());
    }
    // Counted in the order each first won, so that of two level the one first to win is first,
    // as a JavaScript map keeps them.
    let mut wins: Vec<(&str, usize)> = Vec::new();
    let mut at: HashMap<&str, usize> = HashMap::new();
    for result in results {
        let place = *at.entry(&result.winner).or_insert_with(|| {
            wins.push((&result.winner, 0));
            wins.len() - 1
        });
        wins[place].1 += 1;
    }
    wins.sort_by_key(|&(_, count)| std::cmp::Reverse(count));
    match (wins.first(), wins.get(1)) {
        (Some(first), None) => first.0.to_owned(),
        (Some(first), Some(second)) if first.1 > second.1 => first.0.to_owned(),
        _ => String::new(),
    }
}

fn block_of(
    rankings: &RankingsToRead,
    competition: &CompetitionOfRanking,
    several: bool,
) -> Vec<String> {
    let results = &competition.results;
    let kind = type_of(results);
    let winners = results
        .iter()
        .map(|result| result.winner.len())
        .max()
        .unwrap_or(0);
    let losers = results
        .iter()
        .map(|result| result.loser.len())
        .max()
        .unwrap_or(0);
    let mut lines = vec![
        format!(
            "Event {}{}",
            rankings.name,
            if several {
                format!(" {}", competition.name)
            } else {
                String::new()
            }
        ),
        format!("Date {}", when_of(&rankings.starts, &rankings.finishes)),
        format!(
            "Winner {}",
            winner_of(competition, kind, rankings.played_by_teams)
        ),
        format!("Type {kind}"),
        format!("Country {}", rankings.country),
        "Order firstname".to_owned(),
        String::new(),
    ];
    for (at, result) in results.iter().enumerate() {
        let scores: Vec<String> = result
            .games
            .iter()
            .map(|game| score_of(&game.winner_score, &game.loser_score))
            .collect();
        lines.push(format!(
            "{:>2} {:<winners$} beat {:<losers$} {}",
            at + 1,
            result.winner,
            result.loser,
            scores.join(", ")
        ));
    }
    lines.push("End".to_owned());
    lines
}

/// The text file of `given`, or nothing where it has no rankings to write.
///
/// # Panics
///
/// Never in practice: only where the fixed patterns it is read with are not patterns.
#[must_use]
pub fn rankings_text_file(given: &RankingsToRead) -> Option<String> {
    let rankings = plain_of(given);
    let Rankings::Available {
        competitions,
        competition_count,
    } = &rankings.rankings
    else {
        return None;
    };
    let several = *competition_count > 1;
    let mut lines: Vec<String> = Vec::new();
    for (at, competition) in competitions.iter().enumerate() {
        if at > 0 {
            lines.push(String::new());
        }
        lines.extend(block_of(&rankings, competition, several));
    }
    Some(lines.iter().fold(String::new(), |mut text, line| {
        let _ = write!(text, "{line}\r\n");
        text
    }))
}
