//! A competition's Scores tab (`scores_tab.feature`). A score is found by its winner and its
//! loser, and by its scores as well where the two played more than once, as the tab shows them.
//! The TypeScript is `specs/web/admin/{year}/{sport}/{slug}/competitions/{competition-slug}/view/
//! tabs/scores/scores-tab.steps.ts`.
use cucumber::{given, then, when};
use playwright_rs::protocol::GetByRoleOptions;
use playwright_rs::{AriaRole, BoundingBox, Locator};

use crate::admin_year_sport_slug_competitions_competition_slug_view_tabs_players_competition_players_tab::{
    CompetitionTab, attribute_soon, has_the_focus, open_competition_tab, read,
};
use crate::support::marks::unmarked_within;
use crate::support::tournament_page::{eventually, settled, tab_panel};
use crate::support::world::WebWorld;

#[given(regex = r#"^the scores of "([^"]*)" in "([^"]*)" are open(?:ed)?$"#)]
#[when(regex = r#"^the scores of "([^"]*)" in "([^"]*)" are open(?:ed)?$"#)]
async fn the_scores_of_in_are_open(world: &mut WebWorld, competition: String, name: String) {
    open_competition_tab(world, &competition, &name, CompetitionTab::Scores).await;
}

/// The lists of the tab, by the name each is listed under.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum List {
    InUse,
    Archived,
}

impl List {
    fn name(self) -> &'static str {
        match self {
            Self::InUse => "in-use",
            Self::Archived => "archived",
        }
    }
}

// A table whose rows are its body's, as a competition's scores are and as a test's (view.feature
// beneath the test) are.
fn rows(world: &WebWorld, list: Option<List>) -> Locator {
    tab_panel(world).locator(match list {
        None => "[data-listed] > .listed-item".to_owned(),
        Some(list) => format!(r#"[data-listed="{}"] > .listed-item"#, list.name()),
    })
}

async fn part_of(row: &Locator, part: &str) -> Result<String, String> {
    Ok(read(
        row.locator(format!(".score-{part}")).inner_text().await,
        "The score could not be read",
    )?
    .trim()
    .to_owned())
}

// What a row says, as "Sam Someone 26 Alex Another 17".
async fn said(row: &Locator) -> Result<String, String> {
    Ok([
        part_of(row, "winner").await?,
        part_of(row, "winner-score").await?,
        part_of(row, "loser").await?,
        part_of(row, "loser-score").await?,
    ]
    .join(" "))
}

async fn said_in(world: &WebWorld, list: Option<List>) -> Result<Vec<String>, String> {
    let all = rows(world, list);
    let count = read(all.count().await, "The scores could not be counted")?;
    let mut found = Vec::with_capacity(count);
    for each in 0..count {
        let at = i32::try_from(each).expect("a row's place");
        found.push(said(&all.nth(at)).await?);
    }
    Ok(found)
}

// Whether what a row says is the score of `winner` beating `loser`, and 26 to 17 where the
// scenario says the scores.
fn is_score(row: &str, winner: &str, loser: &str, scores: Option<&str>) -> bool {
    match scores {
        None => row.starts_with(&format!("{winner} ")) && row.contains(&format!(" {loser} ")),
        Some(scores) => {
            let mut each = scores.split(" to ");
            let winner_score = each.next().unwrap_or_default();
            let loser_score = each.next().unwrap_or_default();
            row == format!("{winner} {winner_score} {loser} {loser_score}")
        }
    }
}

async fn row_of(
    world: &WebWorld,
    winner: &str,
    loser: &str,
    scores: Option<&str>,
) -> Result<Locator, String> {
    let all = said_in(world, None).await?;
    let place = all
        .iter()
        .position(|row| is_score(row, winner, loser, scores))
        .ok_or_else(|| format!("The scores are {all:?}."))?;
    Ok(rows(world, None).nth(i32::try_from(place).expect("a row's place")))
}

async fn place_in(
    world: &WebWorld,
    winner: &str,
    loser: &str,
    list: Option<List>,
) -> Result<Option<usize>, String> {
    Ok(said_in(world, list)
        .await?
        .iter()
        .position(|row| is_score(row, winner, loser, None)))
}

// The scores a step names, as "26 to 17", or none where it names none.
fn scores_of(scores: &str) -> Option<&str> {
    (!scores.is_empty()).then_some(scores)
}

// The score of "([^"]*)" beating "([^"]*)", and its scores where they are said, in every step
// that finds a score so.
#[then(regex = r#"^the score of "([^"]*)" beating "([^"]*)"(?: (\S+ to \S+))? is listed$"#)]
async fn the_score_of_beating_is_listed(
    world: &mut WebWorld,
    winner: String,
    loser: String,
    scores: String,
) {
    let world = &*world;
    eventually(world, || async {
        row_of(world, &winner, &loser, scores_of(&scores))
            .await
            .map(|_| ())
    })
    .await;
}

#[then(
    regex = r#"^the score of "([^"]*)" beating "([^"]*)" is (listed among the archived|not listed among the archived|not listed among those in use)$"#
)]
async fn the_score_of_beating_is_listed_among(
    world: &mut WebWorld,
    winner: String,
    loser: String,
    said: String,
) {
    let world = &*world;
    let (list, expected) = match said.as_str() {
        "listed among the archived" => (List::Archived, true),
        "not listed among the archived" => (List::Archived, false),
        _ => (List::InUse, false),
    };
    eventually(world, || async {
        if place_in(world, &winner, &loser, Some(list))
            .await?
            .is_some()
            == expected
        {
            Ok(())
        } else {
            Err(format!(
                "The {} scores are {:?}.",
                list.name(),
                said_in(world, Some(list)).await?
            ))
        }
    })
    .await;
}

