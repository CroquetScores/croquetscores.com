//! A year's page: the twelve months of the year, each closed, and the way to load one month's
//! tournaments alone when it is pressed (year.feature, `year_months.feature`), with the filter that
//! narrows them to a country, a region of it and a sport, and the years there are tournaments in as
//! the secondary navigation, with this one marked among them. How a month's tournaments are drawn,
//! narrowed and sorted is shared with the home page (`tournament_lists.rs`).
//!
//! A year holds hundreds of tournaments and a reader is after a month's, so the page does not list
//! them. Loading a year whole on every visit would ask the database for a great deal nobody reads,
//! and cutting it into pages would only spread the same question over several visits. So a month
//! is fetched when it is pressed, as the table alone, and put under the month without the page
//! being loaded again. That needs scripting; without it the page says so and lists no month,
//! rather than listing months that lead nowhere. The months are in a template and put on the page
//! by the script that follows it, so that a browser without scripting has none to show.
//!
//! A year with no tournaments in it still has a page, since a link to it may have been kept from a
//! year that had some, and its months open on saying so; an address that is not a year is not this
//! page. A sport's page in a year (`year_sport.rs`) is drawn here as well, since it is a year's page
//! with a sport of its own, which its filter does not offer.

use std::collections::HashMap;
use std::sync::Arc;

use axum::Router;
use axum::extract::rejection::PathRejection;
use axum::extract::{Path, Request, State};
use axum::http::request::Parts;
use axum::response::Response;
use axum::routing::get;
use croquetscores_application::mediator::Mediator;
use croquetscores_application::operations::tournaments::itself::tournament_years::TournamentYears;
use croquetscores_application::operations::tournaments::websites::tournaments_in_year::TournamentsInYear;
use croquetscores_domain::tournaments::value_objects::sport::Sport;

use crate::languages::page_words::{Speaking, speaking_of};
use crate::public::PublicPages;
use crate::public::fields_of;
use crate::public::lists::tournament_lists::{
    Asked, Column, Listing, Order, Page, Sorting, asked_of, chosen_of, drawn, filter,
    keeping_filter, one_of, refused_with, send_to_days_chosen, sent_page, sent_refused_alone,
    settled_when_pressed, shown_on_year_page, sorting_read, table, years_of,
};
use crate::serving::errors::{Failed, not_there};
use crate::serving::site::website_of;
use crate::writing::dates::month_named;
use crate::writing::escape::escape;

// The page, by its year, and a month's tournaments under it, by the month. Neither is held to
// being a year or a month by the route, so each says so itself.
const YEAR_PATH: &str = "/{year}";
const MONTH_PATH: &str = "/{year}/months/{month}";

// What the page's sorting and filter are remembered as, the same for every year, so that a reader
// who sorted one year's months finds the next year's sorted alike, and a sport's page's the same
// for every sport.
fn page_of(sport: Option<Sport>) -> &'static str {
    if sport.is_some() { "sport" } else { "year" }
}

// The months' tables share one name, since sorting one month sorts every other the same way.
const TABLE: &str = "tournaments";

/// The router given, with the page and its months on it.
///
/// # Panics
///
/// Never in practice: only where a route it adds is at an address already on the router, as
/// `Router::route` says, and no two of the site's routes share one.
pub fn register_year_page(
    router: Router<Arc<Mediator>>,
    pages: &Arc<PublicPages>,
) -> Router<Arc<Mediator>> {
    let for_months = Arc::clone(pages);
    let pages = Arc::clone(pages);
    router
        .route(
            YEAR_PATH,
            get(
                move |State(mediator): State<Arc<Mediator>>,
                      year: Result<Path<String>, PathRejection>,
                      request: Request| async move {
                    // An address whose escapes are no text is no year either, and is not there,
                    // as it was before this route took every address of one part.
                    let Ok(Path(year)) = year else {
                        return Ok(not_there());
                    };
                    let (parts, _) = request.into_parts();
                    year_page(&pages, &mediator, &year, None, &parts).await
                },
            ),
        )
        .route(
            MONTH_PATH,
            get(
                move |State(mediator): State<Arc<Mediator>>,
                      asked: Result<Path<(String, String)>, PathRejection>,
                      request: Request| async move {
                    let Ok(Path((year, month))) = asked else {
                        return Ok(not_there());
                    };
                    let (parts, _) = request.into_parts();
                    month_of(&for_months, &mediator, &year, &month, None, &parts).await
                },
            ),
        )
}

