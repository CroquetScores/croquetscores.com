//! What the pages that list a website's tournaments share, in `public/lists/tournament_lists.rs`: a
//! list drawn as a table of the tournaments' dates, sports, flags and names.

use crate::writing::country_order::in_country_groups;
use std::collections::HashMap;

use croquetscores_application::operations::tournaments::websites::tournaments_of_website::TournamentOfWebsite;
use croquetscores_domain::text::{by_name, by_name_in};
use croquetscores_domain::tournaments::value_objects::countries::Countries;

use crate::languages::page_words::Speaking;
use crate::readers::remembered_filter::{FILTER_LIST, Filter};
use crate::readers::remembered_sorting::{FORGET, KEEP};
use crate::serving::assets::Assets;
use crate::writing::dates::{dated, dated_with_year, day_written};
use crate::writing::escape::escape;

use super::asked::{Asked, address_with};
use super::filter::{Choice, field, options};
use super::sorting::{Column, Sorting, pressed, sorted, sorting_read, sorting_written};

/// One of a page's lists, and what it is headed and says.
#[derive(Debug)]
pub struct Listing<'a> {
    /// The name its sorting is kept under in the page's address.
    pub table: &'a str,
    /// Its heading, already in the reader's language.
    pub heading: &'a str,
    /// The id of what names it where something on the page around it does, as a year's month is
    /// named by its own button, so that it is not headed twice; nothing where its heading does.
    pub named_by: Option<&'a str>,
    /// What it says when there is nothing in it, already in the reader's language.
    pub none: &'a str,
    /// What is in it.
    pub listed: &'a [TournamentOfWebsite],
    /// What it is sorted by when the reader has said nothing, or nothing where it is in an order
    /// no column shows.
    pub sorted_at_first: Option<Sorting>,
    /// Whether each row's dates say their year, for a list over more than one.
    pub with_year: bool,
    /// This year, where a list whose dates say their year marks the ones that are it, which a phone
    /// leaves out to give the names the room (src/assets/site.css); nothing where none is marked.
    pub this_year: Option<&'a str>,
    /// Whether the list is in the order it was given and is not one to sort, as the tournaments a
    /// reader visited are, latest first. It has no column headings to press and no way back to a
    /// usual order.
    pub unsorted: bool,
    /// Where each row's button that removes it from the list posts, as the tournaments a reader
    /// visited each have, since that list is the reader's own to change; nothing where the list
    /// is the site's and has no such button.
    pub removed_at: Option<&'a str>,
    /// Anything said beneath the table, already escaped.
    pub after: &'a str,
}

