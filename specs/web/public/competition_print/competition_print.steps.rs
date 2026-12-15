//! A competition's page as it is printed, in a real browser.
//!
//! What the printer is shown is the page under the browser's print rules, which a browser can be
//! asked to apply to the page on the screen, so that what is checked is what the stylesheet says
//! rather than a print preview nobody can read back. The paper's shape is the page's named page,
//! which the browser reports as the `page` of the body it is set on.
use cucumber::{then, when};
use playwright_rs::protocol::{EmulateMediaOptions, Media, Viewport};
use playwright_rs::{BoundingBox, Locator};

use crate::support::page_reads::trimmed;
use crate::support::world::WebWorld;

fn print_button(world: &WebWorld) -> Locator {
    world.page().locator("main .print-button")
}

fn results(world: &WebWorld) -> Locator {
    world
        .page()
        .locator("main :is(.block-grid, .knockout, .swiss, .test-matches)")
}

async fn visible(found: &Locator) -> bool {
    found.is_visible().await.expect("whether it is seen read")
}

async fn box_of(found: &Locator) -> Option<BoundingBox> {
    found.bounding_box().await.expect("it measured")
}

/// Both boxes, where both are drawn.
///
/// # Panics
///
/// Where either is not drawn.
fn both(first: Option<BoundingBox>, second: Option<BoundingBox>) -> (BoundingBox, BoundingBox) {
    match (first, second) {
        (Some(first), Some(second)) => (first, second),
        _ => panic!("One of them is not drawn."),
    }
}

async fn media(world: &WebWorld, media: Media) {
    world
        .page()
        .emulate_media(EmulateMediaOptions::builder().media(media).build())
        .await
        .expect("the media emulated");
}

async fn dispatch(world: &WebWorld, event: &str) {
    world
        .page()
        .evaluate::<_, ()>(
            "(name) => { globalThis.dispatchEvent(new Event(name)); }",
            Some(&event),
        )
        .await
        .unwrap_or_else(|failure| panic!("{event} could not be sent: {failure}"));
}

// What the paper is wide enough for is the page's own, kept as a setting of the stylesheet's,
// which a scenario narrows so that a few players are already too many.
#[when(expr = "the paper is {int} pixels wide")]
async fn the_paper_is_pixels_wide(world: &mut WebWorld, width: u32) {
    world
        .page()
        .evaluate::<_, ()>(
            r#"(pixels) => {
              globalThis.document.documentElement.style.setProperty(
                "--print-width",
                `${String(pixels)}px`,
              );
            }"#,
            Some(&width),
        )
        .await
        .expect("the paper narrowed");
}

// The events a browser sends the page just before it lays it out for the printer and just after
// it is printed, which the page cuts a wide grid up between.
#[when("the page is laid out for the printer")]
async fn the_page_is_laid_out_for_the_printer(world: &mut WebWorld) {
    media(world, Media::Print).await;
    dispatch(world, "beforeprint").await;
}

#[when("the printing is done")]
async fn the_printing_is_done(world: &mut WebWorld) {
    dispatch(world, "afterprint").await;
    media(world, Media::Screen).await;
}

#[then("the print button is offered")]
async fn the_print_button_is_offered(world: &mut WebWorld) {
    assert!(
        visible(&print_button(world)).await,
        "No print button is seen."
    );
}

#[then("the print button is in the page")]
async fn the_print_button_is_in_the_page(world: &mut WebWorld) {
    assert_eq!(
        print_button(world)
            .count()
            .await
            .expect("the print buttons counted"),
        1
    );
}

#[then("the print button is not offered")]
async fn the_print_button_is_not_offered(world: &mut WebWorld) {
    assert!(
        !visible(&print_button(world)).await,
        "The print button is seen."
    );
}

#[then("the print button is not printed")]
async fn the_print_button_is_not_printed(world: &mut WebWorld) {
    assert!(
        !visible(&print_button(world)).await,
        "The print button is printed."
    );
}

#[then(expr = "the printed tournament name is {string}")]
async fn the_printed_tournament_name_is(world: &mut WebWorld, name: String) {
    let printed = world.page().locator("main .print-tournament");
    assert!(
        visible(&printed).await,
        "The tournament name is not printed."
    );
    assert_eq!(
        printed.inner_text().await.expect("the name read").trim(),
        name
    );
}