// A year is four digits, the first not a nought, as it is in a tournament's address, since no
// tournament can start in any other. Anything else is not found. "0000" in particular is no year
// Postgres has, and asking it for the days of one would fail rather than find none.
fn year_in(written: &str) -> Option<i32> {
    let digits = written.as_bytes();
    let is_one =
        digits.len() == 4 && digits.iter().all(u8::is_ascii_digit) && digits.first() != Some(&b'0');
    if is_one { written.parse().ok() } else { None }
}

// A month is written with two digits, so that each month has one address and not two.
fn month_in(written: &str) -> Option<u32> {
    if written.len() != 2 || !written.bytes().all(|digit| digit.is_ascii_digit()) {
        return None;
    }
    written
        .parse()
        .ok()
        .filter(|month| (1..=12).contains(month))
}

// The sport's name in the reader's language.
fn named(speaking: &Speaking<'_>, sport: Sport) -> String {
    speaking.say(&format!("sport.{}", sport.code()), &HashMap::new())
}

// Where the page for the year written `year` is, of `sport` where it has one.
fn path_of(year: &str, sport: Option<Sport>) -> String {
    match sport {
        Some(sport) => format!("/{year}/{}", sport.code()),
        None => format!("/{year}"),
    }
}

/// The page of the year written `written`, or of `sport` in it where there is one, or not there
/// where it is not a year.
///
/// # Panics
///
/// Where the request was never placed on a website or spoken to, as `website_of` and `speaking_of`
/// say; where the reader's language, and the one it falls back to, have no words for a key it says,
/// as `Speaking::say` does; where a file it names is not among the site's, as `Assets::url` does;
/// or where the mediator does, as `Mediator::query` says. Where the domain's tables of countries
/// are at fault, as `Countries::there_are` says, which is never so in practice. Where the Markdown
/// it draws holds markup that does not begin with a tag, as `markdown_without_html` says, which is
/// never so in practice. Where `filter` does, as it says.
pub(crate) async fn year_page(
    pages: &PublicPages,
    mediator: &Mediator,
    written: &str,
    sport: Option<Sport>,
    request: &Parts,
) -> Result<Response, Failed> {
    let Some(year) = year_in(written) else {
        return Ok(not_there());
    };
    let (address, headers, extensions) = (&request.uri, &request.headers, &request.extensions);
    let fields = fields_of(address);
    if let Some(sent) = send_to_days_chosen(&fields, sport.map(Sport::code)) {
        return Ok(sent);
    }
    let website = website_of(extensions);
    // The page has a sport to offer only where it has none of its own.
    let offers_sport = sport.is_none();
    let page = page_of(sport);
    // The page lists no table of its own to sort, but a filter pressed on it is still remembered,
    // as the months' tables are asked for under it.
    if let Some(sent) =
        settled_when_pressed(&fields, address, headers, website, page, &[], offers_sport)
    {
        return Ok(sent);
    }
    let path = path_of(written, sport);
    let speaking = speaking_of(extensions);
    let asked = asked_of(&fields, headers, website, &path, page, &[], offers_sport);
    let sport_named = sport.map(|sport| named(&speaking, sport));
    let (heading, title) = match &sport_named {
        Some(named) => (
            speaking.say(
                "yearSport.heading",
                &HashMap::from([("sport", named.as_str()), ("year", written)]),
            ),
            format!("{named} {written}"),
        ),
        None => (
            speaking.say("year.heading", &HashMap::from([("year", written)])),
            written.to_owned(),
        ),
    };

    let years = mediator
        .query(TournamentYears {
            website: website.host().to_owned(),
            sport: sport.map(|sport| sport.code().to_owned()),
        })
        .await
        .map_err(Failed)?;
    // A sport's page offers no sport, so its filter says none, and every year leads to the sport's
    // page in that year, where the sport is in the path and so is not said twice.
    let bar = years_of(&years, &speaking, Some(year), &|each| {
        keeping_filter(&asked.in_address, &path_of(&each.to_string(), sport))
    });
    // Nothing is counted here, so the filter is told there are none or enough, as the year says.
    let body = format!(
        r"{}
          <h1>{}</h1>
{}",
        filter(website, &asked, &speaking, shown_on_year_page(year)),
        escape(&heading),
        months_of(&speaking, &path, latest_first(&fields, &asked)),
    );
    let page = Page {
        title: &title,
        description: Some(&heading),
        // The page's own path, which the navigation's "Tournaments" leads to only on this year's
        // page without a sport: another year's, and a sport's within this year, are pages of
        // their own and are not marked (navigation.feature).
        current_path: Some(&path),
        path: address
            .path_and_query()
            .map_or(path.as_str(), |written| written.as_str()),
        years: bar.as_ref(),
    };
    Ok(sent_page(headers, drawn(pages, extensions, &page, &body)))
}

