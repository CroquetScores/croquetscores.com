//! A test's grid, as `test.ts` is for the TypeScript site (test.feature), drawn as the old site
//! drew it: what each match is the best of, then a table headed by the two teams by their names,
//! the first on the left and each over its own side, a row for each match played in the order it
//! began, the first team's player on the left and the second's on the right with the match's games
//! between them, and beneath the matches each team's games and hoops on its own side. What every
//! view of a competition shares is `competition_pages.rs`'s.

use std::collections::HashMap;
use std::fmt::Write as _;

use croquetscores_application::operations::tournaments::public_test_of_tournament::{
    GameOfTestMatch, MatchOfTest, TeamOfTest, TestToRead,
};

use crate::escape::escape;
use crate::language::Speaking;
use crate::numbers::number_in;

// One side's score in a game, marked as won by more than its colour where it won: a word said
// aloud, and a weight.
fn score_of(game: &GameOfTestMatch, side: usize, speaking: &Speaking<'_>) -> String {
    let won = game.winner == Some(side);
    let said = if won {
        format!(
            r#" <span class="visually-hidden">{}</span>"#,
            escape(&speaking.say("block.won", &HashMap::new()))
        )
    } else {
        String::new()
    };
    format!(
        r#"<span class="test-score{}">{}</span>{said}"#,
        if won { " test-won" } else { "" },
        escape(&game.scores[side])
    )
}

fn match_row(played: &MatchOfTest, speaking: &Speaking<'_>) -> String {
    let games = played.games.iter().fold(String::new(), |mut games, game| {
        let _ = write!(
            games,
            r#"<span class="test-game">{} - {}</span>"#,
            score_of(game, 0, speaking),
            score_of(game, 1, speaking)
        );
        games
    });
    format!(
        r#"              <tr class="test-match">
                <td class="test-side">{}</td>
                <td class="test-games">{games}</td>
                <td class="test-side">{}</td>
              </tr>"#,
        escape(&played.sides[0]),
        escape(&played.sides[1])
    )
}

// A total beneath the matches, with the words it is headed by.
struct Total {
    word: &'static str,
    of: fn(&TeamOfTest) -> i64,
}

/// A test's grid, which shows no flag and so needs no assets.
///
/// # Panics
///
/// Where the reader's language, and the one it falls back to, have no words for a key it says, as
/// `Speaking::say` does.
#[must_use]
pub fn test_grid(asked: &TestToRead, speaking: &Speaking<'_>) -> String {
    let nothing = HashMap::new();
    let say = |key: &str| speaking.say(key, &nothing);
    let [first, second] = &asked.test.teams;
    let mut totals = Vec::new();
    // A match the best of 1 is its one game, so its matches would only say its games again.
    if asked.test.best_of > 1 {
        totals.push(Total {
            word: "test.matches",
            of: |team| i64::try_from(team.matches).unwrap_or(i64::MAX),
        });
    }
    totals.push(Total {
        word: "test.games",
        of: |team| i64::try_from(team.games).unwrap_or(i64::MAX),
    });
    totals.push(Total {
        word: "test.hoops",
        of: |team| i64::try_from(team.hoops).unwrap_or(i64::MAX),
    });
    let language = speaking.language.tag;
    let footed: Vec<String> = totals
        .iter()
        .map(|total| {
            format!(
                r#"              <tr class="test-total">
                <td class="test-total-number">{}</td>
                <th scope="row" class="test-total-name">{}</th>
                <td class="test-total-number">{}</td>
              </tr>"#,
                escape(&number_in((total.of)(first), language)),
                escape(&say(total.word)),
                escape(&number_in((total.of)(second), language)),
            )
        })
        .collect();
    let rows: Vec<String> = asked
        .matches
        .iter()
        .map(|played| match_row(played, speaking))
        .collect();
    let count = asked.test.best_of.to_string();
    format!(
        r#"          <p class="test-best-of">{}</p>
          <div class="test-scroll" role="region" aria-labelledby="competition-heading" tabindex="0">
          <table class="test-matches">
            <thead>
              <tr>
                <th scope="col" class="test-team">{}</th>
                <th scope="col" class="test-vs">{}</th>
                <th scope="col" class="test-team">{}</th>
              </tr>
            </thead>
            <tbody>
{}
            </tbody>
            <tfoot>
{}
            </tfoot>
          </table>
          </div>"#,
        escape(&speaking.say("test.bestOf", &HashMap::from([("count", count.as_str())]))),
        escape(&first.name),
        escape(&say("test.vs")),
        escape(&second.name),
        rows.join("\n"),
        footed.join("\n"),
    )
}
