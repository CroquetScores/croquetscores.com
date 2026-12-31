//! A tournament's Competitions tab (`competitions_tab.feature`), and its Tests tab, which lists its
//! tests as this lists competitions.
use std::sync::Arc;
use std::time::Duration;

use cucumber::{given, then, when};
use playwright_rs::protocol::{FilterOptions, Route};
use playwright_rs::{AriaRole, Locator};

use crate::admin_year_sport_slug_competitions_competition_slug_view_tabs_players_competition_players_tab::has_the_focus;
use crate::support::browsing::dragging::{
    draggable, finger_dragged, handle_hidden, handle_out_of_reach, handle_tall_enough,
    mouse_dragged, mouse_held_over, row_listed, rows_of, said_in_the_test_locale,
    said_when_pointed_at,
};
use crate::support::locales::marks::unmarked_within;
use crate::support::browsing::ordinals::ordinal;
use crate::support::browsing::matching::{exact_role, exactly};
use crate::support::browsing::page_reads::{attached_within, attribute_within, read, trimmed};
use crate::support::on_pages::tournament_page::{
    Tab, eventually, open_tab, retried, settled, tab_panel,
};
use crate::support::running::held_back::{Take, hold_back, is_held_back, take_next_request};
use crate::support::world::WebWorld;

// A tournament played by teams lists its tests as a Standard one lists its competitions, a test
// being one of its competitions, so each step that reads a competition's row reads a test's too:
// the steps say "(?:competition|test)".

/// One of the tab's two lists.
#[derive(Clone, Copy)]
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

fn in_list(world: &WebWorld, list: List) -> Locator {
    tab_panel(world).locator(format!(
        r#"ul[data-listed="{}"] > .listed-item"#,
        list.name()
    ))
}

// The words exactly, rather than any row whose name holds them: "Block A" is in "Block AB".
fn row_of(world: &WebWorld, name: &str) -> Locator {
    tab_panel(world)
        .locator("ul[data-listed] > .listed-item")
        .filter(
            FilterOptions::default().has(
                world
                    .page()
                    .locator(format!(".listed-name >> {}", exactly(name))),
            ),
        )
}

async fn names_in(world: &WebWorld, list: List) -> Result<Vec<String>, String> {
    read(
        in_list(world, list)
            .locator(".listed-name")
            .all_inner_texts()
            .await,
        "The names could not be read",
    )
    .map(trimmed)
}

async fn all_names(world: &WebWorld) -> Result<Vec<String>, String> {
    let mut names = names_in(world, List::InUse).await?;
    names.extend(names_in(world, List::Archived).await?);
    Ok(names)
}

// A button or a link, whichever it is, by the name it is read out by exactly, which for Up and
// Down is not what is shown: they are drawn as arrows.
fn option_of(world: &WebWorld, name: &str, option: &str) -> Locator {
    let options = row_of(world, name).locator(".listed-options");
    options
        .get_by_role(AriaRole::Button, Some(exact_role(option)))
        .or_(&options.get_by_role(AriaRole::Link, Some(exact_role(option))))
}

async fn count_of(found: &Locator) -> Result<usize, String> {
    read(found.count().await, "The tab could not be read")
}

/// That `name` offers `option` once, for a check that is asked again until it is satisfied.
async fn offers_once(world: &WebWorld, name: &str, option: &str) -> Result<(), String> {
    let offered = count_of(&option_of(world, name, option)).await?;
    if offered == 1 {
        Ok(())
    } else {
        Err(format!("{name} offers {offered} of {option}."))
    }
}

#[given(regex = r#"^the competitions of "([^"]*)" are open(?:ed)?$"#)]
#[when(regex = r#"^the competitions of "([^"]*)" are open(?:ed)?$"#)]
async fn the_competitions_of_are_open(world: &mut WebWorld, name: String) {
    open_tab(world, &name, Tab::Competitions).await;
}