// Said to what reads the page aloud and drawn as nothing, a box of one pixel, which the browser
// still calls visible.
#[then("the tournament name is not seen")]
async fn the_tournament_name_is_not_seen(world: &mut WebWorld) {
    let found = box_of(&world.page().locator("main .print-tournament")).await;
    assert!(
        found
            .as_ref()
            .is_some_and(|found| found.width <= 1.0 && found.height <= 1.0),
        "The tournament name is drawn as {found:?}."
    );
}

#[then(expr = "the first-level heading is {string}")]
async fn the_first_level_heading_is(world: &mut WebWorld, name: String) {
    // The whole page, not only its main part, since the layout has a first-level heading of its
    // own on some pages, and a page has but one.
    let headings = world.page().locator("h1");
    assert_eq!(headings.count().await.expect("the headings counted"), 1);
    assert_eq!(
        headings
            .text_content()
            .await
            .expect("the heading read")
            .unwrap_or_default()
            .trim(),
        name
    );
}

// A heading is as large as it is drawn, which is the size the browser reports for it once the
// page is laid out for the printer.
async fn size_of(world: &WebWorld, selector: &str) -> f64 {
    world
        .page()
        .locator(selector)
        .first()
        .evaluate(
            "(element) => parseFloat(getComputedStyle(element).fontSize)",
            None::<()>,
        )
        .await
        .unwrap_or_else(|failure| panic!("{selector} could not be measured: {failure}"))
}

#[then("the printed tournament name is larger than the printed competition name")]
async fn the_printed_tournament_name_is_larger_than_the_printed_competition_name(
    world: &mut WebWorld,
) {
    let tournament = size_of(world, "main .print-tournament").await;
    let competition = size_of(world, "main h2").await;
    assert!(tournament > competition, "{tournament} and {competition}");
}

#[then(expr = "the printed competition name is {string}")]
async fn the_printed_competition_name_is(world: &mut WebWorld, name: String) {
    let heading = world.page().locator("main h2").first();
    assert!(
        visible(&heading).await,
        "The competition name is not printed."
    );
    assert_eq!(
        heading.inner_text().await.expect("the name read").trim(),
        name
    );
}

#[then("the printed tournament name is above the printed competition name")]
async fn the_printed_tournament_name_is_above_the_printed_competition_name(world: &mut WebWorld) {
    let (tournament, competition) = both(
        box_of(&world.page().locator("main .print-tournament")).await,
        box_of(&world.page().locator("main h2").first()).await,
    );
    assert!(
        tournament.y + tournament.height <= competition.y,
        "The tournament name is not above the competition name."
    );
}

#[then("the block's place column is printed")]
async fn the_blocks_place_column_is_printed(world: &mut WebWorld) {
    let heading = world
        .page()
        .locator("main .block-grid-placing-heading")
        .first();
    assert!(visible(&heading).await, "The place column is not printed.");
    assert_eq!(
        heading.inner_text().await.expect("the heading read").trim(),
        "#"
    );
}

#[then("the block's carry forward columns are printed")]
async fn the_blocks_carry_forward_columns_are_printed(world: &mut WebWorld) {
    let columns = world
        .page()
        .locator("main .block-grid-carried-heading")
        .locator("visible=true");
    assert!(
        columns.count().await.expect("the columns counted") > 0,
        "The carry forward's columns are not printed."
    );
}

fn tie_break_words(world: &WebWorld) -> Locator {
    world.page().locator("main .block-tie-break")
}

#[then("the words beneath the block's grid about its tie break are printed")]
async fn the_words_beneath_the_blocks_grid_about_its_tie_break_are_printed(world: &mut WebWorld) {
    assert!(
        visible(&tie_break_words(world)).await,
        "The words about the tie break are not printed."
    );
}

