//! What every competition's pages share: finding the competition, what is not a page and where an
//! old address leads, the heading, the section bar with the competition marked, the views offered,
//! which view the competition's own address shows, and what is said under its results. Each view
//! draws only what is its own: so far a block's grid (block.rs) and its summary
//! (`block_summary.rs`), a knockout's grid and its summary (knockout.rs), a Swiss's grid and its
//! summary (swiss.rs), a test's grid (test.rs), and every kind's order of play
//! (`order_of_play.rs`). A block's, a knockout's and a Swiss's pages are under the tournament's
//! "competitions", and a test's under its "tests".
//!
//! A reader keeps the view they chose until they choose another. Opening a view at its own address
//! is choosing it, and a competition's own address, where the section bar and every other page
//! lead, shows the view chosen last, or the grid where none has been. The pages have no scripting,
//! so the choice is kept in a cookie the server reads, as the theme is (theme.rs), and it is one
//! for every competition rather than one a competition, so that a reader who wants the summary on
//! a phone chooses it once.
//!
//! A test in a group marks its group in the section bar, and offers the group's Summary and tests
//! above its heading.
//!
//! Beside the views is a printer, which prints the page, with what cuts a grid or a draw wider than
//! the paper into pieces that fit it (`print_pieces.rs`).
//!
//! An archived competition and a slug no competition has are not pages, any more than a
//! tournament a reader is not sent to is. An address the tournament has moved on from leads to the
//! same page of the competition where the tournament is now.

use std::collections::HashMap;
use std::sync::Arc;

use axum::Router;
use axum::extract::rejection::PathRejection;
use axum::extract::{Path, Request, State};
use axum::http::HeaderValue;
use axum::http::header::SET_COOKIE;
use axum::http::request::Parts;
use axum::response::Response;
use axum::routing::get;
use croquetscores_application::mediator::Mediator;
use croquetscores_application::operations::tournaments::public_pages::public_block_of_tournament::{
    BlockToRead, PublicBlockOfTournament,
};
use croquetscores_application::operations::tournaments::public_pages::public_knockout_of_tournament::{
    KnockoutToRead, PublicKnockoutOfTournament,
};
use croquetscores_application::operations::tournaments::public_pages::public_swiss_of_tournament::{
    PublicSwissOfTournament, SwissToRead,
};
use croquetscores_application::operations::tournaments::public_pages::public_test_of_tournament::{
    PublicTestOfTournament, TestToRead,
};
use croquetscores_application::operations::tournaments::public_pages::tournament_for_readers::CompetitionOfTournament;
use croquetscores_application::operations::tournaments::public_pages::tournament_of_page::TournamentHeading;
use croquetscores_domain::read_only_date::ReadOnlyDate;

use crate::languages::page_words::{Speaking, speaking_of};
use crate::public::PublicPages;
use crate::public::fields_of;
use crate::public::lists::tournament_lists::sent_page;
use crate::public::tournaments::block::grid;
use crate::public::tournaments::block_summary::summary;
use crate::public::tournaments::games_sorting::{PAGE as SORTING_PAGE, games_sortable};
use crate::public::tournaments::knockout::{knockout_grid, knockout_summary};
use crate::public::tournaments::order_of_play::{
    block_order_of_play, knockout_order_of_play, swiss_order_of_play, test_order_of_play,
};
use crate::public::tournaments::print_pieces::PRINT_PIECES_SCRIPT;
use crate::public::tournaments::swiss::swiss_table;
use crate::public::tournaments::test::test_grid;
use crate::public::tournaments::tournament_pages::{
    TournamentPage, group_address, group_links, is_a_year, moved_on, refused_as,
    tournament_page_drawn,
};
use crate::readers::cookies::decoded_cookie_of;
use crate::readers::remembered_sorting::{kept_for_a_year, settle_what_was_pressed};
use crate::requests::requested_at::RequestedAt;
use crate::serving::assets::Assets;
use crate::serving::errors::{Failed, not_there};
use crate::serving::site::website_of;
use crate::writing::escape::escape;

// A competition's own address, by the tournament's year, sport and name, what the tournament keeps
// it under, and the competition's slug. The year is not held to being one by the route, so the
// page says so itself.
fn competition_path(base: Base) -> String {
    format!(
        "/{{year}}/{{sport}}/{{slug}}/{}/{{competition}}",
        base.written()
    )
}