#[given(regex = r#"^"([^"]*)" is pressed on the (?:competition|test) "([^"]*)"$"#)]
#[when(regex = r#"^"([^"]*)" is pressed on the (?:competition|test) "([^"]*)"$"#)]
async fn is_pressed_on_the_competition(world: &mut WebWorld, option: String, name: String) {
    let world = &*world;
    // The tab does not settle while the scenario holds an answer back, and what is asked then is
    // what a press does before it has.
    if !is_held_back(world) {
        settled(world).await;
    }
    retried(|| offers_once(world, &name, &option)).await;
    option_of(world, &name, &option)
        .click(None)
        .await
        .unwrap_or_else(|failure| panic!("{option} on {name} could not be pressed: {failure}"));
}

// Both presses made before the page can draw anything between them, which is as quick as a hand
// can be and quicker: presses made one after the other by the scenario might each find the one
// before it answered, and pass whether or not the second is passed over.
#[when(expr = "{string} is pressed twice at once on the competition {string}")]
async fn is_pressed_twice_at_once(world: &mut WebWorld, option: String, name: String) {
    let world = &*world;
    eventually(world, || offers_once(world, &name, &option)).await;
    option_of(world, &name, &option)
        .evaluate::<bool>(
            "(button) => { button.click(); button.click(); return true; }",
            (),
        )
        .await
        .unwrap_or_else(|failure| panic!("{option} on {name} could not be pressed: {failure}"));
}

// Where the tab sends what is done to a competition: archived, restored or moved.
fn a_thing_done(path: &str) -> bool {
    path.contains("/competitions/")
        && ["/archive", "/restore", "/up", "/down", "/move"]
            .iter()
            .any(|action| path.ends_with(action))
}

#[given("the answer to the next thing done to a competition is held back")]
async fn the_answer_to_the_next_thing_done_is_held_back(world: &mut WebWorld) {
    hold_back(world, "POST", a_thing_done).await;
}

#[given("the next thing done to a competition never reaches the site")]
async fn the_next_thing_done_never_reaches_the_site(world: &mut WebWorld) {
    let take: Take = Arc::new(|route: Route| Box::pin(async move { route.abort(None).await }));
    take_next_request(world, "POST", a_thing_done, take).await;
}

// Waits for the tab to settle and no more: the page's sections ask for the same list, so counting
// what was asked for would not say that the tab had. Were it not to, what the scenario does next
// would not be listed, and the scenario fails by that.
#[given("the list of competitions has been asked for again")]
async fn the_list_of_competitions_has_been_asked_for_again(world: &mut WebWorld) {
    settled(world).await;
}

// The path of everything the page has asked for and been answered, from the browser's own record.
async fn asked_for(world: &WebWorld) -> Result<Vec<String>, String> {
    read(
        world
            .page()
            .evaluate(
                "performance.getEntriesByType('resource').map(({ name }) => new URL(name).pathname)",
                (),
            )
            .await,
        "What the page asked for could not be read",
    )
}

// Long enough for a second request to have been answered, were there one, and for what came of it
// to be drawn: nothing on the page says that another was not sent.
async fn time_for_another_answer(world: &WebWorld) {
    settled(world).await;
    tokio::time::sleep(Duration::from_millis(500)).await;
}

#[then(regex = r"^the site was asked to do (\d+) things? to a competition$")]
async fn the_site_was_asked_to_do(world: &mut WebWorld, times: usize) {
    let world = &*world;
    time_for_another_answer(world).await;
    let asked = asked_for(world).await.expect("what the page asked for");
    let done: Vec<&String> = asked.iter().filter(|path| a_thing_done(path)).collect();
    assert_eq!(done.len(), times, "The site was asked for {done:?}.");
}

#[then(regex = r#"^the (?:competition|test) "([^"]*)" is listed$"#)]
async fn the_competition_is_listed(world: &mut WebWorld, name: String) {
    let world = &*world;
    eventually(world, || async {
        let names = all_names(world).await?;
        if names.contains(&name) {
            Ok(())
        } else {
            Err(format!("The competitions are {names:?}."))
        }
    })
    .await;
}

