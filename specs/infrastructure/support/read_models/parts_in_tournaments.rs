//! The steps of who has a part in each tournament, over the world of the tournaments the read
//! models hold, in `support/read_models/held_tournaments.rs`: accounts given a part and taken off
//! one, by events made as a tournament keeps them, projected into the read model beside the
//! tournaments read model it is asked with; the lists of an account's tournaments and their years,
//! and the part an account has in one tournament, as the read model answers them; and the rows it
//! keeps read back. Included by the steps of `read_models/tournaments_by_account.feature`.
use std::str::FromStr;
use std::sync::Arc;

use croquetscores_application::operations::tournaments::itself::tournaments_of_account::{
    PartInList, PartInTournamentOfAccount, TournamentOfAccount, TournamentsByAccount as _,
};
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::tournaments::tournament::TournamentId;
use croquetscores_domain::tournaments::value_objects::website::Website;
use cucumber::{given, then, when};
use serde_json::json;

use crate::held_tournaments::{HeldRow, HeldTournaments, Lookup};

/// Every change is made at the same moment, unless a scenario says when.
const AT: &str = "2026-09-26T10:00:00.000Z";

/// The codes of the two sports with world rankings, which a world ranking officer of association
/// and golf croquet looks after, as the officer holds them.
const RANKED: [&str; 2] = ["ac", "gc"];

impl HeldTournaments {
    /// An event of `name` about the account at `address`, made by whoever created `called`, at the
    /// moment the scenario said, where it said one.
    ///
    /// # Panics
    ///
    /// Where no tournament called `called` was created, `name` and what it says are not an event
    /// the site reads, or projecting it fails, as `HeldTournaments::creator_of` and
    /// `HeldTournaments::append_to` say.
    async fn about_an_account(&mut self, called: &str, name: &str, address: &str) {
        let at = self.now.clone().unwrap_or_else(|| AT.to_owned());
        self.about_an_account_at(called, name, address, &at).await;
    }

    /// The same, at `at`, where a scenario says when with the step itself.
    ///
    /// # Panics
    ///
    /// Where no tournament called `called` was created, `name` and what it says are not an event
    /// the site reads, or projecting it fails, as `HeldTournaments::creator_of` and
    /// `HeldTournaments::append_to` say.
    async fn about_an_account_at(&mut self, called: &str, name: &str, address: &str, at: &str) {
        let account = self.account_for(address);
        let data = json!({
            "createdBy": self.creator_of(called).value(),
            "occurredAt": at,
            "account": account.value(),
        });
        self.append_to(called, name, &data).await;
    }

    /// Looks for the part the account at `address` has in the tournament `tournament`.
    ///
    /// # Panics
    ///
    /// Where the scenario's database cannot be made or reached, as `ScenarioDatabase::create` says,
    /// or looking fails.
    async fn part_looked_for(&mut self, tournament: &str, address: &str) {
        let account = self.account_for(address);
        let standing = self.standing().await;
        let by_account = Arc::clone(&standing.by_account);
        let found = standing
            .unit_of_work
            .in_transaction(|| async { by_account.part_in(tournament, &account).await })
            .await
            .expect("looked for");
        self.of_accounts.part = found.into();
    }

    /// The part that was found.
    ///
    /// # Panics
    ///
    /// Where nothing has been looked for yet, or no part was found.
    fn the_part_found(&self) -> PartInTournamentOfAccount {
        *self
            .of_accounts
            .part
            .expect_found("Nothing has been looked for.", "No part was found.")
    }

    /// What a list answered, held as the tournaments' rows are so that the steps of what is held
    /// ask it: on the website it was asked of, and for the sport its address says.
    fn list_found(&mut self, website: Website, found: Vec<TournamentOfAccount>) {
        self.held = found
            .iter()
            .map(|each| HeldRow {
                name: each.name.clone(),
                website: website.host().to_owned(),
                starts: each.starts.clone(),
                finishes: each.finishes.clone(),
                address: each.address.clone(),
                country: each.country.clone(),
                region: each.region.clone(),
                sport: each
                    .address
                    .split('/')
                    .nth(1)
                    .unwrap_or_default()
                    .to_owned(),
                archived: each.archived,
                national: each.national,
                international: each.international,
                moments: None,
            })
            .collect();
        self.looked_for_a_list = false;
        self.of_accounts.found = found;
    }

