//! The page where an administrator anonymises a player (`anonymise_player.feature`), in a real
//! browser. What it lists is filled in once the API has answered, so every step waits for what it
//! looks at. The dialog it asks in is the modal dialog's, whose steps are shared
//! (`support/on_pages/modal_dialog.rs`), and so are those of its buttons, its heading and its
//! width. An anonymising done before is set up through the site's test control, as the
//! administrator, at the moment of setting up, and read back from the list beneath the search.
use cucumber::{given, then, when};
use playwright_rs::Locator;

use serde_json::json;

use crate::support::already_there::competitions::{tournament_of, within};
use crate::support::browsing::page_reads::{attached_within, attribute_within, read, said};
use crate::support::locales::marks::unmarked_within;
use crate::support::on_pages::modal_dialog::{dialog_of, field_of, opened};
use crate::support::on_pages::tournament_page::retried;
use crate::support::running::control::{Method, call};
use crate::support::running::kept::kept_of;
use crate::support::world::WebWorld;

// What an anonymised player is called, before the id that makes the name their own
// (`anonymise_players.feature`).
const ANONYMOUS: &str = "Anonymised Player ";

fn listed(world: &WebWorld) -> Locator {
    world.page().locator("main .anonymise-found > li")
}

fn first_listed(world: &WebWorld) -> Locator {
    listed(world).first()
}

// The tick box of the player listed as `name`, as the page marks them.
fn player_listed(world: &WebWorld, name: &str) -> Locator {
    world.page().locator(format!(
        "main label.anonymise-choice[data-player=\"{name}\"]"
    ))
}

/// Waits until `check` holds of what the page says, which it says once the API has answered.
///
/// # Panics
///
/// Where it does not hold within the time `retried` gives it.
async fn holds<F, Fut>(check: F)
where
    F: FnMut() -> Fut,
    Fut: Future<Output = Result<(), String>>,
{
    retried(check).await;
}

#[then("the page warns that anonymising cannot be undone")]
async fn the_page_warns(world: &mut WebWorld) {
    let found = world.page().locator("main [data-warning]");
    holds(|| async { attached_within(&found, 100.0).await }).await;
}

#[then("no players are listed to anonymise")]
async fn no_players_listed(world: &mut WebWorld) {
    // Once the page has drawn its heading, so that nothing listed is nothing drawn yet.
    let heading = world.page().locator("main h1");
    holds(|| async { attached_within(&heading, 100.0).await }).await;
    let count = said(listed(world).count().await).expect("the players could be counted");
    assert_eq!(count, 0, "Players are listed before any search.");
}

/// Types `text` in the search and presses Search, then waits for the page to list what it found,
/// or to say it found nobody.
///
/// # Panics
///
/// Where the page has no search, or lists nothing in the time `retried` gives it.
#[given(expr = "the players to anonymise have been searched for {string}")]
#[when(expr = "the players to anonymise are searched for {string}")]
async fn searched_for(world: &mut WebWorld, text: String) {
    let page = world.page();
    page.locator("main input[name=search]")
        .fill(&text, None)
        .await
        .unwrap_or_else(|failure| panic!("The search could not be typed in: {failure}"));
    // By what it does rather than its words, which are the reader's language's.
    page.locator("main .anonymise-search button[type=submit]")
        .click(None)
        .await
        .unwrap_or_else(|failure| panic!("Search could not be pressed: {failure}"));
    let answered = page.locator(
        "main :is(.anonymise-found > li, .anonymise-writing > li, [data-none], [data-refused])",
    );
    holds(|| async { attached_within(&answered.first(), 100.0).await }).await;
}

#[then(regex = r"^(\d+) players? (?:is|are) listed to anonymise$")]
async fn so_many_listed(world: &mut WebWorld, count: usize) {
    let found = listed(world);
    holds(|| async {
        let listed = read(found.count().await, "The players could not be counted")?;
        if listed == count {
            Ok(())
        } else {
            Err(format!("{listed} players are listed."))
        }
    })
    .await;
}

/// Waits until what the first player listed says in `selector` is `expected`.
async fn first_says(world: &WebWorld, selector: &str, expected: &str) {
    let found = first_listed(world).locator(selector);
    holds(|| async {
        attached_within(&found, 100.0).await?;
        let shown = read(found.inner_text().await, "It could not be read")?;
        if shown.trim() == expected {
            Ok(())
        } else {
            Err(format!("It says {shown:?}."))
        }
    })
    .await;
}