#[then(regex = r#"^the (first|second|third|fourth) (?:competition|test) listed is "([^"]*)"$"#)]
async fn the_nth_competition_listed_is(world: &mut WebWorld, place: String, name: String) {
    let world = &*world;
    let at = ordinal(&place);
    eventually(world, || async {
        let names = names_in(world, List::InUse).await?;
        if names.get(at) == Some(&name) {
            Ok(())
        } else {
            Err(format!("The competitions in use are {names:?}."))
        }
    })
    .await;
}

#[then(regex = r#"^the (?:competition|test) "([^"]*)" is listed after "([^"]*)"$"#)]
async fn the_competition_is_listed_after(world: &mut WebWorld, later: String, earlier: String) {
    let world = &*world;
    eventually(world, || async {
        let names = all_names(world).await?;
        let at = |name: &str| names.iter().position(|each| each == name);
        match (at(&earlier), at(&later)) {
            (Some(first), Some(second)) if second > first => Ok(()),
            _ => Err(format!("The competitions are {names:?}.")),
        }
    })
    .await;
}

// Neither among those in use nor among the archived.
#[then(regex = r#"^the (?:competition|test) "([^"]*)" is not listed$"#)]
async fn the_competition_is_not_listed(world: &mut WebWorld, name: String) {
    let world = &*world;
    eventually(world, || async {
        let names = all_names(world).await?;
        if names.contains(&name) {
            Err(format!("The competitions are {names:?}."))
        } else {
            Ok(())
        }
    })
    .await;
}

#[given(regex = r#"^the (?:competition|test) "([^"]*)" is listed among the archived$"#)]
#[then(regex = r#"^the (?:competition|test) "([^"]*)" is listed among the archived$"#)]
async fn the_competition_is_listed_among_the_archived(world: &mut WebWorld, name: String) {
    let world = &*world;
    eventually(world, || async {
        let names = names_in(world, List::Archived).await?;
        if names.contains(&name) {
            Ok(())
        } else {
            Err(format!("The archived are {names:?}."))
        }
    })
    .await;
}

#[then(regex = r#"^the (?:competition|test) "([^"]*)" is not listed among the archived$"#)]
async fn the_competition_is_not_listed_among_the_archived(world: &mut WebWorld, name: String) {
    let world = &*world;
    eventually(world, || async {
        let names = names_in(world, List::Archived).await?;
        if names.contains(&name) {
            Err(format!("The archived are {names:?}."))
        } else {
            Ok(())
        }
    })
    .await;
}

#[then(expr = "the competition {string} is not listed among those in use")]
async fn the_competition_is_not_listed_among_those_in_use(world: &mut WebWorld, name: String) {
    let world = &*world;
    eventually(world, || async {
        let names = names_in(world, List::InUse).await?;
        if names.contains(&name) {
            Err(format!("Those in use are {names:?}."))
        } else {
            Ok(())
        }
    })
    .await;
}

#[then(expr = "the competition {string} is said to be a {string}")]
async fn the_competition_is_said_to_be_a(world: &mut WebWorld, name: String, kind: String) {
    let world = &*world;
    eventually(world, || async {
        let said = read(
            row_of(world, &name)
                .locator(".listed-about")
                .inner_text()
                .await,
            "The competition could not be read",
        )?;
        if said.trim() == kind {
            Ok(())
        } else {
            Err(format!("{name} is said to be {said:?}."))
        }
    })
    .await;
}

#[then(regex = r#"^the (?:competition|test) "([^"]*)" offers "([^"]*)"$"#)]
async fn the_competition_offers(world: &mut WebWorld, name: String, option: String) {
    let world = &*world;
    eventually(world, || offers_once(world, &name, &option)).await;
}

#[then(regex = r#"^the (?:competition|test) "([^"]*)" does not offer "([^"]*)"$"#)]
async fn the_competition_does_not_offer(world: &mut WebWorld, name: String, option: String) {
    let world = &*world;
    eventually(world, || async {
        let rows = count_of(&row_of(world, &name)).await?;
        if rows != 1 {
            return Err(format!("{name} is listed {rows} times."));
        }
        let offered = count_of(&option_of(world, &name, &option)).await?;
        if offered == 0 {
            Ok(())
        } else {
            Err(format!("{name} offers {option}."))
        }
    })
    .await;
}