// The pieces are put after the grid they are cut from, so the words beneath it have to come after
// the last of them rather than between them.
#[then("the words beneath the block's grid about its tie break are printed after its last piece")]
async fn the_words_beneath_the_blocks_grid_about_its_tie_break_are_printed_after_its_last_piece(
    world: &mut WebWorld,
) {
    let (last, words) = both(
        box_of(&world.page().locator("main .print-piece").last()).await,
        box_of(&tie_break_words(world)).await,
    );
    assert!(
        words.y >= last.y + last.height,
        "{} and {}",
        words.y,
        last.y
    );
}

#[then("the results are printed")]
async fn the_results_are_printed(world: &mut WebWorld) {
    assert!(
        visible(&results(world).first()).await,
        "The results are not printed."
    );
}

#[then("the site's bar is not printed")]
async fn the_sites_bar_is_not_printed(world: &mut WebWorld) {
    assert!(
        !visible(&world.page().locator(".site-bar")).await,
        "The site's bar is printed."
    );
}

#[then("the section bar is not printed")]
async fn the_section_bar_is_not_printed(world: &mut WebWorld) {
    assert!(
        !visible(&world.page().locator(".site-sections")).await,
        "The section bar is printed."
    );
}

#[then("the footer is not printed")]
async fn the_footer_is_not_printed(world: &mut WebWorld) {
    assert!(
        !visible(&world.page().locator(".site-footer")).await,
        "The footer is printed."
    );
}

// Next to it is on the same line and no further from it than the gap the group of the two puts
// between them.
#[then("the views are next to the print button")]
async fn the_views_are_next_to_the_print_button(world: &mut WebWorld) {
    let (views, button) = both(
        box_of(&world.page().locator("main .competition-views")).await,
        box_of(&print_button(world)).await,
    );
    assert!(
        views.y < button.y + button.height && button.y < views.y + views.height,
        "The views and the print button are not on one line."
    );
    // The gap is the group's own, read from it, so that the scenario follows the stylesheet's
    // choice of how wide it is rather than a number of its own.
    let gap: f64 = world
        .page()
        .locator("main .competition-actions")
        .evaluate(
            "(actions) => Number.parseFloat(getComputedStyle(actions).columnGap)",
            None::<()>,
        )
        .await
        .expect("the gap read");
    let apart = button.x - (views.x + views.width);
    assert!(
        (-0.5..=gap + 0.5).contains(&apart),
        "The views end {apart} pixels from the print button."
    );
}

// The narrowest phone there is, below which the scenario would be about no window anyone reads
// on. Five pixels at a time, since a pixel at a time is fifty relayouts to learn what five tell
// as well.
const NARROWEST_PHONE: u32 = 320;

#[when("the window is narrowed until the views leave no room beside them")]
async fn the_window_is_narrowed_until_the_views_leave_no_room_beside_them(world: &mut WebWorld) {
    let size = world
        .page()
        .viewport_size()
        .expect("The page has no viewport.");
    let mut width = size.width;
    while width >= NARROWEST_PHONE {
        world
            .page()
            .set_viewport_size(Viewport {
                width,
                height: size.height,
            })
            .await
            .expect("the window narrowed");
        let (views, button) = both(
            box_of(&world.page().locator("main .competition-views")).await,
            box_of(&print_button(world)).await,
        );
        if button.y >= views.y + views.height - 0.5 {
            return;
        }
        width -= 5;
    }
    panic!("The print button is still beside the views at {NARROWEST_PHONE} pixels wide.");
}

#[then("the print button is beneath the views")]
async fn the_print_button_is_beneath_the_views(world: &mut WebWorld) {
    let (views, button) = both(
        box_of(&world.page().locator("main .competition-views")).await,
        box_of(&print_button(world)).await,
    );
    assert!(
        button.y >= views.y + views.height - 0.5,
        "The print button starts {} pixels down and the views end {}.",
        button.y,
        views.y + views.height
    );
}

#[then("the print button is against the right edge")]
async fn the_print_button_is_against_the_right_edge(world: &mut WebWorld) {
    let (heading, button) = both(
        box_of(&world.page().locator("main .competition-heading")).await,
        box_of(&print_button(world)).await,
    );
    assert!(
        (heading.x + heading.width - (button.x + button.width)).abs() <= 1.0,
        "The print button is not against the right edge."
    );
}