#[then(
    regex = r#"^the score of "([^"]*)" beating "([^"]*)" is listed (after|before) the score of "([^"]*)" beating "([^"]*)"$"#
)]
async fn the_score_of_beating_is_listed_before(
    world: &mut WebWorld,
    winner: String,
    loser: String,
    words: String,
    other_winner: String,
    other_loser: String,
) {
    let world = &*world;
    let earlier = words == "before";
    eventually(world, || async {
        let one = place_in(world, &winner, &loser, None).await?;
        let other = place_in(world, &other_winner, &other_loser, None).await?;
        let (Some(one), Some(other)) = (one, other) else {
            return Err("One is not listed.".to_owned());
        };
        if (one < other) == earlier {
            Ok(())
        } else {
            Err(format!("One is {one} in the list and the other {other}."))
        }
    })
    .await;
}

#[then(regex = r#"^the (first|last) score listed is of "([^"]*)" beating "([^"]*)"$"#)]
async fn the_first_score_listed_is_of_beating(
    world: &mut WebWorld,
    which: String,
    winner: String,
    loser: String,
) {
    let world = &*world;
    eventually(world, || async {
        let all = said_in(world, Some(List::InUse)).await?;
        let row = if which == "first" {
            all.first()
        } else {
            all.last()
        };
        match row {
            Some(row) if is_score(row, &winner, &loser, None) => Ok(()),
            _ => Err(format!("The scores are {all:?}.")),
        }
    })
    .await;
}

fn part_named(part: &str) -> &str {
    match part {
        "winner's score" => "winner-score",
        "loser's score" => "loser-score",
        part => part,
    }
}

#[then(
    regex = r#"^the first (score listed|archived score) shows "([^"]*)" as its (winner|winner's score|loser|loser's score)$"#
)]
async fn the_first_score_listed_shows_as_its(
    world: &mut WebWorld,
    which: String,
    shown: String,
    part: String,
) {
    let world = &*world;
    let list = if which == "score listed" {
        List::InUse
    } else {
        List::Archived
    };
    eventually(world, || async {
        let found = part_of(&rows(world, Some(list)).first(), part_named(&part)).await?;
        if found == shown {
            Ok(())
        } else {
            Err(format!("It shows {found:?}."))
        }
    })
    .await;
}