// What a tournament keeps a competition under in its address: a block, a knockout and a Swiss
// under its competitions, and a test under its tests.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Base {
    Competitions,
    Tests,
}

impl Base {
    fn written(self) -> &'static str {
        match self {
            Self::Competitions => "competitions",
            Self::Tests => "tests",
        }
    }
}

/// A view of a competition.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CompetitionView {
    /// Every result at once: a block's grid.
    Grid,
    /// A short table for a phone: a block's summary.
    Summary,
    /// Every game, the oldest first.
    OrderOfPlay,
}

// A view as it is offered.
struct Offered {
    view: CompetitionView,
    // What the cookie calls it.
    name: &'static str,
    // Where it is found after the competition's own address.
    path: &'static str,
    // The words it is offered by.
    word: &'static str,
}

// Each view, in the order offered.
const VIEWS: &[Offered] = &[
    Offered {
        view: CompetitionView::Grid,
        name: "grid",
        path: "/grid",
        word: "competition.view.grid",
    },
    Offered {
        view: CompetitionView::Summary,
        name: "summary",
        path: "/summary",
        word: "competition.view.summary",
    },
    Offered {
        view: CompetitionView::OrderOfPlay,
        name: "orderOfPlay",
        path: "/order-of-play",
        word: "competition.view.orderOfPlay",
    },
];

// Named for the block, whose pages had views first, and kept so, since a reader's choice made then
// is still theirs.
const VIEW_COOKIE: &str = "blockView";

// What answers asking for a block as there being nothing at the address at all.
const NO_BLOCK: &[&str] = &[
    "PublicBlockOfTournament.NoSuchTournament",
    "PublicBlockOfTournament.NoSuchCompetition",
];

// What answers asking for a knockout as there being nothing at the address at all.
const NO_KNOCKOUT: &[&str] = &[
    "PublicKnockoutOfTournament.NoSuchTournament",
    "PublicKnockoutOfTournament.NoSuchCompetition",
];

// What answers asking for a Swiss as there being nothing at the address.
const NO_SWISS: &[&str] = &[
    "PublicSwissOfTournament.NoSuchTournament",
    "PublicSwissOfTournament.NoSuchCompetition",
    "PublicSwissOfTournament.NotASwiss",
];

// What answers asking for a test as there being nothing at the address.
const NO_TEST: &[&str] = &[
    "PublicTestOfTournament.NoSuchTournament",
    "PublicTestOfTournament.NoSuchCompetition",
    "PublicTestOfTournament.NotATest",
];

// The views each kind offers, in the order offered.
const BLOCK_VIEWS: &[CompetitionView] = &[
    CompetitionView::Grid,
    CompetitionView::Summary,
    CompetitionView::OrderOfPlay,
];
const KNOCKOUT_VIEWS: &[CompetitionView] = &[
    CompetitionView::Grid,
    CompetitionView::Summary,
    CompetitionView::OrderOfPlay,
];
const SWISS_VIEWS: &[CompetitionView] = &[
    CompetitionView::Grid,
    CompetitionView::Summary,
    CompetitionView::OrderOfPlay,
];
// A test has no summary, its grid being already as short as one.
const TEST_VIEWS: &[CompetitionView] = &[CompetitionView::Grid, CompetitionView::OrderOfPlay];

// A competition of any kind that has pages, as its pages are given it. A test is given the name
// it is said by, which its teams' names make in the reader's language.
enum Found {
    Block(BlockToRead),
    Knockout(KnockoutToRead),
    Swiss(SwissToRead),
    Test(TestToRead, String),
}

impl Found {
    fn tournament(&self) -> &TournamentHeading {
        match self {
            Self::Block(asked) => &asked.tournament,
            Self::Knockout(asked) => &asked.tournament,
            Self::Swiss(asked) => &asked.tournament,
            Self::Test(asked, _) => &asked.tournament,
        }
    }

    fn name(&self) -> &str {
        match self {
            Self::Block(asked) => &asked.block.name,
            Self::Knockout(asked) => &asked.knockout.name,
            Self::Swiss(asked) => &asked.swiss.name,
            Self::Test(_, name) => name,
        }
    }

