//! A knockout's grid and its summary, as `knockout.ts` and `knockoutSummary.ts` are for the
//! TypeScript site (knockout.feature, knockoutSummary.feature).
//!
//! The grid is the draw drawn out as the old site drew it, a column for each round, first round
//! first, each headed by the round's name for whatever reads the page aloud, though not shown, as
//! the old site showed none. A round's matches are in the order of the draw, each its two sides one
//! above the other with a cell for each game the match is the best of, and each two whose winners
//! meet next bracketed together by a line that leads on to that match. Above each round's matches
//! is what they are the best of. Every round's column is as tall as the first's and gives each pair
//! an equal share of it, so that a later round's match stands level with the gap between the two
//! before it, with nothing to measure.
//!
//! While there is more of the grid to the right than shows, an arrow halfway down its right edge
//! says so, and once it is scrolled from its start, one halfway down its left edge leads back.
//! They need no scripting: each leads to a round, the final or the first, and following a link to
//! part of a page scrolls whatever holds it to bring it into view. Whether there is more either way
//! is the stylesheet's to know. The same two stand above the grid and below it as well, since
//! halfway down a grid of many rounds can be out of the window.
//!
//! The summary, the view for a phone, has the rounds one beneath another rather than side by side,
//! each headed by its name and what its matches are the best of, and each match drawn as the grid
//! draws it. A match whose sides are not yet both known is not listed, since there is nothing yet
//! to say of it, nor is a round with no such match; the grid shows where they will be.
//!
//! What every view of a competition shares is `competition_pages.rs`'s.

use std::collections::HashMap;
use std::fmt::Write as _;

use croquetscores_application::operations::tournaments::public_knockout_of_tournament::{
    KnockoutToRead, MatchOfKnockout, RoundOfKnockout, SideOfKnockout,
};

use crate::assets::Assets;
use crate::escape::escape;
use crate::language::Speaking;
use crate::public::tournament_pages::{Marking, player_shown};

/// The name of the round at `at`, the first being 0, of a knockout of `rounds` rounds, as the old
/// site named them: counted back from the last, the Final, the Semi Finals and the Quarter Finals,
/// and any before those counted on from the first.
///
/// # Panics
///
/// Where the reader's language, and the one it falls back to, have no words for a key it says, as
/// `Speaking::say` does.
#[must_use]
pub fn round_name(at: usize, rounds: usize, speaking: &Speaking<'_>) -> String {
    let nothing = HashMap::new();
    match rounds.saturating_sub(1).saturating_sub(at) {
        0 => speaking.say("knockout.round.final", &nothing),
        1 => speaking.say("knockout.round.semis", &nothing),
        2 => speaking.say("knockout.round.quarters", &nothing),
        _ => {
            let number = (at + 1).to_string();
            speaking.say(
                "knockout.round.number",
                &HashMap::from([("number", number.as_str())]),
            )
        }
    }
}

// Who a side is: a player as the tournament's other pages show one, saying so where they have
// withdrawn; a bye, said as one; or nothing, where the place is not yet known or nobody was
// entered in it.
fn side_named(side: &SideOfKnockout, speaking: &Speaking<'_>, assets: &Assets) -> String {
    let nothing = HashMap::new();
    match side {
        SideOfKnockout::Player(entered) => {
            let withdrawn = if entered.withdrawn {
                format!(
                    r#" <span class="knockout-withdrawn">{}</span>"#,
                    escape(&speaking.say("block.withdrawn", &nothing))
                )
            } else {
                String::new()
            };
            let href = format!("/{}", entered.player.address);
            player_shown(
                (&entered.player).into(),
                "player",
                speaking,
                assets,
                Marking {
                    href: Some(&href),
                    withdrawn: entered.withdrawn,
                    after: &withdrawn,
                },
            )
        }
        SideOfKnockout::Bye => format!(
            r#"<span class="knockout-bye">{}</span>"#,
            escape(&speaking.say("knockout.bye", &nothing))
        ),
        SideOfKnockout::Empty | SideOfKnockout::NotYetKnown => String::new(),
    }
}

// Whether a side is known: a player or a bye.
fn is_known(side: &SideOfKnockout) -> bool {
    matches!(side, SideOfKnockout::Player(_) | SideOfKnockout::Bye)
}