#[then(expr = "in the first score listed {string} is shown before {string}")]
async fn in_the_first_score_listed_is_shown_before(
    world: &mut WebWorld,
    one: String,
    other: String,
) {
    let world = &*world;
    eventually(world, || async {
        let row = said_in(world, Some(List::InUse))
            .await?
            .into_iter()
            .next()
            .unwrap_or_default();
        match (row.find(&one), row.find(&other)) {
            (Some(first), Some(second)) if first < second => Ok(()),
            _ => Err(format!("It says {row}.")),
        }
    })
    .await;
}

// By the name it is read out by, which for Up and Down is not what is shown: they are drawn as
// arrows.
async fn option_of(
    world: &WebWorld,
    option: &str,
    winner: &str,
    loser: &str,
    scores: Option<&str>,
) -> Result<Locator, String> {
    Ok(row_of(world, winner, loser, scores)
        .await?
        .locator(".listed-options")
        .get_by_role(
            AriaRole::Button,
            Some(GetByRoleOptions::default().name(option).exact(true)),
        ))
}

#[then(
    regex = r#"^the score of "([^"]*)" beating "([^"]*)"(?: (\S+ to \S+))? (offers|does not offer) "([^"]*)"$"#
)]
async fn the_score_of_beating_offers(
    world: &mut WebWorld,
    winner: String,
    loser: String,
    scores: String,
    offers: String,
    option: String,
) {
    let world = &*world;
    eventually(world, || async {
        let found = option_of(world, &option, &winner, &loser, scores_of(&scores)).await?;
        let count = read(found.count().await, "It could not be counted")?;
        if count == usize::from(offers == "offers") {
            Ok(())
        } else {
            Err(format!("It is offered {count} times."))
        }
    })
    .await;
}

#[given(
    regex = r#"^"([^"]*)" is pressed on the score of "([^"]*)" beating "([^"]*)"(?: (\S+ to \S+))?$"#
)]
#[when(
    regex = r#"^"([^"]*)" is pressed on the score of "([^"]*)" beating "([^"]*)"(?: (\S+ to \S+))?$"#
)]
async fn is_pressed_on_the_score_of_beating(
    world: &mut WebWorld,
    option: String,
    winner: String,
    loser: String,
    scores: String,
) {
    settled(world).await;
    option_of(world, &option, &winner, &loser, scores_of(&scores))
        .await
        .unwrap_or_else(|failure| panic!("{failure}"))
        .click(None)
        .await
        .unwrap_or_else(|failure| panic!("{option} could not be pressed: {failure}"));
    settled(world).await;
}

#[then(regex = r#"^the score of "([^"]*)" beating "([^"]*)" is (not )?struck through$"#)]
async fn the_score_of_beating_is_struck_through(
    world: &mut WebWorld,
    winner: String,
    loser: String,
    not: String,
) {
    let world = &*world;
    eventually(world, || async {
        let line: String = read(
            row_of(world, &winner, &loser, None)
                .await?
                .locator(".score-winner")
                .evaluate(
                    "(element) => getComputedStyle(element).textDecorationLine",
                    None::<()>,
                )
                .await,
            "The line could not be read",
        )?;
        if line.contains("line-through") == not.is_empty() {
            Ok(())
        } else {
            Err(format!("It is drawn with {line:?}."))
        }
    })
    .await;
}

async fn count_in_row(
    world: &WebWorld,
    winner: &str,
    loser: &str,
    selector: &str,
) -> Result<usize, String> {
    read(
        row_of(world, winner, loser, None)
            .await?
            .locator(selector)
            .count()
            .await,
        "It could not be counted",
    )
}

// By what it is marked with, since the words are in the reader's language.
#[then(expr = "the score of {string} beating {string} is announced as withdrawn")]
async fn the_score_of_beating_is_announced_as_withdrawn(
    world: &mut WebWorld,
    winner: String,
    loser: String,
) {
    let world = &*world;
    eventually(world, || async {
        match count_in_row(
            world,
            &winner,
            &loser,
            r#".visually-hidden[data-said="withdrawn"]"#,
        )
        .await?
        {
            1 => Ok(()),
            count => Err(format!("It is announced as withdrawn {count} times.")),
        }
    })
    .await;
}

