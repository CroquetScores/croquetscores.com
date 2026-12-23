//! The steps of importing the players the world rankings know, over the world of the application's
//! features about accounts and the rankings (`support/world_rankings/world_rankings.rs`): imports
//! sent through the mediator the import is stood up in, as an administrator sends them from the
//! page for it, and what the import reported, logged and emailed looked at. What the import reports
//! is kept in the order it reports it. Included by the steps of the features about importing the
//! players.
use std::sync::Arc;

use croquetscores_application::operations::world_rankings::import_world_ranking_players::ImportWorldRankingPlayers;
use croquetscores_application::operations::world_rankings::importing_world_ranking_players::{
    ImportReport, Report,
};
use cucumber::{given, then, when};

use crate::accounts::{Accounts, SeenEmail};
use crate::world_rankings::sport_called;

/// The administrator every scenario's Background names, who imports where a scenario says only that
/// the players have been imported.
const ADMINISTRATOR: &str = "admin@example.com";

/// Where the site's own administrator is told, which the scenarios' Background says.
const SITE_ADMINISTRATOR: &str = "administrator@example.com";

impl Accounts {
    /// Sends an import as the account at `address`, keeping what it reports, and what it was
    /// answered with.
    ///
    /// # Panics
    ///
    /// Where there is no account at `address`, the lock on what was reported is poisoned, something
    /// having panicked while it held it, or the mediator panics, as `Mediator::send` says.
    async fn import_as(&mut self, address: &str) {
        let reports = Arc::clone(&self.world_rankings.reports);
        reports.lock().expect("what was reported").clear();
        let report: Report =
            Arc::new(move |said| reports.lock().expect("what was reported").push(said));
        let command = ImportWorldRankingPlayers::new(
            self.the_account_at(address).await.id().value(),
            report,
            self.moment(),
            "croquetscores.com",
        );
        // Counted where there is a tournament to count, so that what the import leaves recorded of
        // it, in following a rename, can be told from what was there before.
        if let (Some(keeping), Some(looked_at)) = (
            self.tournaments.keeping.as_ref(),
            self.tournaments.looking.as_ref(),
        ) {
            self.tournaments.events_before = keeping.0.tournament_events(looked_at).await.len();
        }
        let outcome = self.mediator().send(command).await;
        self.answered_or_refused(outcome);
    }

    /// What the last import reported, in the order it reported it.
    ///
    /// # Panics
    ///
    /// Where the lock on what was reported is poisoned, something having panicked while it held it.
    fn reported(&self) -> Vec<ImportReport> {
        self.world_rankings
            .reports
            .lock()
            .expect("what was reported")
            .clone()
    }

    /// The emails queued for the site's administrator telling of `about`.
    ///
    /// # Panics
    ///
    /// Where `about` is neither "duplicate names" nor "a name taken", or nothing keeps accounts.
    async fn told_of(&self, about: &str) -> Vec<SeenEmail> {
        let kind = match about {
            "duplicate names" => "Email.WorldRankingDuplicateNames",
            "a name taken" => "Email.WorldRankingNameTaken",
            other => panic!("Nothing is told about {other}."),
        };
        self.emails()
            .await
            .into_iter()
            .filter(|email| email.kind == kind && email.to.as_deref() == Some(SITE_ADMINISTRATOR))
            .collect()
    }
}

/// Imports the world ranking players, as the account at `reader`.
///
/// # Panics
///
/// Where there is no account at `reader`, the lock on what was reported is poisoned, something
/// having panicked while it held it, or the mediator panics on the import.
#[when(expr = "the reader signed in to the account for {string} imports the world ranking players")]
async fn imports(world: &mut Accounts, reader: String) {
    world.import_as(&reader).await;
}

/// Imports the world ranking players, as the administrator, and expects it done.
///
/// # Panics
///
/// Where the import was refused, there is no account at the administrator's address, the lock on
/// what was reported is poisoned, something having panicked while it held it, or the mediator
/// panics on the import.
#[given(expr = "the world ranking players have been imported")]
async fn have_been_imported(world: &mut Accounts) {
    world.import_as(ADMINISTRATOR).await;
    assert_eq!(world.failure, None, "The import was refused.");
}