// The side at `which` of `played`, on a row of its own: who it is, then its score in each game the
// match is the best of, marked won or lost for it by more than its colour, and empty for a game not
// played. A withdrawn player's scores are struck through with their name, as a block's are.
fn side_row(
    played: &MatchOfKnockout,
    which: usize,
    best_of: u32,
    speaking: &Speaking<'_>,
    assets: &Assets,
) -> String {
    let side = &played.sides[which];
    let struck = match side {
        SideOfKnockout::Player(entered) if entered.withdrawn => " data-withdrawn",
        _ => "",
    };
    let mut cells = String::new();
    for at in 0..best_of as usize {
        match played.games.get(at) {
            None => {
                let _ = write!(cells, r#"<td class="knockout-score"{struck}></td>"#);
            }
            Some(game) => {
                let result = if game.winner == which { "won" } else { "lost" };
                let _ = write!(
                    cells,
                    r#"<td class="knockout-score"{struck}><span class="knockout-{result}"><span class="knockout-points">{}</span> <span class="visually-hidden">{}</span></span></td>"#,
                    escape(&game.scores[which]),
                    escape(&speaking.say(&format!("block.{result}"), &HashMap::new()))
                );
            }
        }
    }
    format!(
        r#"<tr class="knockout-side{}"><th scope="row" class="knockout-name">{}</th>{cells}</tr>"#,
        if is_known(side) {
            ""
        } else {
            " knockout-side-unknown"
        },
        side_named(side, speaking, assets)
    )
}

/// A match as the grid and the summary draw it: its two sides, one above the other.
///
/// # Panics
///
/// Where the reader's language, and the one it falls back to, have no words for a key it says, as
/// `Speaking::say` does, or a file it names is not among the site's, as `Assets::url` does. Where
/// the domain's list of flags is at fault, as `Flags::there_are` says, which is never so in
/// practice.
#[must_use]
pub fn match_shown(
    played: &MatchOfKnockout,
    best_of: u32,
    speaking: &Speaking<'_>,
    assets: &Assets,
) -> String {
    format!(
        "<table class=\"knockout-match\"><tbody>\n{}\n{}\n</tbody></table>",
        side_row(played, 0, best_of, speaking, assets),
        side_row(played, 1, best_of, speaking, assets)
    )
}

// What a round's matches are the best of.
fn best_of_said(round: &RoundOfKnockout, speaking: &Speaking<'_>) -> String {
    let count = round.best_of.to_string();
    escape(&speaking.say(
        "knockout.bestOf",
        &HashMap::from([("count", count.as_str())]),
    ))
}

// The first round is the arrows' way back and the final their way on. Each is named on a part of
// its own, the first on its round and the final on its matches, since a knockout of one round has
// its first round for its final, and one part can have but one name. A round's matches are drawn
// two by two, as the old site joined them: the two whose winners meet in the next round, which a
// line brackets together. The final is a pair of one, since nothing follows it.
fn round_shown(
    round: &RoundOfKnockout,
    at: usize,
    rounds: usize,
    speaking: &Speaking<'_>,
    assets: &Assets,
) -> String {
    let pairs: Vec<String> = round
        .matches
        .chunks(2)
        .map(|pair| {
            format!(
                r#"<div class="knockout-pair{}">{}</div>"#,
                if pair.len() == 1 {
                    " knockout-pair-alone"
                } else {
                    ""
                },
                pair.iter()
                    .map(|played| match_shown(played, round.best_of, speaking, assets))
                    .collect::<String>()
            )
        })
        .collect();
    format!(
        r#"            <section class="knockout-round"{} aria-labelledby="knockout-round-{at}">
              <h2 class="knockout-round-name visually-hidden" id="knockout-round-{at}">{}</h2>
              <p class="knockout-best-of">{}</p>
              <div class="knockout-matches"{}>
{}
              </div>
            </section>"#,
        if at == 0 {
            r#" id="knockout-first""#
        } else {
            ""
        },
        escape(&round_name(at, rounds, speaking)),
        best_of_said(round, speaking),
        if at + 1 == rounds {
            r#" id="knockout-final""#
        } else {
            ""
        },
        pairs.join("\n")
    )
}

// The arrows' shafts and heads, drawn rather than written, so that each stands in the middle of
// its circle whatever the font, which places an arrow written as a letter where its own spacing
// puts it.
const ONWARD: &str = "M5 12h14M13 6l6 6-6 6";
const BACK: &str = "M19 12H5M11 6l-6 6 6 6";

fn arrow_drawn(path: &str) -> String {
    format!(
        r#"<svg viewBox="0 0 24 24" width="24" height="24" aria-hidden="true" focusable="false"><path d="{path}" fill="none" stroke="currentColor" stroke-width="2.5" stroke-linecap="round" stroke-linejoin="round"/></svg>"#
    )
}

// The two arrows in a row of their own, above the grid or below it.
fn arrows_at(edge: &str, speaking: &Speaking<'_>) -> String {
    let nothing = HashMap::new();
    format!(
        r##"              <div class="knockout-edge knockout-{edge}">
                <a class="knockout-edge-arrow knockout-edge-back" href="#knockout-first">{}<span class="visually-hidden">{}</span></a>
                <a class="knockout-edge-arrow knockout-edge-onward" href="#knockout-final">{}<span class="visually-hidden">{}</span></a>
              </div>"##,
        arrow_drawn(BACK),
        escape(&speaking.say("knockout.back", &nothing)),
        arrow_drawn(ONWARD),
        escape(&speaking.say("knockout.onward", &nothing)),
    )
}

/// A knockout's grid.
///
/// # Panics
///
/// Where the reader's language, and the one it falls back to, have no words for a key it says, as
/// `Speaking::say` does, or a file it names is not among the site's, as `Assets::url` does. Where
/// the domain's list of flags is at fault, as `Flags::there_are` says, which is never so in
/// practice.
#[must_use]
pub fn knockout_grid(asked: &KnockoutToRead, speaking: &Speaking<'_>, assets: &Assets) -> String {
    let nothing = HashMap::new();
    let rounds = asked.rounds.len();
    let shown: Vec<String> = asked
        .rounds
        .iter()
        .enumerate()
        .map(|(at, round)| round_shown(round, at, rounds, speaking, assets))
        .collect();
    format!(
        r##"          <div class="knockout-frame">
            <div class="knockout-scroll" role="region" aria-labelledby="competition-heading" tabindex="0">
{}
              <div class="knockout">
{}
              </div>
{}
            </div>
            <a class="knockout-arrow knockout-back" href="#knockout-first">{}<span class="visually-hidden">{}</span></a>
            <a class="knockout-arrow knockout-onward" href="#knockout-final">{}<span class="visually-hidden">{}</span></a>
          </div>"##,
        arrows_at("above", speaking),
        shown.join("\n"),
        arrows_at("below", speaking),
        arrow_drawn(BACK),
        escape(&speaking.say("knockout.back", &nothing)),
        arrow_drawn(ONWARD),
        escape(&speaking.say("knockout.onward", &nothing)),
    )
}

/// A knockout's summary.
///
/// # Panics
///
/// Where the reader's language, and the one it falls back to, have no words for a key it says, as
/// `Speaking::say` does, or a file it names is not among the site's, as `Assets::url` does. Where
/// the domain's list of flags is at fault, as `Flags::there_are` says, which is never so in
/// practice.
#[must_use]
pub fn knockout_summary(
    asked: &KnockoutToRead,
    speaking: &Speaking<'_>,
    assets: &Assets,
) -> String {
    let rounds = asked.rounds.len();
    let shown: Vec<String> = asked
        .rounds
        .iter()
        .enumerate()
        .filter_map(|(at, round)| {
            let listed: Vec<String> = round
                .matches
                .iter()
                .filter(|played| played.sides.iter().all(is_known))
                .map(|played| match_shown(played, round.best_of, speaking, assets))
                .collect();
            if listed.is_empty() {
                return None;
            }
            Some(format!(
                r#"              <section class="knockout-summary-round" aria-labelledby="knockout-round-{at}">
                <h2 class="knockout-round-name" id="knockout-round-{at}">{}</h2>
                <p class="knockout-best-of">{}</p>
{}
              </section>"#,
                escape(&round_name(at, rounds, speaking)),
                best_of_said(round, speaking),
                listed.join("\n")
            ))
        })
        .collect();
    format!(
        r#"          <div class="knockout-summary-scroll" role="region" aria-labelledby="competition-heading" tabindex="0">
            <div class="knockout-summary">
{}
            </div>
          </div>"#,
        shown.join("\n")
    )
}
