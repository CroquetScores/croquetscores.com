//! The steps of `new.feature`, in `admin/tournaments/new/new.steps.rs`: what the reader does.

use crate::support::browsing::matching::exact_role;
use crate::support::browsing::page_reads::said;
use crate::support::world::WebWorld;
use cucumber::{given, then, when};
use playwright_rs::AriaRole;
use playwright_rs::protocol::SelectOption;

use super::form_asks::value_comes_to_be;
use super::{drawn, eventually, field, soon};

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
pub(super) async fn says(world: &mut WebWorld, label: String, words: String) {
    value_comes_to_be(world, &label, &words).await;
}
