//! The new tournament page (`new.feature`), and the steps that read and fill in any of the admin's
//! forms, which the features of the other forms say in the same words.
//!
//! The admin draws the form itself, after asking the API what the website offers, so a step reads
//! it once it is drawn, and asks again for a while before taking what it reads as failing: a field
//! that appears when a country is chosen appears a moment after the choice.
use std::future::Future;

use cucumber::{given, then, when};
use playwright_rs::protocol::{FilterOptions, SelectOption, WaitForOptions, WaitForState};
use playwright_rs::{AriaRole, BoundingBox, Locator};
use serde::Deserialize;

use crate::support::browsing::matching::exact_role;
use crate::support::browsing::ordinals::ordinal;
use crate::support::browsing::page_reads::said;
use crate::support::locales::marks::unmarked_within;
use crate::support::on_pages::modal_dialog::dialog_of;
use crate::support::on_pages::tournament_page::retried;
use crate::support::running::kept::kept_called;
use crate::support::world::WebWorld;

const NEW_TOURNAMENT: &str = "/admin/tournaments/new";

// The admin's forms: the one a page is for, a tab's own, and one in a modal dialog, which is the
// only one that can be used while it is open. The public lists' filter among them, which says what
// was chosen in the same words a dialog's form does.
const FORMS: &str = "dialog[open] form, body:not(:has(dialog[open])) :is(form.dialog-form, form.tab-form, form.tournament-filter)";

/// Waits for the form, or what the page says in its place where the reader cannot use it
/// (`edit.feature`), or a tournament's tab once it has what it lists, which is when its form is
/// drawn where it has one, and which may have no form of its own once its dialog is closed: any is
/// the page drawn.
///
/// # Panics
///
/// Where none of them is ever drawn.
async fn drawn(world: &WebWorld) {
    world
        .page()
        .locator(format!(
            r#"{FORMS}, main .page-refused, :is(#tab-panel, #page-list) section[aria-busy="false"]"#
        ))
        .first()
        .wait_for(None)
        .await
        .unwrap_or_else(|failure| panic!("The page never drew its form: {failure}"));
}

/// Waits for the page to be [`drawn`], then asks `check` again and again until it is satisfied
/// ([`retried`]), which leaves the step time to fail with what it found rather than with the
/// runner's word that it took too long.
///
/// # Panics
///
/// Where the page is never drawn, or `check` is never satisfied.
async fn eventually<F, Fut>(world: &WebWorld, check: F)
where
    F: FnMut() -> Fut,
    Fut: Future<Output = Result<(), String>>,
{
    drawn(world).await;
    retried(check).await;
}

/// Waits for `found` to be on the page for half a second at most, so that one not drawn yet is
/// asked about again rather than waited out.
async fn soon(found: &Locator) -> Result<(), String> {
    said(
        found
            .wait_for(
                WaitForOptions::builder()
                    .state(WaitForState::Attached)
                    .timeout(500.0)
                    .build(),
            )
            .await,
    )
}

