//! The steps the application's features about tournaments share, in `support/tournaments.rs`: what
//! a tournament is afterwards.

use crate::accounts::Accounts;
use cucumber::then;

/// Checks what the tournament looked at is called.
///
/// # Panics
///
/// Where it is called something else; or where the scenario looks at no tournament, nothing keeps
/// tournaments, or nothing is kept of the tournament. Otherwise never in practice: only where
/// `Tournament::name` does, and it says why it does not.
#[then(expr = "the tournament is called {string}")]
async fn is_called(world: &mut Accounts, name: String) {
    assert_eq!(world.the_tournament().await.name().as_str(), name);
}

/// Checks when the tournament looked at starts.
///
/// # Panics
///
/// Where it starts at another moment; or where the scenario looks at no tournament, nothing keeps
/// tournaments, or nothing is kept of the tournament. Otherwise never in practice: only where
/// `Tournament::starts` does, and it says why it does not.
#[then(expr = "the tournament starts at {string}")]
async fn starts_at(world: &mut Accounts, moment: String) {
    assert_eq!(
        world.the_tournament().await.starts().to_iso_string(),
        moment
    );
}

/// Checks when the tournament looked at finishes.
///
/// # Panics
///
/// Where it finishes at another moment; or where the scenario looks at no tournament, nothing keeps
/// tournaments, or nothing is kept of the tournament. Otherwise never in practice: only where
/// `Tournament::finishes` does, and it says why it does not.
#[then(expr = "the tournament finishes at {string}")]
async fn finishes_at(world: &mut Accounts, moment: String) {
    assert_eq!(
        world.the_tournament().await.finishes().to_iso_string(),
        moment
    );
}

/// Checks how the tournament looked at is played.
///
/// # Panics
///
/// Where it is played as something else; or where the scenario looks at no tournament, nothing
/// keeps tournaments, or nothing is kept of the tournament. Otherwise never in practice: only where
/// `Tournament::format` does, and it says why it does not.
#[then(expr = "the tournament is played as {string}")]
async fn played_as(world: &mut Accounts, format: String) {
    assert_eq!(world.the_tournament().await.format().name(), format);
}

/// Checks the tournament looked at draws level tests.
///
/// # Panics
///
/// Where it does not; or where the scenario looks at no tournament, nothing keeps tournaments, or
/// nothing is kept of the tournament. Otherwise never in practice: only where
/// `Tournament::level_tests_drawn` does, and it says why it does not.
#[then(expr = "the tournament draws level tests")]
async fn draws_level_tests(world: &mut Accounts) {
    assert!(world.the_tournament().await.level_tests_drawn());
}

/// Checks the country the tournament looked at is played in.
///
/// # Panics
///
/// Where it is played in another; or where the scenario looks at no tournament, nothing keeps
/// tournaments, or nothing is kept of the tournament. Otherwise never in practice: only where
/// `Tournament::country` does, and it says why it does not.
#[then(expr = "the tournament is played in the country {string}")]
async fn played_in_the_country(world: &mut Accounts, country: String) {
    assert_eq!(world.the_tournament().await.country().code(), country);
}

/// Checks the region the tournament looked at is played in.
///
/// # Panics
///
/// Where it is played in another, or in none; or where the scenario looks at no tournament, nothing
/// keeps tournaments, or nothing is kept of the tournament. Otherwise never in practice: only where
/// `Tournament::region` does, and it says why it does not.
#[then(expr = "the tournament is played in the region {string}")]
async fn played_in_the_region(world: &mut Accounts, region: String) {
    assert_eq!(
        world
            .the_tournament()
            .await
            .region()
            .map(|region| region.code().to_owned()),
        Some(region)
    );
}

/// Checks the subtitle of the tournament looked at.
///
/// # Panics
///
/// Where it has another, or none; or where the scenario looks at no tournament, nothing keeps
/// tournaments, or nothing is kept of the tournament. Otherwise never in practice: only where
/// `Tournament::subtitle` does, and it says why it does not.
#[then(expr = "the tournament's subtitle is {string}")]
async fn subtitle_is(world: &mut Accounts, subtitle: String) {
    assert_eq!(
        world
            .the_tournament()
            .await
            .subtitle()
            .map(|subtitle| subtitle.markdown().to_owned()),
        Some(subtitle)
    );
}