#[then(expr = "the first player listed to anonymise is called {string}")]
async fn first_called(world: &mut WebWorld, name: String) {
    first_says(world, "[data-name]", &name).await;
}

#[then(expr = "the first player listed to anonymise is of the tournament {string}")]
async fn first_of_tournament(world: &mut WebWorld, tournament: String) {
    first_says(world, "[data-tournament]", &tournament).await;
}

#[then(expr = "the first player listed to anonymise is of a tournament that starts on {string}")]
async fn first_starting(world: &mut WebWorld, day: String) {
    first_says(world, "[data-starts]", &day).await;
}

#[then(expr = "the first player listed to anonymise is of a tournament on {string}")]
async fn first_on_website(world: &mut WebWorld, website: String) {
    first_says(world, "[data-website]", &website).await;
}

#[then(expr = "the first player listed to anonymise is of the team {string}")]
async fn first_of_team(world: &mut WebWorld, team: String) {
    let found = first_listed(world).locator(format!("[data-team=\"{team}\"]"));
    holds(|| async { attached_within(&found, 100.0).await }).await;
}

#[then(regex = r"^the first player listed to anonymise is (not )?said to be archived$")]
async fn first_archived(world: &mut WebWorld, not: String) {
    let first = first_listed(world);
    holds(|| async { attached_within(&first, 100.0).await }).await;
    let marked =
        said(first.locator("[data-archived]").count().await).expect("the mark could be counted");
    assert_eq!(marked > 0, not.is_empty(), "It is said otherwise.");
}

#[then("the page says no players were found to anonymise")]
async fn says_none_found(world: &mut WebWorld) {
    let found = world.page().locator("main [data-none]");
    holds(|| async { attached_within(&found, 100.0).await }).await;
}

#[then("the page says more players were found than are listed")]
async fn says_more(world: &mut WebWorld) {
    let found = world.page().locator("main [data-more]");
    holds(|| async { attached_within(&found, 100.0).await }).await;
}

// How many players listed are ticked, once some are listed.
async fn ticked(world: &WebWorld) -> usize {
    let boxes = world
        .page()
        .locator("main .anonymise-found input[type=checkbox]:checked");
    said(boxes.count().await).expect("the boxes could be counted")
}

#[then("no player listed to anonymise is ticked")]
async fn none_ticked(world: &mut WebWorld) {
    assert_eq!(ticked(world).await, 0);
}

#[then(regex = r"^(\d+) players? listed to anonymise (?:is|are) ticked$")]
async fn so_many_ticked(world: &mut WebWorld, count: usize) {
    assert_eq!(ticked(world).await, count);
}

#[given(expr = "the player listed to anonymise {string} is ticked")]
#[when(expr = "the player listed to anonymise {string} is ticked")]
async fn player_ticked(world: &mut WebWorld, name: String) {
    player_listed(world, &name)
        .locator("input[type=checkbox]")
        .check(None)
        .await
        .unwrap_or_else(|failure| panic!("{name} could not be ticked: {failure}"));
}

// A tick box of the page's by the words beside it, which are its label.
fn box_called(world: &WebWorld, words: &str) -> Locator {
    world.page().locator(format!(
        "main label:has-text(\"{words}\") input[type=checkbox]"
    ))
}

#[given(expr = "{string} is ticked")]
#[when(expr = "{string} is ticked")]
async fn is_ticked(world: &mut WebWorld, words: String) {
    box_called(world, &words)
        .check(None)
        .await
        .unwrap_or_else(|failure| panic!("{words} could not be ticked: {failure}"));
}

#[when(expr = "{string} is unticked")]
async fn is_unticked(world: &mut WebWorld, words: String) {
    box_called(world, &words)
        .uncheck(None)
        .await
        .unwrap_or_else(|failure| panic!("{words} could not be unticked: {failure}"));
}

#[then(expr = "the modal dialog says {int} players are to be anonymised")]
async fn dialog_says_how_many(world: &mut WebWorld, count: usize) {
    let found = world.page().locator("dialog[open] [data-count]");
    holds(|| async {
        attached_within(&found, 100.0).await?;
        let said = read(
            found.get_attribute("data-count").await,
            "It could not be read",
        )?;
        if said.as_deref() == Some(count.to_string().as_str()) {
            Ok(())
        } else {
            Err(format!("It says {said:?}."))
        }
    })
    .await;
}