    /// The tournament called `name` among those a list found.
    ///
    /// # Panics
    ///
    /// Where the list found no tournament called `name`.
    fn found(&self, name: &str) -> &TournamentOfAccount {
        self.of_accounts
            .found
            .iter()
            .find(|each| each.name == name)
            .unwrap_or_else(|| panic!("{name} is not found: {:?}", self.of_accounts.found))
    }

    /// When the read model last changed the part of the account at `address` in the tournament
    /// `called`.
    ///
    /// # Panics
    ///
    /// Where no tournament called `called` was created or it cannot be read, the scenario's
    /// database cannot be made or reached, as `ScenarioDatabase::create` says, or the read model
    /// holds no such part, or the moment it keeps is further from 1970 than a moment can be. Where
    /// `HeldTournaments::the_tournament` does, as it says.
    async fn changed_at(&mut self, address: &str, called: &str) -> ReadOnlyDate {
        let account = self.account_for(address);
        let tournament = self.the_tournament(called).id().value().to_owned();
        let standing = self.standing().await;
        let millis: i64 = sqlx::query_scalar(
            "select round(extract(epoch from changed_at) * 1000)::bigint
               from tournaments_by_account where tournament_id = $1 and account_id = $2",
        )
        .bind(tournament)
        .bind(account.value())
        .fetch_one(&mut standing.database.connect().await)
        .await
        .expect("its moment");
        ReadOnlyDate::from_millis(millis).expect("a moment")
    }
}

/// The website at `host`.
///
/// # Panics
///
/// Where `host` is not a website's.
fn website(host: &str) -> Website {
    Website::from_str(host).expect("a website")
}

/// The codes of the sports a world ranking officer looks after, as the read model is asked them.
fn ranked() -> Vec<String> {
    RANKED.iter().map(|code| (*code).to_owned()).collect()
}

// What was done -----------------------------------------------------------------------------------

/// Stands up the tournaments by account read model, kept beside the tournaments read model.
///
/// # Panics
///
/// Where the scenario's database cannot be made or reached, as `ScenarioDatabase::create` says.
#[given(expr = "the tournaments by account read model")]
async fn the_read_model(world: &mut HeldTournaments) {
    world.of_accounts.keeping = true;
    world.standing().await;
}

#[given(expr = "the moment {string}")]
fn the_moment(world: &mut HeldTournaments, moment: String) {
    world.now = Some(moment);
}

/// Makes the account at `address` a manager of `called`.
///
/// # Panics
///
/// Where no tournament called `called` was created, or the event cannot be appended or projected,
/// as `HeldTournaments::append_to` says.
#[given(expr = "the account for {string} is made a manager of {string}")]
#[when(expr = "the account for {string} is made a manager of {string}")]
async fn made_a_manager(world: &mut HeldTournaments, address: String, called: String) {
    world
        .about_an_account(&called, "tournament-manager-added", &address)
        .await;
}

/// Makes the account at `address` a manager of `called`, at `at`.
///
/// # Panics
///
/// Where no tournament called `called` was created, or the event cannot be appended or projected,
/// as `HeldTournaments::append_to` says.
#[given(expr = "the account for {string} is made a manager of {string} at {string}")]
#[when(expr = "the account for {string} is made a manager of {string} at {string}")]
async fn made_a_manager_at(
    world: &mut HeldTournaments,
    address: String,
    called: String,
    at: String,
) {
    world
        .about_an_account_at(&called, "tournament-manager-added", &address, &at)
        .await;
}

/// Makes the account at `address` a scorer of `called`.
///
/// # Panics
///
/// Where no tournament called `called` was created, or the event cannot be appended or projected,
/// as `HeldTournaments::append_to` says.
#[given(expr = "the account for {string} is made a scorer of {string}")]
#[when(expr = "the account for {string} is made a scorer of {string}")]
async fn made_a_scorer(world: &mut HeldTournaments, address: String, called: String) {
    world
        .about_an_account(&called, "tournament-scorer-added", &address)
        .await;
}

/// Takes the account at `address` off the managers of `called`.
///
/// # Panics
///
/// Where no tournament called `called` was created, or the event cannot be appended or projected,
/// as `HeldTournaments::append_to` says.
#[given(expr = "the account for {string} is taken off the managers of {string}")]
#[when(expr = "the account for {string} is taken off the managers of {string}")]
async fn taken_off_the_managers(world: &mut HeldTournaments, address: String, called: String) {
    world
        .about_an_account(&called, "tournament-manager-removed", &address)
        .await;
}