/// Checks the website the tournament looked at is on.
///
/// # Panics
///
/// Where it is on another; or where the scenario looks at no tournament, nothing keeps tournaments,
/// or nothing is kept of the tournament. Otherwise never in practice: only where
/// `Tournament::website` does, and it says why it does not.
#[then(expr = "the tournament is on the website {string}")]
async fn is_on_the_website(world: &mut Accounts, website: String) {
    assert_eq!(world.the_tournament().await.website().host(), website);
}

/// Checks the account registered at `address` manages the tournament looked at.
///
/// # Panics
///
/// Where it does not, or `address` is not an email address or no account was registered at it; or
/// where the scenario looks at no tournament, nothing keeps tournaments, or nothing is kept of the
/// tournament.
#[then(expr = "the account for {string} manages the tournament")]
async fn manages(world: &mut Accounts, address: String) {
    let account = world.account_id_for(&address);
    assert!(world.the_tournament().await.manages(&account));
}

/// Checks whether the tournament looked at is national, or international.
///
/// # Panics
///
/// Where it is not as the step says; or where the scenario looks at no tournament, nothing keeps
/// tournaments, or nothing is kept of the tournament. Otherwise never in practice: only where
/// `Tournament::international` or `Tournament::national` does, and each says why it does not.
#[then(regex = r"^the tournament is (not )?(national|international)$")]
async fn is_notable(world: &mut Accounts, not: String, level: String) {
    let tournament = world.the_tournament().await;
    let is = if level == "national" {
        tournament.national()
    } else {
        tournament.international()
    };
    assert_eq!(is, not.is_empty());
}

/// Checks the tournament looked at is archived.
///
/// # Panics
///
/// Where it is not; or where the scenario looks at no tournament, nothing keeps tournaments, or
/// nothing is kept of the tournament.
#[then(expr = "the tournament is archived")]
async fn is_archived(world: &mut Accounts) {
    assert!(world.the_tournament().await.archived());
}

/// Checks the tournament looked at is not archived.
///
/// # Panics
///
/// Where it is; or where the scenario looks at no tournament, nothing keeps tournaments, or nothing
/// is kept of the tournament.
#[then(expr = "the tournament is not archived")]
async fn is_not_archived(world: &mut Accounts) {
    assert!(!world.the_tournament().await.archived());
}

/// Checks where the tournament looked at is found.
///
/// # Panics
///
/// Where it is found at another address; or where the scenario looks at no tournament, nothing
/// keeps tournaments, or nothing is kept of the tournament. Otherwise never in practice: only where
/// `Tournament::address` does, and it says why it does not.
#[then(expr = "the tournament is found at {string}")]
async fn is_found_at(world: &mut Accounts, address: String) {
    assert_eq!(world.the_tournament().await.address().to_string(), address);
}

/// Checks nothing is kept of the tournament asked about.
///
/// # Panics
///
/// Where something is; or where the scenario looks at no tournament, nothing keeps tournaments, or
/// reading its events fails.
#[expect(
    clippy::assert_is_empty,
    reason = "assert_eq! would print another message when the step fails, which is behaviour"
)]
#[then(expr = "nothing is kept of the tournament asked about")]
async fn nothing_kept_of_asked_about(world: &mut Accounts) {
    let id = world.tournament_looked_at();
    assert!(
        world
            .tournaments_keeping()
            .tournament_events(&id)
            .await
            .is_empty()
    );
}

/// Checks the request recorded nothing of the tournament looked at.
///
/// # Panics
///
/// Where it recorded something; or where the scenario looks at no tournament, nothing keeps
/// tournaments, or reading its events fails.
#[then(expr = "nothing more is recorded of the tournament")]
async fn nothing_more_recorded(world: &mut Accounts) {
    let id = world.tournament_looked_at();
    let events = world.tournaments_keeping().tournament_events(&id).await;
    assert_eq!(events.len(), world.tournaments.events_before);
}