/// Waits until the website's names have been asked for, which the form does when the reader first
/// types in the name and says when it has the answer, so that a step saying a name is not there is
/// not true only because it is early. Nothing is asked for until something is typed, so nothing is
/// waited for before.
///
/// # Panics
///
/// Where the names are never known.
async fn settled_names(world: &WebWorld) {
    drawn(world).await;
    let typed = field(world, "Name")
        .input_value(None)
        .await
        .unwrap_or_else(|failure| panic!("The name could not be read: {failure}"));
    if typed.is_empty() {
        return;
    }
    world
        .page()
        .locator(FORMS)
        .locator(r#"#field-name[data-names="known"]"#)
        .wait_for(None)
        .await
        .unwrap_or_else(|failure| panic!("The names were never known: {failure}"));
}

// A field by the words it is labelled with, which is how the reader and a screen reader find it.
fn field(world: &WebWorld, label: &str) -> Locator {
    world.page().locator(FORMS).get_by_label(label, true)
}

async fn open_new_tournament(world: &WebWorld) {
    world
        .page()
        .goto(&format!("{}{NEW_TOURNAMENT}", world.base_url), None)
        .await
        .unwrap_or_else(|failure| panic!("The new tournament page did not open: {failure}"));
}

// The reader's own clock, which is the browser's and not the server's: the two are set apart so
// that a scenario can say which one a page reads. Fixed rather than started running, so that what
// a scenario says is the date for as long as it takes. The moments the scenarios give are
// mid-month, so that the time zone of the machine running them cannot move one into another month.
#[given(expr = "the reader's clock reads {string}")]
async fn the_readers_clock_reads(world: &mut WebWorld, moment: String) {
    let at: jiff::Timestamp = moment
        .parse()
        .unwrap_or_else(|failure| panic!("{moment} is not a moment: {failure}"));
    let at = u64::try_from(at.as_millisecond())
        .unwrap_or_else(|_| panic!("{moment} is before the browser's clock begins."));
    world
        .context()
        .clock()
        .set_fixed_time(at)
        .await
        .unwrap_or_else(|failure| panic!("The browser's clock could not be set: {failure}"));
}

#[given("the new tournament page is open")]
async fn the_new_tournament_page_is_open(world: &mut WebWorld) {
    open_new_tournament(world).await;
}

#[when("the new tournament page is opened")]
async fn the_new_tournament_page_is_opened(world: &mut WebWorld) {
    open_new_tournament(world).await;
}

// What the form asks -----------------------------------------------------------------------------

#[then(expr = "the form asks for {string}")]
async fn the_form_asks_for(world: &mut WebWorld, label: String) {
    eventually(world, || async {
        let found = field(world, &label);
        if said(found.count().await)? != 1 {
            return Err(format!("Nothing asks for {label}."));
        }
        if said(found.is_visible().await)? {
            Ok(())
        } else {
            Err(format!("{label} is not shown."))
        }
    })
    .await;
}

#[then(expr = "the form does not ask for {string}")]
async fn the_form_does_not_ask_for(world: &mut WebWorld, label: String) {
    eventually(world, || async {
        if said(field(world, &label).count().await)? == 0 {
            Ok(())
        } else {
            Err(format!("The form asks for {label}."))
        }
    })
    .await;
}

#[then(expr = "the dialog is titled {string}")]
async fn the_dialog_is_titled(world: &mut WebWorld, title: String) {
    eventually(world, || async {
        let found = said(world.page().locator(".dialog-title").text_content().await)?;
        if found.as_deref() == Some(title.as_str()) {
            Ok(())
        } else {
            Err(format!("The dialog is titled {found:?}."))
        }
    })
    .await;
}

fn buttons(world: &WebWorld) -> Locator {
    world.page().locator("form.dialog-form button")
}

#[then(expr = "the form's button is {string}")]
async fn the_forms_button_is(world: &mut WebWorld, label: String) {
    eventually(world, || async {
        let found = said(buttons(world).first().text_content().await)?;
        if found.as_deref() == Some(label.as_str()) {
            Ok(())
        } else {
            Err(format!("The form's button is {found:?}."))
        }
    })
    .await;
}

#[then(regex = r"^the form has (\d+) buttons?$")]
async fn the_form_has_buttons(world: &mut WebWorld, count: usize) {
    eventually(world, || async {
        let found = said(buttons(world).count().await)?;
        if found == count {
            Ok(())
        } else {
            Err(format!("The form has {found} buttons."))
        }
    })
    .await;
}

/// What a list offers, in the order it offers it, less the choice of nothing a list with nothing
/// chosen begins with.
async fn offered_in(world: &WebWorld, label: &str) -> Result<Vec<String>, String> {
    Ok(said(
        field(world, label)
            .locator("option")
            .all_text_contents()
            .await,
    )?
    .into_iter()
    .filter(|words| !words.is_empty())
    .collect())
}

fn list_label(list: &str) -> &'static str {
    if list == "sport" { "Sport" } else { "Format" }
}

#[then(
    regex = r#"^the (first|second|third|fourth|fifth|sixth|seventh) (sport|format) offered is "([^"]*)"$"#
)]
async fn the_nth_offered_is(world: &mut WebWorld, which: String, list: String, words: String) {
    let label = list_label(&list);
    eventually(world, || async {
        let offered = offered_in(world, label).await?;
        if offered.get(ordinal(&which)) == Some(&words) {
            Ok(())
        } else {
            Err(format!("The {list}s offered are {offered:?}."))
        }
    })
    .await;
}