/// Takes the account at `address` off the scorers of `called`.
///
/// # Panics
///
/// Where no tournament called `called` was created, or the event cannot be appended or projected,
/// as `HeldTournaments::append_to` says.
#[given(expr = "the account for {string} is taken off the scorers of {string}")]
#[when(expr = "the account for {string} is taken off the scorers of {string}")]
async fn taken_off_the_scorers(world: &mut HeldTournaments, address: String, called: String) {
    world
        .about_an_account(&called, "tournament-scorer-removed", &address)
        .await;
}

// Written straight into the table, as nothing on the site writes it, for a row the events never
// said.
/// Holds the account at `address` as a manager of `called`, though no event said so.
///
/// # Panics
///
/// Where no tournament called `called` was created, or it cannot be read back; or where the
/// scenario's database cannot be made or reached, or it does not take the row. Where
/// `HeldTournaments::the_tournament` does, as it says.
#[given(expr = "the account for {string} is held as a manager of {string} though no event said so")]
async fn held_with_no_event(world: &mut HeldTournaments, address: String, called: String) {
    let account = world.account_for(&address);
    let tournament = world.the_tournament(&called).id().value().to_owned();
    let standing = world.standing().await;
    sqlx::query(
        "insert into tournaments_by_account (tournament_id, account_id, part, changed_at)
         values ($1, $2, 'manager', now())",
    )
    .bind(tournament)
    .bind(account.value())
    .execute(&mut standing.database.connect().await)
    .await
    .expect("held");
}

// Its competitions --------------------------------------------------------------------------------

/// Adds the block `block` to `called`, counting towards the world rankings.
///
/// # Panics
///
/// Where the scenario already has a competition called `block`, or no tournament called `called`
/// was created, or the event cannot be appended, as `HeldTournaments::block_added` says.
#[given(expr = "{string} has a block {string} that counts towards the world rankings")]
async fn has_a_block_that_counts(world: &mut HeldTournaments, called: String, block: String) {
    world.block_added(&called, &block, true).await;
}

/// Adds the block `block` to `called`, not counting towards the world rankings.
///
/// # Panics
///
/// Where the scenario already has a competition called `block`, or no tournament called `called`
/// was created, or the event cannot be appended, as `HeldTournaments::block_added` says.
#[given(expr = "{string} has a block {string} that does not count towards the world rankings")]
async fn has_a_block_that_does_not_count(
    world: &mut HeldTournaments,
    called: String,
    block: String,
) {
    world.block_added(&called, &block, false).await;
}

/// Changes the block `block` of `called` to count towards the world rankings.
///
/// # Panics
///
/// Where no block called `block` was added to `called`, or the update cannot be appended, as
/// `HeldTournaments::block_updated` says.
#[given(expr = "the block {string} of {string} is changed to count towards the world rankings")]
async fn block_changed_to_count(world: &mut HeldTournaments, block: String, called: String) {
    world
        .block_updated(&called, &block, |now| now["worldRankings"] = json!(true))
        .await;
}

/// Changes the block `block` of `called` not to count towards the world rankings.
///
/// # Panics
///
/// Where no block called `block` was added to `called`, or the update cannot be appended, as
/// `HeldTournaments::block_updated` says.
#[given(expr = "the block {string} of {string} is changed not to count towards the world rankings")]
async fn block_changed_not_to_count(world: &mut HeldTournaments, block: String, called: String) {
    world
        .block_updated(&called, &block, |now| now["worldRankings"] = json!(false))
        .await;
}

/// Archives the block `block` of `called`.
///
/// # Panics
///
/// Where no competition called `block` was added to `called`, or the event cannot be appended, as
/// `HeldTournaments::competition_archived` says.
#[given(expr = "the block {string} of {string} is archived")]
async fn block_archived(world: &mut HeldTournaments, block: String, called: String) {
    world.competition_archived(&called, &block, None).await;
}

/// Restores the block `block` of `called`.
///
/// # Panics
///
/// Where no competition called `block` was added to `called`, or the event cannot be appended, as
/// `HeldTournaments::competition_restored` says.
#[given(expr = "the block {string} of {string} is restored")]
async fn block_restored(world: &mut HeldTournaments, block: String, called: String) {
    world.competition_restored(&called, &block).await;
}

// Looking -----------------------------------------------------------------------------------------

