//! The steps of `test_control.feature`, in `test_control.steps.rs`: accounts,
//! managers, tournaments and commentaries made through the control.

use axum::body::Body;
use axum::http::{Method, Request, StatusCode};
use cucumber::{given, then, when};
use serde_json::{Value, json};

use super::{
    ACCOUNTS, Answer, COMMENTARIES, COMMENTS, COMMENTS_DELETED, COMMENTS_EDITED, THE_BUILD,
    TOURNAMENTS, TOURNAMENTS_ARCHIVED, TestControlSite,
};

/// Has the control make an account for `address`.
///
/// # Panics
///
/// As `made_through_the_control` does: where no site was started, the site was given no token, or
/// the control's answer is not `201 Created`.
#[given(expr = "an account for {string} made through the control")]
async fn an_account_made_through_the_control(world: &mut TestControlSite, address: String) {
    made_through_the_control(world, json!({ "emailAddress": address })).await;
}

/// Has the control make an account for `address` called `name`.
///
/// # Panics
///
/// As `made_through_the_control` does: where no site was started, the site was given no token, or
/// the control's answer is not `201 Created`.
#[given(expr = "an account for {string} called {string} made through the control")]
async fn an_account_called_made_through_the_control(
    world: &mut TestControlSite,
    address: String,
    name: String,
) {
    made_through_the_control(world, json!({ "emailAddress": address, "name": name })).await;
}

/// Has the control bring over an account for `address` as the import did, with the password
/// `password`.
///
/// # Panics
///
/// As `made_through_the_control` does: where no site was started, the site was given no token, or
/// the control's answer is not `201 Created`.
#[given(expr = "an account for {string} brought over by the import with the password {string}")]
async fn an_account_brought_over(world: &mut TestControlSite, address: String, password: String) {
    let body = json!({ "emailAddress": address, "password": password, "imported": true });
    made_through_the_control(world, body).await;
}

/// Has the control make an account for `address` with no password.
///
/// # Panics
///
/// As `made_through_the_control` does: where no site was started, the site was given no token, or
/// the control's answer is not `201 Created`.
#[given(expr = "an account for {string} with no password made through the control")]
async fn an_account_with_no_password(world: &mut TestControlSite, address: String) {
    let body = json!({ "emailAddress": address, "noPassword": true });
    made_through_the_control(world, body).await;
}

/// An account the control is asked to bring over, with nothing asserted of the answer, since the
/// scenario says what it is.
///
/// # Panics
///
/// Where no site was started, or the site was given no token.
#[when(expr = "an account for {string} is brought over by the import with the password {string}")]
async fn an_account_is_brought_over(
    world: &mut TestControlSite,
    address: String,
    password: String,
) {
    let token = world.token();
    let body = json!({ "emailAddress": address, "password": password, "imported": true });
    world.answer = Some(
        world
            .send(Method::POST, ACCOUNTS, Some(&token), Some(body))
            .await,
    );
    world.asked = Some(ACCOUNTS.to_owned());
}

/// Has the control make an account for `address` that is not confirmed.
///
/// # Panics
///
/// As `made_through_the_control` does: where no site was started, the site was given no token, or
/// the control's answer is not `201 Created`.
#[given(expr = "an unconfirmed account for {string} made through the control")]
async fn an_unconfirmed_account_made_through_the_control(
    world: &mut TestControlSite,
    address: String,
) {
    let body = json!({ "emailAddress": address, "confirmed": false });
    made_through_the_control(world, body).await;
}

/// An account the control is asked to make as `body` says. Asserted here, since what a scenario
/// says of the account is said of one that is there, and one the control refused to make would
/// leave it saying nothing.
///
/// # Panics
///
/// Where no site was started, the site was given no token, or the control's answer is not
/// `201 Created`.
async fn made_through_the_control(world: &mut TestControlSite, body: Value) {
    let token = world.token();
    let answer = world
        .send(Method::POST, ACCOUNTS, Some(&token), Some(body))
        .await;
    assert_eq!(answer.status, StatusCode::CREATED, "{answer:?}");
    world.answer = Some(answer);
    world.asked = Some(ACCOUNTS.to_owned());
}

/// The account that manages the tournament, and so starts its commentary and writes its comments.
pub(super) const MANAGER: &str = "manager@example.com";

/// What the tournament is said to be besides its name, in the form's own words.
fn a_tournament_called(name: &str) -> Value {
    a_tournament_of(name, "ac", "Standard")
}