#[then(regex = r"^(\d+) (sport|format)s? (?:is|are) offered$")]
async fn are_offered(world: &mut WebWorld, count: usize, list: String) {
    let label = list_label(&list);
    eventually(world, || async {
        let offered = offered_in(world, label).await?;
        if offered.len() == count {
            Ok(())
        } else {
            Err(format!("The {list}s offered are {offered:?}."))
        }
    })
    .await;
}

#[then(
    regex = r#"^the (first|second|third|fourth|fifth|sixth|seventh) country in the form is "([^"]*)"$"#
)]
async fn the_nth_country_in_the_form_is(world: &mut WebWorld, which: String, country: String) {
    eventually(world, || async {
        let offered = offered_in(world, "Country").await?;
        if offered.get(ordinal(&which)) == Some(&country) {
            Ok(())
        } else {
            Err(format!("The countries offered are {offered:?}."))
        }
    })
    .await;
}

#[then(regex = r"^the form's country list has (\d+) lines? drawn in it$")]
async fn the_forms_country_list_has_lines_drawn_in_it(world: &mut WebWorld, count: usize) {
    eventually(world, || async {
        let found = said(field(world, "Country").locator("hr").count().await)?;
        if found == count {
            Ok(())
        } else {
            Err(format!("The country list has {found} lines drawn in it."))
        }
    })
    .await;
}

// Run in the page, where there is a document. The country list is the one that offers Australia. A
// function, since playwright-rs calls whatever it is given with the element.
const DRAWN_SCRIPT: &str = r#"() => {
  const select = [...document.querySelectorAll("select")].find((each) =>
    each.textContent.includes("Australia"),
  );
  const option = getComputedStyle(select.querySelector("option"));
  return { ink: option.color, ground: option.backgroundColor };
}"#;

/// The colours an option of the country list is drawn in.
#[derive(Deserialize)]
struct Drawn {
    ink: String,
    ground: String,
}

#[then(expr = "the options of the form's country list are {string} on {string}")]
async fn the_options_of_the_forms_country_list_are_on(
    world: &mut WebWorld,
    ink: String,
    ground: String,
) {
    eventually(world, || async {
        let drawn = said(
            field(world, "Country")
                .evaluate::<Drawn>(DRAWN_SCRIPT, ())
                .await,
        )?;
        if drawn.ink == ink && drawn.ground == ground {
            Ok(())
        } else {
            Err(format!(
                "The options are {} on {}.",
                drawn.ink, drawn.ground
            ))
        }
    })
    .await;
}

#[then(expr = "the region {string} is offered")]
async fn the_region_is_offered(world: &mut WebWorld, region: String) {
    eventually(world, || async {
        if offered_in(world, "Region").await?.contains(&region) {
            Ok(())
        } else {
            Err(format!("{region} is not offered."))
        }
    })
    .await;
}

#[then(expr = "the region {string} is not offered")]
async fn the_region_is_not_offered(world: &mut WebWorld, region: String) {
    // Asked once the list has regions in it, since a list not yet filled offers nothing and would
    // say so of any region.
    eventually(world, || async {
        let offered = offered_in(world, "Region").await?;
        if offered.is_empty() {
            Err("No region is offered yet.".to_owned())
        } else if offered.contains(&region) {
            Err(format!("{region} is offered."))
        } else {
            Ok(())
        }
    })
    .await;
}

async fn chosen_in(world: &WebWorld, label: &str) -> Result<String, String> {
    Ok(said(
        field(world, label)
            .locator("option:checked")
            .text_content()
            .await,
    )?
    .unwrap_or_default())
}

async fn chosen_comes_to_be(world: &WebWorld, label: &str, chosen: &str) {
    eventually(world, || async {
        let found = chosen_in(world, label).await?;
        if found == chosen {
            Ok(())
        } else {
            Err(format!("The {label} chosen is {found:?}."))
        }
    })
    .await;
}