/// Looks for the tournaments of the account at `address`, on the website at `host`, in `year`.
///
/// # Panics
///
/// Where the scenario's database cannot be made or reached, as `ScenarioDatabase::create` says,
/// looking fails, or `host` is not a website's.
async fn tournaments_looked_for(world: &mut HeldTournaments, address: &str, host: &str, year: i32) {
    let account = world.account_for(address);
    let standing = world.standing().await;
    let by_account = Arc::clone(&standing.by_account);
    let found = standing
        .unit_of_work
        .in_transaction(|| async {
            by_account
                .tournaments_of(&account, website(host), year)
                .await
        })
        .await
        .expect("looked for");
    world.list_found(website(host), found);
}

/// Looks for the tournaments of the account at `address` on croquetscores.com in `year`.
///
/// # Panics
///
/// Where the scenario's database cannot be made or reached, or looking fails, as
/// `tournaments_looked_for` says.
#[when(expr = "the tournaments of the account for {string} in {int} are looked for")]
async fn tournaments_of_looked_for(world: &mut HeldTournaments, address: String, year: i32) {
    tournaments_looked_for(world, &address, "croquetscores.com", year).await;
}

/// Looks for the tournaments of the account at `address` on the website at `host` in `year`.
///
/// # Panics
///
/// Where `host` is not a website's, or the scenario's database cannot be made or reached, or
/// looking fails, as `tournaments_looked_for` says.
#[when(expr = "the tournaments of the account for {string} on {string} in {int} are looked for")]
async fn tournaments_on_looked_for(
    world: &mut HeldTournaments,
    address: String,
    host: String,
    year: i32,
) {
    tournaments_looked_for(world, &address, &host, year).await;
}

/// Looks for the years of the account at `address`'s tournaments, on the website at `host`.
///
/// # Panics
///
/// Where the scenario's database cannot be made or reached, as `ScenarioDatabase::create` says,
/// looking fails, or `host` is not a website's.
async fn years_looked_for(world: &mut HeldTournaments, address: &str, host: &str) {
    let account = world.account_for(address);
    let standing = world.standing().await;
    let by_account = Arc::clone(&standing.by_account);
    let years = standing
        .unit_of_work
        .in_transaction(|| async { by_account.years_of(&account, website(host)).await })
        .await
        .expect("looked for");
    world.years = years;
}

/// Looks for the years of the account at `address`'s tournaments on croquetscores.com.
///
/// # Panics
///
/// Where the scenario's database cannot be made or reached, or looking fails, as `years_looked_for`
/// says.
#[when(expr = "the years of the account for {string} are looked for")]
async fn years_of_looked_for(world: &mut HeldTournaments, address: String) {
    years_looked_for(world, &address, "croquetscores.com").await;
}

/// Looks for the years of the account at `address`'s tournaments on the website at `host`.
///
/// # Panics
///
/// Where `host` is not a website's, or the scenario's database cannot be made or reached, or
/// looking fails, as `years_looked_for` says.
#[when(expr = "the years of the account for {string} on {string} are looked for")]
async fn years_on_looked_for(world: &mut HeldTournaments, address: String, host: String) {
    years_looked_for(world, &address, &host).await;
}

/// Every tournament, as an administrator's list asks for it.
///
/// # Panics
///
/// Where `host` is not a website's, or the scenario's database cannot be made or reached, or
/// looking fails.
#[when(expr = "every tournament on {string} in {int} is looked for")]
async fn every_tournament_looked_for(world: &mut HeldTournaments, host: String, year: i32) {
    let standing = world.standing().await;
    let by_account = Arc::clone(&standing.by_account);
    let found = standing
        .unit_of_work
        .in_transaction(|| async { by_account.every_tournament(website(&host), year).await })
        .await
        .expect("looked for");
    world.list_found(website(&host), found);
}

/// Looks for the years of every tournament on the website at `host`.
///
/// # Panics
///
/// Where `host` is not a website's, or the scenario's database cannot be made or reached, or
/// looking fails.
#[when(expr = "the years of every tournament on {string} are looked for")]
async fn every_year_looked_for(world: &mut HeldTournaments, host: String) {
    let standing = world.standing().await;
    let by_account = Arc::clone(&standing.by_account);
    let years = standing
        .unit_of_work
        .in_transaction(|| async { by_account.every_year(website(&host)).await })
        .await
        .expect("looked for");
    world.years = years;
}

