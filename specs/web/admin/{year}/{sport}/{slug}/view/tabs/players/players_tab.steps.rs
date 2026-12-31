//! A tournament's Players tab (`players_tab.feature`), and the lists drawn as its own is: a
//! tournament's teams, a team's players, and a competition's players, which it lists as those
//! playing and the withdrawn rather than those in use and the archived.
use cucumber::{given, then, when};
use playwright_rs::protocol::FilterOptions;
use playwright_rs::{AriaRole, Locator};

use crate::admin_year_sport_slug_competitions_competition_slug_view_tabs_players_competition_players_tab::has_the_focus;
use crate::support::browsing::icons::assert_drawn_as_trash_can;
use crate::support::locales::marks::{is_marked, unmarked_within};
use crate::support::browsing::matching::{exact_role, exactly};
use crate::support::on_pages::modal_dialog::{dialog_of, opened};
use crate::support::browsing::page_reads::{attached_within, nth, read, trimmed};
use crate::support::on_pages::pressed_twice::press_twice_at_once;
use crate::support::on_pages::tournament_page::{
    Tab, eventually, open_tab, retried, settled, tab_panel,
};
use crate::support::running::held_back::{hold_back, is_held_back};
use crate::support::world::WebWorld;

// A team's list is drawn as a player's is, its rows, options and archived alike, so each step
// that reads a player's row reads a team's too: the steps say "(?:player|team)".

/// One of the two lists, where a step names one. Those in use are a competition's players
/// playing.
#[derive(Clone, Copy)]
enum List {
    InUse,
    Archived,
}

fn rows_in(world: &WebWorld, list: Option<List>) -> Locator {
    tab_panel(world).locator(match list {
        None => "ul[data-listed] > .listed-item",
        Some(List::InUse) => {
            r#"ul[data-listed="in-use"] > .listed-item, ul[data-listed="playing"] > .listed-item"#
        }
        Some(List::Archived) => r#"ul[data-listed="archived"] > .listed-item"#,
    })
}

fn rows(world: &WebWorld) -> Locator {
    rows_in(world, None)
}

// The words exactly, rather than any row whose name holds them: "Sam" is in "Sam Someone".
fn row_of(world: &WebWorld, name: &str) -> Locator {
    rows(world).filter(
        FilterOptions::default().has(
            world
                .page()
                .locator(format!(".listed-name >> {}", exactly(name))),
        ),
    )
}

async fn names_in(world: &WebWorld, list: Option<List>) -> Result<Vec<String>, String> {
    read(
        rows_in(world, list)
            .locator(".listed-name")
            .all_inner_texts()
            .await,
        "The names could not be read",
    )
    .map(trimmed)
}

// By the name it is read out by, which for Up and Down is not what is shown: they are drawn as
// arrows. A button or a link, whichever it is: a team's View is a link.
fn option_of(world: &WebWorld, name: &str, option: &str) -> Locator {
    let options = row_of(world, name).locator(".listed-options");
    options
        .get_by_role(AriaRole::Button, Some(exact_role(option)))
        .or_(&options.get_by_role(AriaRole::Link, Some(exact_role(option))))
}

async fn count_of(found: &Locator) -> Result<usize, String> {
    read(found.count().await, "The tab could not be read")
}

/// That there are `expected` of `found`, for a check that is asked again until it is satisfied.
async fn counted(found: &Locator, expected: usize, what: &str) -> Result<(), String> {
    let counted = count_of(found).await?;
    if counted == expected {
        Ok(())
    } else {
        Err(format!("There are {counted} of {what}, not {expected}."))
    }
}

/// That `name` is listed once, for a check that is asked again until it is satisfied.
async fn listed_once(world: &WebWorld, name: &str) -> Result<(), String> {
    counted(&row_of(world, name), 1, name).await
}

#[given(regex = r#"^the players of "([^"]*)" are open(?:ed)?$"#)]
#[when(regex = r#"^the players of "([^"]*)" are open(?:ed)?$"#)]
async fn the_players_of_are_open(world: &mut WebWorld, name: String) {
    open_tab(world, &name, Tab::Players).await;
}

// A name that can be pressed is a button where it opens a dialog, as a player's does, and a link
// where it leads to a page, as a team's does.
fn pressable_name(world: &WebWorld, name: &str) -> Locator {
    row_of(world, name).locator(":is(button, a).listed-name")
}

