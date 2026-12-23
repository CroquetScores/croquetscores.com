//! A block's summary: a short table for a phone, a row for each player ranked with their totals
//! beside them and their place, where the grid has a column for every player. Beneath it the page
//! says how the players level on matches won are told apart (`block_summary.feature`). What every
//! view of a competition shares is `competition_pages.rs`'s.

use std::collections::HashMap;

use croquetscores_application::operations::tournaments::public_pages::public_block_of_tournament::{
    BlockToRead, PlayerOfBlock,
};
use croquetscores_domain::tournaments::value_objects::pair_name::pair_sides;

use crate::languages::page_words::Speaking;
use crate::public::tournaments::block::{a_word_to_a_line, place_shown, tie_break_said};
use crate::public::tournaments::tournament_pages::{Marking, PlayerShown, player_shown};
use crate::serving::assets::Assets;
use crate::writing::escape::escape;

// Ahead and behind each carry their sign, so that they read as such down the column, and none
// carries none.
fn signed(count: i64) -> String {
    if count > 0 {
        format!("+{count}")
    } else {
        count.to_string()
    }
}

// A number beside each player, with the words it is headed by.
struct Column {
    word: &'static str,
    of: fn(&PlayerOfBlock) -> String,
}

// The numbers beside each player: the matches they have won and lost, then, where a match is more
// than one game, their net games, which decide a tie before hoops do, then their net hoops, of
// percentage points in an Advantage block. Where each match is a single game there are no net
// games to give. The games won are left to the grid, which has the room, since a phone's table is
// only as wide as its window. The place is the last, which is where a reader looks for it.
fn columns_of(best_of: u32, advantage: bool) -> Vec<Column> {
    let mut columns = vec![
        Column {
            word: "block.wins",
            of: |player| player.matches_won.to_string(),
        },
        Column {
            word: "block.losses",
            of: |player| player.matches_lost.to_string(),
        },
    ];
    if best_of != 1 {
        columns.push(Column {
            word: "block.netGames",
            of: |player| signed(player.net_games),
        });
    }
    columns.push(Column {
        word: if advantage {
            "block.netSf"
        } else {
            "block.netHoops"
        },
        of: |player| signed(player.net_hoops),
    });
    columns.push(Column {
        word: "block.placing",
        of: place_shown,
    });
    columns
}

// A name held together with no-break spaces, so that a narrow row never leaves a first name on one
// line and its last name on the next. A doubles pair is held together on each side of its
// ampersand, which stays with the first player and is followed by the one space a line may break
// at. Done here and not where every page shows a player, since other pages draw them with room to
// spare.
fn held(name: &str) -> String {
    let together = |words: &str| words.split_whitespace().collect::<Vec<_>>().join("\u{a0}");
    pair_sides(name).map_or_else(
        || together(name),
        |(first, second)| format!("{}\u{a0}& {}", together(&first), together(&second)),
    )
}

/// The block's summary, as its summary's address draws it.
///
/// # Panics
///
/// Where the reader's language, and the one it falls back to, have no words for a key it says, as
/// `Speaking::say` does, or a file it names is not among the site's, as `Assets::url` does. Where
/// the domain's list of flags is at fault, as `Flags::there_are` says, which is never so in
/// practice.
#[must_use]
pub fn summary(asked: &BlockToRead, speaking: &Speaking<'_>, assets: &Assets) -> String {
    let nothing = HashMap::new();
    let say = |key: &str| speaking.say(key, &nothing);
    let columns = columns_of(asked.block.best_of, asked.block.advantage);
    let rows: Vec<String> = asked
        .ranked
        .iter()
        .filter_map(|id| asked.players.iter().find(|player| &player.id == id))
        .map(|player| {
            let withdrawn = if player.withdrawn {
                format!(
                    r#" <span class="block-summary-withdrawn">{}</span>"#,
                    escape(&say("block.withdrawn"))
                )
            } else {
                String::new()
            };
            let name = held(&player.name);
            let href = format!("/{}", player.address);
            let shown = player_shown(
                PlayerShown {
                    name: &name,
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
            let totals: Vec<String> = columns
                .iter()
                .map(|column| {
                    format!(
                        r#"                <td class="block-summary-total">{}</td>"#,
                        escape(&(column.of)(player))
                    )
                })
                .collect();
            format!(
                r#"              <tr>
                <th scope="row" class="block-summary-player">{shown}</th>
{}
              </tr>"#,
                totals.join("\n")
            )
        })
        .collect();
    let headings: Vec<String> = columns
        .iter()
        .map(|column| {
            format!(
                r#"                <th scope="col" class="block-summary-heading">{}</th>"#,
                a_word_to_a_line(&escape(&say(column.word)))
            )
        })
        .collect();
    format!(
        r#"          <div class="block-summary-scroll" role="region" aria-labelledby="competition-heading" tabindex="0">
          <table class="block-summary">
            <thead>
              <tr>
                <td class="block-summary-corner"></td>
{}
              </tr>
            </thead>
            <tbody>
{}
            </tbody>
          </table>
          </div>
          {}"#,
        headings.join("\n"),
        rows.join("\n"),
        tie_break_said(asked, speaking)
    )
}