    fn offered(&self) -> &'static [CompetitionView] {
        match self {
            Self::Block(_) => BLOCK_VIEWS,
            Self::Knockout(_) => KNOCKOUT_VIEWS,
            Self::Swiss(_) => SWISS_VIEWS,
            Self::Test(..) => TEST_VIEWS,
        }
    }

    // A block's grid is as wide as it has players and a knockout's draw as wide as it has rounds,
    // so they are printed across the paper; a Swiss's table and a test's are narrow and long, so
    // up it.
    fn paper(&self) -> &'static str {
        match self {
            Self::Block(_) | Self::Knockout(_) => "landscape",
            Self::Swiss(_) | Self::Test(..) => "portrait",
        }
    }

    // The most hoops its games are played to, whether it is played as Advantage, and the most
    // usual for its sport; nothing for a test, whose games are the teams' players' own.
    fn played_to(&self) -> Option<(Option<u32>, bool, u32)> {
        match self {
            Self::Block(asked) => Some((
                asked.block.maximum_hoops,
                asked.block.advantage,
                asked.usual_maximum_hoops,
            )),
            Self::Knockout(asked) => Some((
                asked.knockout.maximum_hoops,
                asked.knockout.advantage,
                asked.usual_maximum_hoops,
            )),
            Self::Swiss(asked) => Some((
                asked.swiss.maximum_hoops,
                asked.swiss.advantage,
                asked.usual_maximum_hoops,
            )),
            Self::Test(..) => None,
        }
    }

    // Each view of the kinds that offer it. A view not offered is not asked for, since the page
    // is not there, so it is drawn as the order of play rather than as nothing.
    fn drawn(&self, view: CompetitionView, drawing: &Drawing<'_>) -> String {
        let Drawing {
            request,
            now,
            speaking,
            assets,
        } = *drawing;
        match (self, view) {
            (Self::Block(asked), CompetitionView::Grid) => grid(asked, speaking, assets),
            (Self::Block(asked), CompetitionView::Summary) => summary(asked, speaking, assets),
            (Self::Block(asked), CompetitionView::OrderOfPlay) => {
                block_order_of_play(asked, request, now, speaking, assets)
            }
            (Self::Swiss(asked), CompetitionView::Grid) => {
                swiss_table(asked, true, speaking, assets)
            }
            // A Swiss's summary is its grid's table without the results, so that it is never wider
            // than a phone (swiss_summary.feature).
            (Self::Swiss(asked), CompetitionView::Summary) => {
                swiss_table(asked, false, speaking, assets)
            }
            (Self::Swiss(asked), CompetitionView::OrderOfPlay) => {
                swiss_order_of_play(asked, request, now, speaking, assets)
            }
            (Self::Knockout(asked), CompetitionView::Grid) => {
                knockout_grid(asked, speaking, assets)
            }
            (Self::Knockout(asked), CompetitionView::Summary) => {
                knockout_summary(asked, speaking, assets)
            }
            (Self::Knockout(asked), CompetitionView::OrderOfPlay) => {
                knockout_order_of_play(asked, request, now, speaking, assets)
            }
            (Self::Test(asked, _), CompetitionView::OrderOfPlay) => {
                test_order_of_play(asked, request, now, speaking, assets)
            }
            (Self::Test(asked, _), _) => test_grid(asked, speaking),
        }
    }
}

// What a view is drawn for: the request, the moment it arrived, the reader's language, and the
// site's assets.
#[derive(Clone, Copy)]
struct Drawing<'a> {
    request: &'a Parts,
    now: ReadOnlyDate,
    speaking: &'a Speaking<'a>,
    assets: &'a Assets,
}