#[then(expr = "the page says {int} players were anonymised")]
async fn says_anonymised(world: &mut WebWorld, count: usize) {
    let found = world.page().locator("main [data-anonymised]");
    holds(|| async {
        attached_within(&found, 100.0).await?;
        let said = read(
            found.get_attribute("data-anonymised").await,
            "It could not be read",
        )?;
        if said.as_deref() == Some(count.to_string().as_str()) {
            Ok(())
        } else {
            Err(format!("It says {said:?}."))
        }
    })
    .await;
}

/// Checks whether the player the scenario added to `tournament` as `name` is anonymised, by what
/// the site keeps of them, which is the anonymous name once they are. Asked again until it is so,
/// since the page sends what was pressed a moment after it is pressed.
///
/// # Panics
///
/// Where it is not so in the time `retried` gives it, or the scenario added no such player.
#[given(regex = r#"^the player "([^"]*)" of "([^"]*)" is (not )?anonymised$"#)]
#[then(regex = r#"^the player "([^"]*)" of "([^"]*)" is (not )?anonymised$"#)]
async fn player_anonymised(world: &mut WebWorld, name: String, tournament: String, not: String) {
    let id = world
        .players
        .get(&within(&tournament, &name))
        .unwrap_or_else(|| panic!("No player called {name} was added to {tournament}."))
        .clone();
    let world = &*world;
    holds(|| async {
        let kept = kept_of(world, &tournament).await;
        let player = kept
            .players
            .iter()
            .find(|player| player.id == id)
            .ok_or_else(|| format!("{tournament} no longer has {name}."))?;
        if player.name.starts_with(ANONYMOUS) == not.is_empty() {
            Ok(())
        } else {
            Err(format!("{name} is called {}.", player.name))
        }
    })
    .await;
}

// The names, the days, the tournaments and the websites listed are nobody's language. Read once
// the players or the commentaries and notes are listed, so that the words of an empty page are not
// all that is read.
#[then("every word in the admin's content but its names, dates and websites is in the test locale")]
async fn every_word_but_names(world: &mut WebWorld) {
    let first = world
        .page()
        .locator("main :is(.anonymise-found, .anonymise-writing) > li")
        .first();
    holds(|| async { attached_within(&first, 100.0).await }).await;
    let stray = unmarked_within(
        world,
        "main",
        &[
            "[data-name]",
            "[data-tournament]",
            "[data-starts]",
            "[data-website]",
        ],
    )
    .await;
    assert!(
        stray.is_empty(),
        "Words on the page came from elsewhere: {stray:?}."
    );
}

#[then(expr = "the player listed to anonymise {string} is at least {int} pixels tall")]
async fn player_tall_enough(world: &mut WebWorld, name: String, pixels: u32) {
    let found = player_listed(world, &name);
    holds(|| async {
        let Some(laid_out) = said(found.bounding_box().await)? else {
            return Err("It is not laid out.".to_owned());
        };
        if laid_out.height >= f64::from(pixels) {
            Ok(())
        } else {
            Err(format!("It is {} pixels tall.", laid_out.height))
        }
    })
    .await;
}

// The comment field ----------------------------------------------------------------------------

// The open dialog's comment field, by what it is for rather than its label, which is the reader's
// language's.
fn comment_field(world: &WebWorld) -> Locator {
    dialog_of(world).locator("textarea[name=comment]")
}

/// Writes `text` in the comment field, in place of whatever it held.
///
/// # Panics
///
/// Where no dialog is open, or it has no comment field.
#[given(expr = "{string} is written in the comment field")]
#[when(expr = "{string} is written in the comment field")]
async fn written_in_the_comment_field(world: &mut WebWorld, text: String) {
    opened(world).await;
    comment_field(world)
        .fill(&text, None)
        .await
        .unwrap_or_else(|failure| panic!("The comment could not be written in: {failure}"));
}

/// Checks the open dialog has a field labelled `label`, and that it is the comment field.
///
/// # Panics
///
/// Where no dialog is open, or it has no field labelled `label`, or that field is another.
#[then(expr = "the modal dialog has a comment field labelled {string}")]
async fn has_a_comment_field_labelled(world: &mut WebWorld, label: String) {
    opened(world).await;
    let found = field_of(world, &label);
    let name = said(found.get_attribute("name").await)
        .unwrap_or_else(|failure| panic!("No field is labelled {label}: {failure}"));
    assert_eq!(name.as_deref(), Some("comment"));
}

