//! The new tournament page (`new.feature`), and the steps that read and fill in any of the admin's
//! forms, which the features of the other forms say in the same words.
//!
//! The admin draws the form itself, after asking the API what the website offers, so a step reads
//! it once it is drawn, and asks again for a while before taking what it reads as failing: a field
//! that appears when a country is chosen appears a moment after the choice.

// The parts, a module for each.
#[path = "support/new/form_asks.rs"]
mod form_asks;
#[path = "support/new/in_the_readers_language.rs"]
mod in_the_readers_language;
#[path = "support/new/kept_and_laid_out.rs"]
mod kept_and_laid_out;
#[path = "support/new/reader_does.rs"]
mod reader_does;
#[path = "support/new/suggested_and_refused.rs"]
mod suggested_and_refused;

use std::future::Future;

use cucumber::{given, when};
use playwright_rs::Locator;
use playwright_rs::protocol::{WaitForOptions, WaitForState};

use crate::support::browsing::page_reads::said;
use crate::support::on_pages::tournament_page::retried;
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

// What the reader does ---------------------------------------------------------------------------

// What the name suggests -------------------------------------------------------------------------

// What was refused -------------------------------------------------------------------------------

// What was kept ----------------------------------------------------------------------------------

// Where the fields are ---------------------------------------------------------------------------

// The form in the reader's language --------------------------------------------------------------