// The competition found at `asking`, asked of as a block, then, where it is not one, as a
// knockout, and then as a Swiss; nothing where none is there. Each is asked in full, in turn,
// since the kind is only known from the answer.
async fn competition_at(
    mediator: &Mediator,
    website: &str,
    asking: &Asking<'_>,
) -> Result<Option<Found>, Failed> {
    match mediator
        .query(PublicBlockOfTournament {
            website: website.to_owned(),
            address: asking.address.to_owned(),
            slug: asking.competition.to_owned(),
        })
        .await
    {
        Ok(asked) => return Ok(Some(Found::Block(asked))),
        Err(failure) if refused_as(&failure, NO_BLOCK) => return Ok(None),
        Err(failure) if !refused_as(&failure, &["PublicBlockOfTournament.NotABlock"]) => {
            return Err(Failed(failure));
        }
        Err(_) => {}
    }
    match mediator
        .query(PublicKnockoutOfTournament {
            website: website.to_owned(),
            address: asking.address.to_owned(),
            slug: asking.competition.to_owned(),
        })
        .await
    {
        Ok(asked) => return Ok(Some(Found::Knockout(asked))),
        Err(failure) if refused_as(&failure, NO_KNOCKOUT) => return Ok(None),
        Err(failure) if !refused_as(&failure, &["PublicKnockoutOfTournament.NotAKnockout"]) => {
            return Err(Failed(failure));
        }
        Err(_) => {}
    }
    match mediator
        .query(PublicSwissOfTournament {
            website: website.to_owned(),
            address: asking.address.to_owned(),
            slug: asking.competition.to_owned(),
        })
        .await
    {
        Ok(asked) => Ok(Some(Found::Swiss(asked))),
        Err(failure) if refused_as(&failure, NO_SWISS) => Ok(None),
        Err(failure) => Err(Failed(failure)),
    }
}

// The test found at `asking` among the tournament's tests; nothing where none is there, or what is
// there is not a test. It is said by its teams' names, as "Australia vs England", in the reader's
// language, where the section bar, which has less room, says it by their short names.
async fn test_at(
    mediator: &Mediator,
    website: &str,
    asking: &Asking<'_>,
    speaking: &Speaking<'_>,
) -> Result<Option<Found>, Failed> {
    match mediator
        .query(PublicTestOfTournament {
            website: website.to_owned(),
            address: asking.address.to_owned(),
            slug: asking.competition.to_owned(),
        })
        .await
    {
        Ok(asked) => {
            let [first, second] = &asked.test.teams;
            let name = speaking.say(
                "tournament.test",
                &HashMap::from([
                    ("first", first.name.as_str()),
                    ("second", second.name.as_str()),
                ]),
            );
            Ok(Some(Found::Test(asked, name)))
        }
        Err(failure) if refused_as(&failure, NO_TEST) => Ok(None),
        Err(failure) => Err(Failed(failure)),
    }
}

/// The router given, with the competitions' pages on it, those under the tournament's
/// competitions and those under its tests: each competition's own address, which shows the view
/// chosen last and chooses nothing, then each view at its own, which chooses it.
pub fn register_competition_pages(
    mut router: Router<Arc<Mediator>>,
    pages: &Arc<PublicPages>,
) -> Router<Arc<Mediator>> {
    for base in [Base::Competitions, Base::Tests] {
        router = served(router, pages, base, "", None);
        for offered in VIEWS {
            router = served(router, pages, base, offered.path, Some(offered.view));
        }
    }
    router
}

// The router given, with the competition's page at `path` after its own address on it, showing
// `view`, or where nothing is said, the view chosen last.
fn served(
    router: Router<Arc<Mediator>>,
    pages: &Arc<PublicPages>,
    base: Base,
    path: &'static str,
    view: Option<CompetitionView>,
) -> Router<Arc<Mediator>> {
    let pages = Arc::clone(pages);
    router.route(
        &format!("{}{path}", competition_path(base)),
        get(
            move |State(mediator): State<Arc<Mediator>>,
                  asked: Result<Path<(String, String, String, String)>, PathRejection>,
                  requested_at: RequestedAt,
                  request: Request| async move {
                let Ok(Path((year, sport, slug, competition))) = asked else {
                    return Ok(not_there());
                };
                if !is_a_year(&year) {
                    return Ok(not_there());
                }
                let (parts, _) = request.into_parts();
                let address = format!("{year}/{sport}/{slug}");
                let asking = Asking {
                    address: &address,
                    base,
                    competition: &competition,
                    path,
                    view,
                };
                competition_page(&pages, &mediator, &asking, requested_at.moment(), &parts).await
            },
        ),
    )
}

// Which competition's page is asked for, and which view of it.
struct Asking<'a> {
    address: &'a str,
    base: Base,
    competition: &'a str,
    path: &'a str,
    view: Option<CompetitionView>,
}