/// Checks the comment field holds nothing.
///
/// # Panics
///
/// Where no dialog is open, or it has no comment field, or the field holds something.
#[then("the comment field holds nothing")]
async fn the_comment_field_holds_nothing(world: &mut WebWorld) {
    opened(world).await;
    let held = said(comment_field(world).input_value(None).await)
        .unwrap_or_else(|failure| panic!("The comment could not be read: {failure}"));
    assert_eq!(held, "");
}

// By what it does rather than its words, which are the reader's language's.
#[when("the way to anonymise is pressed")]
async fn the_way_to_anonymise_is_pressed(world: &mut WebWorld) {
    world
        .page()
        .locator("main button.anonymise-button")
        .click(None)
        .await
        .unwrap_or_else(|failure| panic!("The way to anonymise could not be pressed: {failure}"));
}

// Its own, since the step for every modal dialog's words waits for a competition's tab as well.
#[then("every word in the dialog asking to anonymise is in the test locale")]
async fn every_word_in_the_dialog_asking_to_anonymise(world: &mut WebWorld) {
    opened(world).await;
    let stray = unmarked_within(world, "dialog[open]", &[]).await;
    assert!(
        stray.is_empty(),
        "Words in the dialog came from elsewhere: {stray:?}"
    );
}

/// Checks the comment field holds `text`, exactly.
///
/// # Panics
///
/// Where no dialog is open, or it has no comment field, or the field holds something else.
#[then(expr = "the comment field still holds {string}")]
async fn the_comment_field_still_holds(world: &mut WebWorld, text: String) {
    opened(world).await;
    let held = said(comment_field(world).input_value(None).await)
        .unwrap_or_else(|failure| panic!("The comment could not be read: {failure}"));
    assert_eq!(held, text);
}

// Pairs ------------------------------------------------------------------------------------------

#[then(expr = "the player listed to anonymise {string} says {string} comes off")]
async fn says_comes_off(world: &mut WebWorld, name: String, side: String) {
    let found = player_listed(world, &name).locator("[data-comes-off]");
    let (found, side) = (&found, &side);
    holds(|| async move {
        let said = attribute_within(found, "data-comes-off", 100.0).await?;
        if said.as_deref() == Some(side.as_str()) {
            Ok(())
        } else {
            Err(format!("It says {said:?} comes off."))
        }
    })
    .await;
}

#[then(expr = "the player listed to anonymise {string} says the whole pair comes off")]
async fn says_whole_pair_comes_off(world: &mut WebWorld, name: String) {
    let found = player_listed(world, &name).locator("[data-whole]");
    holds(|| async { attached_within(&found, 100.0).await }).await;
}

/// Checks the pair the scenario added to `tournament` as `name` is called the anonymous name in
/// place of one side and `partner` in the other's, by what the site keeps of it. Asked again until
/// it is so, since the page sends what was pressed a moment after it is pressed.
///
/// # Panics
///
/// Where it is not so in the time `retried` gives it, or the scenario added no such pair.
#[then(expr = "the pair {string} of {string} keeps the partner {string}")]
async fn pair_keeps_the_partner(
    world: &mut WebWorld,
    name: String,
    tournament: String,
    partner: String,
) {
    let id = world
        .players
        .get(&within(&tournament, &name))
        .unwrap_or_else(|| panic!("No player called {name} was added to {tournament}."))
        .clone();
    let anonymous = format!(
        "{ANONYMOUS}{}",
        id.split_once('/').map_or(id.as_str(), |(_, uuid)| uuid)
    );
    let world = &*world;
    let (id, anonymous, partner, name, tournament) =
        (&id, &anonymous, &partner, &name, &tournament);
    holds(|| async move {
        let kept = kept_of(world, tournament).await;
        let pair = kept
            .players
            .iter()
            .find(|player| player.id == *id)
            .ok_or_else(|| format!("{tournament} no longer has {name}."))?;
        if pair.name == format!("{anonymous} & {partner}")
            || pair.name == format!("{partner} & {anonymous}")
        {
            Ok(())
        } else {
            Err(format!("{name} is called {}.", pair.name))
        }
    })
    .await;
}

