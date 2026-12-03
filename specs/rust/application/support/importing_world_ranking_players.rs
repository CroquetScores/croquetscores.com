// The steps of importing the players the world rankings know, over the world of the application's
// features about accounts and the rankings (support/world_rankings.rs): imports sent through the
// mediator the import is stood up in, as an administrator sends them from the page for it, and what
// the import reported, logged and emailed looked at. What the import reports is kept in the order it
// reports it. Included by the steps of the features about importing the players.
use std::sync::Arc;

use croquetscores_application::operations::world_rankings::import_world_ranking_players::ImportWorldRankingPlayers;
use croquetscores_application::operations::world_rankings::importing_world_ranking_players::{
    ImportReport, Report,
};
use cucumber::{given, then, when};

use crate::accounts::Accounts;
use crate::world_rankings::sport_called;

// The administrator every scenario's Background names, who imports where a scenario says only that
// the players have been imported.
const ADMINISTRATOR: &str = "admin@example.com";

// Where the site's own administrator is told, which the scenarios' Background says.
const SITE_ADMINISTRATOR: &str = "administrator@example.com";

impl Accounts {
    async fn import_as(&mut self, address: &str) {
        let reports = Arc::clone(&self.world_rankings.reports);
        reports.lock().expect("what was reported").clear();
        let report: Report =
            Arc::new(move |said| reports.lock().expect("what was reported").push(said));
        let command = ImportWorldRankingPlayers::new(
            self.the_account_at(address).await.id().value(),
            report,
            Some(self.moment()),
            "croquetscores.com",
        )
        .expect("an import");
        let outcome = self.mediator().send(command).await;
        self.answered_or_refused(outcome);
    }

    fn reported(&self) -> Vec<ImportReport> {
        self.world_rankings
            .reports
            .lock()
            .expect("what was reported")
            .clone()
    }

    async fn told_of(&self, about: &str) -> Vec<crate::accounts::SeenEmail> {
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

#[when(expr = "the reader signed in to the account for {string} imports the world ranking players")]
async fn imports(world: &mut Accounts, reader: String) {
    world.import_as(&reader).await;
}

#[given(expr = "the world ranking players have been imported")]
async fn have_been_imported(world: &mut Accounts) {
    world.import_as(ADMINISTRATOR).await;
    assert_eq!(world.failure, None, "The import was refused.");
}

#[then(expr = "the import is refused with {string}")]
fn the_import_is_refused_with(world: &mut Accounts, code: String) {
    assert_eq!(world.failure.as_deref(), Some(code.as_str()));
}

#[then(expr = "the import made no reports")]
fn the_import_made_no_reports(world: &mut Accounts) {
    assert_eq!(world.reported(), Vec::new());
}

// A report by its place, as a scenario names it.
const PLACES: [&str; 6] = ["first", "second", "third", "fourth", "fifth", "sixth"];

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

#[then(
    regex = r"^the import's (first|second|third|fourth|fifth|sixth|last) report is that it has finished$"
)]
fn report_is_finished(world: &mut Accounts, place: String) {
    assert_eq!(report_at(world, &place), ImportReport::Finished);
}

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

#[then(
    regex = r"^the administrator of the site was emailed (once|twice) about (duplicate names|a name taken)$"
)]
async fn the_administrator_was_emailed(world: &mut Accounts, times: String, about: String) {
    let told = world.told_of(&about).await;
    assert_eq!(told.len(), if times == "once" { 1 } else { 2 }, "{told:?}");
}

#[then(expr = "the administrator of the site was not emailed about duplicate names")]
async fn the_administrator_was_not_emailed(world: &mut Accounts) {
    assert_eq!(world.told_of("duplicate names").await.len(), 0);
}

// What the email says is what fills it, which is what the application decides, and not how it is
// written out, which is the site's email writer's.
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

#[then(expr = "the email to the administrator names {string}")]
async fn the_email_names(world: &mut Accounts, name: String) {
    let told = names_told(world).await;
    assert!(
        told.contains(&name),
        "The email does not name {name}: {told}"
    );
}

// Told as a number is written beside a name: in brackets and after a comma and a space.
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

// The queue refusing what the import gives it, as an administrator who cannot be reached is.
#[given(expr = "the administrator cannot be emailed")]
fn the_administrator_cannot_be_emailed(world: &mut Accounts) {
    world
        .world_rankings
        .queue_refusing
        .store(true, std::sync::atomic::Ordering::SeqCst);
}