// The same words say it of the lists' filter, which is a form of the same kind.
#[then(regex = r#"^the (sport|country|region) chosen is "([^"]*)"$"#)]
async fn the_chosen_is(world: &mut WebWorld, which: String, chosen: String) {
    let label = match which.as_str() {
        "sport" => "Sport",
        "country" => "Country",
        _ => "Region",
    };
    chosen_comes_to_be(world, label, &chosen).await;
}

/// Asks again and again until the field labelled `label` holds `expected`.
///
/// # Panics
///
/// Where it never does.
async fn value_comes_to_be(world: &WebWorld, label: &str, expected: &str) {
    eventually(world, || async {
        let value = said(field(world, label).input_value(None).await)?;
        if value == expected {
            Ok(())
        } else {
            Err(format!("{label} says {value:?}."))
        }
    })
    .await;
}

#[then("no region is chosen")]
async fn no_region_is_chosen(world: &mut WebWorld) {
    value_comes_to_be(world, "Region", "").await;
}

#[then(expr = "the format chosen is {string}")]
async fn the_format_chosen_is(world: &mut WebWorld, format: String) {
    chosen_comes_to_be(world, "Format", &format).await;
}

async fn ticked_comes_to_be(world: &WebWorld, label: &str, ticked: bool) {
    eventually(world, || async {
        let found = said(field(world, label).is_checked().await)?;
        if found == ticked {
            Ok(())
        } else if ticked {
            Err(format!("{label} is not ticked."))
        } else {
            Err(format!("{label} is ticked."))
        }
    })
    .await;
}

#[then(expr = "{string} is ticked")]
async fn is_ticked(world: &mut WebWorld, label: String) {
    ticked_comes_to_be(world, &label, true).await;
}

#[then(expr = "{string} is not ticked")]
async fn is_not_ticked(world: &mut WebWorld, label: String) {
    ticked_comes_to_be(world, &label, false).await;
}

// A group of fields by the words on its legend, which is how a screen reader names it.
fn group(world: &WebWorld, legend: &str) -> Locator {
    world
        .page()
        .locator(FORMS)
        .get_by_role(AriaRole::Group, Some(exact_role(legend)))
}

#[then(expr = "{string} is in the group {string}")]
async fn is_in_the_group(world: &mut WebWorld, label: String, legend: String) {
    eventually(world, || async {
        let found = said(
            group(world, &legend)
                .get_by_label(&label, true)
                .count()
                .await,
        )?;
        if found == 1 {
            Ok(())
        } else {
            Err(format!("{label} is not in the group {legend}."))
        }
    })
    .await;
}

#[then(expr = "{string} is not in the group {string}")]
async fn is_not_in_the_group(world: &mut WebWorld, label: String, legend: String) {
    eventually(world, || async {
        // The group is asserted first: with none there, nothing is in it, and the scenario would
        // pass for a reason other than the one it names.
        if said(group(world, &legend).count().await)? != 1 {
            return Err(format!("There is no group {legend}."));
        }
        let found = said(
            group(world, &legend)
                .get_by_label(&label, true)
                .count()
                .await,
        )?;
        if found == 0 {
            Ok(())
        } else {
            Err(format!("{label} is in the group {legend}."))
        }
    })
    .await;
}

#[then(expr = "{string} is empty")]
async fn is_empty(world: &mut WebWorld, label: String) {
    value_comes_to_be(world, &label, "").await;
}

#[then(expr = "{string} still says {string}")]
async fn still_says(world: &mut WebWorld, label: String, words: String) {
    value_comes_to_be(world, &label, &words).await;
}

// What the reader does ---------------------------------------------------------------------------

async fn choose(world: &WebWorld, label: &str, choice: SelectOption) {
    drawn(world).await;
    field(world, label)
        .select_option(choice, None)
        .await
        .unwrap_or_else(|failure| panic!("Nothing could be chosen for {label}: {failure}"));
}

#[given(expr = "the country {string} is chosen")]
#[when(expr = "the country {string} is chosen")]
async fn the_country_is_chosen(world: &mut WebWorld, country: String) {
    choose(world, "Country", SelectOption::Label(country)).await;
}

