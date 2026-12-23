//! A competition's order of play, the same whatever the competition: every game of it in use,
//! in the order it was played, the oldest first, so that it reads as it unfolded
//! (`order_of_play.feature`). A game is shown as the tournament's page shows one, but for the
//! competition beside it, since every game here is the competition's. What every view of a
//! competition shares is `competition_pages.rs`'s.

use std::collections::HashMap;

use axum::http::request::Parts;
use croquetscores_application::operations::tournaments::public_pages::public_block_of_tournament::{
    BlockToRead, PlayerOfBlock,
};
use croquetscores_application::operations::tournaments::public_pages::public_knockout_of_tournament::KnockoutToRead;
use croquetscores_application::operations::tournaments::public_pages::public_swiss_of_tournament::{
    PlayerInGame, SwissToRead,
};
use croquetscores_application::operations::tournaments::public_pages::public_test_of_tournament::TestToRead;
use croquetscores_domain::read_only_date::ReadOnlyDate;

use crate::languages::page_words::Speaking;
use crate::public::fields_of;
use crate::public::tournaments::games_sorting::{Column, LIST, Order, sorted_games, sorting_of};
use crate::public::tournaments::tournament_pages::{GameShown, game_shown};
use crate::readers::remembered_sorting::{FORGET, KEEP};
use crate::serving::assets::Assets;
use crate::writing::escape::escape;

// The page's own address, ending in the order of play even where the page was opened at the
// competition's own address, so that a heading pressed leads to the view it sorts. A path starting
// with two slashes would be taken for another site's address when it is a link, so it is never
// written as it is.
fn address_of(request: &Parts) -> String {
    let path = format!("/{}", request.uri.path().trim_matches('/'));
    if path.ends_with("/order-of-play") {
        path
    } else {
        format!("{path}/order-of-play")
    }
}

// Drawn as words would be, so that it takes the colour of the heading it is in, and hidden from a
// screen reader, which is told by aria-sort instead.
fn arrow(order: Order) -> &'static str {
    match order {
        Order::Ascending => "↑",
        Order::Descending => "↓",
    }
}

fn aria_sort(order: Order) -> &'static str {
    match order {
        Order::Ascending => "ascending",
        Order::Descending => "descending",
    }
}