// Whether the tournaments are sorted latest first by their start, as the address or the reader's
// device says, which is when the months run from December back to January. A month is a stretch
// of start dates, so it is the date column that turns them round; a sorting by anything else says
// nothing of dates and leaves the year in its order. The months' script turns them round by the
// same rule when a reader sorts. The page itself settles nothing of the sorting, as it lists no
// table: it only reads it, as the months' tables are asked for under it. A sorting the address
// gives twice is read as it was first given, as the months' tables read it, so that the months run
// the way their tables are sorted.
fn latest_first(fields: &[(String, String)], asked: &Asked) -> bool {
    let sorting = sorting_read(one_of(fields, TABLE).as_deref())
        .or_else(|| sorting_read(asked.remembered.get(TABLE).map(String::as_str)));
    sorting.is_some_and(|sorting| sorting.column == Column::Date && sorting.order == Order::Down)
}

// The twelve months of the year, closed, under the page's own address `base`, which is also where
// a month's tournaments are fetched from, each named whole in the reader's language as that
// language writes it on its own, which is how a list of them is read.
fn months_of(speaking: &Speaking<'_>, base: &str, latest_first: bool) -> String {
    let nothing = HashMap::new();
    let say = |key: &str| escape(&speaking.say(key, &nothing));
    let mut in_order: Vec<u32> = (1..=12).collect();
    if latest_first {
        in_order.reverse();
    }
    let months = in_order
        .into_iter()
        .map(|month| {
            format!(
                r#"          <li class="year-month" data-month="{month:02}" data-state="closed">
            <button type="button" class="year-month-toggle" id="month-toggle-{month:02}" aria-expanded="false"><span class="year-month-mark" aria-hidden="true">+</span> <span class="year-month-name">{}</span></button>
            <div class="year-month-body" hidden></div>
          </li>"#,
                escape(month_named(month, speaking.language.tag)),
            )
        })
        .collect::<Vec<_>>()
        .join("\n");
    format!(
        r#"        <section class="year-months" data-base="{}" data-latest-first="{latest_first}" data-failed="{}" data-show-all="{}" data-hide-all="{}">
          <noscript><p class="notice">{}</p></noscript>
          <template>
            <button type="button" class="year-months-all"><span class="year-month-mark" aria-hidden="true">+</span> <span class="year-months-all-words">{}</span></button>
            <ol class="year-month-list">
{months}
            </ol>
          </template>{MONTHS_SCRIPT}
        </section>"#,
        escape(base),
        say("year.monthFailed"),
        say("year.showAll"),
        say("year.hideAll"),
        say("year.needsScripting"),
        say("year.showAll"),
    )
}

