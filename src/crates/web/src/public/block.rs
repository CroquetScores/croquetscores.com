//! A block's grid, at the block's own address, as `block.ts` is for the TypeScript site: its
//! results as the old site showed them. A row for each player in the block's order, and a column
//! for each in the same order, so that where a player's row meets their opponent's column are the
//! games between them; then each player's totals and their place (block.feature). What every view
//! of a competition shares is `competition_pages.rs`'s.

use std::collections::HashMap;

use croquetscores_application::operations::tournaments::placings_of_block::TellsApartBy;
use croquetscores_application::operations::tournaments::public_block_of_tournament::{
    BlockToRead, GameOfBlock, PlayerOfBlock,
};
use croquetscores_domain::tournaments::value_objects::pair_name::pair_members;

use crate::assets::Assets;
use crate::escape::escape;
use crate::language::Speaking;
use crate::public::tournament_pages::{Marking, PlayerShown, player_shown};

fn initials_of_player(name: &str) -> String {
    name.split_whitespace()
        .filter_map(|word| word.chars().find(|letter| letter.is_alphanumeric()))
        .collect()
}

/// The first letter or digit of each word of `name`, a word being what spaces part, each as it
/// was written: so `"Kerri-Ann Organ"` is `"KO"` and `"Jan van Dijk"` is `"JvD"`.
///
/// A doubles pair's are each player's joined by an ampersand: "Tim Murphy & Alison Sharpe" is
/// "TM&AS". Where the last name is said once, as in "Rosie & Pete Landrebe", it is the last name
/// of both, so that is "RL&PL".
#[must_use]
pub fn initials_of(name: &str) -> String {
    pair_members(name).map_or_else(
        || initials_of_player(name),
        |(first, second)| {
            format!(
                "{}&{}",
                initials_of_player(&first),
                initials_of_player(&second)
            )
        },
    )
}

// A total of a player's, with the words it is headed by.
struct Total {
    word: &'static str,
    of: fn(&PlayerOfBlock) -> i64,
}

// A player's totals. Where each match is a single game a game won is a match won, so the old
// site's wins and net hoops are all there is to say; otherwise matches decide a block before
// games, and games before hoops, and the totals are in that order. An Advantage block's net hoops
// are the same sum, of percentage points, and are called so.
fn totals_of(best_of: u32, advantage: bool) -> Vec<Total> {
    let net_hoops = Total {
        word: if advantage {
            "block.netSf"
        } else {
            "block.netHoops"
        },
        of: |player| player.net_hoops,
    };
    if best_of == 1 {
        vec![
            Total {
                word: "block.wins",
                of: |player| player.games_won,
            },
            net_hoops,
        ]
    } else {
        vec![
            Total {
                word: "block.matches",
                of: |player| player.matches_won,
            },
            Total {
                word: "block.netGames",
                of: |player| player.net_games,
            },
            Total {
                word: "block.games",
                of: |player| player.games_won,
            },
            net_hoops,
        ]
    }
}

/// A player's place as a page shows it: "1", and "=2" where others share second, since players
/// who cannot be told apart share a place. Nothing where the player has withdrawn, as they have no
/// place.
#[must_use]
pub fn place_shown(player: &PlayerOfBlock) -> String {
    player.placing.as_ref().map_or_else(String::new, |placing| {
        format!("{}{}", if placing.shared { "=" } else { "" }, placing.place)
    })
}

// The words that say what tells apart the players level on matches won, from what the answer
// says it was, so that the page can never say one thing and the ranking do another. The steps are
// always looked at in the same order and each begins a different sentence, so the first says
// which sentence it is.
fn tie_break_words(asked: &BlockToRead) -> &'static str {
    let block = &asked.block;
    match block.tells_apart_by.first() {
        None => "block.tieBreak.other",
        Some(TellsApartBy::NetGames) if block.advantage => "block.tieBreak.netGamesNetSfWhoBeatWho",
        Some(TellsApartBy::NetGames) => "block.tieBreak.netGamesNetHoopsWhoBeatWho",
        Some(TellsApartBy::NetHoops) if block.advantage => "block.tieBreak.netSfWhoBeatWho",
        Some(TellsApartBy::NetHoops) => "block.tieBreak.netHoopsWhoBeatWho",
        Some(TellsApartBy::WhoBeatWho) => "block.tieBreak.whoBeatWho",
    }
}

/// A paragraph saying how the block's players level on matches won are told apart, on a line of
/// its own to follow what it is put after, or nothing where none are level, since there is then
/// nothing for a tie break to have done.
///
/// # Panics
///
/// Where the reader's language, and the one it falls back to, have no words for a key it says, as
/// `Speaking::say` does.
#[must_use]
pub fn tie_break_said(asked: &BlockToRead, speaking: &Speaking<'_>) -> String {
    if asked.block.level_on_matches_won {
        format!(
            "\n          <p class=\"block-tie-break\">{}</p>",
            escape(&speaking.say(tie_break_words(asked), &HashMap::new()))
        )
    } else {
        String::new()
    }
}

/// `words`, already escaped, with each space a line break, so that a heading of more than one
/// word has a word to a line and its column is no wider than its numbers need.
#[must_use]
pub fn a_word_to_a_line(words: &str) -> String {
    words.split(' ').collect::<Vec<_>>().join("<br/>")
}