// The games, oldest first, as the page lists them.
fn order_of_play(
    games: Vec<GameShown<'_>>,
    request: &Parts,
    now: ReadOnlyDate,
    speaking: &Speaking<'_>,
    assets: &Assets,
) -> String {
    let nothing = HashMap::new();
    if games.is_empty() {
        return format!(
            r#"          <p class="games-none">{}</p>"#,
            escape(&speaking.say("orderOfPlay.none", &nothing))
        );
    }
    let sorting = sorting_of(&fields_of(&request.uri), &request.headers);
    let here = address_of(request);
    // Pressing the heading the games are sorted by sorts them the other way, and the other sorts
    // them the way it is first sorted.
    let heading = |of: Column, words: &str| {
        let sorted_by = of == sorting.column;
        let next = if sorted_by {
            sorting.order.other()
        } else {
            of.first_order()
        };
        format!(
            r#"<th scope="col" class="games-column games-column-{}"{}><a href="{}">{}<span class="games-column-words">{}</span></a></th>"#,
            of.written(),
            if sorted_by {
                format!(r#" aria-sort="{}""#, aria_sort(sorting.order))
            } else {
                String::new()
            },
            escape(&format!(
                "{here}?sort={}&order={}&{KEEP}={LIST}",
                of.written(),
                next.written()
            )),
            if sorted_by {
                format!(
                    r#"<span class="sort-arrow" aria-hidden="true">{}</span>"#,
                    arrow(sorting.order)
                )
            } else {
                String::new()
            },
            escape(words),
        )
    };
    let rows: Vec<String> =
        sorted_games(games, sorting.column, sorting.order, speaking.language.tag)
            .iter()
            .map(|game| game_shown(game, None, now, speaking, assets, true))
            .collect();
    let usual = if sorting.remembered {
        format!(
            r#"
          <p class="tournament-list-usual games-usual"><a href="{}">{}</a></p>"#,
            escape(&format!("{here}?{FORGET}={LIST}")),
            escape(&speaking.say("tournamentList.usualOrder", &nothing)),
        )
    } else {
        String::new()
    };
    format!(
        r#"          <table class="games-table">
            <thead>
              <tr>{}{}</tr>
            </thead>
            <tbody>
{}
            </tbody>
          </table>{usual}"#,
        heading(
            Column::Game,
            &speaking.say("orderOfPlay.column.game", &nothing)
        ),
        heading(
            Column::Date,
            &speaking.say("orderOfPlay.column.date", &nothing)
        ),
        rows.join("\n"),
    )
}

// A player of a block as a game of it names them.
fn in_game(player: &PlayerOfBlock) -> PlayerInGame {
    PlayerInGame {
        player_id: player.player_id.clone(),
        name: player.name.clone(),
        representing: player.representing.clone(),
        handicap: player.handicap.clone(),
        flag: player.flag.clone(),
        address: player.address.clone(),
    }
}

/// A block's order of play, its games naming players by their ids. Each game is said to have
/// been added so long before `now`, as each kind's order of play says it.
///
/// # Panics
///
/// Where the reader's language, and the one it falls back to, have no words for a key it says, as
/// `Speaking::say` does, or a file it names is not among the site's, as `Assets::url` does. Where
/// the domain's list of flags is at fault, as `Flags::there_are` says, which is never so in
/// practice. Nor where `sorted_games` does, and it says why it does not.
#[must_use]
pub fn block_order_of_play(
    asked: &BlockToRead,
    request: &Parts,
    now: ReadOnlyDate,
    speaking: &Speaking<'_>,
    assets: &Assets,
) -> String {
    let by_id: HashMap<&str, PlayerInGame> = asked
        .players
        .iter()
        .map(|player| (player.id.as_str(), in_game(player)))
        .collect();
    let nobody = PlayerInGame::default();
    let player = |id: &str| by_id.get(id).unwrap_or(&nobody);
    let games = asked
        .games
        .iter()
        .map(|game| GameShown {
            winner: player(&game.winner),
            winner_score: &game.winner_score,
            loser: player(&game.loser),
            loser_score: &game.loser_score,
            drawn: game.drawn,
            withdrawn: game.withdrawn,
            added_at: Some(game.added_at),
        })
        .collect();
    order_of_play(games, request, now, speaking, assets)
}

/// A Swiss's order of play.
///
/// # Panics
///
/// Where the reader's language, and the one it falls back to, have no words for a key it says, as
/// `Speaking::say` does, or a file it names is not among the site's, as `Assets::url` does. Where
/// the domain's list of flags is at fault, as `Flags::there_are` says, which is never so in
/// practice. Nor where `sorted_games` does, and it says why it does not.
#[must_use]
pub fn swiss_order_of_play(
    asked: &SwissToRead,
    request: &Parts,
    now: ReadOnlyDate,
    speaking: &Speaking<'_>,
    assets: &Assets,
) -> String {
    let games = asked
        .games
        .iter()
        .map(|game| GameShown {
            winner: &game.winner,
            winner_score: &game.winner_score,
            loser: &game.loser,
            loser_score: &game.loser_score,
            drawn: game.drawn,
            withdrawn: game.withdrawn,
            added_at: Some(game.added_at),
        })
        .collect();
    order_of_play(games, request, now, speaking, assets)
}

// A game of a knockout or a test, which is never withdrawn: neither kind can withdraw a game, and
// a withdrawn player's games in a knockout decided matches that stand.
fn never_withdrawn<'a>(
    (winner, winner_score): (&'a PlayerInGame, &'a str),
    (loser, loser_score): (&'a PlayerInGame, &'a str),
    drawn: bool,
    added_at: ReadOnlyDate,
) -> GameShown<'a> {
    GameShown {
        winner,
        winner_score,
        loser,
        loser_score,
        drawn,
        withdrawn: false,
        added_at: Some(added_at),
    }
}

/// A knockout's order of play.
///
/// # Panics
///
/// Where the reader's language, and the one it falls back to, have no words for a key it says, as
/// `Speaking::say` does, or a file it names is not among the site's, as `Assets::url` does. Where
/// the domain's list of flags is at fault, as `Flags::there_are` says, which is never so in
/// practice. Nor where `sorted_games` does, and it says why it does not.
#[must_use]
pub fn knockout_order_of_play(
    asked: &KnockoutToRead,
    request: &Parts,
    now: ReadOnlyDate,
    speaking: &Speaking<'_>,
    assets: &Assets,
) -> String {
    let games = asked
        .games
        .iter()
        .map(|game| {
            never_withdrawn(
                (&game.winner, &game.winner_score),
                (&game.loser, &game.loser_score),
                game.drawn,
                game.added_at,
            )
        })
        .collect();
    order_of_play(games, request, now, speaking, assets)
}

/// A test's order of play, its players shown as representing their teams.
///
/// # Panics
///
/// Where the reader's language, and the one it falls back to, have no words for a key it says, as
/// `Speaking::say` does, or a file it names is not among the site's, as `Assets::url` does. Where
/// the domain's list of flags is at fault, as `Flags::there_are` says, which is never so in
/// practice. Nor where `sorted_games` does, and it says why it does not.
#[must_use]
pub fn test_order_of_play(
    asked: &TestToRead,
    request: &Parts,
    now: ReadOnlyDate,
    speaking: &Speaking<'_>,
    assets: &Assets,
) -> String {
    let games = asked
        .games
        .iter()
        .map(|game| {
            never_withdrawn(
                (&game.winner, &game.winner_score),
                (&game.loser, &game.loser_score),
                game.drawn,
                game.added_at,
            )
        })
        .collect();
    order_of_play(games, request, now, speaking, assets)
}