#[given(regex = r#"^the name of the (?:player|team) "([^"]*)" is pressed$"#)]
#[when(regex = r#"^the name of the (?:player|team) "([^"]*)" is pressed$"#)]
async fn the_name_of_the_player_is_pressed(world: &mut WebWorld, name: String) {
    let world = &*world;
    let button = pressable_name(world, &name);
    eventually(world, || async { counted(&button, 1, &name).await }).await;
    button
        .click(None)
        .await
        .unwrap_or_else(|failure| panic!("The name of {name} could not be pressed: {failure}"));
}

#[given(regex = r#"^"([^"]*)" is pressed on the (?:player|team) "([^"]*)"$"#)]
#[when(regex = r#"^"([^"]*)" is pressed on the (?:player|team) "([^"]*)"$"#)]
async fn is_pressed_on_the_player(world: &mut WebWorld, option: String, name: String) {
    let world = &*world;
    // The list does not settle while the scenario holds an answer back, and what is asked then is
    // what a press does before it has.
    if !is_held_back(world) {
        settled(world).await;
    }
    retried(|| async {
        counted(
            &option_of(world, &name, &option),
            1,
            &format!("{option} on {name}"),
        )
        .await
    })
    .await;
    option_of(world, &name, &option)
        .click(None)
        .await
        .unwrap_or_else(|failure| panic!("{option} on {name} could not be pressed: {failure}"));
}

#[when(regex = r#"^"([^"]*)" is pressed twice at once on the (?:player|team) "([^"]*)"$"#)]
async fn is_pressed_twice_at_once_on_the_player(
    world: &mut WebWorld,
    option: String,
    name: String,
) {
    settled(world).await;
    press_twice_at_once(
        &option_of(world, &name, &option),
        &format!("{option} on {name}"),
    )
    .await;
}

// Where a list of players sends what is done to one of them.
fn a_thing_done(path: &str) -> bool {
    path.contains("/players/")
        && [
            "/archive",
            "/restore",
            "/withdraw",
            "/unwithdraw",
            "/remove",
            "/up",
            "/down",
            "/move",
        ]
        .iter()
        .any(|action| path.ends_with(action))
}

#[given("the answer to the next thing done to a player is held back")]
async fn the_answer_to_the_next_thing_done_to_a_player_is_held_back(world: &mut WebWorld) {
    hold_back(world, "POST", a_thing_done).await;
}

