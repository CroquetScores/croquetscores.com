//! A form's request id written over before it is sent, as anybody can write over anything in the
//! address a form is sent to. Here rather than beside one feature, because every page that makes
//! an id is held to what it does with one it did not make. The TypeScript harness's was
//! `specs/web/support/requestIds.ts`.
use base64::Engine as _;
use cucumber::given;
use regex::Regex;

use super::evaluate_with::evaluate_with;
use super::world::WebWorld;

const FORM: &str = r#"main form[action*="request="]"#;

// Random rather than one letter over and over, because Postgres compresses what it keeps, and a
// run of one letter would fit where an id of the same length that could not be compressed would
// not.
fn made_up(length: usize) -> String {
    let mut made = vec![0_u8; length];
    getrandom::fill(&mut made).expect("random bytes");
    let mut written = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(made);
    written.truncate(length);
    written
}

#[given(expr = "the form's request id is written over with one {int} characters long")]
async fn the_forms_request_id_is_written_over(world: &mut WebWorld, length: usize) {
    let form = world.page().locator(FORM);
    assert_eq!(
        form.count().await.expect("the forms counted"),
        1,
        "The page has no form, or more than one, that carries a request id."
    );
    // Written over in place, so that whatever else the address carries, a reader's link among
    // it, goes as it was drawn.
    let action = form
        .get_attribute("action")
        .await
        .expect("the form's address read")
        .unwrap_or_default();
    let written_over = Regex::new(r"([?&]request=)[^&]*")
        .expect("the pattern")
        .replace(&action, |found: &regex::Captures| {
            format!("{}{}", &found[1], made_up(length))
        })
        .into_owned();
    evaluate_with::<()>(
        world.page(),
        r#"(action) => {
          document
            .querySelector('main form[action*="request="]')
            .setAttribute("action", action);
        }"#,
        &written_over,
    )
    .await;
}
