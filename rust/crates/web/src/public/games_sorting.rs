//! How a competition's order of play is sorted, as `gamesSorting.ts` sorts it for the TypeScript
//! site: by its games, the winner's name and then the loser's, or by when they were added, which
//! is the order they were played in and the one the page begins with. The headings are links of
//! the page's own, so the page needs no scripting, and the sorting is remembered on the reader's
//! device as every sortable list's is (`remembered_sorting.rs`). It is one sorting for every
//! competition rather than one a competition, as the view chosen is (`competition_pages.rs`).

use std::convert::Infallible;
use std::fmt;
use std::str::FromStr;

use axum::http::HeaderMap;
use croquetscores_domain::text::{by_name, by_name_in, folded_for_search};

use crate::public::search::typed_in;
use crate::public::tournament_pages::GameShown;
use crate::remembered_sorting::{Sortable, remembered_of};

/// The name the page's sortings are remembered under.
pub const PAGE: &str = "order-of-play";

/// The name the games' sorting is remembered under.
pub const LIST: &str = "games";

/// What the games can be sorted by.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Column {
    /// The winner's name, and then the loser's.
    Game,
    /// When the game was added.
    Date,
}

/// What refuses to be read as a column the games are sorted by.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NotAColumn;

impl fmt::Display for NotAColumn {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("not a column the games are sorted by")
    }
}

impl std::error::Error for NotAColumn {}

impl FromStr for Column {
    type Err = NotAColumn;

    /// The column as the address and the cookie write it.
    fn from_str(written: &str) -> Result<Self, Self::Err> {
        match written {
            "game" => Ok(Self::Game),
            "date" => Ok(Self::Date),
            _ => Err(NotAColumn),
        }
    }
}

impl Column {
    /// As the address and the cookie write it.
    #[must_use]
    pub fn written(self) -> &'static str {
        match self {
            Self::Game => "game",
            Self::Date => "date",
        }
    }

    /// The way it is sorted when it is pressed and the games were not sorted by it: names from A
    /// to Z, and the oldest game first, which is how the page begins.
    #[must_use]
    pub fn first_order(self) -> Order {
        match self {
            Self::Game | Self::Date => Order::Ascending,
        }
    }
}

/// Which way the games are sorted.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Order {
    /// From A, or from the oldest.
    Ascending,
    /// From Z, or from the newest.
    Descending,
}

impl FromStr for Order {
    type Err = Infallible;

    /// The order as the address and the cookie write it. An order that is not one is ascending,
    /// as the other lists take it, so nothing is refused.
    fn from_str(written: &str) -> Result<Self, Self::Err> {
        Ok(if written == "desc" {
            Self::Descending
        } else {
            Self::Ascending
        })
    }
}

impl Order {
    /// As the address and the cookie write it.
    #[must_use]
    pub fn written(self) -> &'static str {
        match self {
            Self::Ascending => "asc",
            Self::Descending => "desc",
        }
    }

    /// The other way.
    #[must_use]
    pub fn other(self) -> Self {
        match self {
            Self::Ascending => Self::Descending,
            Self::Descending => Self::Ascending,
        }
    }
}

/// The games as a list a heading pressed is remembered for, by what the address `fields` says.
#[must_use]
pub fn games_sortable(fields: &[(String, String)]) -> Sortable {
    Sortable {
        name: LIST.to_owned(),
        parameters: vec!["sort".to_owned(), "order".to_owned()],
        written: typed_in(fields, "sort")
            .parse::<Column>()
            .ok()
            .map(|column| format!("{}-{}", column.written(), order_in(fields).written())),
    }
}

// An order is read from the address both where a column is chosen and where it is kept, and is
// never refused, so there is one reading of it.
fn order_in(fields: &[(String, String)]) -> Order {
    let Ok(order) = typed_in(fields, "order").parse();
    order
}

// How the games were remembered, where it was remembered as a sorting the page has. Read by its
// first two parts, as the TypeScript site reads it.
fn remembered_sorting_of(written: Option<&String>) -> Option<(Column, Order)> {
    let mut parts = written?.split('-');
    let column = parts.next()?.parse::<Column>().ok()?;
    match parts.next()? {
        "asc" => Some((column, Order::Ascending)),
        "desc" => Some((column, Order::Descending)),
        _ => None,
    }
}

/// How the games are to be sorted.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sorting {
    /// By what.
    pub column: Column,
    /// Which way.
    pub order: Order,
    /// Whether the device remembers a sorting other than the usual order, for the way back to be
    /// offered.
    pub remembered: bool,
}

/// How the games are to be sorted: as the address's `fields` say, and failing that as the device
/// whose request carried `headers` remembers, and failing that the oldest first.
#[must_use]
pub fn sorting_of(fields: &[(String, String)], headers: &HeaderMap) -> Sorting {
    let asked = typed_in(fields, "sort");
    let chosen = asked.parse::<Column>().ok();
    // An address that sorts by something the page does not have is the usual order, not whatever
    // the device remembers: it said how to sort.
    if chosen.is_none() && !asked.is_empty() {
        return Sorting {
            column: Column::Date,
            order: Column::Date.first_order(),
            remembered: false,
        };
    }
    let remembered = remembered_sorting_of(remembered_of(headers, PAGE).get(LIST));
    let (column, order) = match (chosen, remembered) {
        (Some(column), _) => (column, order_in(fields)),
        (None, Some(remembered)) => remembered,
        (None, None) => (Column::Date, Column::Date.first_order()),
    };
    Sorting {
        column,
        order,
        remembered: remembered
            .is_some_and(|remembered| remembered != (Column::Date, Column::Date.first_order())),
    }
}

/// `games`, which come oldest first, sorted, their names compared as the language written as
/// `language` orders them. Alike in what they are sorted by, a game keeps the place it was in, so
/// that the newest first is the oldest first turned round.
///
/// # Panics
///
/// Never in practice: only where `by_name` does, and it says why it does not.
#[must_use]
pub fn sorted_games<'a>(
    mut games: Vec<GameShown<'a>>,
    column: Column,
    order: Order,
    language: &str,
) -> Vec<GameShown<'a>> {
    match column {
        Column::Date => {
            if order == Order::Descending {
                games.reverse();
            }
        }
        Column::Game => {
            // Folded once a game rather than at every comparison, and compared by one collator
            // rather than one made each time.
            let in_language = by_name_in(language).ok();
            let compared = |one: &str, other: &str| match &in_language {
                Some(in_language) => in_language(one, other),
                None => by_name(one, other),
            };
            let mut named: Vec<(String, String, GameShown<'a>)> = games
                .into_iter()
                .map(|game| {
                    (
                        folded_for_search(&game.winner.name),
                        folded_for_search(&game.loser.name),
                        game,
                    )
                })
                .collect();
            // A stable sort, so that games alike in their names keep the order they were played
            // in whichever way the names are sorted.
            named.sort_by(|one, other| {
                let by = compared(&one.0, &other.0).then_with(|| compared(&one.1, &other.1));
                if order == Order::Ascending {
                    by
                } else {
                    by.reverse()
                }
            });
            games = named.into_iter().map(|(_, _, game)| game).collect();
        }
    }
    games
}