/// Reads the first comment of the commentary page open, or the first commentary's title of the list
/// of them, which is to say `said` with `{name}` in it written as the anonymous name of the player the
/// scenario added to `tournament` as `name`.
///
/// # Panics
///
/// Where it does not say it, or the scenario added no such player.
#[then(
    regex = r#"^the first (comment says|commentary listed is) "(.*)", where \{name\} is what "([^"]*)" of "([^"]*)" is called once anonymised$"#
)]
async fn first_written_names_the_anonymous(
    world: &mut WebWorld,
    which: String,
    said_with_name: String,
    name: String,
    tournament: String,
) {
    let id = world
        .players
        .get(&within(&tournament, &name))
        .unwrap_or_else(|| panic!("No player called {name} was added to {tournament}."))
        .clone();
    let anonymous = format!(
        "{ANONYMOUS}{}",
        id.split_once('/').map_or(id.as_str(), |(_, uuid)| uuid)
    );
    let expected = said_with_name.replace("{name}", &anonymous);
    let found = if which == "comment says" {
        "main .comments > .comment .comment-text"
    } else {
        "main .commentaries > .commentary-listed .commentary-listed-title"
    };
    let first = world.page().locator(found).first();
    let text = read(first.inner_text().await, "the first written").expect("read");
    assert_eq!(text.trim(), expected);
}

fn writing_listed(world: &WebWorld) -> Locator {
    world.page().locator("main .anonymise-writing > li")
}

#[then(regex = r"^(\d+) commentar(?:y|ies) or notes? (?:is|are) listed to anonymise$")]
async fn so_much_writing_listed(world: &mut WebWorld, count: usize) {
    let found = writing_listed(world);
    holds(|| async {
        let listed = read(
            found.count().await,
            "The commentaries and notes could not be counted",
        )?;
        if listed == count {
            Ok(())
        } else {
            Err(format!("{listed} commentaries and notes are listed."))
        }
    })
    .await;
}

/// Waits until what the first commentary or note listed says in `selector` is `expected`.
async fn first_written_says(world: &WebWorld, selector: &str, expected: &str) {
    let found = writing_listed(world).first().locator(selector);
    holds(|| async {
        attached_within(&found, 100.0).await?;
        let shown = read(found.inner_text().await, "It could not be read")?;
        if shown.trim() == expected {
            Ok(())
        } else {
            Err(format!("It says {shown:?}."))
        }
    })
    .await;
}

#[then(expr = "the first commentary or note listed to anonymise is called {string}")]
async fn first_written_called(world: &mut WebWorld, title: String) {
    first_written_says(world, "[data-name]", &title).await;
}

// A commentary by what the page marks it as rather than by its words, which are the reader's
// language's.
#[then(expr = "the first commentary or note listed to anonymise is a commentary of {string}")]
async fn first_written_a_commentary_of(world: &mut WebWorld, tournament: String) {
    first_written_says(
        world,
        "[data-kind=commentary] [data-tournament]",
        &tournament,
    )
    .await;
}

// How many commentaries and notes listed are ticked, once some are listed.
async fn writing_ticked(world: &WebWorld) -> usize {
    let first = writing_listed(world).first();
    holds(|| async { attached_within(&first, 100.0).await }).await;
    let boxes = world
        .page()
        .locator("main .anonymise-writing input[type=checkbox]:checked");
    said(boxes.count().await).expect("the boxes could be counted")
}

#[then("no commentary or note listed to anonymise is ticked")]
async fn no_writing_ticked(world: &mut WebWorld) {
    assert_eq!(writing_ticked(world).await, 0);
}

#[then(regex = r"^(\d+) commentar(?:y|ies) or notes? listed to anonymise (?:is|are) ticked$")]
async fn so_much_writing_ticked(world: &mut WebWorld, count: usize) {
    assert_eq!(writing_ticked(world).await, count);
}

#[given(expr = "the commentary or note listed to anonymise {string} is ticked")]
#[when(expr = "the commentary or note listed to anonymise {string} is ticked")]
async fn writing_ticked_called(world: &mut WebWorld, title: String) {
    world
        .page()
        .locator(format!(
            "main label.anonymise-choice[data-writing=\"{title}\"] input[type=checkbox]"
        ))
        .check(None)
        .await
        .unwrap_or_else(|failure| panic!("{title} could not be ticked: {failure}"));
}

