//! The steps of `test_control.feature` that give the site tournaments, in
//! `support/test_control/tournaments.rs`: its managers and scorers.

use super::super::{
    MANAGER, MANAGERS, SCORERS, TestControlSite, answered_with, controlled, the_tournament,
};
use axum::http::StatusCode;
use cucumber::when;
use serde_json::json;

/// Has the control make `address` a manager of the tournament, and checks that it did.
///
/// # Panics
///
/// As `made_a` does: where no site was started, or the control's answer is not `200 OK`.
#[when(expr = "{string} is made a manager of the tournament through the control")]
async fn made_a_manager(world: &mut TestControlSite, address: String) {
    made_a(world, MANAGERS, &address).await;
}

/// Has the control make `address` a scorer of the tournament, and checks that it did.
///
/// # Panics
///
/// As `made_a` does: where no site was started, or the control's answer is not `200 OK`.
#[when(expr = "{string} is made a scorer of the tournament through the control")]
async fn made_a_scorer(world: &mut TestControlSite, address: String) {
    made_a(world, SCORERS, &address).await;
}

/// The account for `address` made one of those `path` makes, and held to have been made one.
///
/// # Panics
///
/// Where no site was started, or the control's answer is not `200 OK`.
async fn made_a(world: &mut TestControlSite, path: &str, address: &str) {
    let body = json!({
        "manager": MANAGER,
        "tournament": the_tournament(world),
        "emailAddress": address,
    });
    controlled(world, path, body).await;
    answered_with(world, StatusCode::OK);
}