// Whatever the button is called in the reader's language, by what it does.
#[given(expr = "the way to archive the player {string} is pressed")]
#[when(expr = "the way to archive the player {string} is pressed")]
async fn the_way_to_archive_the_player_is_pressed(world: &mut WebWorld, name: String) {
    let archive = row_of(world, &name).locator(r#".listed-options button[data-action="archive"]"#);
    archive
        .wait_for(None)
        .await
        .unwrap_or_else(|failure| panic!("{name} offers no way to archive: {failure}"));
    archive.click(None).await.unwrap_or_else(|failure| {
        panic!("The way to archive {name} could not be pressed: {failure}")
    });
}

#[then(expr = "Remove for the player {string} is a trash can")]
async fn remove_for_the_player_is_a_trash_can(world: &mut WebWorld, name: String) {
    let world = &*world;
    let remove = row_of(world, &name).locator(r#".listed-options button[data-action="remove"]"#);
    // Waited for by retrying; what it is drawn as is then asserted once, since the shared
    // assertion panics rather than saying what it found.
    eventually(world, || attached_within(&remove, 500.0)).await;
    assert_drawn_as_trash_can(&remove).await;
}

#[then(regex = r#"^the (?:player|team) "([^"]*)" is listed$"#)]
async fn the_player_is_listed(world: &mut WebWorld, name: String) {
    let world = &*world;
    eventually(world, || async {
        let names = names_in(world, None).await?;
        if names.contains(&name) {
            Ok(())
        } else {
            Err(format!("The players are {names:?}."))
        }
    })
    .await;
}

#[then(regex = r#"^the first (?:player|team) listed is "([^"]*)"$"#)]
async fn the_first_player_listed_is(world: &mut WebWorld, name: String) {
    let world = &*world;
    eventually(world, || async {
        let in_use = names_in(world, Some(List::InUse)).await?;
        if in_use.first() == Some(&name) {
            Ok(())
        } else {
            Err(format!(
                "The players are {:?}.",
                names_in(world, None).await?
            ))
        }
    })
    .await;
}

/// That `earlier` is listed and `later` after it, for a check that is asked again until it is
/// satisfied.
async fn in_order(world: &WebWorld, earlier: &str, later: &str) -> Result<(), String> {
    let names = names_in(world, None).await?;
    let at = |name: &str| names.iter().position(|each| each == name);
    match (at(earlier), at(later)) {
        (Some(first), Some(second)) if second > first => Ok(()),
        _ => Err(format!("The players are {names:?}.")),
    }
}

#[then(regex = r#"^the (?:player|team) "([^"]*)" is listed after "([^"]*)"$"#)]
async fn the_player_is_listed_after(world: &mut WebWorld, later: String, earlier: String) {
    let world = &*world;
    eventually(world, || in_order(world, &earlier, &later)).await;
}

#[then(expr = "the player {string} is listed before {string}")]
async fn the_player_is_listed_before(world: &mut WebWorld, earlier: String, later: String) {
    let world = &*world;
    eventually(world, || in_order(world, &earlier, &later)).await;
}

#[then(regex = r#"^the (?:player|team) "([^"]*)" is listed among the archived$"#)]
async fn the_player_is_listed_among_the_archived(world: &mut WebWorld, name: String) {
    let world = &*world;
    eventually(world, || async {
        let names = names_in(world, Some(List::Archived)).await?;
        if names.contains(&name) {
            Ok(())
        } else {
            Err(format!("The archived are {names:?}."))
        }
    })
    .await;
}

#[then(regex = r#"^the (?:player|team) "([^"]*)" is not listed among the archived$"#)]
async fn the_player_is_not_listed_among_the_archived(world: &mut WebWorld, name: String) {
    let world = &*world;
    eventually(world, || async {
        let names = names_in(world, Some(List::Archived)).await?;
        if names.contains(&name) {
            Err(format!("The archived are {names:?}."))
        } else {
            Ok(())
        }
    })
    .await;
}

#[then(expr = "the player {string} is not listed among those in use")]
async fn the_player_is_not_listed_among_those_in_use(world: &mut WebWorld, name: String) {
    let world = &*world;
    eventually(world, || async {
        let names = names_in(world, Some(List::InUse)).await?;
        if names.contains(&name) {
            Err(format!("Those in use are {names:?}."))
        } else {
            Ok(())
        }
    })
    .await;
}

#[then(regex = r#"^the (?:player|team) "([^"]*)" offers "([^"]*)"$"#)]
async fn the_player_offers(world: &mut WebWorld, name: String, option: String) {
    let world = &*world;
    eventually(world, || async {
        counted(
            &option_of(world, &name, &option),
            1,
            &format!("{option} on {name}"),
        )
        .await
    })
    .await;
}

/// What an option is read out by: its label, or else its words.
async fn read_out_as(option: &Locator) -> Result<String, String> {
    match read(
        option.get_attribute("aria-label").await,
        "An option could not be read",
    )? {
        Some(label) => Ok(label),
        None => Ok(
            read(option.inner_text().await, "An option could not be read")?
                .trim()
                .to_owned(),
        ),
    }
}

// Buttons and links alike, a team's View being a link, and none of the room kept where an option
// is not offered.
fn options_offered(world: &WebWorld, name: &str) -> Locator {
    row_of(world, name).locator(".listed-options > :is(button, a)")
}

// By the names they are read out by, as option_of finds them, since Up and Down are drawn as
// arrows and say nothing as text.
#[then(regex = r#"^"([^"]*)" on the (?:player|team) "([^"]*)" comes before "([^"]*)"$"#)]
async fn on_the_player_comes_before(
    world: &mut WebWorld,
    option: String,
    name: String,
    after: String,
) {
    let world = &*world;
    eventually(world, || async {
        let mut offered = Vec::new();
        for button in read(
            options_offered(world, &name).all().await,
            "The options could not be read",
        )? {
            offered.push(read_out_as(&button).await?);
        }
        let at = |said: &str| offered.iter().position(|each| each == said);
        match (at(&option), at(&after)) {
            (Some(first), Some(second)) if first < second => Ok(()),
            _ => Err(format!("The player {name} offers {offered:?}.")),
        }
    })
    .await;
}

// By the name it is read out by, as option_of finds an option, and none of the room kept where
// one is not offered.
#[then(regex = r#"^the first thing the (?:player|team) "([^"]*)" offers is "([^"]*)"$"#)]
async fn the_first_thing_the_player_offers_is(world: &mut WebWorld, name: String, option: String) {
    let world = &*world;
    eventually(world, || async {
        let offered = read_out_as(&options_offered(world, &name).first()).await?;
        if offered == option {
            Ok(())
        } else {
            Err(format!("The first thing {name} offers is {offered:?}."))
        }
    })
    .await;
}

#[then(regex = r#"^the (?:player|team) "([^"]*)" does not offer "([^"]*)"$"#)]
async fn the_player_does_not_offer(world: &mut WebWorld, name: String, option: String) {
    let world = &*world;
    eventually(world, || async {
        listed_once(world, &name).await?;
        counted(
            &option_of(world, &name, &option),
            0,
            &format!("{option} on {name}"),
        )
        .await
    })
    .await;
}

async fn representing_of(world: &WebWorld, name: &str) -> Result<String, String> {
    Ok(read(
        row_of(world, name)
            .locator(".listed-about")
            .inner_text()
            .await,
        "What the row says beside the name could not be read",
    )?
    .trim()
    .to_owned())
}

/// That the row of `name` says `expected` beside the name, for a check that is asked again until
/// it is satisfied.
async fn shown_beside(world: &WebWorld, name: &str, expected: &str) -> Result<(), String> {
    let shown = representing_of(world, name).await?;
    if shown == expected {
        Ok(())
    } else {
        Err(format!("{name} is shown beside {shown:?}."))
    }
}

#[then(expr = "the player {string} is shown representing {string}")]
async fn the_player_is_shown_representing(
    world: &mut WebWorld,
    name: String,
    representing: String,
) {
    let world = &*world;
    eventually(world, || shown_beside(world, &name, &representing)).await;
}

#[then(expr = "the player {string} is shown representing nothing")]
async fn the_player_is_shown_representing_nothing(world: &mut WebWorld, name: String) {
    let world = &*world;
    eventually(world, || async {
        listed_once(world, &name).await?;
        shown_beside(world, &name, "").await
    })
    .await;
}

// Drawn in brackets beside the name, where a player's would say what they represent.
#[then(expr = "the team {string} is shown known for short as {string}")]
async fn the_team_is_shown_known_for_short_as(
    world: &mut WebWorld,
    name: String,
    short_name: String,
) {
    let world = &*world;
    eventually(world, || shown_beside(world, &name, &short_name)).await;
}

fn flag_of(world: &WebWorld, name: &str) -> Locator {
    row_of(world, name).locator("img.listed-flag")
}

/// That the flag of `name` has `expected` as its attribute `attribute`, for a check that is asked
/// again until it is satisfied.
async fn flag_says(
    world: &WebWorld,
    name: &str,
    attribute: &str,
    expected: &str,
) -> Result<(), String> {
    let said = read(
        flag_of(world, name).get_attribute(attribute).await,
        "The flag could not be read",
    )?;
    if said.as_deref() == Some(expected) {
        Ok(())
    } else {
        Err(format!("The flag of {name} says {said:?}."))
    }
}

#[then(regex = r#"^the (?:player|team) "([^"]*)" is shown flying the flag "([^"]*)"$"#)]
async fn the_player_is_shown_flying_the_flag(world: &mut WebWorld, name: String, flag: String) {
    let world = &*world;
    eventually(world, || flag_says(world, &name, "data-flag", &flag)).await;
}

#[then(regex = r#"^the (?:player|team) "([^"]*)" is shown flying no flag$"#)]
async fn the_player_is_shown_flying_no_flag(world: &mut WebWorld, name: String) {
    let world = &*world;
    eventually(world, || async {
        listed_once(world, &name).await?;
        counted(&flag_of(world, &name), 0, &format!("the flags of {name}")).await
    })
    .await;
}

#[then(regex = r#"^the flag of the (?:player|team) "([^"]*)" is named "([^"]*)"$"#)]
async fn the_flag_of_the_player_is_named(world: &mut WebWorld, name: String, called: String) {
    let world = &*world;
    eventually(world, || flag_says(world, &name, "alt", &called)).await;
}

#[then(expr = "the flag of the player {string} is named in the test locale")]
async fn the_flag_of_the_player_is_named_in_the_test_locale(world: &mut WebWorld, name: String) {
    let world = &*world;
    eventually(world, || async {
        let called = read(
            flag_of(world, &name).get_attribute("alt").await,
            "The flag could not be read",
        )?
        .unwrap_or_default();
        if is_marked(&called) {
            Ok(())
        } else {
            Err(format!("The flag is named {called}."))
        }
    })
    .await;
}

async fn struck_through(world: &WebWorld, name: &str) -> Result<bool, String> {
    let named = row_of(world, name).locator(".listed-name");
    // On the page first, as Playwright for JavaScript waits for it before it runs anything on
    // it, and Playwright for Rust does not.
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
    Ok(line.contains("line-through"))
}

#[then(regex = r#"^the (?:player|team) "([^"]*)" is struck through$"#)]
async fn the_player_is_struck_through(world: &mut WebWorld, name: String) {
    let world = &*world;
    eventually(world, || async {
        if struck_through(world, &name).await? {
            Ok(())
        } else {
            Err(format!("{name} is not struck through."))
        }
    })
    .await;
}

#[then(expr = "the player {string} is not struck through")]
async fn the_player_is_not_struck_through(world: &mut WebWorld, name: String) {
    let world = &*world;
    eventually(world, || async {
        if struck_through(world, &name).await? {
            Err(format!("{name} is struck through."))
        } else {
            Ok(())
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

// Where a link a row offers goes: a team's View, to its page.
#[then(expr = "{string} on the team {string} leads to {string}")]
async fn on_the_team_leads_to(world: &mut WebWorld, option: String, name: String, path: String) {
    let world = &*world;
    eventually(world, || async {
        leads_to(&option_of(world, &name, &option), &path).await
    })
    .await;
}

#[then(expr = "the name of the team {string} leads to {string}")]
async fn the_name_of_the_team_leads_to(world: &mut WebWorld, name: String, path: String) {
    let world = &*world;
    eventually(world, || async {
        leads_to(&row_of(world, &name).locator("a.listed-name"), &path).await
    })
    .await;
}

// Where the reader is put back once a dialog opened from a row closes: a team's Edit, or a
// competition's player's Carry Forward.
#[then(regex = r#"^"([^"]*)" on the (?:player|team) "([^"]*)" has the focus$"#)]
async fn on_the_player_has_the_focus(world: &mut WebWorld, option: String, name: String) {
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

// In words beside the name, for a reader who is not looking, since a line through a name is not
// read out.
#[then(regex = r#"^the (?:player|team) "([^"]*)" is announced as archived$"#)]
async fn the_player_is_announced_as_archived(world: &mut WebWorld, name: String) {
    let world = &*world;
    eventually(world, || async {
        counted(
            &row_of(world, &name).locator(".visually-hidden"),
            1,
            &format!("the words beside {name} for a reader who is not looking"),
        )
        .await
    })
    .await;
}

#[then(regex = r#"^the name of the (?:player|team) "([^"]*)" cannot be pressed$"#)]
async fn the_name_of_the_player_cannot_be_pressed(world: &mut WebWorld, name: String) {
    let world = &*world;
    eventually(world, || async {
        listed_once(world, &name).await?;
        counted(
            &pressable_name(world, &name),
            0,
            &format!("the names of {name} that can be pressed"),
        )
        .await
    })
    .await;
}

#[then(regex = r#"^the archived (?:players|teams) are headed "([^"]*)"$"#)]
async fn the_archived_players_are_headed(world: &mut WebWorld, heading: String) {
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

#[then(regex = r"^no heading for the archived (?:players|teams) is shown$")]
async fn no_heading_for_the_archived_players_is_shown(world: &mut WebWorld) {
    let world = &*world;
    eventually(world, || async {
        if count_of(&rows(world)).await? == 0 {
            return Err("Nothing is listed.".to_owned());
        }
        counted(
            &tab_panel(world).locator(".listed-archived-heading"),
            0,
            "the headings for the archived",
        )
        .await
    })
    .await;
}

// The tab's own list, or a team's page's, which is its players.
#[then(regex = r"^the (?:tab|page) says there are no (?:players|teams)$")]
async fn the_tab_says_there_are_no_players(world: &mut WebWorld) {
    let world = &*world;
    eventually(world, || async {
        counted(&rows(world), 0, "the rows").await?;
        counted(
            &tab_panel(world).locator(".listed-none"),
            1,
            "the words saying there are none",
        )
        .await
    })
    .await;
}

#[then("the tab does not say there are no players")]
async fn the_tab_does_not_say_there_are_no_players(world: &mut WebWorld) {
    let world = &*world;
    eventually(world, || async {
        if count_of(&rows(world)).await? == 0 {
            return Err("Nothing is listed.".to_owned());
        }
        counted(
            &tab_panel(world).locator(".listed-none"),
            0,
            "the words saying there are none",
        )
        .await
    })
    .await;
}

// What the tab offers above its list, rather than what any one player offers.
fn tab_offers(world: &WebWorld, option: &str) -> Locator {
    tab_panel(world).locator(format!("section > p button >> {}", exactly(option)))
}

#[then(expr = "the tab offers {string}")]
async fn the_tab_offers(world: &mut WebWorld, option: String) {
    let world = &*world;
    eventually(world, || async {
        counted(&tab_offers(world, &option), 1, &option).await
    })
    .await;
}

// Beside it in the same row of what the tab offers, and after it: where the second is after the
// first in the page, by the order of the two in the document, which is the order they are read and
// tabbed in. Asked of every button the tab offers at once, each found in the page by its words as
// Playwright matches them (its spaces run together, and none at either end), since Playwright for
// Rust cannot hand one element to a script run on another.
#[then(expr = "{string} is after {string}")]
async fn is_after(world: &mut WebWorld, option: String, before: String) {
    let world = &*world;
    eventually(world, || async {
        if count_of(&tab_offers(world, &before)).await? == 0
            || count_of(&tab_offers(world, &option)).await? == 0
        {
            return Err("One is not offered.".to_owned());
        }
        let follows: bool = read(
            tab_panel(world)
                .locator("section > p button")
                .evaluate_all(
                    r"(buttons, [before, option]) => {
                      const called = (words) => buttons.find(
                        (button) => button.textContent.replace(/\s+/g, ' ').trim() === words
                      );
                      const first = called(before);
                      const second = called(option);
                      return first !== undefined && second !== undefined
                        && (first.compareDocumentPosition(second) & Node.DOCUMENT_POSITION_FOLLOWING) !== 0;
                    }",
                    Some([&before, &option]),
                )
                .await,
            "The page could not be asked",
        )?;
        if follows {
            Ok(())
        } else {
            Err(format!("{option} does not come after {before}."))
        }
    })
    .await;
}

// Above whichever the tab lists: its players, its teams, its competitions or its tests.
#[then(regex = r#"^"([^"]*)" is above the (?:players|teams|competitions|tests)$"#)]
async fn is_above_the_list(world: &mut WebWorld, option: String) {
    let world = &*world;
    eventually(world, || async {
        let offer = tab_offers(world, &option);
        let list = tab_panel(world).locator("ul[data-listed]").first();
        attached_within(&offer, 500.0).await?;
        attached_within(&list, 500.0).await?;
        let offer = read(offer.bounding_box().await, "It could not be measured")?;
        let list = read(list.bounding_box().await, "It could not be measured")?;
        let (Some(offer), Some(list)) = (offer, list) else {
            return Err("One is not laid out.".to_owned());
        };
        if offer.y + offer.height <= list.y {
            Ok(())
        } else {
            Err(format!("{option} is not above."))
        }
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

#[then(expr = "the name of the player {string} is at least {int} pixels tall")]
async fn the_name_of_the_player_is_at_least_pixels_tall(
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

#[then(regex = r#"^"([^"]*)" on the (?:player|team) "([^"]*)" is at least (\d+) pixels tall$"#)]
async fn on_the_player_is_at_least_pixels_tall(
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

// A player's name and what they represent are what the manager typed, and nobody's language. A
// flag's name is a word of the reader's, and is looked at by its own step.
#[then(regex = r"^every word in the tab but the (?:players|teams)' own is in the test locale$")]
async fn every_word_in_the_tab_but_the_players_own(world: &mut WebWorld) {
    let world = &*world;
    eventually(world, || async {
        let stray = unmarked_within(
            world,
            "#tab-panel section",
            &[
                ".listed-name",
                ".listed-about",
                // A competition's drop-down of players to add, by name.
                r#"select.listed-choice option:not([value=""])"#,
            ],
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

// The dialog open over the page, by its title.
#[then(
    regex = r#"^the (?:players|player|score|competition|team|team player|test|carry forward) dialog is titled "([^"]*)"$"#
)]
async fn the_dialog_is_titled(world: &mut WebWorld, title: String) {
    opened(world).await;
    let titled = dialog_of(world)
        .locator(".dialog-title")
        .inner_text()
        .await
        .unwrap_or_else(|failure| panic!("The dialog's title could not be read: {failure}"));
    assert_eq!(titled.trim(), title, "The dialog is titled {titled:?}.");
}

// A row by its place in the list, since a knockout's byes are all called Bye.
const PLACES: [&str; 4] = ["first", "second", "third", "fourth"];

fn place_of(place: &str) -> usize {
    PLACES
        .iter()
        .position(|each| *each == place)
        .expect("a place of the four")
}

fn row_at(world: &WebWorld, place: &str) -> Locator {
    nth(&rows(world), place_of(place))
}

fn option_at(world: &WebWorld, place: &str, option: &str) -> Locator {
    row_at(world, place)
        .locator(".listed-options")
        .get_by_role(AriaRole::Button, Some(exact_role(option)))
}

// The first has a step of its own, which reads only those in use.
#[then(regex = r#"^the (second|third|fourth) (?:player|team) listed is "([^"]*)"$"#)]
async fn the_nth_player_listed_is(world: &mut WebWorld, place: String, name: String) {
    let world = &*world;
    eventually(world, || async {
        let names = names_in(world, None).await?;
        if names.get(place_of(&place)) == Some(&name) {
            Ok(())
        } else {
            Err(format!("The players are {names:?}."))
        }
    })
    .await;
}

#[then(regex = r#"^the (first|second|third|fourth) player listed offers "([^"]*)"$"#)]
async fn the_nth_player_listed_offers(world: &mut WebWorld, place: String, option: String) {
    let world = &*world;
    eventually(world, || async {
        counted(
            &option_at(world, &place, &option),
            1,
            &format!("{option} on the {place} player"),
        )
        .await
    })
    .await;
}

#[then(regex = r#"^the (first|second|third|fourth) player listed does not offer "([^"]*)"$"#)]
async fn the_nth_player_listed_does_not_offer(world: &mut WebWorld, place: String, option: String) {
    let world = &*world;
    eventually(world, || async {
        counted(&row_at(world, &place), 1, &format!("the {place} player")).await?;
        counted(
            &option_at(world, &place, &option),
            0,
            &format!("{option} on the {place} player"),
        )
        .await
    })
    .await;
}

#[given(regex = r#"^"([^"]*)" is pressed on the (first|second|third|fourth) player listed$"#)]
#[when(regex = r#"^"([^"]*)" is pressed on the (first|second|third|fourth) player listed$"#)]
async fn is_pressed_on_the_nth_player_listed(world: &mut WebWorld, option: String, place: String) {
    let world = &*world;
    eventually(world, || async {
        counted(
            &option_at(world, &place, &option),
            1,
            &format!("{option} on the {place} player"),
        )
        .await
    })
    .await;
    option_at(world, &place, &option)
        .click(None)
        .await
        .unwrap_or_else(|failure| {
            panic!("{option} on the {place} player could not be pressed: {failure}")
        });
}

#[then("the first player listed is in the test locale")]
async fn the_first_player_listed_is_in_the_test_locale(world: &mut WebWorld) {
    let world = &*world;
    eventually(world, || async {
        let names = names_in(world, None).await?;
        match names.first() {
            Some(first) if is_marked(first) => Ok(()),
            first => Err(format!("The first player is {first:?}.")),
        }
    })
    .await;
}