/// Looks for the tournaments of the account at `address` as a world ranking officer of association
/// and golf croquet, on croquetscores.com in `year`.
///
/// # Panics
///
/// Where the scenario's database cannot be made or reached, or looking fails.
#[when(
    expr = "the tournaments of the account for {string} as a world ranking officer of association and golf croquet in {int} are looked for"
)]
async fn ranking_officer_looked_for(world: &mut HeldTournaments, address: String, year: i32) {
    let account = world.account_for(&address);
    let standing = world.standing().await;
    let by_account = Arc::clone(&standing.by_account);
    let found = standing
        .unit_of_work
        .in_transaction(|| async {
            by_account
                .tournaments_of_ranking_officer(
                    &account,
                    website("croquetscores.com"),
                    year,
                    &ranked(),
                )
                .await
        })
        .await
        .expect("looked for");
    world.list_found(website("croquetscores.com"), found);
}

/// Looks for the years of the account at `address`'s tournaments as a world ranking officer of
/// association and golf croquet, on croquetscores.com.
///
/// # Panics
///
/// Where the scenario's database cannot be made or reached, or looking fails.
#[when(
    expr = "the years of the account for {string} as a world ranking officer of association and golf croquet are looked for"
)]
async fn ranking_officer_years_looked_for(world: &mut HeldTournaments, address: String) {
    let account = world.account_for(&address);
    let standing = world.standing().await;
    let by_account = Arc::clone(&standing.by_account);
    let years = standing
        .unit_of_work
        .in_transaction(|| async {
            by_account
                .years_of_ranking_officer(&account, website("croquetscores.com"), &ranked())
                .await
        })
        .await
        .expect("looked for");
    world.years = years;
}

/// Looks for the part the account at `address` has in `called`.
///
/// # Panics
///
/// Where no tournament called `called` was created, or it cannot be read back; or where the
/// scenario's database cannot be made or reached, or looking fails. Where
/// `HeldTournaments::the_tournament` does, as it says.
#[when(expr = "the part of the account for {string} in {string} is looked for")]
async fn part_looked_for(world: &mut HeldTournaments, address: String, called: String) {
    let tournament = world.the_tournament(&called).id().value().to_owned();
    world.part_looked_for(&tournament, &address).await;
}

/// Looks for the part the account at `address` has in a tournament there is not.
///
/// # Panics
///
/// Where the scenario's database cannot be made or reached, or looking fails.
#[when(expr = "the part of the account for {string} in a tournament there is not is looked for")]
async fn part_looked_for_in_none(world: &mut HeldTournaments, address: String) {
    let tournament = TournamentId::mint().value().to_owned();
    world.part_looked_for(&tournament, &address).await;
}

/// Looks for the part the account at `address` has in the tournament written as `written`.
///
/// # Panics
///
/// Where the scenario's database cannot be made or reached, or looking fails.
#[when(
    expr = "the part of the account for {string} in the tournament written as {string} is looked for"
)]
async fn part_looked_for_in_written(world: &mut HeldTournaments, address: String, written: String) {
    world.part_looked_for(&written, &address).await;
}

// What was found ----------------------------------------------------------------------------------

/// Checks the list found `name`, as one the account manages.
///
/// # Panics
///
/// Where the list found no tournament called `name`, or found it as one with another part.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "{string} is held as one it manages")]
fn held_as_managed(world: &mut HeldTournaments, name: String) {
    assert_eq!(world.found(&name).part, PartInList::Manager);
}

/// Checks the list found `name`, as one the account scores.
///
/// # Panics
///
/// Where the list found no tournament called `name`, or found it as one with another part.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "{string} is held as one it scores")]
fn held_as_scored(world: &mut HeldTournaments, name: String) {
    assert_eq!(world.found(&name).part, PartInList::Scorer);
}

/// Checks the list found `name`, as one whose rankings the account looks after.
///
/// # Panics
///
/// Where the list found no tournament called `name`, or found it as one with another part.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "{string} is held as one whose rankings it looks after")]
fn held_as_ranked(world: &mut HeldTournaments, name: String) {
    assert_eq!(world.found(&name).part, PartInList::RankingOfficer);
}

/// Checks the list found `name`, archived.
///
/// # Panics
///
/// Where the list found no tournament called `name`, or found it not archived.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "{string} is held as archived")]
fn held_as_archived(world: &mut HeldTournaments, name: String) {
    assert!(world.found(&name).archived);
}