/// Checks the request recorded one thing of the tournament looked at.
///
/// # Panics
///
/// Where it recorded another number; or where the scenario looks at no tournament, nothing keeps
/// tournaments, or reading its events fails.
#[then(expr = "one thing more is recorded of the tournament")]
async fn one_more_recorded(world: &mut Accounts) {
    let id = world.tournament_looked_at();
    let events = world.tournaments_keeping().tournament_events(&id).await;
    assert_eq!(events.len(), world.tournaments.events_before + 1);
}

/// Checks the request recorded `count` things of the tournament looked at.
///
/// # Panics
///
/// Where it recorded another number; or where the scenario looks at no tournament, nothing keeps
/// tournaments, or reading its events fails.
#[then(expr = "{int} things more are recorded of the tournament")]
async fn more_recorded(world: &mut Accounts, count: usize) {
    let id = world.tournament_looked_at();
    let events = world.tournaments_keeping().tournament_events(&id).await;
    assert_eq!(events.len(), world.tournaments.events_before + count);
}

/// Checks who caused the last thing the tournament looked at recorded.
///
/// # Panics
///
/// Where another account caused it, or `address` is not an email address or no account was
/// registered at it; or where the request recorded nothing, as `the_last_recorded` says.
#[then(expr = "the last thing the tournament recorded was caused by the account for {string}")]
async fn last_caused_by(world: &mut Accounts, address: String) {
    let account = world.account_id_for(&address);
    assert_eq!(
        world.the_last_recorded().await["createdBy"].as_str(),
        Some(account.value())
    );
}

/// Checks the last thing the tournament looked at recorded was caused by no account, which is
/// said by leaving who caused it out.
///
/// # Panics
///
/// Where it says who caused it; or where the request recorded nothing, as `the_last_recorded`
/// says.
#[then(expr = "the last thing the tournament recorded was caused by no account")]
async fn last_caused_by_no_account(world: &mut Accounts) {
    let recorded = world.the_last_recorded().await;
    assert_eq!(recorded.get("createdBy"), None, "Recorded {recorded}.");
}

/// Checks when the last thing the tournament looked at recorded happened.
///
/// # Panics
///
/// Where it happened at another moment; or where the request recorded nothing, as
/// `the_last_recorded` says.
#[then(expr = "the last thing the tournament recorded happened at {string}")]
async fn last_happened_at(world: &mut Accounts, moment: String) {
    assert_eq!(
        world.the_last_recorded().await["occurredAt"].as_str(),
        Some(moment.as_str())
    );
}

/// Checks the account registered at `address` does not manage the tournament looked at.
///
/// # Panics
///
/// Where it does, or `address` is not an email address or no account was registered at it; or where
/// the scenario looks at no tournament, nothing keeps tournaments, or nothing is kept of the
/// tournament.
#[then(expr = "the account for {string} does not manage the tournament")]
async fn does_not_manage(world: &mut Accounts, address: String) {
    let account = world.account_id_for(&address);
    assert!(!world.the_tournament().await.manages(&account));
}

/// Checks the account registered at `address` scores the tournament looked at.
///
/// # Panics
///
/// Where it does not, or `address` is not an email address or no account was registered at it; or
/// where the scenario looks at no tournament, nothing keeps tournaments, or nothing is kept of the
/// tournament.
#[then(expr = "the account for {string} scores the tournament")]
async fn scores(world: &mut Accounts, address: String) {
    let account = world.account_id_for(&address);
    assert!(world.the_tournament().await.scores(&account));
}

/// Checks the account registered at `address` does not score the tournament looked at.
///
/// # Panics
///
/// Where it does, or `address` is not an email address or no account was registered at it; or where
/// the scenario looks at no tournament, nothing keeps tournaments, or nothing is kept of the
/// tournament.
#[then(expr = "the account for {string} does not score the tournament")]
async fn does_not_score(world: &mut Accounts, address: String) {
    let account = world.account_id_for(&address);
    assert!(!world.the_tournament().await.scores(&account));
}

/// Checks no tournament is kept.
///
/// # Panics
///
/// Where one is; or where nothing keeps tournaments, or the scenario's database cannot be counted.
#[then(expr = "no tournament is kept")]
async fn no_tournament_is_kept(world: &mut Accounts) {
    assert_eq!(world.tournaments_keeping().tournaments_kept().await, 0);
}
