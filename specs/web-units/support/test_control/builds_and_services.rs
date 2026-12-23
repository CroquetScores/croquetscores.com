//! The steps of `test_control.feature`, in `test_control.steps.rs`: the build
//! the site names, what the API may read, database access, the services taken down and brought
//! back, and reCAPTCHA.

use axum::http::{Method, StatusCode};
use cucumber::{given, then, when};
use serde_json::{Value, json};

use super::control_of_made::asked_for_the_build;
use super::control_of_starting::kept_in;
use super::{
    API_READS, DATABASE_ACCESS, RECAPTCHA, RECAPTCHA_TOKENS, SERVICES, THE_BUILD, TestControlSite,
};

/// Asks the control which build the site is, and keeps the build it names.
///
/// # Panics
///
/// As `asked_for_the_build` does: where no site was started, the site was given no token, or the
/// control's answer is not `200 OK` naming the build.
#[when("the build the site names is asked for")]
async fn the_build_is_asked_for(world: &mut TestControlSite) {
    asked_for_the_build(world).await;
}

/// Asks the control again which build the site is, and keeps the build it names beside the first.
///
/// # Panics
///
/// As `asked_for_the_build` does: where no site was started, the site was given no token, or the
/// control's answer is not `200 OK` naming the build.
#[when("the build the site names is asked for again")]
async fn the_build_is_asked_for_again(world: &mut TestControlSite) {
    asked_for_the_build(world).await;
}

/// Tells the site through the control that it was deployed again, and checks that it was told.
///
/// # Panics
///
/// Where no site was started, the site was given no token, or the control's answer is not `200 OK`.
#[when("the site is told it was deployed again through the control")]
async fn the_site_is_told_it_was_deployed_again(world: &mut TestControlSite) {
    let token = world.token();
    let answer = world.ask(Method::POST, THE_BUILD, Some(&token)).await;
    assert_eq!(answer.status, StatusCode::OK, "{answer:?}");
}

/// Checks that the second build the site named is not the first.
///
/// # Panics
///
/// Where the build was not asked for twice, or the two builds named are the same.
#[then("the build named is not the one named before")]
fn the_build_named_is_not_the_one_before(world: &mut TestControlSite) {
    let [before, now] = world.builds.as_slice() else {
        panic!("The build was not asked for twice: {:?}", world.builds);
    };
    assert_ne!(now, before);
}

/// Checks that the second build the site named is the first.
///
/// # Panics
///
/// Where the build was not asked for twice, or the two builds named are not the same.
#[then("the build named is the one named before")]
fn the_build_named_is_the_one_before(world: &mut TestControlSite) {
    let [before, now] = world.builds.as_slice() else {
        panic!("The build was not asked for twice: {:?}", world.builds);
    };
    assert_eq!(now, before);
}

/// Checks that the site answered that what it was asked to make was made.
///
/// # Panics
///
/// Where nothing was asked of the site, or its answer is not `201 Created`.
#[then("the site answers that it was made")]
fn the_site_answers_that_it_was_made(world: &mut TestControlSite) {
    let answer = world.answer();
    assert_eq!(answer.status, StatusCode::CREATED, "{answer:?}");
}

// With the token of a site given one, and none for a site given none, as the clock is asked for,
// so that a site with no control is asked as any reader would ask it.
/// Asks the control to tell the API it may not read the events.
///
/// # Panics
///
/// Where no site was started.
#[when("the API is told it may not read the events")]
async fn the_api_is_told_it_may_not_read_the_events(world: &mut TestControlSite) {
    let token = world.token.clone();
    let body = json!({ "refused": true });
    world.asked = Some(API_READS.to_owned());
    world.answer = Some(
        world
            .send(Method::POST, API_READS, token.as_deref(), Some(body))
            .await,
    );
}

/// Nothing in the body, which names neither on nor a number of minutes off.
///
/// # Panics
///
/// As `switch_database_access` does: where no site was started, or the site was given no token.
#[when("database access is switched through the control saying nothing")]
async fn database_access_is_switched_saying_nothing(world: &mut TestControlSite) {
    switch_database_access(world, json!({})).await;
}

// Asserted here, where it is a Given, since a scenario that goes on from access that was never
// turned off would say nothing of turning it on.
/// Has the control turn database access off for `minutes` minutes, and checks that it did.
///
/// # Panics
///
/// Where no site was started, the site was given no token, or the control's answer is not `200 OK`.
#[given(expr = "database access is turned off for {int} minutes through the control")]
async fn database_access_has_been_turned_off(world: &mut TestControlSite, minutes: i64) {
    database_access_is_turned_off(world, minutes).await;
    let answer = world.answer();
    assert_eq!(answer.status, StatusCode::OK, "{answer:?}");
}

// Not asserted here, since what the site answers a switch it cannot make is for a scenario's own
// Then.
/// Asks the control to turn database access off for `minutes` minutes.
///
/// # Panics
///
/// As `switch_database_access` does: where no site was started, or the site was given no token.
#[when(expr = "database access is turned off for {int} minutes through the control")]
async fn database_access_is_turned_off(world: &mut TestControlSite, minutes: i64) {
    switch_database_access(world, json!({ "minutes": minutes })).await;
}