// Struck through so that one archived is not taken for one in use.
#[then(regex = r#"^the (?:competition|test) "([^"]*)" is struck through$"#)]
async fn the_competition_is_struck_through(world: &mut WebWorld, name: String) {
    let world = &*world;
    eventually(world, || async {
        let named = row_of(world, &name).locator(".listed-name");
        attached_within(&named, 500.0).await?;
        let line: String = read(
            named
                .evaluate(
                    "(element) => getComputedStyle(element).textDecorationLine",
                    (),
                )
                .await,
            "The name could not be read",
        )?;
        if line.contains("line-through") {
            Ok(())
        } else {
            Err(format!("It is drawn {line}."))
        }
    })
    .await;
}

#[then(regex = r#"^the archived (?:competition|test)s are headed "([^"]*)"$"#)]
async fn the_archived_competitions_are_headed(world: &mut WebWorld, heading: String) {
    let world = &*world;
    eventually(world, || async {
        let said = read(
            tab_panel(world)
                .locator(".listed-archived-heading")
                .inner_text()
                .await,
            "The heading could not be read",
        )?;
        if said.trim() == heading {
            Ok(())
        } else {
            Err(format!("The archived are headed {said:?}."))
        }
    })
    .await;
}

#[then("no heading for the archived competitions is shown")]
async fn no_heading_for_the_archived_competitions_is_shown(world: &mut WebWorld) {
    let world = &*world;
    eventually(world, || async {
        if count_of(&in_list(world, List::InUse)).await? == 0 {
            return Err("No competition is in use.".to_owned());
        }
        let headings = count_of(&tab_panel(world).locator(".listed-archived-heading")).await?;
        if headings == 0 {
            Ok(())
        } else {
            Err("The archived competitions are headed.".to_owned())
        }
    })
    .await;
}

#[then(regex = r"^the tab says there are no (?:competitions|tests|notes)$")]
async fn the_tab_says_there_are_none(world: &mut WebWorld) {
    let world = &*world;
    eventually(world, || async {
        let said = count_of(&tab_panel(world).locator(".listed-none")).await?;
        if said == 1 {
            Ok(())
        } else {
            Err(format!("The tab says there are none {said} times."))
        }
    })
    .await;
}

#[then("the tab does not say there are no competitions")]
async fn the_tab_does_not_say_there_are_no_competitions(world: &mut WebWorld) {
    let world = &*world;
    eventually(world, || async {
        if all_names(world).await?.is_empty() {
            return Err("No competition is listed.".to_owned());
        }
        let said = count_of(&tab_panel(world).locator(".listed-none")).await?;
        if said == 0 {
            Ok(())
        } else {
            Err("The tab says there are no competitions.".to_owned())
        }
    })
    .await;
}

async fn leads_to(link: &Locator, path: &str) -> Result<(), String> {
    let href = read(
        link.get_attribute("href").await,
        "The link could not be read",
    )?;
    if href.as_deref() == Some(path) {
        Ok(())
    } else {
        Err(format!("It leads to {href:?}."))
    }
}

// In the order the row offers them, read by the name each is given: its words or, where it is
// drawn as a picture, its label.
#[then(regex = r#"^"([^"]*)" on the (?:competition|test) "([^"]*)" comes before "([^"]*)"$"#)]
async fn on_the_competition_comes_before(
    world: &mut WebWorld,
    option: String,
    name: String,
    after: String,
) {
    let world = &*world;
    eventually(world, || async {
        let mut shown = Vec::new();
        for each in read(
            row_of(world, &name)
                .locator(".listed-options > *")
                .all()
                .await,
            "The options could not be read",
        )? {
            let label = read(
                each.get_attribute("aria-label").await,
                "An option could not be read",
            )?;
            shown.push(match label {
                Some(label) => label,
                None => read(each.text_content().await, "An option could not be read")?
                    .unwrap_or_default()
                    .trim()
                    .to_owned(),
            });
        }
        let at = |said: &str| shown.iter().position(|each| each == said);
        match (at(&option), at(&after)) {
            (Some(first), Some(second)) if first < second => Ok(()),
            _ => Err(format!("The competition {name} offers {shown:?}.")),
        }
    })
    .await;
}