#[then(expr = "the score of {string} beating {string} is announced as archived")]
async fn the_score_of_beating_is_announced_as_archived(
    world: &mut WebWorld,
    winner: String,
    loser: String,
) {
    let world = &*world;
    eventually(world, || async {
        match count_in_row(world, &winner, &loser, ".visually-hidden").await? {
            1 => Ok(()),
            count => Err(format!("{count} things are announced of it.")),
        }
    })
    .await;
}

fn heading(world: &WebWorld) -> Locator {
    tab_panel(world).locator(".listed-archived-heading")
}

#[then(expr = "the archived scores are headed {string}")]
async fn the_archived_scores_are_headed(world: &mut WebWorld, words: String) {
    let world = &*world;
    eventually(world, || async {
        let said = read(
            heading(world).inner_text().await,
            "The heading could not be read",
        )?;
        if said.trim() == words {
            Ok(())
        } else {
            Err(format!("They are headed {said:?}."))
        }
    })
    .await;
}

#[then("no heading for the archived scores is shown")]
async fn no_heading_for_the_archived_scores_is_shown(world: &mut WebWorld) {
    let world = &*world;
    eventually(world, || async {
        if read(
            rows(world, None).count().await,
            "The scores could not be counted",
        )? == 0
        {
            return Err("No score is listed.".to_owned());
        }
        match read(
            heading(world).count().await,
            "The heading could not be counted",
        )? {
            0 => Ok(()),
            count => Err(format!("{count} headings are shown.")),
        }
    })
    .await;
}

// The tab's own list, or a test's page's, which is its scores.
#[then(regex = r"^the (?:tab|page) says there are no scores$")]
async fn the_tab_says_there_are_no_scores(world: &mut WebWorld) {
    let world = &*world;
    eventually(world, || async {
        let count = read(
            rows(world, None).count().await,
            "The scores could not be counted",
        )?;
        if count != 0 {
            return Err(format!("{count} scores are listed."));
        }
        match read(
            tab_panel(world).locator(".listed-none").count().await,
            "What the tab says could not be counted",
        )? {
            1 => Ok(()),
            count => Err(format!("It says there are none {count} times.")),
        }
    })
    .await;
}

async fn box_of(found: &Locator, what: &str) -> Result<BoundingBox, String> {
    read(found.bounding_box().await, "It could not be measured")?
        .ok_or_else(|| format!("{what} is not laid out."))
}

#[then(expr = "{string} is above the scores")]
async fn is_above_the_scores(world: &mut WebWorld, option: String) {
    let world = &*world;
    eventually(world, || async {
        let offer = box_of(
            &tab_panel(world)
                .locator("section > p button")
                .filter(playwright_rs::protocol::FilterOptions::default().has_text(&option)),
            "One",
        )
        .await?;
        let list = box_of(&tab_panel(world).locator("[data-listed]").first(), "One").await?;
        if offer.y + offer.height <= list.y {
            Ok(())
        } else {
            Err(format!("{option} is not above."))
        }
    })
    .await;
}

#[then(
    regex = r#"^"([^"]*)" on the score of "([^"]*)" beating "([^"]*)"(?: (\S+ to \S+))? is at least (\d+) pixels tall$"#
)]
async fn on_the_score_of_beating_is_at_least_pixels_tall(
    world: &mut WebWorld,
    option: String,
    winner: String,
    loser: String,
    scores: String,
    pixels: f64,
) {
    let world = &*world;
    eventually(world, || async {
        let found = option_of(world, &option, &winner, &loser, scores_of(&scores)).await?;
        let height = box_of(&found, "It").await?.height;
        if height >= pixels {
            Ok(())
        } else {
            Err(format!("It is {height}."))
        }
    })
    .await;
}

fn none_stray(stray: &[String], what: &str) -> Result<(), String> {
    if stray.is_empty() {
        Ok(())
    } else {
        Err(format!("Words in {what} came from elsewhere: {stray:?}"))
    }
}

// A player's name is what the manager typed, and nobody's language, and a score is a number and
// whatever the scorer wrote after it.
#[then("every word in the tab but the players' names is in the test locale")]
async fn every_word_in_the_tab_but_the_players_names(world: &mut WebWorld) {
    let world = &*world;
    eventually(world, || async {
        let stray = unmarked_within(
            world,
            "#tab-panel section",
            &[
                ".score-number",
                ".score-winner",
                ".score-winner-score",
                ".score-loser",
                ".score-loser-score",
            ],
        )
        .await;
        none_stray(&stray, "the tab")
    })
    .await;
}