/// A month's table as a page of its own would draw it, and nothing round it. The links in it are
/// the page's, so that a flag leads to the page narrowed to its country; only sorting stays in the
/// month, by the months' script.
///
/// # Panics
///
/// Where the request was never placed on a website or spoken to, as `website_of` and `speaking_of`
/// say; where the reader's language, and the one it falls back to, have no words for a key it says,
/// as `Speaking::say` does; where a file it names is not among the site's, as `Assets::url` does;
/// or where the mediator does, as `Mediator::query` says. Where the domain's tables of countries
/// are at fault, as `Countries::there_are` says, which is never so in practice.
pub(crate) async fn month_of(
    pages: &PublicPages,
    mediator: &Mediator,
    written_year: &str,
    written_month: &str,
    sport: Option<Sport>,
    request: &Parts,
) -> Result<Response, Failed> {
    let (Some(year), Some(month)) = (year_in(written_year), month_in(written_month)) else {
        return Ok(not_there());
    };
    let (address, headers, extensions) = (&request.uri, &request.headers, &request.extensions);
    let fields = fields_of(address);
    let website = website_of(extensions);
    let offers_sport = sport.is_none();
    let page = page_of(sport);
    if let Some(sent) = settled_when_pressed(
        &fields,
        address,
        headers,
        website,
        page,
        &[TABLE],
        offers_sport,
    ) {
        return Ok(sent);
    }
    let speaking = speaking_of(extensions);
    let asked = asked_of(
        &fields,
        headers,
        website,
        &path_of(written_year, sport),
        page,
        &[TABLE],
        offers_sport,
    );
    let mut chose = chosen_of(&asked);
    if let Some(sport) = sport {
        chose.sport = Some(sport.code().to_owned());
    }
    let listed = mediator
        .query(TournamentsInYear {
            website: website.host().to_owned(),
            year: f64::from(year),
            chose,
            month: Some(f64::from(month)),
        })
        .await;
    let listed = match listed {
        Ok(listed) => listed,
        Err(failure) => {
            return match refused_with(&failure) {
                Some(code) => Ok(sent_refused_alone(&speaking, code)),
                None => Err(Failed(failure)),
            };
        }
    };
    let sport_named = sport.map_or_else(String::new, |sport| named(&speaking, sport));
    let none = speaking.say(
        if sport.is_some() {
            "yearSport.monthNone"
        } else {
            "year.monthNone"
        },
        &HashMap::from([
            ("month", month_named(month, speaking.language.tag)),
            ("year", written_year),
            ("sport", sport_named.as_str()),
        ]),
    );
    let named_by = format!("month-toggle-{month:02}");
    Ok(sent_page(
        headers,
        table(
            &Listing {
                table: TABLE,
                heading: "",
                // Named by the month's own button, which is its heading, so that a month is not
                // headed twice.
                named_by: Some(&named_by),
                none: &none,
                listed: &listed,
                sorted_at_first: Some(Sorting {
                    column: Column::Date,
                    order: Order::Up,
                }),
                with_year: false,
                this_year: None,
                unsorted: false,
                removed_at: None,
                after: "",
            },
            &asked,
            &speaking,
            &pages.assets,
        ),
    ))
}