/// Checks the last import was refused with `code`.
///
/// # Panics
///
/// Where it was refused with another code, or not refused.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the import is refused with {string}")]
fn the_import_is_refused_with(world: &mut Accounts, code: String) {
    assert_eq!(world.failure.as_deref(), Some(code.as_str()));
}

/// Checks the last import reported nothing.
///
/// # Panics
///
/// Where it reported something, or the lock on what was reported is poisoned, something having
/// panicked while it held it.
#[then(expr = "the import made no reports")]
fn the_import_made_no_reports(world: &mut Accounts) {
    assert_eq!(world.reported(), Vec::new());
}

/// A report by its place, as a scenario names it.
const PLACES: [&str; 6] = ["first", "second", "third", "fourth", "fifth", "sixth"];

/// The report at `place`, as a scenario names it, of those the last import made.
///
/// # Panics
///
/// Where there is no report at `place`, or the lock on what was reported is poisoned, something
/// having panicked while it held it.
fn report_at(world: &Accounts, place: &str) -> ImportReport {
    let reports = world.reported();
    let report = if place == "last" {
        reports.last()
    } else {
        PLACES
            .iter()
            .position(|named| *named == place)
            .and_then(|at| reports.get(at))
    };
    report
        .unwrap_or_else(|| panic!("There is no {place} report among {reports:?}."))
        .clone()
}

/// Checks the report at `place` is that the list of `sport` is being read.
///
/// # Panics
///
/// Where it is another report, there is no report at `place`, or the lock on what was reported is
/// poisoned, something having panicked while it held it.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(
    regex = r"^the import's (first|second|third|fourth|fifth|sixth|last) report is that the (association croquet|golf croquet) list is being read$"
)]
fn report_is_reading(world: &mut Accounts, place: String, sport: String) {
    assert_eq!(
        report_at(world, &place),
        ImportReport::Reading {
            sport: sport_called(&sport)
        }
    );
}

/// Checks the report at `place` is that so many players of `sport` were read, or kept.
///
/// # Panics
///
/// Where it is another report, there is no report at `place`, or the lock on what was reported is
/// poisoned, something having panicked while it held it.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(
    regex = r"^the import's (first|second|third|fourth|fifth|sixth|last) report is that (\d+) (association croquet|golf croquet) players? (?:was|were) (read|kept)$"
)]
fn report_is_read_or_kept(
    world: &mut Accounts,
    place: String,
    players: usize,
    sport: String,
    kind: String,
) {
    let sport = sport_called(&sport);
    let expected = if kind == "read" {
        ImportReport::Read { sport, players }
    } else {
        ImportReport::Kept { sport, players }
    };
    assert_eq!(report_at(world, &place), expected);
}

// The message is for a log, and its words are nobody's contract.
/// Checks the report at `place` is that the list of `sport` was refused with `code`.
///
/// # Panics
///
/// Where it is another report or another refusal, there is no report at `place`, or the lock on
/// what was reported is poisoned, something having panicked while it held it.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(
    regex = r#"^the import's (first|second|third|fourth|fifth|sixth|last) report is that the (association croquet|golf croquet) list was refused with "([^"]*)"$"#
)]
fn report_is_refused(world: &mut Accounts, place: String, sport: String, code: String) {
    match report_at(world, &place) {
        ImportReport::Refused {
            sport: said,
            code: refused,
            ..
        } => assert_eq!((said, refused), (sport_called(&sport), code.as_str())),
        other => panic!("Expected a refusal, and got {other:?}."),
    }
}

/// Checks the report at `place` is that the import has finished.
///
/// # Panics
///
/// Where it is another report, there is no report at `place`, or the lock on what was reported is
/// poisoned, something having panicked while it held it.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(
    regex = r"^the import's (first|second|third|fourth|fifth|sixth|last) report is that it has finished$"
)]
fn report_is_finished(world: &mut Accounts, place: String) {
    assert_eq!(report_at(world, &place), ImportReport::Finished);
}