/// Checks the list found `name`, not archived.
///
/// # Panics
///
/// Where the list found no tournament called `name`, or found it archived.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "{string} is held as not archived")]
fn held_as_not_archived(world: &mut HeldTournaments, name: String) {
    assert!(!world.found(&name).archived);
}

/// Checks the list found `name`, counting towards the world rankings.
///
/// # Panics
///
/// Where the list found no tournament called `name`, or found it not counting.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "{string} is held as counting towards the world rankings")]
fn held_as_counting(world: &mut HeldTournaments, name: String) {
    assert!(world.found(&name).world_rankings);
}

/// Checks the list found `name`, not counting towards the world rankings.
///
/// # Panics
///
/// Where the list found no tournament called `name`, or found it counting.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "{string} is held as not counting towards the world rankings")]
fn held_as_not_counting(world: &mut HeldTournaments, name: String) {
    assert!(!world.found(&name).world_rankings);
}

/// Checks the part found is `part`.
///
/// # Panics
///
/// Where nothing has been looked for, or no part was found, or another part was.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the part found is {string}")]
fn the_part_found_is(world: &mut HeldTournaments, part: String) {
    assert_eq!(world.the_part_found().part.code(), part);
}

/// Checks the look found no part.
///
/// # Panics
///
/// Where nothing has been looked for, or a part was found.
#[then(expr = "no part is found")]
fn no_part_found(world: &mut HeldTournaments) {
    assert_eq!(world.of_accounts.part, Lookup::NothingFound);
}

/// Checks the tournament of the part found is archived.
///
/// # Panics
///
/// Where nothing has been looked for, or no part was found, or its tournament is not archived.
#[then(expr = "the tournament of the part found is archived")]
fn part_found_archived(world: &mut HeldTournaments) {
    assert!(world.the_part_found().archived);
}

/// Checks the tournament of the part found is not archived.
///
/// # Panics
///
/// Where nothing has been looked for, or no part was found, or its tournament is archived.
#[then(expr = "the tournament of the part found is not archived")]
fn part_found_not_archived(world: &mut HeldTournaments) {
    assert!(!world.the_part_found().archived);
}

// What it keeps -----------------------------------------------------------------------------------

/// Checks the read model last changed the part of the account at `address` in `called` at `moment`.
///
/// # Panics
///
/// Where no tournament called `called` was created, or it cannot be read back; where the scenario's
/// database cannot be made or reached; where the read model holds no such part; or where it last
/// changed at another moment, as `HeldTournaments::changed_at` says of all but the last.
#[then(expr = "the row of the account for {string} in {string} last changed at {string}")]
async fn last_changed_at(
    world: &mut HeldTournaments,
    address: String,
    called: String,
    moment: String,
) {
    assert_eq!(
        world.changed_at(&address, &called).await.to_iso_string(),
        moment
    );
}

/// Checks the read model last changed the part of the account at `address` in `called` no later
/// than the database's now.
///
/// # Panics
///
/// Where no tournament called `called` was created, or it cannot be read back; where the scenario's
/// database cannot be made or reached; where the read model holds no such part; or where it changed
/// later than now.
#[then(expr = "the row of the account for {string} in {string} last changed no later than now")]
async fn last_changed_no_later_than_now(
    world: &mut HeldTournaments,
    address: String,
    called: String,
) {
    let at = world.changed_at(&address, &called).await;
    let standing = world.standing().await;
    let now: i64 = sqlx::query_scalar("select round(extract(epoch from now()) * 1000)::bigint")
        .fetch_one(&mut standing.database.connect().await)
        .await
        .expect("now");
    assert!(at.to_millis() <= now, "{at:?}");
}

/// Checks how many accounts have a part in `called`.
///
/// # Panics
///
/// Where no tournament called `called` was created, or it cannot be read back; where the scenario's
/// database cannot be made or reached, or the read model cannot be read; or where some other number
/// than `count` have a part. Where `HeldTournaments::the_tournament` does, as it says.
#[then(expr = "{int} account(s) has/have a part in {string}")]
async fn accounts_with_a_part(world: &mut HeldTournaments, count: i64, called: String) {
    let tournament = world.the_tournament(&called).id().value().to_owned();
    let standing = world.standing().await;
    let held: i64 =
        sqlx::query_scalar("select count(*) from tournaments_by_account where tournament_id = $1")
            .bind(tournament)
            .fetch_one(&mut standing.database.connect().await)
            .await
            .expect("counted");
    assert_eq!(held, count);
}
