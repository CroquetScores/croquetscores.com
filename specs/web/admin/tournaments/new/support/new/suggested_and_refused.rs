//! The steps of `new.feature`, in `admin/tournaments/new/new.steps.rs`: what the name suggests, and
//! what was refused.

use crate::support::browsing::ordinals::ordinal;
use crate::support::browsing::page_reads::said;
use crate::support::world::WebWorld;
use cucumber::{then, when};
use playwright_rs::Locator;

use super::{FORMS, eventually, field, settled_names, soon};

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