#[then("the views are not printed")]
async fn the_views_are_not_printed(world: &mut WebWorld) {
    assert!(
        !visible(&world.page().locator("main .competition-views")).await,
        "The views are printed."
    );
}

#[then(regex = r"^the paper is (landscape|portrait)$")]
async fn the_paper_is(world: &mut WebWorld, shape: String) {
    let named: String = world
        .page()
        .evaluate::<(), _>("() => getComputedStyle(document.body).page", None)
        .await
        .expect("the paper's shape read");
    assert_eq!(named, shape);
}

// A grid or a draw is printed in as many pieces as are drawn, the whole of it that the printer is
// not shown being hidden for it.
fn drawn(world: &WebWorld, selector: &str) -> Locator {
    world
        .page()
        .locator(format!("main {selector}"))
        .locator("visible=true")
}

async fn width_of_paper(world: &WebWorld) -> f64 {
    world
        .page()
        .evaluate::<(), _>(
            r#"() => {
              const ruler = document.createElement("div");
              ruler.style.cssText = "position:absolute;width:var(--print-width)";
              document.body.appendChild(ruler);
              const width = ruler.getBoundingClientRect().width;
              ruler.remove();
              return width;
            }"#,
            None,
        )
        .await
        .expect("the paper measured")
}

async fn pieces_counted(world: &WebWorld, selector: &str) -> usize {
    drawn(world, selector)
        .count()
        .await
        .expect("the pieces counted")
}

#[then("the block's grid is printed in one piece")]
async fn the_blocks_grid_is_printed_in_one_piece(world: &mut WebWorld) {
    assert_eq!(pieces_counted(world, "table.block-grid").await, 1);
}

#[then("the block's grid is printed in more than one piece")]
async fn the_blocks_grid_is_printed_in_more_than_one_piece(world: &mut WebWorld) {
    let pieces = pieces_counted(world, "table.block-grid").await;
    assert!(pieces > 1, "It is printed in {pieces}.");
}

#[then("the block's grid is in one piece")]
async fn the_blocks_grid_is_in_one_piece(world: &mut WebWorld) {
    let grids = world.page().locator("main table.block-grid");
    assert_eq!(grids.count().await.expect("the grids counted"), 1);
    assert!(visible(&grids).await, "The grid is not seen.");
}

async fn no_piece_wider_than_the_paper(world: &WebWorld, selector: &str) {
    let paper = width_of_paper(world).await;
    for piece in drawn(world, selector)
        .all()
        .await
        .expect("the pieces found")
    {
        let found = box_of(&piece).await;
        assert!(
            found.as_ref().is_some_and(|found| found.width <= paper),
            "{:?}",
            found.as_ref().map(|found| found.width)
        );
    }
}

#[then("no piece of the block's grid is wider than the paper")]
async fn no_piece_of_the_blocks_grid_is_wider_than_the_paper(world: &mut WebWorld) {
    no_piece_wider_than_the_paper(world, "table.block-grid").await;
}

#[then(expr = "each piece of the block's grid names the player {string}")]
async fn each_piece_of_the_blocks_grid_names_the_player(world: &mut WebWorld, name: String) {
    let pieces = drawn(world, "table.block-grid")
        .all()
        .await
        .expect("the pieces found");
    assert!(!pieces.is_empty(), "The grid is printed in no pieces.");
    for piece in pieces {
        let named = piece
            .locator("th.block-grid-player")
            .get_by_text(&name, false);
        assert_eq!(
            named.count().await.expect("the names counted"),
            1,
            "A piece does not name {name} once."
        );
    }
}

async fn trimmed_texts(world: &WebWorld, selector: &str) -> Vec<String> {
    trimmed(
        world
            .page()
            .locator(selector)
            .all_text_contents()
            .await
            .expect("the texts read"),
    )
}

