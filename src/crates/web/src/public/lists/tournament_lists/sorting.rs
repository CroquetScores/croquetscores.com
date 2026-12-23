//! What the pages that list a website's tournaments share, in `public/lists/tournament_lists.rs`:
//! how a list is sorted, by its dates or its names, and how a press of a column's heading changes
//! it.

use croquetscores_application::operations::tournaments::websites::tournaments_of_website::TournamentOfWebsite;
use croquetscores_domain::text::{by_name, by_name_in};

/// A column a list can be sorted by. The flags' column is not among them: a flag says what it is,
/// so its column has no heading to press.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Column {
    /// The tournament's days.
    Date,
    /// The tournament's name.
    Name,
}

impl Column {
    pub(crate) fn written(self) -> &'static str {
        match self {
            Self::Date => "date",
            Self::Name => "name",
        }
    }

    pub(crate) fn words(self) -> &'static str {
        match self {
            Self::Date => "tournamentList.column.date",
            Self::Name => "tournamentList.column.name",
        }
    }
}

/// Which way a list is sorted.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Order {
    /// From the smallest.
    Up,
    /// From the largest.
    Down,
}

impl Order {
    pub(crate) fn written(self) -> &'static str {
        match self {
            Self::Up => "up",
            Self::Down => "down",
        }
    }

    pub(crate) fn aria_sort(self) -> &'static str {
        match self {
            Self::Up => "ascending",
            Self::Down => "descending",
        }
    }

    // Drawn as words would be, rather than as a picture, so that it takes the colour of the
    // heading it is in. Hidden from a screen reader, which is told by aria-sort instead.
    pub(crate) fn arrow(self) -> &'static str {
        match self {
            Self::Up => "↑",
            Self::Down => "↓",
        }
    }
}

/// What a list is sorted by.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sorting {
    /// The column.
    pub column: Column,
    /// Which way.
    pub order: Order,
}

// Written into the address as the column and which way, as "name-up".
pub(crate) fn sorting_written(sorting: Sorting) -> String {
    format!("{}-{}", sorting.column.written(), sorting.order.written())
}

// Anything that is not a sorting this page would write is taken as no sorting at all rather than
// refused: sorting is a convenience, and an address that says something odd about it still says
// what the reader came for. Read by its first two parts.
pub(crate) fn sorting_read(written: Option<&str>) -> Option<Sorting> {
    let mut parts = written.unwrap_or_default().split('-');
    let column = match parts.next() {
        Some("date") => Column::Date,
        Some("name") => Column::Name,
        _ => return None,
    };
    let order = match parts.next() {
        Some("up") => Order::Up,
        Some("down") => Order::Down,
        _ => return None,
    };
    Some(Sorting { column, order })
}

// Pressing the column sorted by turns it round, and any other sorts by it from the smallest up.
pub(crate) fn pressed(column: Column, now: Option<Sorting>) -> Sorting {
    match now {
        Some(now) if now.column == column => Sorting {
            column,
            order: match now.order {
                Order::Up => Order::Down,
                Order::Down => Order::Up,
            },
        },
        _ => Sorting {
            column,
            order: Order::Up,
        },
    }
}

// The rows of `listed` sorted by `sorting`, with the names in the order of the language tagged
// `language`, rows alike in it keeping the order they were listed in, which a stable sort leaves
// them in. A day is written as the year, the month and the day, so its writing sorts as the day
// does.
pub(super) fn sorted<'a>(
    listed: &'a [TournamentOfWebsite],
    sorting: Option<Sorting>,
    language: &str,
) -> Vec<&'a TournamentOfWebsite> {
    sorted_by(listed, sorting, language, |tournament| {
        (&tournament.starts, &tournament.name)
    })
}

/// The rows of `listed` sorted as the lists of tournaments are, by `sorting`, each row's start
/// and name being what `keys` says of it, as the search's rows are sorted by their tournament's
/// start and their own name.
///
/// # Panics
///
/// Never in practice: only where `by_name` does, and it says why it does not.
pub(crate) fn sorted_by<'a, T>(
    listed: &'a [T],
    sorting: Option<Sorting>,
    language: &str,
    keys: impl Fn(&T) -> (&str, &str),
) -> Vec<&'a T> {
    let mut rows: Vec<&T> = listed.iter().collect();
    let Some(sorting) = sorting else {
        return rows;
    };
    // A language whose names cannot be put in order is put in the order of English, which every
    // reader is offered.
    let in_language = by_name_in(language).ok();
    let by = |one: &T, other: &T| {
        let ((one_starts, one_name), (other_starts, other_name)) = (keys(one), keys(other));
        match sorting.column {
            Column::Date => one_starts.cmp(other_starts),
            Column::Name => in_language.as_ref().map_or_else(
                || by_name(one_name, other_name),
                |by_name| by_name(one_name, other_name),
            ),
        }
    };
    rows.sort_by(|one, other| match sorting.order {
        Order::Up => by(one, other),
        Order::Down => by(other, one),
    });
    rows
}