/// Waits until the element `selector` of the page has `attribute` as `expected`.
async fn marked(world: &WebWorld, selector: &str, attribute: &str, expected: &str) {
    let found = world.page().locator(selector);
    holds(|| async {
        attached_within(&found, 100.0).await?;
        let said = read(found.get_attribute(attribute).await, "It could not be read")?;
        if said.as_deref() == Some(expected) {
            Ok(())
        } else {
            Err(format!("It says {said:?}."))
        }
    })
    .await;
}

// By the marks the dialog gives what it says rather than its words, which are the reader's
// language's.
#[then(
    regex = r#"^the modal dialog says "([^"]*)" is to be taken out of (\d+) commentar(?:y|ies) (?:or|and) notes?$"#
)]
async fn dialog_says_taken_out(world: &mut WebWorld, name: String, count: usize) {
    marked(
        world,
        "dialog[open] [data-taken-from]",
        "data-taken-name",
        &name,
    )
    .await;
    marked(
        world,
        "dialog[open] [data-taken-from]",
        "data-taken-from",
        &count.to_string(),
    )
    .await;
}

#[then(
    regex = r"^the page says the name was taken out of (\d+) commentar(?:y|ies) (?:or|and) notes?$"
)]
async fn says_taken_out(world: &mut WebWorld, count: usize) {
    marked(
        world,
        "main [data-taken-out]",
        "data-taken-out",
        &count.to_string(),
    )
    .await;
}

// Once the page has said what the name was taken out of and searched again, which it does after.
#[then("no commentaries or notes are listed to anonymise")]
async fn no_writing_listed(world: &mut WebWorld) {
    let done = world.page().locator("main [data-taken-out]");
    holds(|| async { attached_within(&done, 100.0).await }).await;
    let found = writing_listed(world);
    holds(|| async {
        let listed = read(
            found.count().await,
            "The commentaries and notes could not be counted",
        )?;
        if listed == 0 {
            Ok(())
        } else {
            Err(format!("{listed} commentaries and notes are listed."))
        }
    })
    .await;
}

fn before_listed(world: &WebWorld) -> Locator {
    world.page().locator("main .anonymised-list > li")
}

// A feature's text cannot hold a line break, so a comment of more than one line says each as `\n`.
fn with_lines(said: &str) -> String {
    said.replace("\\n", "\n")
}

/// The comment the next anonymising set up through the test control is sent with.
#[derive(Debug, Default)]
struct CommentGiven(String);

/// The players the next anonymising set up through the test control chooses, each by their
/// tournament's id and their own.
#[derive(Debug, Default)]
struct ChosenToAnonymise(Vec<(String, String)>);

#[given(expr = "the comment given is {string}")]
async fn the_comment_given_is(world: &mut WebWorld, comment: String) {
    world.kept_mut::<CommentGiven>().0 = with_lines(&comment);
}

/// Chooses the tournament's player `name` of `tournament` for the next anonymising.
///
/// # Panics
///
/// Where the scenario added no such player.
#[given(expr = "{string} of {string} is chosen to be anonymised")]
async fn chosen_to_be_anonymised(world: &mut WebWorld, name: String, tournament: String) {
    let player = world
        .players
        .get(&within(&tournament, &name))
        .unwrap_or_else(|| panic!("No player called {name} was added to {tournament}."))
        .clone();
    let tournament = tournament_of(world, &tournament).id.clone();
    world
        .kept_mut::<ChosenToAnonymise>()
        .0
        .push((tournament, player));
}

/// Anonymises the players chosen, with the comment given, as the administrator at `address`,
/// through the site's test control, before the page is opened.
///
/// # Panics
///
/// Where the site will not anonymise them.
#[given(expr = "{string} has anonymised the players chosen")]
async fn has_anonymised(world: &mut WebWorld, address: String) {
    let players: Vec<_> = std::mem::take(&mut world.kept_mut::<ChosenToAnonymise>().0)
        .into_iter()
        .map(|(tournament, player)| json!({ "tournament": tournament, "player": player }))
        .collect();
    let body = json!({
        "manager": address,
        "players": players,
        "comment": world.kept_mut::<CommentGiven>().0.clone(),
    });
    let answer = call(Method::Post, "/tournaments/players/anonymise", Some(body)).await;
    assert_eq!(
        answer.status, 200,
        "The site would not anonymise the players chosen: {}",
        answer.body
    );
}

#[then(expr = "the page has a heading {string}")]
async fn has_a_heading(world: &mut WebWorld, words: String) {
    let heading = world
        .page()
        .locator(format!("main h2:text-is(\"{words}\")"));
    holds(|| async { attached_within(&heading, 100.0).await }).await;
}

