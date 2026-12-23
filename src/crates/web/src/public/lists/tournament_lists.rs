//! What the pages that list a website's tournaments share: so far the home page's two lists
//! (home.rs), a year's months, each a table named by the month's own button (year.rs), and the
//! tournaments from one day to another, whose dates say their year (`tournaments_in_days.rs`). Each
//! list is a table of the tournaments' dates, sports, flags and names that can be sorted by its
//! dates or its names; every list on a page is narrowed together by a country, a region of it and a
//! sport, which a tournament's flag narrows to its own country; and the years there are tournaments
//! in are the secondary navigation.
//!
//! None of it needs scripting. A column is sorted by a link and the lists narrowed by a form sent
//! with GET, so that everything the reader chose is in the page's address: it can be linked to, it
//! is there when the page is opened again, and going back undoes it.
//!
//! A list in the order it was given, and a year marked as this one on a phone, come with the
//! page that draws them.

// Each part of what the lists share, in a module of its own.
mod asked;
mod filter;
mod sending;
mod sorting;
mod table;
mod years;

pub use asked::{
    Asked, DAYS_PATH, asked_of, carried, carrying, chosen_of, keeping_filter, send_to_days_chosen,
    settled_when_pressed,
};
pub(crate) use asked::{one_of, redirected};
pub(crate) use filter::{REGIONS_SCRIPT, TO_FOLLOWS_FROM};
pub use filter::{filter, shown_on_year_page};
pub use sending::{Page, drawn, refused_with, sent_page, sent_refused, sent_refused_alone};
pub use sorting::{Column, Order, Sorting};
pub(crate) use sorting::{pressed, sorted_by, sorting_read, sorting_written};
pub(crate) use table::ROWS_SCRIPT;
pub use table::{Listing, dates_of_any_year, table};
pub use years::years_of;