// The view the reader whose request is `request` chose last, of those `offered`, or the first
// offered, the grid, where they have chosen none, or one this competition does not offer: a
// cookie that names no view offered means as much.
fn chosen_by(request: &Parts, offered: &[CompetitionView]) -> CompetitionView {
    decoded_cookie_of(&request.headers, VIEW_COOKIE)
        .and_then(|written| VIEWS.iter().find(|each| each.name == written))
        .map(|each| each.view)
        .filter(|view| offered.contains(view))
        .or_else(|| offered.first().copied())
        .unwrap_or(CompetitionView::Grid)
}

// The printer's path.
const PRINTER_PATH: &str = "M19 8H5a3 3 0 0 0-3 3v6h4v4h12v-4h4v-6a3 3 0 0 0-3-3Zm-3 11H8v-5h8v5Zm3-7a1 1 0 1 1 0-2 1 1 0 0 1 0 2ZM18 3H6v4h12V3Z";

// What shows the printer and prints the page when it is pressed. A constant, so that the policy for
// what a page may run can name it by its hash (requests/security_headers.rs).
pub(crate) const PRINT_BUTTON_SCRIPT: &str = r#"
              (function () {
                var button = document.currentScript.parentElement.querySelector(".print-button");
                button.hidden = false;
                button.addEventListener("click", function () {
                  window.print();
                });
              })();
            "#;

// A printer, pressed to print the page. It is drawn hidden and shown by the script beside it, since
// without scripting pressing it does nothing, and a button that does nothing is worse than none.
// The script is written beside the button, as the search's is (layout.rs), so that the button is
// never seen and then taken away. The button is looked for in the script's parent, which is the
// group of the views and the printer, so the script has to stay in the group with the button;
// anything else put between them is passed over.
fn print_button(speaking: &Speaking<'_>) -> String {
    format!(
        r#"            <button type="button" class="print-button" hidden>
              <svg class="icon icon-printer" viewBox="0 0 24 24" aria-hidden="true" focusable="false"><path d="{PRINTER_PATH}" /></svg>
              <span class="visually-hidden">{}</span>
            </button>
            <script>{PRINT_BUTTON_SCRIPT}</script>"#,
        escape(&speaking.say("competition.print", &HashMap::new()))
    )
}

// The views `offered`, each leading to its own address after `here`, the one being read marked as
// such.
fn views_offered(
    here: &str,
    offered: &[CompetitionView],
    current: CompetitionView,
    speaking: &Speaking<'_>,
) -> String {
    let nothing = HashMap::new();
    let each: Vec<String> = VIEWS
        .iter()
        .filter(|each| offered.contains(&each.view))
        .map(|offered| {
            format!(
                r#"              <li><a class="competition-view" href="{}"{}>{}</a></li>"#,
                escape(&format!("{here}{}", offered.path)),
                if offered.view == current {
                    r#" aria-current="page""#
                } else {
                    ""
                },
                escape(&speaking.say(offered.word, &nothing))
            )
        })
        .collect();
    format!(
        r#"          <nav class="competition-views" aria-label="{}">
            <ul>
{}
            </ul>
          </nav>"#,
        escape(&speaking.say("competition.views", &nothing)),
        each.join("\n")
    )
}

// A test in a group is one of its group's, so its page marks the group rather than itself, and
// offers the group's Summary and tests above its heading, as the group's page does. The group's
// address, and those links, for the competition at `here`; nothing and no links for a competition
// in no group.
fn group_of(
    tournament: &TournamentHeading,
    here: &str,
    speaking: &Speaking<'_>,
) -> (Option<String>, String) {
    let group = tournament
        .competitions
        .iter()
        .find(|each| format!("/{}", each.address) == here)
        .and_then(|each| each.group.as_ref());
    let group_here = group.map(|group| group_address(&tournament.address, &group.slug));
    let links = group.map_or_else(String::new, |group| {
        let tests: Vec<&CompetitionOfTournament> = tournament
            .competitions
            .iter()
            .filter(|each| {
                each.group
                    .as_ref()
                    .is_some_and(|theirs| theirs.slug == group.slug)
            })
            .collect();
        format!(
            "{}\n",
            group_links(&tournament.address, group, &tests, here, speaking)
        )
    });
    (group_here, links)
}