#[then("the page says nobody has been anonymised before")]
async fn says_none_before(world: &mut WebWorld) {
    let none = world.page().locator("main [data-none-before]");
    holds(|| async { attached_within(&none, 100.0).await }).await;
}

#[then(regex = r"^(\d+) anonymisings? (?:is|are) listed as done before$")]
async fn so_many_before(world: &mut WebWorld, count: usize) {
    let found = before_listed(world);
    holds(|| async {
        let listed = read(found.count().await, "The anonymisings could not be counted")?;
        if listed == count {
            Ok(())
        } else {
            Err(format!("{listed} anonymisings are listed."))
        }
    })
    .await;
}

/// Waits until the first anonymising listed has `name` on what `selector` finds, as `expected`.
async fn first_before_marks(world: &WebWorld, selector: &str, name: &str, expected: &str) {
    let found = before_listed(world).first().locator(selector);
    holds(|| async {
        attached_within(&found, 100.0).await?;
        let shown = read(found.get_attribute(name).await, "It could not be read")?;
        if shown.as_deref() == Some(expected) {
            Ok(())
        } else {
            Err(format!("It says {shown:?}."))
        }
    })
    .await;
}

// Read from the moment the page gives the time, and not from its words, which are written as the
// reader's language and time zone write a moment.
#[then(expr = "the first anonymising listed says it was done at {string}")]
async fn first_before_done_at(world: &mut WebWorld, moment: String) {
    let found = before_listed(world).first().locator("[data-done-at]");
    holds(|| async {
        attached_within(&found, 100.0).await?;
        let shown = read(
            found.get_attribute("datetime").await,
            "It could not be read",
        )?
        .unwrap_or_default();
        let (said, expected) = (
            shown.parse::<jiff::Timestamp>(),
            moment.parse::<jiff::Timestamp>(),
        );
        match (said, expected) {
            (Ok(said), Ok(expected)) if said == expected => Ok(()),
            _ => Err(format!("It says {shown:?}.")),
        }
    })
    .await;
}

#[then(expr = "the first anonymising listed says it was done by {string}")]
async fn first_before_done_by(world: &mut WebWorld, name: String) {
    first_before_marks(world, "[data-done-by]", "data-done-by", &name).await;
}

#[then(regex = r"^the first anonymising listed says it anonymised (\d+) players?$")]
async fn first_before_players(world: &mut WebWorld, count: usize) {
    first_before_marks(world, "[data-players]", "data-players", &count.to_string()).await;
}

/// Waits until the comment of the first anonymising listed, as the page shows it, passes `check`.
async fn first_comment(world: &WebWorld, check: impl Fn(&str) -> Result<(), String>) {
    let found = before_listed(world).first().locator("[data-comment]");
    holds(|| async {
        attached_within(&found, 100.0).await?;
        let shown = read(found.inner_text().await, "It could not be read")?;
        check(&shown)
    })
    .await;
}

#[then(expr = "the first anonymising listed has the comment {string}")]
async fn first_before_comment(world: &mut WebWorld, comment: String) {
    let expected = with_lines(&comment);
    first_comment(world, |shown| {
        if shown == expected {
            Ok(())
        } else {
            Err(format!("It says {shown:?}."))
        }
    })
    .await;
}

// Counted from the text the browser shows, which keeps the comment's line breaks only where the
// page lets it.
#[then(expr = "the first anonymising listed shows its comment on {int} lines")]
async fn first_before_lines(world: &mut WebWorld, count: usize) {
    first_comment(world, |shown| {
        let lines = shown.split('\n').count();
        if lines == count {
            Ok(())
        } else {
            Err(format!("It is shown on {lines} lines: {shown:?}."))
        }
    })
    .await;
}

// The names, the moments and the comments listed are nobody's language. Read once an anonymising
// is listed, so that the words of an empty list are not all that is read.
#[then("every word in the admin's content but its names, dates and comments is in the test locale")]
async fn every_word_but_comments(world: &mut WebWorld) {
    let first = before_listed(world).first();
    holds(|| async { attached_within(&first, 100.0).await }).await;
    let stray = unmarked_within(world, "main", &["[data-done-at]", "[data-comment]"]).await;
    assert!(
        stray.is_empty(),
        "Words on the page came from elsewhere: {stray:?}."
    );
}