// Read a heading row at a time, the same row of every piece one after another, since a grid with
// a carry forward is headed on two rows, and its group's heading is in one piece's first row where
// the grid has it before the second row's headings.
#[then("the pieces of the block's grid have every column once")]
async fn the_pieces_of_the_blocks_grid_have_every_column_once(world: &mut WebWorld) {
    let heading_rows = world
        .page()
        .locator("main .block-grid-scroll[data-print-split] thead tr")
        .count()
        .await
        .expect("the heading rows counted");
    let mut whole = Vec::new();
    let mut pieces = Vec::new();
    for row in 1..=heading_rows {
        whole.extend(
            trimmed_texts(
                world,
                &format!(
                    "main .block-grid-scroll[data-print-split] thead tr:nth-of-type({row}) th"
                ),
            )
            .await,
        );
        pieces.extend(
            trimmed_texts(
                world,
                &format!(
                    "main .block-grid-scroll:not([data-print-split]) thead tr:nth-of-type({row}) th"
                ),
            )
            .await,
        );
    }
    assert!(!whole.is_empty(), "The grid has no columns.");
    // Each piece has the column of names again, which heads no column of the grid's and is read
    // as nothing.
    let headed = |headings: Vec<String>| -> Vec<String> {
        headings
            .into_iter()
            .filter(|heading| !heading.is_empty())
            .collect()
    };
    assert_eq!(headed(pieces), headed(whole));
}

// In one piece: the piece with the group's heading has every carried column, and no other piece
// has any.
#[then("the block's carry forward columns are printed in one piece")]
async fn the_blocks_carry_forward_columns_are_printed_in_one_piece(world: &mut WebWorld) {
    let whole = world
        .page()
        .locator("main .block-grid-scroll[data-print-split] .block-grid-carried-heading")
        .count()
        .await
        .expect("the carried columns counted");
    assert!(whole > 0, "The grid carries nothing forward.");
    let pieces = drawn(world, "table.block-grid")
        .all()
        .await
        .expect("the pieces found");
    assert!(
        pieces.len() > 1,
        "The grid is printed in {} piece.",
        pieces.len()
    );
    let mut held = Vec::new();
    for piece in pieces {
        held.push(
            piece
                .locator(".block-grid-carried-heading")
                .count()
                .await
                .expect("the carried columns counted"),
        );
    }
    assert_eq!(
        held.iter().filter(|count| **count > 0).collect::<Vec<_>>(),
        vec![&whole],
        "The pieces hold {held:?} of {whole} carried columns."
    );
}

#[then("the knockout's draw is printed in one piece")]
async fn the_knockouts_draw_is_printed_in_one_piece(world: &mut WebWorld) {
    assert_eq!(pieces_counted(world, ".knockout").await, 1);
}

#[then("the knockout's draw is printed in more than one piece")]
async fn the_knockouts_draw_is_printed_in_more_than_one_piece(world: &mut WebWorld) {
    let pieces = pieces_counted(world, ".knockout").await;
    assert!(pieces > 1, "It is printed in {pieces}.");
}

#[then("no piece of the knockout's draw is wider than the paper")]
async fn no_piece_of_the_knockouts_draw_is_wider_than_the_paper(world: &mut WebWorld) {
    no_piece_wider_than_the_paper(world, ".knockout").await;
}

#[then("the pieces of the knockout's draw have every round once")]
async fn the_pieces_of_the_knockouts_draw_have_every_round_once(world: &mut WebWorld) {
    let whole = trimmed_texts(
        world,
        "main .knockout[data-print-split] .knockout-round-name",
    )
    .await;
    let pieces = trimmed_texts(
        world,
        "main .knockout:not([data-print-split]) .knockout-round-name",
    )
    .await;
    assert!(whole.len() > 1, "The draw has {whole:?}.");
    assert_eq!(pieces, whole);
}

// Every link of the page, whether or not it is on the paper, since a link drawn in some place the
// printer is shown is one that is looked at.
#[then("no link is underlined")]
async fn no_link_is_underlined(world: &mut WebWorld) {
    let links = world.page().locator("main a");
    assert!(
        links.count().await.expect("the links counted") > 0,
        "The page has no links."
    );
    let decorations: Vec<String> = links
        .evaluate_all(
            "(elements) => elements.map((element) => getComputedStyle(element).textDecorationLine)",
            None::<()>,
        )
        .await
        .expect("the links read");
    assert_eq!(
        decorations
            .into_iter()
            .filter(|line| line.contains("underline"))
            .collect::<Vec<_>>(),
        Vec::<String>::new()
    );
}