/// A tournament called `name` of the sport `sport`, played in the format `format`, both by their
/// codes, as the form says them.
pub(super) fn a_tournament_of(name: &str, sport: &str, format: &str) -> Value {
    json!({
        "name": name,
        "starts": "2026-10-03T00:00:00Z",
        "finishes": "2026-10-05T00:00:00Z",
        "format": format,
        "sport": sport,
        "country": "au",
        "region": "vic",
    })
}

// Asserted where it is made, since a scenario that goes on to start a commentary would otherwise
// say nothing of the tournament it asks about.
/// Has the control make a tournament called `name` with `manager` its manager, and checks that it
/// was made.
///
/// # Panics
///
/// Where no site was started, or the control's answer is not `201 Created` telling the tournament's
/// id and address in JSON.
#[given(expr = "{string} is made the manager of a tournament called {string} through the control")]
async fn a_tournament_is_made_through_the_control(
    world: &mut TestControlSite,
    manager: String,
    name: String,
) {
    a_tournament_is_asked_for_through_the_control(world, manager, name).await;
    let answer = world.answer();
    assert_eq!(answer.status, StatusCode::CREATED, "{answer:?}");
}

// Not asserted here, since whether it was made is the scenario's own Then. Asked with the token of
// a site given one, and with none where the site was given none, as any reader would ask it.
/// Asks the control to make a tournament called `name` with `manager` its manager, and keeps its id
/// and address where it was made.
///
/// # Panics
///
/// Where no site was started, or the control answers that the tournament was made without telling
/// its id and address in JSON.
#[when(expr = "{string} is made the manager of a tournament called {string} through the control")]
async fn a_tournament_is_asked_for_through_the_control(
    world: &mut TestControlSite,
    manager: String,
    name: String,
) {
    let body = json!({ "manager": manager, "tournament": a_tournament_called(&name) });
    let token = world.token.clone();
    let answer = world
        .send(Method::POST, TOURNAMENTS, token.as_deref(), Some(body))
        .await;
    if answer.status == StatusCode::CREATED {
        let told: Value = serde_json::from_slice(&answer.body).expect("the answer as JSON");
        world.tournament = Some(told["id"].as_str().expect("an id told").to_owned());
        world.address = Some(
            told["address"]
                .as_str()
                .expect("an address told")
                .to_owned(),
        );
    }
    world.answer = Some(answer);
    world.asked = Some(TOURNAMENTS.to_owned());
}

// Not asserted here, since what the site answers is for the scenario's own Then.
/// Asks the control to archive the tournament it made.
///
/// # Panics
///
/// Where no tournament was made, no site was started, or the site was given no token.
#[when("the tournament is archived through the control")]
async fn the_tournament_is_archived_through_the_control(world: &mut TestControlSite) {
    let body = json!({
        "manager": MANAGER,
        "id": world.tournament.clone().expect("No tournament was made."),
    });
    let token = world.token();
    world.answer = Some(
        world
            .send(Method::POST, TOURNAMENTS_ARCHIVED, Some(&token), Some(body))
            .await,
    );
    world.asked = Some(TOURNAMENTS_ARCHIVED.to_owned());
}

/// Checks that the tournament's own page is found at the address the control told.
///
/// # Panics
///
/// As `the_tournaments_page` does: where no tournament was made or no site was started; or where
/// the page's answer is not `200 OK`.
#[then("the tournament is found at the address it gave")]
async fn the_tournament_is_found_at_the_address_it_gave(world: &mut TestControlSite) {
    let answer = the_tournaments_page(world).await;
    assert_eq!(answer.status, StatusCode::OK, "{answer:?}");
}

/// The tournament's own page, at the address the control told, asked for as a reader asks for it,
/// among the public pages the site serves.
///
/// # Panics
///
/// Where no tournament was made, the address it was told to be found at cannot be asked for, or no
/// site was started.
pub(super) async fn the_tournaments_page(world: &mut TestControlSite) -> Answer {
    let address = world.address.clone().expect("No tournament was made.");
    world.built().serve_the_public_pages();
    let request = Request::builder()
        .method(Method::GET)
        .uri(format!("/{address}"))
        .body(Body::empty())
        .expect("a request");
    world.asked_as_a_reader(request).await
}

/// Has the control start a commentary called `title` on the tournament it made, and keeps it.
///
/// # Panics
///
/// Where no tournament was made, or, as `made_by_the_control` does, where no site was started, the
/// site was given no token, or the control's answer is not `201 Created` telling an id.
#[given(expr = "a commentary called {string} is started through the control")]
async fn a_commentary_is_started_through_the_control(world: &mut TestControlSite, title: String) {
    let body = json!({
        "manager": MANAGER,
        "tournament": world.tournament.clone().expect("No tournament was made."),
        "title": title,
    });
    world.commentary = Some(made_by_the_control(world, COMMENTARIES, body).await);
}