// What presses on a month, and what sorts the months' tables, do not load the page. A press on a
// row beyond its link follows the name's link, as the rows of every other table do, since a script
// put in by innerHTML is not run and so the table's own cannot do it. Word for word, comments and
// all, as it has always been sent.
pub(crate) const MONTHS_SCRIPT: &str = r#"
    <script>
      (function () {
        var root = document.currentScript.parentElement;
        root.appendChild(root.querySelector("template").content.cloneNode(true));
        // How the tables are sorted, which is the page's and not a month's: a
        // month sorted sorts every other open month the same way, and one
        // opened afterwards begins sorted so too.
        var sorting = null;
        // "keep" is what tells the server the reader pressed a column, to be
        // remembered by their device, and "forget" that they put the usual
        // order back, as opposed to a month opened with the sorting it already
        // had.
        function searchFor(pressed) {
          var query = new URLSearchParams(window.location.search);
          if (sorting !== null) query.set("tournaments", sorting);
          if (pressed === "keep") query.set("keep", "tournaments");
          if (pressed === "forget") {
            query.delete("tournaments");
            query.set("forget", "tournaments");
          }
          var written = query.toString();
          return written === "" ? "" : "?" + written;
        }
        // The months follow the date column: December first while the
        // tournaments are latest first, and the order of the year otherwise.
        // The server draws them so (latestFirst, below), and says which in
        // data-latest-first, so that what is kept here begins as the page was
        // drawn and not as though nothing had been sorted. Moving a month keeps
        // it as it is, open or closed, with what it loaded. Says whether any
        // moved; none are touched when none need to, which would only cost a
        // reader the focus they had.
        var latestFirst = root.dataset.latestFirst === "true";
        function arrange() {
          var list = root.querySelector(".year-month-list");
          var months = Array.prototype.slice.call(list.children);
          var wanted = months.slice().sort(function (one, other) {
            var by = Number(one.dataset.month) - Number(other.dataset.month);
            return latestFirst ? -by : by;
          });
          var moved = wanted.some(function (month, at) { return month !== months[at]; });
          if (moved) wanted.forEach(function (month) { list.appendChild(month); });
          return moved;
        }
        // The month the reader sorted from is put at the top of the page, since
        // turning the months round would otherwise leave them looking at some
        // other month. Only once the tables have been reloaded, which changes
        // how tall each month is and so where this one comes to rest; scrolling
        // before that as well would pull back a reader who had already moved on.
        function sortFrom(month, pressed) {
          var moved = arrange();
          var opened = Array.prototype.slice.call(
            root.querySelectorAll('.year-month[data-state="open"]')
          );
          var reloading = opened.map(function (open) { return load(open, pressed); });
          if (!moved) return;
          Promise.all(reloading).then(function () { month.scrollIntoView(); });
        }
        function show(month, open) {
          month.querySelector(".year-month-body").hidden = !open;
          month.dataset.state = open ? "open" : "closed";
          var toggle = month.querySelector(".year-month-toggle");
          toggle.setAttribute("aria-expanded", String(open));
          toggle.querySelector(".year-month-mark").textContent = open ? "-" : "+";
          refreshAll();
        }
        // What the control says depends on how many months are open, which a
        // month failing to load changes without being shown or hidden.
        function refreshAll() {
          var every = root.querySelectorAll('.year-month[data-state="open"]').length === 12;
          var all = root.querySelector(".year-months-all");
          all.querySelector(".year-month-mark").textContent = every ? "-" : "+";
          all.querySelector(".year-months-all-words").textContent = every ? root.dataset.hideAll : root.dataset.showAll;
          all.dataset.every = String(every);
        }
        function reveal(month) {
          if (month.dataset.state === "open" || month.hasAttribute("aria-busy")) return;
          if (month.dataset.loaded === searchFor(null)) show(month, true);
          else load(month, null);
        }
        function load(month, pressed) {
          var body = month.querySelector(".year-month-body");
          var search = searchFor(pressed);
          month.setAttribute("aria-busy", "true");
          // Only the newest asking for a month is kept: a sorting pressed twice
          // sends two, and the older answer may arrive after the newer.
          var ticket = String(Number(month.dataset.ticket || 0) + 1);
          month.dataset.ticket = ticket;
          var current = function () { return month.dataset.ticket === ticket; };
          return fetch(root.dataset.base + "/months/" + month.dataset.month + search, {
            credentials: "same-origin",
          })
            .then(function (answer) {
              // A filter the server refuses is answered with the reason, which
              // is shown in the month, and anything else that is not the table
              // is a failure to load it.
              if (!answer.ok && answer.status !== 422) {
                throw new Error(String(answer.status));
              }
              return answer.text().then(function (html) {
                if (!current()) return;
                body.innerHTML = html;
                body.hidden = false;
                if (!answer.ok) {
                  month.dataset.state = "failed";
                  refreshAll();
                  return;
                }
                Array.prototype.forEach.call(
                  body.querySelectorAll(".tournament-list"),
                  function (list) { list.classList.add("tournament-list-pressable"); }
                );
                month.dataset.loaded = searchFor(null);
                show(month, true);
              });
            })
            .catch(function () {
              if (!current()) return;
              body.textContent = root.dataset.failed;
              body.hidden = false;
              month.dataset.state = "failed";
              refreshAll();
            })
            .then(function () { if (current()) month.removeAttribute("aria-busy"); });
        }
        root.addEventListener("click", function (event) {
          if (event.target.closest(".year-months-all") !== null) {
            // Asked once before any month changes, since each change rewrites
            // what the control says. A month that fails to load leaves it
            // offering to show.
            var hiding = event.target.closest(".year-months-all").dataset.every === "true";
            Array.prototype.forEach.call(root.querySelectorAll(".year-month"), function (month) {
              if (hiding) show(month, false);
              else reveal(month);
            });
            return;
          }
          var toggle = event.target.closest(".year-month-toggle");
          if (toggle !== null) {
            var month = toggle.closest(".year-month");
            if (month.dataset.state === "open") {
              show(month, false);
            } else {
              reveal(month);
            }
            return;
          }
          var sort = event.target.closest(".year-month-body thead a");
          if (sort !== null) {
            event.preventDefault();
            sorting = new URLSearchParams(sort.search).get("tournaments");
            latestFirst = sorting === "date-down";
            sortFrom(sort.closest(".year-month"), "keep");
            return;
          }
          var usual = event.target.closest(".year-month-body .tournament-list-usual a");
          if (usual !== null) {
            event.preventDefault();
            sorting = null;
            latestFirst = false;
            sortFrom(usual.closest(".year-month"), "forget");
            return;
          }
          var row = event.target.closest(".year-month-body tbody tr");
          if (row === null || event.target.closest("a") !== null) return;
          if (String(window.getSelection()) !== "") return;
          var link = row.querySelector(".tournament-name");
          if (link !== null) link.click();
        });
      })();
    </script>"#;