async fn competition_page(
    pages: &PublicPages,
    mediator: &Mediator,
    asking: &Asking<'_>,
    now: ReadOnlyDate,
    request: &Parts,
) -> Result<Response, Failed> {
    let website = website_of(&request.extensions);
    let speaking = speaking_of(&request.extensions);
    let found = match asking.base {
        Base::Competitions => competition_at(mediator, website.host(), asking).await?,
        Base::Tests => test_at(mediator, website.host(), asking, &speaking).await?,
    };
    let Some(found) = found else {
        return Ok(not_there());
    };
    let offered = found.offered();
    // A view the competition does not offer is no page of it.
    if asking.view.is_some_and(|view| !offered.contains(&view)) {
        return Ok(not_there());
    }
    let tournament = found.tournament();
    let rest = format!("/{}/{}", asking.base.written(), asking.competition);
    // An address the tournament has moved on from leads to the same view where it is now. It
    // chooses nothing until it is followed.
    if let Some(moved) = moved_on(
        tournament,
        asking.address,
        &format!("{rest}{}", asking.path),
    ) {
        return Ok(moved);
    }
    let shown = asking.view.unwrap_or_else(|| chosen_by(request, offered));
    // A heading of the order of play pressed is remembered, and the reader sent on to the address
    // without it.
    if shown == CompetitionView::OrderOfPlay {
        let fields = fields_of(&request.uri);
        if let Some(settled) = settle_what_was_pressed(
            &fields,
            &request.uri,
            &request.headers,
            SORTING_PAGE,
            &[games_sortable(&fields)],
            Vec::new(),
        ) {
            return Ok(settled);
        }
    }
    let name = found.name();
    let here = format!("/{}{rest}", tournament.address);
    let drawn_view = found.drawn(
        shown,
        &Drawing {
            request,
            now,
            speaking: &speaking,
            assets: &pages.assets,
        },
    );
    let (group_here, links) = group_of(tournament, &here, &speaking);
    let body = format!(
        r#"{links}          <h1 class="print-tournament visually-hidden">{}</h1>
          <div class="competition-heading" data-print="{}">
            <h2 id="competition-heading">{}</h2>
            <div class="competition-actions">
{}
{}
            </div>
          </div>
{drawn_view}
{}
{PRINT_PIECES_SCRIPT}"#,
        escape(&tournament.name),
        found.paper(),
        escape(name),
        views_offered(&here, offered, shown, &speaking),
        print_button(&speaking),
        played_to_note(&found, &speaking),
    );
    let drawn = tournament_page_drawn(
        pages,
        request,
        &TournamentPage {
            tournament,
            played_by_teams: matches!(found, Found::Test(..)),
            title: name,
            description: None,
            current_section: group_here.as_deref().unwrap_or(&here),
        },
        &body,
    );
    let mut sent = sent_page(&request.headers, drawn);
    // Opening a view at its own address is choosing it.
    if let Some(chosen) = asking.view
        && let Some(offered) = VIEWS.iter().find(|offered| offered.view == chosen)
        && let Ok(cookie) = HeaderValue::from_str(&kept_for_a_year(VIEW_COOKIE, offered.name))
    {
        sent.headers_mut().append(SET_COOKIE, cookie);
    }
    Ok(sent)
}

// What a block, a knockout or a Swiss says under its results: that it is played as Advantage Golf
// Croquet, or of how many hoops its games are played to, where that is not the usual for the
// sport. A reader seeing every winning score under 26 cannot otherwise tell a competition played
// to 14 from one whose games were not played out. One played to the usual says nothing, as does
// one with no most, and so does a test, since its games are the teams' players' own.
fn played_to_note(found: &Found, speaking: &Speaking<'_>) -> String {
    let Some((maximum_hoops, advantage, usual_maximum_hoops)) = found.played_to() else {
        return String::new();
    };
    // An Advantage competition says it is that instead, since each of its games has its own
    // targets and there is no number of hoops it is played to.
    if advantage {
        return format!(
            r#"          <p class="competition-advantage">{}</p>"#,
            escape(&speaking.say("competition.advantage", &HashMap::new()))
        );
    }
    match maximum_hoops {
        Some(hoops) if hoops != usual_maximum_hoops => {
            let hoops = hoops.to_string();
            format!(
                r#"          <p class="competition-played-to">{}</p>"#,
                escape(&speaking.say(
                    "competition.playedTo",
                    &HashMap::from([("hoops", hoops.as_str())])
                ))
            )
        }
        _ => String::new(),
    }
}