#[given(expr = "the region {string} is chosen")]
async fn the_region_is_chosen(world: &mut WebWorld, region: String) {
    choose(world, "Region", SelectOption::Label(region)).await;
}

#[given("none is chosen for the region")]
async fn none_is_chosen_for_the_region(world: &mut WebWorld) {
    choose(world, "Region", SelectOption::Value(String::new())).await;
}

#[given(expr = "the sport {string} is chosen")]
async fn the_sport_is_chosen(world: &mut WebWorld, sport: String) {
    choose(world, "Sport", SelectOption::Label(sport)).await;
}

#[given(expr = "the format {string} is chosen")]
#[when(expr = "the format {string} is chosen")]
async fn the_format_is_chosen(world: &mut WebWorld, format: String) {
    choose(world, "Format", SelectOption::Label(format)).await;
}

#[given(expr = "the reader ticks {string}")]
#[when(expr = "the reader ticks {string}")]
async fn the_reader_ticks(world: &mut WebWorld, label: String) {
    drawn(world).await;
    field(world, &label)
        .check(None)
        .await
        .unwrap_or_else(|failure| panic!("{label} could not be ticked: {failure}"));
}

#[given(expr = "the reader unticks {string}")]
#[when(expr = "the reader unticks {string}")]
async fn the_reader_unticks(world: &mut WebWorld, label: String) {
    drawn(world).await;
    field(world, &label)
        .uncheck(None)
        .await
        .unwrap_or_else(|failure| panic!("{label} could not be unticked: {failure}"));
}

async fn type_into(world: &WebWorld, label: &str, words: &str) {
    drawn(world).await;
    field(world, label)
        .fill(words, None)
        .await
        .unwrap_or_else(|failure| panic!("{label} could not be typed in: {failure}"));
}

#[given(expr = "{string} is typed as the {string}")]
#[when(expr = "{string} is typed as the {string}")]
async fn is_typed_as_the(world: &mut WebWorld, words: String, label: String) {
    type_into(world, &label, &words).await;
}

#[given(expr = "{int} characters are typed as the {string}")]
async fn characters_are_typed_as_the(world: &mut WebWorld, count: usize, label: String) {
    type_into(world, &label, &"a".repeat(count)).await;
}

#[then(expr = "the tab asks for {string}")]
async fn the_tab_asks_for(world: &mut WebWorld, label: String) {
    eventually(world, || async {
        let found = said(field(world, &label).count().await)?;
        if found == 1 {
            Ok(())
        } else {
            Err(format!("{found} fields ask for {label}."))
        }
    })
    .await;
}

#[then(expr = "{string} has the focus")]
async fn has_the_focus(world: &mut WebWorld, label: String) {
    eventually(world, || async {
        // A field by its label, and otherwise a button by its words, looked for again each time
        // this is retried, and asked with a short wait of its own, so that one not drawn yet is
        // retried rather than waited out.
        let found = if said(field(world, &label).count().await)? > 0 {
            field(world, &label)
        } else {
            world
                .page()
                .get_by_role(AriaRole::Button, Some(exact_role(&label)))
        };
        soon(&found).await?;
        let focused = said(
            found
                .evaluate::<bool>("(element) => element === document.activeElement", ())
                .await,
        )?;
        if focused {
            Ok(())
        } else {
            Err(format!("{label} does not have the focus."))
        }
    })
    .await;
}

#[then(expr = "{string} says {string}")]
#[when(expr = "{string} says {string}")]
async fn says(world: &mut WebWorld, label: String, words: String) {
    value_comes_to_be(world, &label, &words).await;
}

// What the name suggests -------------------------------------------------------------------------

