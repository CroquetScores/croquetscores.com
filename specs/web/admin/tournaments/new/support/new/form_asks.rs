//! The steps of `new.feature`, in `admin/tournaments/new/new.steps.rs`: what the form asks.

use crate::support::browsing::matching::exact_role;
use crate::support::browsing::ordinals::ordinal;
use crate::support::browsing::page_reads::said;
use crate::support::world::WebWorld;
use cucumber::then;
use playwright_rs::{AriaRole, Locator};
use serde::Deserialize;

use super::{FORMS, eventually, field};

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
pub(super) struct Drawn {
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
pub(super) async fn value_comes_to_be(world: &WebWorld, label: &str, expected: &str) {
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
pub(super) async fn is_empty(world: &mut WebWorld, label: String) {
    value_comes_to_be(world, &label, "").await;
}

#[then(expr = "{string} still says {string}")]
async fn still_says(world: &mut WebWorld, label: String, words: String) {
    value_comes_to_be(world, &label, &words).await;
}
