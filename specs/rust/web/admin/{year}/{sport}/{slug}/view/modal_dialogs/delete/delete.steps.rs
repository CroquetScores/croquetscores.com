//! The dialog an administrator deletes a tournament from (`delete.feature`), in a real browser. What
//! was sent is read from the email queue as it was kept, so that it is what the site would send
//! and not what the page says it sent. The TypeScript is
//! `specs/web/admin/{year}/{sport}/{slug}/view/modal-dialogs/delete/delete.steps.ts`.
use cucumber::{given, then, when};
use playwright_rs::Locator;
use playwright_rs::WaitUntil;
use playwright_rs::protocol::FilterOptions;

use crate::support::control::all_emails;
use crate::support::kept::kept_of;
use crate::support::tournament_page::retried;
use crate::support::world::WebWorld;

fn dialog_of(world: &WebWorld) -> Locator {
    world.page().locator("dialog[open]")
}

fn message_of(world: &WebWorld) -> Locator {
    dialog_of(world).locator("#field-message")
}

// Given and When alike: the features say it both ways.
#[given(expr = "the message to the managers is changed to {string}")]
#[when(expr = "the message to the managers is changed to {string}")]
async fn the_message_to_the_managers_is_changed_to(world: &mut WebWorld, message: String) {
    message_of(world)
        .fill(&message, None)
        .await
        .unwrap_or_else(|failure| panic!("The message could not be changed: {failure}"));
}

#[then(expr = "the message to the managers says {string}")]
async fn the_message_to_the_managers_says(world: &mut WebWorld, said: String) {
    message_of(world)
        .wait_for(None)
        .await
        .unwrap_or_else(|failure| panic!("There is no message to the managers: {failure}"));
    let written = message_of(world)
        .input_value(None)
        .await
        .unwrap_or_else(|failure| panic!("The message could not be read: {failure}"));
    assert!(written.contains(&said), "The message says {written:?}.");
}

#[then(expr = "the message to the managers is refused with {string}")]
async fn the_message_to_the_managers_is_refused_with(world: &mut WebWorld, code: String) {
    let refusal = dialog_of(world).locator(".field-message");
    refusal
        .wait_for(None)
        .await
        .unwrap_or_else(|failure| panic!("Nothing is said of the message: {failure}"));
    let refused_with = refusal
        .get_attribute("data-refused")
        .await
        .unwrap_or_else(|failure| panic!("The refusal could not be read: {failure}"))
        .unwrap_or_default();
    assert!(
        refused_with.split(' ').any(|each| each == code),
        "The message is refused with {refused_with:?}."
    );
}

#[then("the page says its managers have been emailed")]
async fn the_page_says_its_managers_have_been_emailed(world: &mut WebWorld) {
    world
        .page()
        .locator("main [role=status]")
        .filter(FilterOptions::default().has_text("Its managers have been emailed."))
        .wait_for(None)
        .await
        .unwrap_or_else(|failure| {
            panic!("The page never said its managers were emailed: {failure}")
        });
}

/// An email queued for a manager: who to, and the message it carries.
#[derive(Debug)]
struct ToAManager {
    to: String,
    message: String,
}

// What was queued for the managers, which is all of what the scenario queues but for what the
// accounts it made were sent.
async fn queued_to_managers() -> Vec<ToAManager> {
    all_emails()
        .await
        .into_iter()
        .filter(|email| !email.given_up && email.kind == "Email.TournamentDeleted")
        .map(|email| ToAManager {
            message: email
                .fill
                .as_ref()
                .and_then(|fill| fill.get("message").cloned())
                .unwrap_or_default(),
            to: email.to,
        })
        .collect()
}

// Asked again for a while: the page has the answer from the API, and what the API queued is kept a
// moment before it is.
#[then(expr = "the email to the managers is queued for {string}")]
async fn the_email_to_the_managers_is_queued_for(_world: &mut WebWorld, address: String) {
    retried(|| async {
        let queued = queued_to_managers().await;
        let count = queued.iter().filter(|each| each.to == address).count();
        if count == 1 {
            Ok(())
        } else {
            Err(format!(
                "Nothing was queued for {address}, or more than once: {queued:?}"
            ))
        }
    })
    .await;
}

#[then(expr = "the email to the managers queued for {string} says {string}")]
async fn the_email_to_the_managers_queued_for_says(
    _world: &mut WebWorld,
    address: String,
    said: String,
) {
    retried(|| async {
        let queued = queued_to_managers().await;
        match queued.iter().find(|each| each.to == address) {
            None => Err(format!("Nothing was queued for {address}.")),
            Some(each) if each.message == said => Ok(()),
            Some(each) => Err(format!("The email says {:?}.", each.message)),
        }
    })
    .await;
}

#[then("no email is sent to the managers")]
async fn no_email_is_sent_to_the_managers(world: &mut WebWorld) {
    // After the dialog has had the time to have sent one, which it has once it has either closed
    // or said it was refused.
    world
        .page()
        .wait_for_load_state(Some(WaitUntil::NetworkIdle))
        .await
        .unwrap_or_else(|failure| panic!("The page never fell quiet: {failure}"));
    let queued = queued_to_managers().await;
    assert!(queued.is_empty(), "Emails were queued: {queued:?}");
}

#[then(regex = r#"^the tournament "(.*)" is (not )?kept archived$"#)]
async fn the_tournament_is_kept_archived(world: &mut WebWorld, name: String, not: String) {
    let world = &*world;
    let archived = not.is_empty();
    retried(|| async {
        let kept = kept_of(world, &name).await;
        if kept.archived == archived {
            Ok(())
        } else {
            Err(format!(
                "{name} is {}kept archived.",
                if kept.archived { "" } else { "not " }
            ))
        }
    })
    .await;
}