/// Has the control add the comment `text` to the commentary it started, and keeps it.
///
/// # Panics
///
/// Where no commentary was started or no tournament was made, or, as `made_by_the_control` does,
/// where no site was started, the site was given no token, or the control's answer is not
/// `201 Created` telling an id.
#[given(expr = "the comment {string} is added to it through the control")]
async fn a_comment_is_added_through_the_control(world: &mut TestControlSite, text: String) {
    let commentary = world
        .commentary
        .clone()
        .expect("No commentary was started.");
    let body = json!({
        "manager": MANAGER,
        "tournament": world.tournament.clone().expect("No tournament was made."),
        "commentary": commentary,
        "text": text,
    });
    world.comment = Some(made_by_the_control(world, COMMENTS, body).await);
}

// Asserted here, since the comment the scenario goes on to delete is the one
// edited, and a refused edit would leave it saying nothing of that.
/// Has the control edit the comment it added to say `text`, and checks that it did.
///
/// # Panics
///
/// As `the_comment` does: where the control made no tournament, started no commentary or added no
/// comment; or where no site was started, the site was given no token, or the control's answer is
/// not `200 OK`.
#[when(expr = "the comment is edited to say {string} through the control")]
async fn the_comment_is_edited_through_the_control(world: &mut TestControlSite, text: String) {
    let mut body = the_comment(world);
    body["text"] = Value::from(text);
    let token = world.token();
    let answer = world
        .send(Method::POST, COMMENTS_EDITED, Some(&token), Some(body))
        .await;
    assert_eq!(answer.status, StatusCode::OK, "{answer:?}");
    world.answer = Some(answer);
    world.asked = Some(COMMENTS_EDITED.to_owned());
}

// Not asserted here, since what the site answers is for the scenario's own Then.
/// Asks the control to delete the comment it added.
///
/// # Panics
///
/// As `the_comment` does: where the control made no tournament, started no commentary or added no
/// comment; or where no site was started or the site was given no token.
#[when("the comment is deleted through the control")]
async fn the_comment_is_deleted_through_the_control(world: &mut TestControlSite) {
    let body = the_comment(world);
    let token = world.token();
    world.answer = Some(
        world
            .send(Method::POST, COMMENTS_DELETED, Some(&token), Some(body))
            .await,
    );
    world.asked = Some(COMMENTS_DELETED.to_owned());
}

/// The comment the control added, named as editing or deleting it names it, by the manager.
///
/// # Panics
///
/// Where the control made no tournament, started no commentary or added no comment.
fn the_comment(world: &TestControlSite) -> Value {
    json!({
        "manager": MANAGER,
        "tournament": world.tournament.clone().expect("No tournament was made."),
        "commentary": world.commentary.clone().expect("No commentary was started."),
        "comment": world.comment.clone().expect("No comment was added."),
    })
}

/// Something the control is asked to make at `path` as `body` says, and the id it told of it.
/// Asserted here, since what a scenario goes on to do is done to what was made.
///
/// # Panics
///
/// Where no site was started, the site was given no token, or the control's answer is not
/// `201 Created` telling an id in JSON.
async fn made_by_the_control(world: &mut TestControlSite, path: &str, body: Value) -> String {
    let token = world.token();
    let answer = world
        .send(Method::POST, path, Some(&token), Some(body))
        .await;
    assert_eq!(answer.status, StatusCode::CREATED, "{answer:?}");
    let told: Value = serde_json::from_slice(&answer.body).expect("the answer as JSON");
    let id = told["id"].as_str().expect("an id told").to_owned();
    world.answer = Some(answer);
    world.asked = Some(path.to_owned());
    id
}

/// The build the site names, as the control says it, kept with those asked before it.
///
/// # Panics
///
/// Where no site was started, the site was given no token, or the control's answer is not `200 OK`
/// naming the build in JSON.
pub(super) async fn asked_for_the_build(world: &mut TestControlSite) {
    let token = world.token();
    let answer = world.ask(Method::GET, THE_BUILD, Some(&token)).await;
    assert_eq!(answer.status, StatusCode::OK, "{answer:?}");
    let said: Value = serde_json::from_slice(&answer.body).expect("The control answers in JSON.");
    let named = said["build"]
        .as_str()
        .expect("The control names the build.")
        .to_owned();
    world.builds.push(named);
}