// Dates that run from one month into another, as "29 Oct-03 Dec", are the only ones too long for
// the narrow column a phone gives them. They may be broken before the hyphen that joins the two
// ends, and nowhere else, so that each end stays whole and the second line begins with the hyphen
// that says it is the other end. The dates of one month, "19-21 Nov", have no space before their
// hyphen and are left whole, which is how the column comes to be as wide as they are and no wider
// (src/assets/site.css).
fn dates_broken(written: &str) -> String {
    match written.find('-') {
        Some(hyphen) if written[..hyphen].contains(' ') => format!(
            r#"<span class="date-part">{}</span><wbr><span class="date-part">{}</span>"#,
            escape(&written[..hyphen]),
            escape(&written[hyphen..])
        ),
        _ => format!(r#"<span class="date-part">{}</span>"#, escape(written)),
    }
}

// The dates of `tournament` as `listing` says them: with their year where it is a list over more
// than one, each year marked where it is this year.
fn dates_of(listing: &Listing<'_>, tournament: &TournamentOfWebsite, language: &str) -> String {
    let (starts, finishes) = (&tournament.starts, &tournament.finishes);
    if !listing.with_year {
        return dates_broken(&dated(starts, finishes, language));
    }
    let Some(this_year) = listing.this_year else {
        return dates_broken(&dated_with_year(starts, finishes, language));
    };
    dates_of_any_year(starts, finishes, language, this_year)
}

/// The dates from `starts` to `finishes`, each written as the year, the month and the day, as the
/// lists of tournaments of any year write them, already escaped: each year marked where it is
/// `this_year`, so that a phone can leave out the year a reader is in and put any other on a line
/// of its own, and dates that run into another month broken before their hyphen
/// (src/assets/site.css). The tournaments a reader visited, those a search finds and a player's are
/// all of any year, and are written by this alone so that they cannot come to differ.
#[must_use]
pub fn dates_of_any_year(starts: &str, finishes: &str, language: &str, this_year: &str) -> String {
    let year = |said: &str| {
        format!(
            r#"<span class="date-year{}"> {}</span>"#,
            if said == this_year {
                " date-year-current"
            } else {
                ""
            },
            escape(said)
        )
    };
    let start_year = starts.get(0..4).unwrap_or_default();
    let finish_year = finishes.get(0..4).unwrap_or_default();
    if start_year == finish_year {
        return format!(
            "{}{}",
            dates_broken(&dated(starts, finishes, language)),
            year(start_year)
        );
    }
    format!(
        r#"<span class="date-part">{}</span>{}<wbr><span class="date-part">-{}</span>{}"#,
        escape(&day_written(starts, language)),
        year(start_year),
        escape(&day_written(finishes, language)),
        year(finish_year)
    )
}

// The heading over `column` of `listing`, which sorts the list by it when it is pressed.
fn column_heading(
    listing: &Listing<'_>,
    asked: &Asked,
    sorting: Option<Sorting>,
    column: Column,
    speaking: &Speaking<'_>,
) -> String {
    // Said in words and not pressed, since the list is in the order it was given. The headings
    // are still drawn, as they are what the columns' widths and colours are set on.
    if listing.unsorted {
        return format!(
            r#"                <th scope="col">{}</th>"#,
            escape(&speaking.say(column.words(), &HashMap::new()))
        );
    }
    let marked = sorting
        .filter(|sorting| sorting.column == column)
        .map(|sorting| sorting.order);
    // "keep" is what tells the server the reader pressed it, and not that a link to the page
    // was followed (remembered_sorting.rs).
    let href = address_with(
        asked,
        &[
            (listing.table, sorting_written(pressed(column, sorting))),
            (KEEP, listing.table.to_owned()),
        ],
        &asked.in_address,
    );
    format!(
        r#"                <th scope="col"{}><a href="{}">{}{}</a></th>"#,
        marked.map_or_else(String::new, |order| format!(
            r#" aria-sort="{}""#,
            order.aria_sort()
        )),
        escape(&href),
        marked.map_or_else(String::new, |order| format!(
            r#"<span class="sort-arrow" aria-hidden="true">{}</span>"#,
            order.arrow()
        )),
        escape(&speaking.say(column.words(), &HashMap::new())),
    )
}

// A flag leads to the page narrowed to its country, keeping how each list is sorted and the
// sport chosen. A region chosen is dropped, since the flag is the whole country's. It is named
// by what pressing it does, and the picture in it by nothing, so that a screen reader says it
// once.
fn flag_of(
    tournament: &TournamentOfWebsite,
    asked: &Asked,
    speaking: &Speaking<'_>,
    assets: &Assets,
) -> String {
    let Some(country) = Countries::there_are().find(&tournament.country) else {
        return String::new();
    };
    let narrowed = address_with(
        asked,
        &[(KEEP, FILTER_LIST.to_owned())],
        &Filter {
            country: Some(tournament.country.clone()),
            region: None,
            ..asked.chose.clone()
        },
    );
    let name = speaking.say(&format!("country.{}", tournament.country), &HashMap::new());
    let only = speaking.say(
        "tournamentList.onlyIn",
        &HashMap::from([("country", name.as_str())]),
    );
    format!(
        r#"<a href="{}" aria-label="{}"><img src="{}" alt="" /></a>"#,
        escape(&narrowed),
        escape(&only),
        escape(&assets.url(&format!("images/{}", country.flag().relative_path())))
    )
}

// The button that removes `tournament` from a list the reader can change, a form posted to
// `removed_at` so that it works with no scripting. It shows a cross, hidden from a screen reader,
// and is named for its tournament, so that a screen reader's list of buttons tells them apart and
// the word is there as a tooltip for whoever is not sure what the cross does. A cross rather than
// the word, since on a phone the word would take room the name is already short of.
fn remove_of(
    tournament: &TournamentOfWebsite,
    removed_at: &str,
    speaking: &Speaking<'_>,
) -> String {
    let named = speaking.say(
        "home.visitedTournaments.remove",
        &HashMap::from([("name", tournament.name.as_str())]),
    );
    format!(
        r#"<form method="post" action="{}"><input type="hidden" name="remove" value="{}" /><button type="submit" class="tournament-remove-button" aria-label="{named}" title="{named}"><span aria-hidden="true">×</span></button></form>"#,
        escape(removed_at),
        escape(&tournament.address),
        named = escape(&named),
    )
}

// A row is drawn the same however the list is sorted, so it is drawn on its own.
fn row_of(
    listing: &Listing<'_>,
    tournament: &TournamentOfWebsite,
    asked: &Asked,
    speaking: &Speaking<'_>,
    assets: &Assets,
) -> String {
    format!(
        r#"                <tr{}>
                  <td class="tournament-dates">{}</td>
                  <td class="tournament-sport"><span class="sport-code sport-{}">{}</span></td>
                  <td class="tournament-flag">{}</td>
                  <td><a class="tournament-name" href="/{}">{}</a></td>{}
                </tr>"#,
        if tournament.national || tournament.international {
            " data-bold"
        } else {
            ""
        },
        dates_of(listing, tournament, speaking.language.tag),
        escape(&tournament.sport),
        escape(&tournament.sport.to_uppercase()),
        flag_of(tournament, asked, speaking, assets),
        escape(&tournament.address),
        escape(&tournament.name),
        listing
            .removed_at
            .map_or_else(String::new, |removed_at| format!(
                r#"
                  <td class="tournament-remove">{}</td>"#,
                remove_of(tournament, removed_at, speaking)
            )),
    )
}

// How each table is sorted, as hidden fields of the filter's form, kept as the reader left them,
// since what sorts a table is not what the form is about.
pub(super) fn sortings_kept(asked: &Asked) -> Vec<String> {
    asked
        .sorting
        .iter()
        .filter_map(|(table, written)| {
            written.as_ref().map(|written| {
                format!(
                    r#"            <input type="hidden" name="{}" value="{}" />"#,
                    escape(table),
                    escape(written)
                )
            })
        })
        .collect()
}

// The country to narrow the lists to, from every country there is, in the groups every list of
// countries puts them in.
pub(super) fn country_field(asked: &Asked, speaking: &Speaking<'_>) -> String {
    let nothing = HashMap::new();
    let say = |key: &str| speaking.say(key, &nothing);
    let every = Countries::there_are()
        .all()
        .into_iter()
        .map(|country| Choice {
            value: country.code().to_owned(),
            words: say(&format!("country.{}", country.code())),
        })
        .collect();
    let countries = match by_name_in(speaking.language.tag) {
        Ok(by_name) => in_country_groups(every, by_name),
        Err(_) => in_country_groups(every, by_name),
    };
    field(
        "country",
        &say("tournamentList.filter.country"),
        &options(
            &countries,
            &say("tournamentList.filter.anyCountry"),
            asked.chose.country.as_deref(),
        ),
    )
}

/// `listing`, as a table of its tournaments under its heading, for `asked`, in the reader's
/// language.
///
/// # Panics
///
/// Where the reader's language, and the one it falls back to, have no words for a key it says, as
/// `Speaking::say` does, or a file it names is not among the site's, as `Assets::url` does. Where
/// the domain's tables of countries are at fault, as `Countries::there_are` says, which is never so
/// in practice. Nor where `sorted_by` does, and it says why it does not.
#[must_use]
pub fn table(
    listing: &Listing<'_>,
    asked: &Asked,
    speaking: &Speaking<'_>,
    assets: &Assets,
) -> String {
    let nothing = HashMap::new();
    let say = |key: &str| speaking.say(key, &nothing);
    let in_address = asked
        .sorting
        .iter()
        .find(|(table, _)| table == listing.table)
        .and_then(|(_, written)| written.as_deref());
    // What the address says, then what the device remembers, then the order the list begins in.
    let remembered = if listing.unsorted {
        None
    } else {
        sorting_read(asked.remembered.get(listing.table).map(String::as_str))
    };
    let sorting = if listing.unsorted {
        None
    } else {
        sorting_read(in_address)
            .or(remembered)
            .or(listing.sorted_at_first)
    };
    // The sports' column after the dates and the flags' after that, with nothing over either, and
    // then the names, and last, where the list has them, the buttons that remove a row, with
    // nothing over them either. The buttons are at the far end of the row, away from where the
    // name begins, so that a press meant for one is not taken for the other.
    let mut headings = vec![
        column_heading(listing, asked, sorting, Column::Date, speaking),
        r#"                <td class="tournament-sport"></td>"#.to_owned(),
        r#"                <td class="tournament-flag"></td>"#.to_owned(),
        column_heading(listing, asked, sorting, Column::Name, speaking),
    ];
    if listing.removed_at.is_some() {
        headings.push(r#"                <td class="tournament-remove"></td>"#.to_owned());
    }
    let headings = headings.join("\n");
    let rows = sorted(listing.listed, sorting, speaking.language.tag)
        .into_iter()
        .map(|tournament| row_of(listing, tournament, asked, speaking, assets))
        .collect::<Vec<_>>()
        .join("\n");
    let body = if rows.is_empty() {
        String::new()
    } else {
        format!(
            r"
              <tbody>
{rows}
              </tbody>"
        )
    };
    let usual = if remembered.is_some() {
        format!(
            r#"
            <p class="tournament-list-usual"><a href="{}">{}</a></p>"#,
            escape(&address_with(
                asked,
                &[(FORGET, listing.table.to_owned())],
                &asked.in_address
            )),
            escape(&say("tournamentList.usualOrder"))
        )
    } else {
        String::new()
    };
    let none = if listing.listed.is_empty() {
        format!(
            r#"
            <p class="tournament-list-none">{}</p>"#,
            escape(listing.none)
        )
    } else {
        String::new()
    };
    let table = escape(listing.table);
    let id = format!("{}-heading", listing.table);
    let heading = match listing.named_by {
        Some(_) => String::new(),
        None => format!(
            r#"
            <h2 id="{}">{}</h2>"#,
            escape(&id),
            escape(listing.heading)
        ),
    };
    format!(
        r#"          <section class="tournament-list" data-list="{table}" aria-labelledby="{}">{heading}
            <table>
              <thead>
                <tr>
{headings}
                </tr>
              </thead>{body}
            </table>{ROWS_SCRIPT}{usual}{none}{}
          </section>"#,
        escape(listing.named_by.unwrap_or(&id)),
        listing.after,
    )
}

// A press on a row beyond its link follows the name's link, in every browser. The name's link
// reaching over the whole row did that without scripting, but Safari does not make a row the box a
// link reaches over, and the link reached over the page: header and all (`lists/home/`). So the
// link reaches over its own cell, and this does the rest. A press on a link is left to the link,
// and so is one that ends a selection of words, which is not a press to go anywhere. A press on a
// button is left to the button too, as the one that removes a tournament the reader visited is,
// or it would remove the tournament and open it as well. So is one anywhere in that button's cell,
// which a long name that wraps makes taller than the button: a press that just misses the cross
// was meant for it, and is not to open the tournament.
pub(crate) const ROWS_SCRIPT: &str = r#"
            <script>
              (function () {
                var list = document.currentScript.parentElement;
                list.classList.add("tournament-list-pressable");
                list.addEventListener("click", function (event) {
                  var row = event.target.closest("tbody tr");
                  if (row === null || event.target.closest("a, button, .tournament-remove") !== null) return;
                  if (String(window.getSelection()) !== "") return;
                  var link = row.querySelector(".tournament-name");
                  if (link !== null) link.click();
                });
              })();
            </script>"#;