// One score, the row player's, in a game against the column player, marked for the row player by
// more than its colour: a word for whatever reads the page aloud, and a weight or a slant for
// whoever sees it. A withdrawn game is struck through, and said to be withdrawn, since it counts
// for nothing.
fn score_in(game: &GameOfBlock, player: &str, speaking: &Speaking<'_>) -> String {
    let nothing = HashMap::new();
    let won = game.winner == player;
    let result = if game.drawn {
        "drawn"
    } else if won {
        "won"
    } else {
        "lost"
    };
    let score = if won {
        &game.winner_score
    } else {
        &game.loser_score
    };
    let mut said = vec![speaking.say(&format!("block.{result}"), &nothing)];
    if game.withdrawn {
        said.push(speaking.say("block.gameWithdrawn", &nothing));
    }
    let withdrawn = if game.withdrawn {
        " data-withdrawn"
    } else {
        ""
    };
    format!(
        r#"<span class="block-grid-score block-grid-{result}"{withdrawn}><span class="block-grid-points">{}</span> <span class="visually-hidden">{}</span></span>"#,
        escape(score),
        escape(&said.join(", "))
    )
}

/// The block's grid, as its own address and its grid's draw it.
///
/// # Panics
///
/// Where the reader's language, and the one it falls back to, have no words for a key it says, as
/// `Speaking::say` does, or a file it names is not among the site's, as `Assets::url` does. Where
/// the domain's list of flags is at fault, as `Flags::there_are` says, which is never so in
/// practice.
#[must_use]
pub fn grid(asked: &BlockToRead, speaking: &Speaking<'_>, assets: &Assets) -> String {
    let nothing = HashMap::new();
    let say = |key: &str| speaking.say(key, &nothing);
    let totals = totals_of(asked.block.best_of, asked.block.advantage);
    let heading: Vec<String> = asked
        .players
        .iter()
        .map(|player| {
            format!(
                r#"                <th scope="col" class="block-grid-initials"><span aria-hidden="true">{}</span><span class="visually-hidden">{}</span></th>"#,
                escape(&initials_of(&player.name)),
                escape(&player.name)
            )
        })
        .collect();
    let rows: Vec<String> = asked
        .players
        .iter()
        .map(|player| row(asked, player, &totals, speaking, assets))
        .collect();
    let total_headings: Vec<String> = totals
        .iter()
        .map(|total| {
            format!(
                r#"                <th scope="col" class="block-grid-total-heading">{}</th>"#,
                a_word_to_a_line(&escape(&say(total.word)))
            )
        })
        .collect();
    format!(
        r#"          <div class="block-grid-scroll" role="region" aria-labelledby="competition-heading" tabindex="0">
            <table class="block-grid">
              <thead>
              <tr>
                <td class="block-grid-corner"></td>
{}
{}
                <th scope="col" class="block-grid-placing-heading">{}</th>
              </tr>
              </thead>
              <tbody>
{}
              </tbody>
            </table>
          </div>{}"#,
        heading.join("\n"),
        total_headings.join("\n"),
        escape(&say("block.placing")),
        rows.join("\n"),
        tie_break_said(asked, speaking)
    )
}

// A player's row: the player, headed as the tournament's pages show one and leading to their own
// page, the games against each opponent in that opponent's column, their totals and their place.
fn row(
    asked: &BlockToRead,
    player: &PlayerOfBlock,
    totals: &[Total],
    speaking: &Speaking<'_>,
    assets: &Assets,
) -> String {
    let cells: Vec<String> = asked
        .players
        .iter()
        .map(|opponent| {
            if opponent.id == player.id {
                return r#"                <td class="block-grid-self"></td>"#.to_owned();
            }
            let between: String = asked
                .games
                .iter()
                .filter(|game| {
                    (game.winner == player.id && game.loser == opponent.id)
                        || (game.winner == opponent.id && game.loser == player.id)
                })
                .map(|game| score_in(game, &player.id, speaking))
                .collect();
            format!(r#"                <td class="block-grid-cell">{between}</td>"#)
        })
        .collect();
    let withdrawn = if player.withdrawn {
        format!(
            r#" <span class="block-grid-withdrawn">{}</span>"#,
            escape(&speaking.say("block.withdrawn", &HashMap::new()))
        )
    } else {
        String::new()
    };
    let href = format!("/{}", player.address);
    let shown = player_shown(
        PlayerShown {
            name: &player.name,
            representing: player.representing.as_deref(),
            handicap: player.handicap.as_deref(),
            flag: player.flag.as_deref(),
        },
        "player",
        speaking,
        assets,
        Marking {
            href: Some(&href),
            withdrawn: player.withdrawn,
            after: &withdrawn,
        },
    );
    let totals: Vec<String> = totals
        .iter()
        .map(|total| {
            format!(
                r#"                <td class="block-grid-total">{}</td>"#,
                (total.of)(player)
            )
        })
        .collect();
    format!(
        r#"              <tr class="block-grid-row">
                <th scope="row" class="block-grid-player">{shown}</th>
{}
{}
                <td class="block-grid-placing">{}</td>
              </tr>"#,
        cells.join("\n"),
        totals.join("\n"),
        escape(&place_shown(player))
    )
}