// Every word in whatever modal dialog is open, which says nothing typed.
#[then("every word in the modal dialog is in the test locale")]
async fn every_word_in_the_modal_dialog_is_in_the_test_locale(world: &mut WebWorld) {
    world
        .page()
        .locator("dialog[open]")
        .wait_for(None)
        .await
        .unwrap_or_else(|failure| panic!("No modal dialog is open: {failure}"));
    let world = &*world;
    eventually(world, || async {
        let stray = unmarked_within(world, "dialog[open]", &[]).await;
        none_stray(&stray, "the dialog")
    })
    .await;
}

#[given("the way to add a score is pressed")]
#[when("the way to add a score is pressed")]
async fn the_way_to_add_a_score_is_pressed(world: &mut WebWorld) {
    settled(world).await;
    tab_panel(world)
        .locator("section > p button")
        .first()
        .click(None)
        .await
        .unwrap_or_else(|failure| panic!("The way to add a score could not be pressed: {failure}"));
}

// By what it does rather than its words, which are the reader's language's.
#[given(expr = "the way to correct the score of {string} beating {string} is pressed")]
#[when(expr = "the way to correct the score of {string} beating {string} is pressed")]
async fn the_way_to_correct_the_score_of_beating_is_pressed(
    world: &mut WebWorld,
    winner: String,
    loser: String,
) {
    settled(world).await;
    row_of(world, &winner, &loser, None)
        .await
        .unwrap_or_else(|failure| panic!("{failure}"))
        .locator(r#".listed-options button[data-action="edit"]"#)
        .click(None)
        .await
        .unwrap_or_else(|failure| {
            panic!("The way to correct the score could not be pressed: {failure}")
        });
}

#[then(expr = "{string} on the score of {string} beating {string} comes before {string}")]
async fn on_the_score_of_beating_comes_before(
    world: &mut WebWorld,
    option: String,
    winner: String,
    loser: String,
    after: String,
) {
    let world = &*world;
    eventually(world, || async {
        // By the names they are read out by, since Up and Down are drawn as arrows and say
        // nothing as text.
        let buttons = read(
            row_of(world, &winner, &loser, None)
                .await?
                .locator(".listed-options")
                .get_by_role(AriaRole::Button, None)
                .all()
                .await,
            "The buttons could not be found",
        )?;
        let mut offered = Vec::with_capacity(buttons.len());
        for button in buttons {
            let label = read(
                button.get_attribute("aria-label").await,
                "A button could not be read",
            )?;
            offered.push(match label {
                Some(label) => label,
                None => read(button.inner_text().await, "A button could not be read")?
                    .trim()
                    .to_owned(),
            });
        }
        let first = offered.iter().position(|each| *each == option);
        let second = offered.iter().position(|each| *each == after);
        match (first, second) {
            (Some(first), Some(second)) if first < second => Ok(()),
            _ => Err(format!("The score offers {offered:?}.")),
        }
    })
    .await;
}

#[then(expr = "{string} on the score of {string} beating {string} has the focus")]
async fn on_the_score_of_beating_has_the_focus(
    world: &mut WebWorld,
    option: String,
    winner: String,
    loser: String,
) {
    let world = &*world;
    eventually(world, || async {
        let found = option_of(world, &option, &winner, &loser, None).await?;
        if has_the_focus(&found).await? {
            Ok(())
        } else {
            Err("Something else has the focus.".to_owned())
        }
    })
    .await;
}

// Beneath the score it was pressed on, by the refusal's code: the words beside it are only its
// words.
#[then(regex = r#"^the score of "([^"]*)" beating "([^"]*)" says it was refused with "([^"]*)"$"#)]
async fn the_score_of_beating_says_it_was_refused_with(
    world: &mut WebWorld,
    winner: String,
    loser: String,
    code: String,
) {
    let world = &*world;
    eventually(world, || async {
        let row = row_of(world, &winner, &loser, None).await?;
        let refused = attribute_soon(&row.locator(".listed-score-refused"), "data-refused").await?;
        if refused.as_deref() == Some(code.as_str()) {
            Ok(())
        } else {
            Err(format!("It says it was refused with {refused:?}."))
        }
    })
    .await;
}

#[then(regex = r#"^the score of "([^"]*)" beating "([^"]*)" says nothing was refused$"#)]
async fn the_score_of_beating_says_nothing_was_refused(
    world: &mut WebWorld,
    winner: String,
    loser: String,
) {
    let count = count_in_row(world, &winner, &loser, ".listed-score-refused")
        .await
        .unwrap_or_else(|failure| panic!("{failure}"));
    assert_eq!(count, 0, "It says something was refused.");
}

#[then("nothing is said above the list of scores")]
async fn nothing_is_said_above_the_list_of_scores(world: &mut WebWorld) {
    // Once the list has been asked for again after the press.
    let world = &*world;
    eventually(world, || async {
        match read(
            rows(world, None).count().await,
            "The scores could not be counted",
        )? {
            0 => Err("No score is listed.".to_owned()),
            _ => Ok(()),
        }
    })
    .await;
    assert_eq!(
        tab_panel(world)
            .locator(".listed-refused")
            .count()
            .await
            .unwrap_or_else(|failure| panic!("What is said could not be counted: {failure}")),
        0,
        "Something is said above the list."
    );
}

// An error rather than a panic where the page cannot be asked, as where the row has not been
// drawn yet, so that the step that asks asks again, as the TypeScript's does on a throw.
async fn style_of_first_in_use(
    world: &WebWorld,
    within: &str,
    property: &str,
) -> Result<String, String> {
    read(
        world
            .page()
            .evaluate::<(), String>(
                &format!(
                    r#"getComputedStyle(document.querySelector('[data-listed="in-use"] > .listed-item {within}')).{property}"#
                ),
                None,
            )
            .await,
        "The page could not be asked",
    )
}

// Laid out as columns (scores_tab.feature): what each part of a row is drawn as is asked of the
// page, which is where the stylesheet is applied.
#[then(
    "the winner, the winner's score, the loser and the loser's score of the first score listed do not wrap"
)]
async fn the_parts_of_the_first_score_listed_do_not_wrap(world: &mut WebWorld) {
    let world = &*world;
    eventually(world, || async {
        if read(
            rows(world, Some(List::InUse)).count().await,
            "The scores could not be counted",
        )? == 0
        {
            return Err("No score is listed.".to_owned());
        }
        for part in ["winner", "winner-score", "loser", "loser-score"] {
            let white_space =
                style_of_first_in_use(world, &format!(".score-{part}"), "whiteSpace").await?;
            if white_space != "nowrap" {
                return Err(format!("The {part} can wrap."));
            }
        }
        Ok(())
    })
    .await;
}

