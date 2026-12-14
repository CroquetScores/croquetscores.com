//! A Swiss's grid, as `swiss.ts` is for the TypeScript site: a table as the old site's was, a row
//! for each player ranked, with their games, their wins, the share of their games they have won
//! and their results, each game they played said as the opponent's initial and last name and the
//! margin, as "C. Denny +4" (swiss.feature). What every view of a competition shares is
//! `competition_pages.rs`'s.

use std::collections::HashMap;

use croquetscores_application::operations::tournaments::public_player_of_tournament::GameResult;
use croquetscores_application::operations::tournaments::public_swiss_of_tournament::{
    PlayerOfSwiss, ResultOfSwiss, SwissToRead,
};
use croquetscores_domain::tournaments::value_objects::pair_name::{pair_sides, shares_last_name};

use crate::assets::Assets;
use crate::escape::escape;
use crate::language::Speaking;
use crate::public::tournament_pages::{Marking, PlayerShown, player_shown};

/// A player's name as the old site's results said it: the first letter of their first name and
/// their last name, as "C. Denny", their last name being their last word with a letter in it, so
/// that a number added to tell two players of one name apart, as "Andrew Hobbs (2)", is left out.
/// A player of one such word is that word.
///
/// A doubles pair is each of its players so said, joined by an ampersand, as "T. Murphy & A.
/// Sharpe". Where the pair's name says its last name once, so does the result, as "R. & P.
/// Landrebe", since that is how the pair was named.
#[must_use]
pub fn short_name_of(name: &str) -> String {
    let Some(sides) = pair_sides(name) else {
        return short_name_of_player(name);
    };
    if shares_last_name(&sides) {
        // The first letter in it, as a player's own is found, and not whatever character the side
        // happens to begin with.
        let initial = sides
            .0
            .chars()
            .find(|letter| letter.is_alphabetic())
            .map_or_else(|| sides.0.clone(), String::from);
        return format!("{initial}. & {}", short_name_of_player(&sides.1));
    }
    format!(
        "{} & {}",
        short_name_of_player(&sides.0),
        short_name_of_player(&sides.1)
    )
}

fn short_name_of_player(name: &str) -> String {
    let words: Vec<&str> = name
        .split_whitespace()
        .filter(|word| word.chars().any(char::is_alphabetic))
        .collect();
    match (words.first(), words.last()) {
        (Some(first), Some(last)) if words.len() > 1 => {
            let initial: String = first.chars().take(1).collect();
            format!("{initial}. {last}")
        }
        (Some(first), _) => (*first).to_owned(),
        _ => name.to_owned(),
    }
}

// A margin as the old site wrote it: a plus for a game won, a minus for one lost, and none for one
// drawn.
fn margin_of(margin: i64) -> String {
    if margin > 0 {
        format!("+{margin}")
    } else {
        margin.to_string()
    }
}

// A result, said as the old site said it, with the opponent's whole name for whatever reads the
// page aloud, and marked won, lost or drawn by its class as well as by the sign of its margin. The
// game's peeling follows the margin, as "+9tp". In an Advantage Swiss the margin is of percentage
// points and says so, as "+20%", with no peeling: what follows an Advantage score's number is its
// hoops and target, which are not the scorer's own mark to be passed on. A withdrawn game is
// struck through, and said to be withdrawn, since it counts for nothing.
fn result_shown(result: &ResultOfSwiss, advantage: bool, speaking: &Speaking<'_>) -> String {
    let marked = if result.withdrawn {
        " data-withdrawn"
    } else {
        ""
    };
    let said = if result.withdrawn {
        format!(
            r#" <span class="swiss-result-withdrawn visually-hidden">{}</span>"#,
            escape(&speaking.say("block.gameWithdrawn", &HashMap::new()))
        )
    } else {
        String::new()
    };
    let outcome = match result.outcome {
        GameResult::Won => "won",
        GameResult::Lost => "lost",
        GameResult::Drawn => "drawn",
    };
    let margin = if advantage {
        format!("{}%", margin_of(result.margin))
    } else {
        format!("{}{}", margin_of(result.margin), result.peeling)
    };
    format!(
        r#"<span class="swiss-result swiss-{outcome}"{marked}><span class="swiss-result-opponent"><span aria-hidden="true">{}</span><span class="visually-hidden">{}</span></span> <span class="swiss-margin">{}</span>{said}</span>"#,
        escape(&short_name_of(&result.opponent_name)),
        escape(&result.opponent_name),
        escape(&margin)
    )
}