#[then(regex = r#"^"([^"]*)" on the (?:competition|test) "([^"]*)" has the focus$"#)]
async fn on_the_competition_has_the_focus(world: &mut WebWorld, option: String, name: String) {
    let world = &*world;
    eventually(world, || async {
        let found = option_of(world, &name, &option);
        attached_within(&found, 500.0).await?;
        if has_the_focus(&found).await? {
            Ok(())
        } else {
            Err(format!("{option} on {name} does not have the focus."))
        }
    })
    .await;
}

#[then(regex = r#"^the name of the (?:competition|test) "([^"]*)" leads to "([^"]*)"$"#)]
async fn the_name_of_the_competition_leads_to(world: &mut WebWorld, name: String, path: String) {
    let world = &*world;
    eventually(world, || async {
        leads_to(&row_of(world, &name).locator(".listed-name"), &path).await
    })
    .await;
}

#[given(expr = "the name of the competition {string} is pressed")]
#[when(expr = "the name of the competition {string} is pressed")]
async fn the_name_of_the_competition_is_pressed(world: &mut WebWorld, name: String) {
    settled(world).await;
    row_of(world, &name)
        .locator(".listed-name")
        .click(None)
        .await
        .unwrap_or_else(|failure| panic!("The name of {name} could not be pressed: {failure}"));
}

#[then(regex = r#"^"([^"]*)" on the (?:competition|test) "([^"]*)" leads to "([^"]*)"$"#)]
async fn on_the_competition_leads_to(
    world: &mut WebWorld,
    option: String,
    name: String,
    path: String,
) {
    let world = &*world;
    eventually(world, || async {
        leads_to(&option_of(world, &name, &option), &path).await
    })
    .await;
}

/// That `thing` is at least `pixels` tall, for a check that is asked again until it is satisfied.
async fn tall_enough(thing: &Locator, pixels: u32) -> Result<(), String> {
    // Measured once it is on the page, since Playwright for Rust does not wait for it before it
    // measures, as Playwright for JavaScript does.
    attached_within(thing, 500.0).await?;
    let found = read(thing.bounding_box().await, "It could not be measured")?
        .ok_or_else(|| "It is not laid out.".to_owned())?;
    if found.height >= f64::from(pixels) {
        Ok(())
    } else {
        Err(format!("It is {} pixels tall.", found.height))
    }
}

#[then(expr = "the name of the competition {string} is at least {int} pixels tall")]
async fn the_name_of_the_competition_is_at_least_pixels_tall(
    world: &mut WebWorld,
    name: String,
    pixels: u32,
) {
    let world = &*world;
    eventually(world, || async {
        tall_enough(&row_of(world, &name).locator(".listed-name"), pixels).await
    })
    .await;
}

#[then(
    regex = r#"^"([^"]*)" on the (?:competition|test) "([^"]*)" is at least (\d+) pixels tall$"#
)]
async fn on_the_competition_is_at_least_pixels_tall(
    world: &mut WebWorld,
    option: String,
    name: String,
    pixels: u32,
) {
    let world = &*world;
    eventually(world, || async {
        tall_enough(&option_of(world, &name, &option), pixels).await
    })
    .await;
}

// A competition's name is what its manager called it, and nobody's language.
#[then("every word in the tab but the competitions' names is in the test locale")]
async fn every_word_in_the_tab_but_the_competitions_names(world: &mut WebWorld) {
    let world = &*world;
    eventually(world, || async {
        // The Rankings tab's list of competitions left out names them in a class of its own,
        // since a name there is not pressed and is not laid out as a row's name is.
        let stray = unmarked_within(
            world,
            "#tab-panel section",
            &[".listed-name", ".rankings-left-out-name"],
        )
        .await;
        if stray.is_empty() {
            Ok(())
        } else {
            Err(format!("Words in the tab came from elsewhere: {stray:?}"))
        }
    })
    .await;
}