#[then("the losers of the scores listed start at the same place")]
async fn the_losers_of_the_scores_listed_start_at_the_same_place(world: &mut WebWorld) {
    let world = &*world;
    eventually(world, || async {
        let all = rows(world, Some(List::InUse));
        let count = read(all.count().await, "The scores could not be counted")?;
        if count <= 1 {
            return Err("There is only one score to line up.".to_owned());
        }
        let mut starts = Vec::with_capacity(count);
        for each in 0..count {
            let at = i32::try_from(each).expect("a row's place");
            starts.push(
                box_of(&all.nth(at).locator(".score-loser"), "A loser")
                    .await?
                    .x,
            );
        }
        if starts.iter().all(|start| (start - starts[0]).abs() < 1.0) {
            Ok(())
        } else {
            Err(format!("The losers start at {starts:?}."))
        }
    })
    .await;
}

#[then("what can be done with the first score listed reaches the right edge of the list")]
async fn what_can_be_done_reaches_the_right_edge_of_the_list(world: &mut WebWorld) {
    let world = &*world;
    eventually(world, || async {
        let options = box_of(
            &rows(world, Some(List::InUse))
                .first()
                .locator(".listed-options"),
            "One",
        )
        .await?;
        let list = box_of(
            &tab_panel(world).locator(r#"[data-listed="in-use"]"#),
            "One",
        )
        .await?;
        if (options.x + options.width - (list.x + list.width)).abs() < 1.0 {
            Ok(())
        } else {
            Err(format!(
                "The buttons end at {}, the list at {}.",
                options.x + options.width,
                list.x + list.width
            ))
        }
    })
    .await;
}

#[then(expr = "what can be done with the first score listed has {int} pixels of padding before it")]
async fn what_can_be_done_has_pixels_of_padding_before_it(world: &mut WebWorld, pixels: i32) {
    let world = &*world;
    eventually(world, || async {
        if read(
            rows(world, Some(List::InUse)).count().await,
            "The scores could not be counted",
        )? == 0
        {
            return Err("No score is listed.".to_owned());
        }
        let padding = style_of_first_in_use(world, ".listed-options", "paddingInlineStart").await?;
        if padding == format!("{pixels}px") {
            Ok(())
        } else {
            Err(format!("It has {padding} before it."))
        }
    })
    .await;
}

#[then(regex = r#"^the (first|second|third) score listed shows the number "([^"]*)"$"#)]
async fn the_score_listed_shows_the_number(world: &mut WebWorld, which: String, shown: String) {
    let world = &*world;
    let at = match which.as_str() {
        "second" => 1,
        "third" => 2,
        _ => 0,
    };
    eventually(world, || async {
        let found = part_of(&rows(world, Some(List::InUse)).nth(at), "number").await?;
        if found == shown {
            Ok(())
        } else {
            Err(format!("It shows {found:?}."))
        }
    })
    .await;
}

#[then(regex = r#"^the first archived score shows the number "([^"]*)"$"#)]
async fn the_first_archived_score_shows_the_number(world: &mut WebWorld, shown: String) {
    let world = &*world;
    eventually(world, || async {
        let found = part_of(&rows(world, Some(List::Archived)).first(), "number").await?;
        if found == shown {
            Ok(())
        } else {
            Err(format!("It shows {found:?}."))
        }
    })
    .await;
}

#[then("the number of the first score listed is before its winner")]
async fn the_number_of_the_first_score_listed_is_before_its_winner(world: &mut WebWorld) {
    let world = &*world;
    eventually(world, || async {
        let row = rows(world, Some(List::InUse)).first();
        let number = box_of(&row.locator(".score-number"), "One").await?;
        let winner = box_of(&row.locator(".score-winner"), "One").await?;
        if number.x + number.width <= winner.x {
            Ok(())
        } else {
            Err("It is not before.".to_owned())
        }
    })
    .await;
}

// Semantic markup, which is asked of the page by the element, since a table is told to a reader
// who cannot see by being one and by no style.
fn table_of(world: &WebWorld, list: List) -> Locator {
    tab_panel(world).locator(format!(
        r#"table:has(> tbody[data-listed="{}"])"#,
        list.name()
    ))
}

#[then(regex = r"^the (scores in use are|archived scores are) a table$")]
async fn the_scores_are_a_table(world: &mut WebWorld, which: String) {
    let world = &*world;
    let list = if which == "scores in use are" {
        List::InUse
    } else {
        List::Archived
    };
    eventually(world, || async {
        match read(
            table_of(world, list).count().await,
            "The table could not be counted",
        )? {
            1 => Ok(()),
            count => Err(format!("There are {count} such tables.")),
        }
    })
    .await;
}

#[then("the first score listed is a row of the table")]
async fn the_first_score_listed_is_a_row_of_the_table(world: &mut WebWorld) {
    let world = &*world;
    eventually(world, || async {
        let row = rows(world, Some(List::InUse)).first();
        match read(
            row.locator("xpath=self::tr").count().await,
            "It could not be counted",
        )? {
            1 => Ok(()),
            _ => Err("It is not a row of a table.".to_owned()),
        }
    })
    .await;
}

#[then(expr = "the first score listed has {int} cells")]
async fn the_first_score_listed_has_cells(world: &mut WebWorld, cells: usize) {
    let world = &*world;
    eventually(world, || async {
        let count = read(
            rows(world, Some(List::InUse))
                .first()
                .locator("> td")
                .count()
                .await,
            "The cells could not be counted",
        )?;
        if count == cells {
            Ok(())
        } else {
            Err(format!("It has {count} cells."))
        }
    })
    .await;
}

#[then("the table of scores has no column headings")]
async fn the_table_of_scores_has_no_column_headings(world: &mut WebWorld) {
    let world = &*world;
    eventually(world, || async {
        let table = table_of(world, List::InUse);
        if read(table.count().await, "The table could not be counted")? != 1 {
            return Err("There is no table of scores.".to_owned());
        }
        match read(
            table.locator("th").count().await,
            "The headings could not be counted",
        )? {
            0 => Ok(()),
            count => Err(format!("It has {count} column headings.")),
        }
    })
    .await;
}

// The word has a cell of its own, which is the one the reader is told it by.
#[then(expr = "the first score listed shows the word {string} in its own cell")]
async fn the_first_score_listed_shows_the_word_in_its_own_cell(
    world: &mut WebWorld,
    shown: String,
) {
    let world = &*world;
    eventually(world, || async {
        let cell = rows(world, Some(List::InUse))
            .first()
            .locator("> td.score-between");
        if read(cell.count().await, "The cell could not be counted")? != 1 {
            return Err("It has no cell of its own.".to_owned());
        }
        let said = read(cell.inner_text().await, "The cell could not be read")?;
        if said.trim() == shown {
            Ok(())
        } else {
            Err(format!("It says {said:?}."))
        }
    })
    .await;
}

// Drawn, and between the two it comes between, rather than hidden.
#[then("the word between the winner and the loser of the first score listed is drawn between them")]
async fn the_word_between_is_drawn_between_them(world: &mut WebWorld) {
    let world = &*world;
    eventually(world, || async {
        let row = rows(world, Some(List::InUse)).first();
        let score = box_of(&row.locator(".score-winner-score"), "One").await?;
        let between = box_of(&row.locator(".score-between"), "One").await?;
        let loser = box_of(&row.locator(".score-loser"), "One").await?;
        if between.width <= 1.0 {
            return Err("It is not drawn.".to_owned());
        }
        if score.x + score.width > between.x {
            return Err("It is not after the score.".to_owned());
        }
        if between.x + between.width > loser.x {
            return Err("It is not before the loser.".to_owned());
        }
        Ok(())
    })
    .await;
}

// Measured rather than looked for, since a picture can be in the button and still be drawn no
// wider than nothing, as Edit's and Archive's once were in the table's last column on a phone. Its
// outline is drawn on a square, so it is seen whole only as wide as it is tall, and a squeezed one
// is caught as well as one squeezed to nothing; and it is no smaller than the text beside it, the
// root font's size, so that it is still one a reader can make out.
#[then(
    regex = r#"^the picture on "([^"]*)" of the score of "([^"]*)" beating "([^"]*)" can be seen$"#
)]
async fn the_picture_on_of_the_score_of_beating_can_be_seen(
    world: &mut WebWorld,
    option: String,
    winner: String,
    loser: String,
) {
    let world = &*world;
    eventually(world, || async {
        let picture = option_of(world, &option, &winner, &loser, None)
            .await?
            .locator("svg");
        if read(picture.count().await, "The picture could not be counted")? != 1 {
            return Err("It has no picture.".to_owned());
        }
        let drawn = box_of(&picture, "It").await?;
        let text: f64 = read(
            world
                .page()
                .evaluate::<(), String>("getComputedStyle(document.documentElement).fontSize", None)
                .await,
            "The text's size could not be read",
        )?
        .trim_end_matches("px")
        .parse()
        .map_err(|failure| format!("The text's size is not a number: {failure}"))?;
        if (drawn.width - drawn.height).abs() >= 0.5 {
            return Err(format!(
                "It is {} pixels wide and {} tall.",
                drawn.width, drawn.height
            ));
        }
        if drawn.height < text {
            return Err(format!(
                "It is {} pixels tall, smaller than the {text} of the text.",
                drawn.height
            ));
        }
        Ok(())
    })
    .await;
}