/// Asks the control to turn database access on.
///
/// # Panics
///
/// As `switch_database_access` does: where no site was started, or the site was given no token.
#[when("database access is turned on through the control")]
async fn database_access_is_turned_on(world: &mut TestControlSite) {
    switch_database_access(world, json!({ "off": false })).await;
}

/// Asks the control to switch database access as `body` says.
///
/// # Panics
///
/// Where no site was started, or the site was given no token.
async fn switch_database_access(world: &mut TestControlSite, body: Value) {
    let token = world.token();
    world.asked = Some(DATABASE_ACCESS.to_owned());
    world.answer = Some(
        world
            .send(Method::POST, DATABASE_ACCESS, Some(&token), Some(body))
            .await,
    );
}

/// A service taken down, or brought back, with the token as the API's reads are told.
///
/// # Panics
///
/// Where no site was started.
async fn take_down(world: &mut TestControlSite, service: &str, down: bool) {
    let token = world.token.clone();
    let body = json!({ "service": service, "down": down });
    world.asked = Some(SERVICES.to_owned());
    world.answer = Some(
        world
            .send(Method::POST, SERVICES, token.as_deref(), Some(body))
            .await,
    );
}

// Its status is asserted, so that a call the control did not answer fails as that and not as
// a body that says nothing of access.
/// Checks that the control says database access is `which`.
///
/// # Panics
///
/// Where no site was started, the site was given no token, or the control's answer is not `200 OK`
/// saying in JSON that access is `which`.
#[then(regex = r"^the control says database access is (on|off)$")]
async fn the_control_says_database_access_is(world: &mut TestControlSite, which: String) {
    let token = world.token();
    let answer = world.ask(Method::GET, DATABASE_ACCESS, Some(&token)).await;
    assert_eq!(answer.status, StatusCode::OK, "{answer:?}");
    let said: Value = serde_json::from_slice(&answer.body).expect("the answer tells of access");
    assert_eq!(said["off"].as_bool(), Some(which == "off"), "{said}");
}

/// Asks the control to take `service` down.
///
/// # Panics
///
/// As `take_down` does: where no site was started.
#[when(expr = "{string} is taken down")]
async fn is_taken_down(world: &mut TestControlSite, service: String) {
    take_down(world, &service, true).await;
}

/// Asks the control to bring `service` back.
///
/// # Panics
///
/// As `take_down` does: where no site was started.
#[when(expr = "{string} is brought back")]
async fn is_brought_back(world: &mut TestControlSite, service: String) {
    take_down(world, &service, false).await;
}

// With the token of a site given one, and none for a site given none, as the API's reads are told,
// so that a site with no control is asked as any reader would ask it.
/// Asks the control to have reCAPTCHA judge as `judgement` says.
///
/// # Panics
///
/// Where no site was started.
#[when(expr = "reCAPTCHA is told to judge {string}")]
async fn recaptcha_is_told_to_judge(world: &mut TestControlSite, judgement: String) {
    let token = world.token.clone();
    let body = json!({ "judgement": judgement });
    world.asked = Some(RECAPTCHA.to_owned());
    world.answer = Some(
        world
            .send(Method::POST, RECAPTCHA, token.as_deref(), Some(body))
            .await,
    );
}

/// Asks the control for the tokens reCAPTCHA was asked to judge.
///
/// # Panics
///
/// Where no site was started.
#[when("the tokens reCAPTCHA has judged are asked for")]
async fn the_tokens_recaptcha_has_judged_are_asked_for(world: &mut TestControlSite) {
    let token = world.token.clone();
    world.asked = Some(RECAPTCHA_TOKENS.to_owned());
    world.answer = Some(
        world
            .ask(Method::GET, RECAPTCHA_TOKENS, token.as_deref())
            .await,
    );
}

// Its status is asserted, as the emails told are, so that a call the control did not answer fails
// as that and not as a list missing.
/// Checks that the control told of no token reCAPTCHA was asked to judge.
///
/// # Panics
///
/// Where nothing was asked of the site, or its answer is not `200 OK` telling an empty list of
/// tokens in JSON.
#[then("no token is told")]
fn no_token_is_told(world: &mut TestControlSite) {
    let answer = world.answer();
    assert_eq!(answer.status, StatusCode::OK, "{answer:?}");
    let said: Value = serde_json::from_slice(&answer.body).expect("the answer tells of tokens");
    assert_eq!(said["tokens"], json!([]), "{said}");
}

/// Checks that the site's database keeps no failed sign in.
///
/// # Panics
///
/// As `kept_in` does: where no site was started; or where a failed sign in is kept.
#[then("the site has kept no failed sign in")]
async fn the_site_has_kept_no_failed_sign_in(world: &mut TestControlSite) {
    assert_eq!(kept_in(world, "failed_sign_ins").await, 0);
}

/// Checks that the help's search state still has its one row.
///
/// # Panics
///
/// As `kept_in` does: where no site was started; or where the help's search state does not have one
/// row.
#[then("the help is still searchable")]
async fn the_help_is_still_searchable(world: &mut TestControlSite) {
    assert_eq!(kept_in(world, "help_search_state").await, 1);
}