#[then(expr = "the competitions tab says it was refused with {string}")]
async fn the_competitions_tab_says_it_was_refused_with(world: &mut WebWorld, code: String) {
    let world = &*world;
    eventually(world, || async {
        let refused = attribute_within(
            &tab_panel(world).locator(".dialog-problems"),
            "data-refused",
            500.0,
        )
        .await?;
        if refused.as_deref() == Some(code.as_str()) {
            Ok(())
        } else {
            Err(format!("The tab was refused with {refused:?}."))
        }
    })
    .await;
}

#[then("the competitions tab says nothing was refused")]
async fn the_competitions_tab_says_nothing_was_refused(world: &mut WebWorld) {
    let world = &*world;
    time_for_another_answer(world).await;
    eventually(world, || async {
        let problems = count_of(&tab_panel(world).locator(".dialog-problems")).await?;
        if problems == 0 {
            Ok(())
        } else {
            Err("The tab says something was refused.".to_owned())
        }
    })
    .await;
}

// Dragging a competition into another place ---------------------------------------------------
//
// The dragging is `support/browsing/dragging.rs`, shared with the tabs whose players are dragged.

#[given(
    regex = r#"^the competition "([^"]*)" is dragged into the place of the (first|second|third|fourth) competition listed$"#
)]
#[when(
    regex = r#"^the competition "([^"]*)" is dragged into the place of the (first|second|third|fourth) competition listed$"#
)]
async fn the_competition_is_dragged_into_the_place_of(
    world: &mut WebWorld,
    name: String,
    place: String,
) {
    mouse_dragged(world, &row_of(world, &name), &row_listed(world, &place)).await;
}

#[when(expr = "the competition {string} is dragged onto the archived competitions")]
async fn is_dragged_onto_the_archived_competitions(world: &mut WebWorld, name: String) {
    mouse_dragged(
        world,
        &row_of(world, &name),
        &rows_of(world, List::Archived.name()).first(),
    )
    .await;
}

#[given(
    regex = r#"^the competition "([^"]*)" is held in the place of the (first|second|third|fourth) competition listed$"#
)]
async fn is_held_in_the_place_of(world: &mut WebWorld, name: String, place: String) {
    mouse_held_over(world, &row_of(world, &name), &row_listed(world, &place)).await;
}

#[when(
    regex = r#"^a finger drags the competition "([^"]*)" into the place of the (first|second|third|fourth) competition listed$"#
)]
async fn a_finger_drags_the_competition(world: &mut WebWorld, name: String, place: String) {
    finger_dragged(world, &row_of(world, &name), &row_listed(world, &place)).await;
}

#[then(regex = r#"^the competition "([^"]*)" (can|cannot) be dragged$"#)]
async fn the_competition_can_be_dragged(world: &mut WebWorld, name: String, can: String) {
    let world = &*world;
    draggable(world, &row_of(world, &name), &name, can == "can").await;
}

#[then(
    expr = "the handle to drag the competition {string} is hidden from a reader who cannot see it"
)]
async fn the_handle_is_hidden(world: &mut WebWorld, name: String) {
    handle_hidden(world, &row_of(world, &name)).await;
}

#[then(expr = "the handle to drag the competition {string} cannot be reached from the keyboard")]
async fn the_handle_cannot_be_reached(world: &mut WebWorld, name: String) {
    handle_out_of_reach(world, &row_of(world, &name)).await;
}

#[then(expr = "the handle to drag the competition {string} says {string} when pointed at")]
async fn the_handle_says(world: &mut WebWorld, name: String, words: String) {
    let said = said_when_pointed_at(world, &row_of(world, &name), &name).await;
    assert_eq!(said, words, "The handle says {said:?}.");
}

#[then(
    expr = "what the handle to drag the competition {string} says when pointed at is in the test locale"
)]
async fn what_the_handle_says_is_in_the_test_locale(world: &mut WebWorld, name: String) {
    said_in_the_test_locale(world, &row_of(world, &name), &name).await;
}

#[then(expr = "the handle to drag the competition {string} is at least {int} pixels tall")]
async fn the_handle_is_tall_enough(world: &mut WebWorld, name: String, pixels: i32) {
    handle_tall_enough(world, &row_of(world, &name), pixels).await;
}