// The share of the games they have played that a player has won, to one decimal place, as
// "66.7%", or nothing where they have played none. Rounded half up, as the TypeScript site's
// `toFixed` rounds a share that falls halfway, as one game won of sixteen does.
fn share_of(player: &PlayerOfSwiss) -> String {
    if player.games_played <= 0 {
        return String::new();
    }
    let (won, games) = (player.games_won, player.games_played);
    let tenths = (2000 * won + games) / (2 * games);
    format!("{}.{}%", tenths / 10, tenths % 10)
}

// A number beside each player, with the words it is headed by.
struct Column {
    word: &'static str,
    of: fn(&PlayerOfSwiss) -> String,
}

const COLUMNS: &[Column] = &[
    Column {
        word: "swiss.games",
        of: |player| player.games_played.to_string(),
    },
    Column {
        word: "swiss.wins",
        of: |player| {
            if player.games_played == 0 {
                String::new()
            } else {
                player.games_won.to_string()
            }
        },
    },
    Column {
        word: "swiss.winShare",
        of: share_of,
    },
];

/// The Swiss's players ranked, in a table, with their results where `with_results` says, as the
/// grid has them and the summary has not.
///
/// # Panics
///
/// Where the reader's language, and the one it falls back to, have no words for a key it says, as
/// `Speaking::say` does, or a file it names is not among the site's, as `Assets::url` does. Where
/// the domain's list of flags is at fault, as `Flags::there_are` says, which is never so in
/// practice.
#[must_use]
pub fn swiss_table(
    asked: &SwissToRead,
    with_results: bool,
    speaking: &Speaking<'_>,
    assets: &Assets,
) -> String {
    let nothing = HashMap::new();
    let say = |key: &str| speaking.say(key, &nothing);
    let rows: Vec<String> = asked
        .ranked
        .iter()
        .filter_map(|id| asked.players.iter().find(|player| &player.id == id))
        .map(|player| {
            let withdrawn = if player.withdrawn {
                format!(
                    r#" <span class="swiss-withdrawn">{}</span>"#,
                    escape(&say("block.withdrawn"))
                )
            } else {
                String::new()
            };
            let results = if with_results {
                let each: Vec<String> = player
                    .results
                    .iter()
                    .map(|result| result_shown(result, asked.swiss.advantage, speaking))
                    .collect();
                format!(
                    "\n                <td class=\"swiss-results\">{}</td>",
                    each.join(", ")
                )
            } else {
                String::new()
            };
            let href = format!("/{}", player.player.address);
            let shown = player_shown(
                PlayerShown::from(&player.player),
                "player",
                speaking,
                assets,
                Marking {
                    href: Some(&href),
                    withdrawn: player.withdrawn,
                    after: &withdrawn,
                },
            );
            let totals: Vec<String> = COLUMNS
                .iter()
                .map(|column| {
                    format!(
                        r#"                <td class="swiss-total">{}</td>"#,
                        escape(&(column.of)(player))
                    )
                })
                .collect();
            format!(
                r#"              <tr>
                <th scope="row" class="swiss-player">{shown}</th>
{}{results}
              </tr>"#,
                totals.join("\n")
            )
        })
        .collect();
    let headings: Vec<String> = COLUMNS
        .iter()
        .map(|column| column.word)
        .chain(with_results.then_some("swiss.results"))
        .map(|word| {
            format!(
                r#"                <th scope="col" class="swiss-heading">{}</th>"#,
                escape(&say(word))
            )
        })
        .collect();
    format!(
        r#"          <div class="swiss-scroll" role="region" aria-labelledby="competition-heading" tabindex="0">
          <table class="swiss-table">
            <thead>
              <tr>
                <td class="swiss-corner"></td>
{}
              </tr>
            </thead>
            <tbody>
{}
            </tbody>
          </table>
          </div>"#,
        headings.join("\n"),
        rows.join("\n")
    )
}