/// Checks an error the import logged names `name`.
///
/// # Panics
///
/// Where none does, or the lock on what was logged is poisoned, something having panicked while it
/// held it.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "an error was logged naming {string}")]
fn an_error_was_logged_naming(world: &mut Accounts, name: String) {
    let logged = world
        .world_rankings
        .errors
        .lock()
        .expect("what was logged")
        .clone();
    assert!(
        logged.iter().any(|line| line.contains(&name)),
        "Logged {logged:?}."
    );
}

/// Checks how many emails telling of `about` are queued for the site's administrator.
///
/// # Panics
///
/// Where another number are, or nothing keeps accounts.
#[then(
    regex = r"^the administrator of the site was emailed (once|twice) about (duplicate names|a name taken)$"
)]
async fn the_administrator_was_emailed(world: &mut Accounts, times: String, about: String) {
    let told = world.told_of(&about).await;
    assert_eq!(told.len(), if times == "once" { 1 } else { 2 }, "{told:?}");
}

/// Checks no email telling of duplicate names is queued for the site's administrator.
///
/// # Panics
///
/// Where one is, or nothing keeps accounts.
#[then(expr = "the administrator of the site was not emailed about duplicate names")]
async fn the_administrator_was_not_emailed(world: &mut Accounts) {
    assert_eq!(world.told_of("duplicate names").await.len(), 0);
}

// What the email says is what fills it, which is what the application decides, and not how it is
// written out, which is the site's email writer's.
/// The names the emails queued for the site's administrator are filled with, one email to a line.
///
/// # Panics
///
/// Where nothing keeps accounts.
async fn names_told(world: &Accounts) -> String {
    world
        .emails()
        .await
        .into_iter()
        .filter(|email| email.to.as_deref() == Some(SITE_ADMINISTRATOR))
        .filter_map(|email| email.fill.get("names").cloned())
        .collect::<Vec<_>>()
        .join("\n")
}

/// Checks an email to the site's administrator names `name`.
///
/// # Panics
///
/// Where none does, or nothing keeps accounts.
#[then(expr = "the email to the administrator names {string}")]
async fn the_email_names(world: &mut Accounts, name: String) {
    let told = names_told(world).await;
    assert!(
        told.contains(&name),
        "The email does not name {name}: {told}"
    );
}

/// Told as a number is written beside a name: in brackets and after a comma and a space.
///
/// # Panics
///
/// Where no email to the site's administrator names `number` so, or nothing keeps accounts.
#[then(expr = "the email to the administrator names the world ranking number {int}")]
async fn the_email_names_the_number(world: &mut Accounts, number: i32) {
    let told = names_told(world).await;
    let written = number.to_string();
    let named = told.match_indices(&written).any(|(at, _)| {
        let before = told[..at].chars().next_back();
        let after = told[at + written.len()..].chars().next();
        matches!(before, Some('(' | ',' | ' ')) && matches!(after, Some(',' | ')'))
    });
    assert!(named, "The email does not name {number}: {told}");
}

/// The queue refusing what the import gives it, as an administrator who cannot be reached is.
#[given(expr = "the administrator cannot be emailed")]
fn the_administrator_cannot_be_emailed(world: &mut Accounts) {
    world
        .world_rankings
        .queue_refusing
        .store(true, std::sync::atomic::Ordering::SeqCst);
}

/// Checks the tournament's player `name` is kept, in the read models of the tournaments' players,
/// with the id of the world ranking player called `ranked`, by which the rankings find their games.
///
/// # Panics
///
/// Where they are kept with another or none; or where the scenario looks at no tournament, nothing
/// is kept of it, or it has no player called `name`, or more than one.
#[then(expr = "the tournament's player {string} is known to the rankings as {string}")]
async fn the_tournaments_player_is_known_to_the_rankings_as(
    world: &mut Accounts,
    name: String,
    ranked: String,
) {
    let tournament = world.the_tournament().await;
    let called: Vec<_> = tournament
        .players()
        .into_iter()
        .filter(|player| player.name().as_str() == name)
        .collect();
    let [player] = called.as_slice() else {
        panic!("The tournament has {} players called {name}.", called.len());
    };
    let known = world
        .world_ranking_players_kept()
        .known_as(player.id().value())
        .await;
    assert_eq!(known, Some(ranked));
}