// The suggestions of the name field alone: the list it is drawn with, which is not there while
// there is nothing to suggest. Asked again for a while, since the names are asked of the website
// once the form is drawn.
fn suggested(world: &WebWorld) -> Locator {
    world
        .page()
        .locator(FORMS)
        .locator(r#"[role="listbox"]:not([hidden]) [role="option"]"#)
}

async fn names_suggested(world: &WebWorld) -> Result<Vec<String>, String> {
    said(suggested(world).all_text_contents().await)
}

#[then(expr = "the name {string} is suggested")]
async fn the_name_is_suggested(world: &mut WebWorld, name: String) {
    eventually(world, || async {
        if names_suggested(world).await?.contains(&name) {
            Ok(())
        } else {
            Err(format!("{name} is not suggested."))
        }
    })
    .await;
}

#[then(expr = "the name {string} is not suggested")]
async fn the_name_is_not_suggested(world: &mut WebWorld, name: String) {
    // Waited for the form to be drawn, and the names to have been asked for: a list that has not
    // arrived yet would otherwise pass for one without it.
    settled_names(world).await;
    let names = names_suggested(world)
        .await
        .unwrap_or_else(|failure| panic!("The names suggested could not be read: {failure}"));
    assert!(!names.contains(&name), "{name} is suggested.");
}

#[then(regex = r#"^the (first|second|third|fourth|fifth|sixth) name suggested is "([^"]*)"$"#)]
async fn the_nth_name_suggested_is(world: &mut WebWorld, which: String, name: String) {
    eventually(world, || async {
        let names = names_suggested(world).await?;
        if names.get(ordinal(&which)) == Some(&name) {
            Ok(())
        } else {
            Err(format!("The names suggested are {names:?}."))
        }
    })
    .await;
}

#[then("no name is suggested")]
async fn no_name_is_suggested(world: &mut WebWorld) {
    settled_names(world).await;
    let names = names_suggested(world)
        .await
        .unwrap_or_else(|failure| panic!("The names suggested could not be read: {failure}"));
    assert!(names.is_empty(), "The names suggested are {names:?}.");
}

#[then(regex = r"^(\d+) names? (?:is|are) suggested$")]
async fn names_are_suggested(world: &mut WebWorld, count: usize) {
    eventually(world, || async {
        let found = said(suggested(world).count().await)?;
        if found == count {
            Ok(())
        } else {
            Err(format!("{found} names are suggested."))
        }
    })
    .await;
}

#[when(expr = "the name {string} is chosen")]
async fn the_name_is_chosen(world: &mut WebWorld, name: String) {
    suggested(world)
        .get_by_text(&name, true)
        .click(None)
        .await
        .unwrap_or_else(|failure| panic!("The name {name} could not be chosen: {failure}"));
}

// What was refused -------------------------------------------------------------------------------

#[then(expr = "nothing is said beneath {string}")]
async fn nothing_is_said_beneath(world: &mut WebWorld, label: String) {
    eventually(world, || async {
        let described = said(field(world, &label).get_attribute("aria-describedby").await)?;
        if described.is_none() {
            Ok(())
        } else {
            Err(format!("Something is said beneath {label}."))
        }
    })
    .await;
}

// Read from what the field is described by, which is what a screen reader reads out with it, so
// that a refusal said somewhere else on the page does not count as said beside the field.
#[then(expr = "{string} is refused with {string}")]
async fn is_refused_with(world: &mut WebWorld, label: String, code: String) {
    eventually(world, || async {
        let Some(described) = said(field(world, &label).get_attribute("aria-describedby").await)?
        else {
            return Err(format!("Nothing is said beside {label}."));
        };
        // A field may be described by what it is for as well as by what is wrong with it, and
        // only what is wrong says what was refused.
        let mut refused = Vec::new();
        for id in described.split(' ') {
            let describing = world.page().locator(format!("#{id}"));
            soon(&describing).await?;
            if let Some(codes) = said(describing.get_attribute("data-refused").await)? {
                refused.push(codes);
            }
        }
        let refused = refused.join(" ");
        if refused.split(' ').any(|each| each == code) {
            Ok(())
        } else {
            Err(format!("{label} is refused with {refused}."))
        }
    })
    .await;
}

// What was kept ----------------------------------------------------------------------------------

#[then(expr = "the tournament {string} is kept in the format {string}")]
async fn the_tournament_is_kept_in_the_format(world: &mut WebWorld, name: String, format: String) {
    retried(|| async {
        let kept = kept_called(world, &name).await.format;
        if kept == format {
            Ok(())
        } else {
            Err(format!("{name} is kept in the format {kept}."))
        }
    })
    .await;
}

#[then(expr = "the tournament {string} is kept in no region")]
async fn the_tournament_is_kept_in_no_region(world: &mut WebWorld, name: String) {
    retried(|| async {
        match kept_called(world, &name).await.region {
            None => Ok(()),
            Some(region) => Err(format!("{name} is kept in the region {region}.")),
        }
    })
    .await;
}

#[then(expr = "the tournament {string} is kept in the region {string}")]
async fn the_tournament_is_kept_in_the_region(world: &mut WebWorld, name: String, region: String) {
    retried(|| async {
        match kept_called(world, &name).await.region {
            Some(kept) if kept == region => Ok(()),
            Some(kept) => Err(format!("{name} is kept in the region {kept}.")),
            None => Err(format!("{name} is kept in no region.")),
        }
    })
    .await;
}

#[then(expr = "the tournament {string} is kept drawing a level test")]
async fn the_tournament_is_kept_drawing_a_level_test(world: &mut WebWorld, name: String) {
    retried(|| async {
        if kept_called(world, &name).await.level_tests_drawn {
            Ok(())
        } else {
            Err(format!("{name} is kept drawing no level test."))
        }
    })
    .await;
}

#[then(expr = "the tournament {string} is kept as not national")]
async fn the_tournament_is_kept_as_not_national(world: &mut WebWorld, name: String) {
    retried(|| async {
        if kept_called(world, &name).await.national {
            Err(format!("{name} is kept as national."))
        } else {
            Ok(())
        }
    })
    .await;
}

#[then(expr = "the tournament {string} is kept as not international")]
async fn the_tournament_is_kept_as_not_international(world: &mut WebWorld, name: String) {
    retried(|| async {
        if kept_called(world, &name).await.international {
            Err(format!("{name} is kept as international."))
        } else {
            Ok(())
        }
    })
    .await;
}

// Where the fields are ---------------------------------------------------------------------------

/// The box of the field labelled `label`, measured by the box the reader sees, which is the label
/// the field is drawn in, rather than the control inside it.
async fn box_of(world: &WebWorld, label: &str) -> Result<BoundingBox, String> {
    let page = world.page();
    said(
        page.locator("label.field-box")
            // Looked for inside the box, which is where a filter looks.
            .filter(FilterOptions::default().has(page.get_by_label(label, true)))
            .bounding_box()
            .await,
    )?
    .ok_or_else(|| format!("{label} is not on the page."))
}

#[then(expr = "{string} and {string} are on the same row")]
async fn are_on_the_same_row(world: &mut WebWorld, one: String, other: String) {
    eventually(world, || async {
        let first = box_of(world, &one).await?.y.round();
        let second = box_of(world, &other).await?.y.round();
        if (first - second).abs() < f64::EPSILON {
            Ok(())
        } else {
            Err(format!(
                "{one} is {first} pixels down and {other} {second}."
            ))
        }
    })
    .await;
}

#[then(expr = "{string} is to the left of {string}")]
async fn is_to_the_left_of(world: &mut WebWorld, one: String, other: String) {
    eventually(world, || async {
        let first = box_of(world, &one).await?.x;
        let second = box_of(world, &other).await?.x;
        if first < second {
            Ok(())
        } else {
            Err(format!(
                "{one} starts {} pixels across and {other} {}.",
                first.round(),
                second.round()
            ))
        }
    })
    .await;
}

// The form in the reader's language --------------------------------------------------------------

// What was typed is in the fields rather than among the form's words, and is not read for marks.
// Asked again for a while, as the rest of the form is, since the lists fill a moment after the
// form is drawn.
#[then("every word in the form is in the test locale")]
async fn every_word_in_the_form_is_in_the_test_locale(world: &mut WebWorld) {
    eventually(world, || async {
        let stray = unmarked_within(world, "section.dialog", &[]).await;
        if stray.is_empty() {
            Ok(())
        } else {
            Err(format!("Words in the form came from elsewhere: {stray:?}."))
        }
    })
    .await;
}

// Sent by its one button, found by what it is rather than by its words, which are in whatever
// language the page is in.
#[given("the form is sent as it is")]
#[when("the form is sent as it is")]
async fn the_form_is_sent_as_it_is(world: &mut WebWorld) {
    drawn(world).await;
    world
        .page()
        .locator(r#"form.dialog-form button[type="submit"]"#)
        .click(None)
        .await
        .unwrap_or_else(|failure| panic!("The form could not be sent: {failure}"));
}

// Something said beside a field, which is where the form says what it refused.
#[then("the form says what it refused")]
async fn the_form_says_what_it_refused(world: &mut WebWorld) {
    world
        .page()
        .locator("form.dialog-form .field-message")
        .first()
        .wait_for(None)
        .await
        .unwrap_or_else(|failure| panic!("The form says nothing it refused: {failure}"));
}

// By the list's own id rather than by its label, which is in the language the page is in, and a
// scenario about order may be read in any of them.
#[then(expr = "the country {string} is offered before the country {string}")]
async fn the_country_is_offered_before_the_country(
    world: &mut WebWorld,
    one: String,
    other: String,
) {
    eventually(world, || async {
        let countries = said(
            world
                .page()
                .locator("#field-country option")
                .all_text_contents()
                .await,
        )?;
        let Some(first) = countries.iter().position(|each| *each == one) else {
            return Err(format!("{one} is not offered."));
        };
        let Some(second) = countries.iter().position(|each| *each == other) else {
            return Err(format!("{other} is not offered."));
        };
        if first < second {
            Ok(())
        } else {
            Err(format!(
                "{one} is offered {}th and {other} {}th.",
                first + 1,
                second + 1
            ))
        }
    })
    .await;
}

// The name, found by its id and not its label, which is in whatever language the page is in.
#[given(expr = "{string} is typed as the name in the form")]
async fn is_typed_as_the_name_in_the_form(world: &mut WebWorld, words: String) {
    drawn(world).await;
    world
        .page()
        .locator(format!("{FORMS} #field-name"))
        .fill(&words, None)
        .await
        .unwrap_or_else(|failure| panic!("The name could not be typed in: {failure}"));
}

// The dialog that asks whether a tournament named like a test is to be saved here
// (`new.feature`).
#[then(expr = "the modal dialog links to {string}")]
async fn the_modal_dialog_links_to(world: &mut WebWorld, address: String) {
    let link = world.page().locator("dialog[open] a").first();
    link.wait_for(None)
        .await
        .unwrap_or_else(|failure| panic!("The modal dialog has no link: {failure}"));
    let leads_to = link
        .get_attribute("href")
        .await
        .unwrap_or_else(|failure| panic!("The link could not be read: {failure}"));
    assert_eq!(
        leads_to.as_deref(),
        Some(address.as_str()),
        "The modal dialog links to {leads_to:?}."
    );
}

// Not the shared step of the same kind, which waits for a tab to settle and this page has none.
#[then("every word in the question about a test is in the test locale")]
async fn every_word_in_the_question_about_a_test_is_in_the_test_locale(world: &mut WebWorld) {
    dialog_of(world)
        .wait_for(None)
        .await
        .unwrap_or_else(|failure| panic!("No dialog is open: {failure}"));
    // The try website's address is an address and nobody's language.
    let stray = unmarked_within(world, "dialog[open]", &["a"]).await;
    assert!(
        stray.is_empty(),
        "Words in the question came from elsewhere: {stray:?}."
    );
}

#[then("the modal dialog's link opens in another tab")]
async fn the_modal_dialogs_link_opens_in_another_tab(world: &mut WebWorld) {
    let link = world.page().locator("dialog[open] a").first();
    link.wait_for(None)
        .await
        .unwrap_or_else(|failure| panic!("The modal dialog has no link: {failure}"));
    let target = link
        .get_attribute("target")
        .await
        .unwrap_or_else(|failure| panic!("The link could not be read: {failure}"));
    assert_eq!(
        target.as_deref(),
        Some("_blank"),
        "The link opens in {target:?}."
    );
    let rel = link
        .get_attribute("rel")
        .await
        .unwrap_or_else(|failure| panic!("The link could not be read: {failure}"))
        .unwrap_or_default();
    assert!(
        rel.contains("noopener"),
        "The link is related as {rel:?}, without noopener."
    );
}
