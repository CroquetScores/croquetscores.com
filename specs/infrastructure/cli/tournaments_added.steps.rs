//! The steps of `cli/tournaments_added.feature`, carried out against the script's own function over
//! the tournaments read model on a database of the scenario's own, made from events as
//! `tournaments.feature` makes it (`support/read_models/held_tournaments.rs`), with a mail sender
//! the scenario can read and take down. What the email lists is read from the email itself, a line
//! to each tournament under the heading of its website's section. Not a harness of cargo's:
//! cucumber reads the feature and calls them, and there are no tests besides (AI.md section 1).
use crate::held_tournaments;

use std::str::FromStr;
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use croquetscores_application::mediator::failure::Failure;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::tournaments::value_objects::countries::Countries;
use croquetscores_domain::tournaments::value_objects::sport::Sport;
use croquetscores_infrastructure::cli::backup::EmailToSend;
use croquetscores_infrastructure::cli::tournaments_added::{
    TournamentsAddedWorld, run_tournaments_added,
};
use croquetscores_infrastructure::database::unit_of_work::UnitOfWork;
use croquetscores_infrastructure::maintenance::Exit;
use croquetscores_infrastructure::read_models::tournaments::{TournamentAdded, Tournaments};
use cucumber::{World, given, then, when};
use held_tournaments::HeldTournaments;

/// What the script did, kept while it runs.
#[derive(Debug, Default)]
struct Kept {
    emails: Vec<EmailToSend>,
    said: Vec<String>,
}

/// The world the script is handed: the scenario's read model, read in a transaction of its own as
/// the script's own program reads it, and a mail sender that keeps what it was given.
struct Handed {
    administrator: String,
    now: ReadOnlyDate,
    unreadable: bool,
    email_fails: bool,
    unit_of_work: Arc<UnitOfWork>,
    tournaments: Tournaments,
    kept: Mutex<Kept>,
}

impl Handed {
    /// What the script has done so far, held until the guard is dropped.
    ///
    /// # Panics
    ///
    /// Where a lock on what was kept has been poisoned by a panic while it was held.
    fn kept(&self) -> std::sync::MutexGuard<'_, Kept> {
        self.kept.lock().expect("what was kept")
    }
}

#[async_trait]
impl TournamentsAddedWorld for Handed {
    fn administrator(&self) -> String {
        self.administrator.clone()
    }

    fn now(&self) -> ReadOnlyDate {
        self.now
    }

    async fn read(
        &self,
        since: ReadOnlyDate,
        until: ReadOnlyDate,
    ) -> Result<Vec<TournamentAdded>, Failure> {
        if self.unreadable {
            return Err("The database is away.".into());
        }
        self.unit_of_work
            .in_read_only_transaction(|| {
                self.tournaments
                    .added_between(since.to_millis(), until.to_millis())
            })
            .await
    }

    /// Sends the email.
    ///
    /// # Panics
    ///
    /// Where a lock on what was kept has been poisoned by a panic while it was held.
    async fn send(&self, email: &EmailToSend) -> Result<(), Failure> {
        if self.email_fails {
            return Err("The mail sender is down.".into());
        }
        self.kept().emails.push(email.clone());
        Ok(())
    }

    /// Says `line` to whoever ran the script.
    ///
    /// # Panics
    ///
    /// Where a lock on what was kept has been poisoned by a panic while it was held.
    fn say(&self, line: &str) {
        self.kept().said.push(line.to_owned());
    }
}

/// A tournament's line in the email, with the heading of the section it is under.
#[derive(Debug, Clone)]
struct Line {
    section: String,
    /// The name as the link shows it.
    name: String,
    /// Where the name links to, as the email writes it.
    link: String,
    /// What the line says after the name, each part apart.
    parts: Vec<String>,
}

/// Text as the email writes it in an element.
fn escaped(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

/// The last email the script sent.
///
/// # Panics
///
/// Where no email was sent.
fn last_email(world: &HeldTournaments) -> &EmailToSend {
    world.added.emails.last().expect("No email was sent.")
}

/// Each section of the last email, its heading and what is under it, in the order the email has
/// them.
///
/// # Panics
///
/// Where no email was sent, or a heading is not closed.
fn sections(world: &HeldTournaments) -> Vec<(String, String)> {
    last_email(world)
        .body
        .split("<h2>")
        .skip(1)
        .map(|section| {
            let (heading, under) = section.split_once("</h2>").expect("a heading");
            (heading.to_owned(), under.to_owned())
        })
        .collect()
}

/// Every line of the last email, in the order it has them.
///
/// # Panics
///
/// Where no email was sent, or a line is not as the email writes one.
fn lines(world: &HeldTournaments) -> Vec<Line> {
    let mut found = Vec::new();
    for (section, under) in sections(world) {
        for item in under.split("<li>").skip(1) {
            let item = item.split("</li>").next().unwrap_or_default();
            let (link, rest) = item
                .strip_prefix("<a href=\"")
                .and_then(|rest| rest.split_once("\">"))
                .expect("a link");
            let (name, rest) = rest.split_once("</a>: ").expect("a name");
            found.push(Line {
                section: section.clone(),
                name: name.to_owned(),
                link: link.to_owned(),
                parts: rest.split("; ").map(str::to_owned).collect(),
            });
        }
    }
    found
}

/// The line of the tournament `name`, where the last email has one.
///
/// # Panics
///
/// Where no email was sent.
fn line_of(world: &HeldTournaments, name: &str) -> Option<Line> {
    let shown = escaped(name);
    lines(world).into_iter().find(|line| line.name == shown)
}

/// The line of the tournament `name`.
///
/// # Panics
///
/// Where no email was sent, or it does not list `name`.
fn listed(world: &HeldTournaments, name: &str) -> Line {
    line_of(world, name)
        .unwrap_or_else(|| panic!("{name} is not listed: {}", last_email(world).body.clone()))
}

/// How the script ended.
///
/// # Panics
///
/// Where it has not been run.
fn exit(world: &HeldTournaments) -> Exit {
    world.added.exit.expect("The script has not been run.")
}

// The scene -------------------------------------------------------------------

/// Has the script run at the moment `written`.
///
/// # Panics
///
/// Where `written` is not a moment.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the script runs at the moment {string}")]
fn the_moment(world: &mut HeldTournaments, written: String) {
    world.added.now =
        Some(ReadOnlyDate::from_str(&written.replace('Z', ".000Z")).expect("a moment"));
}

#[given(expr = "the administrator is {string}")]
fn the_administrator_is(world: &mut HeldTournaments, address: String) {
    world.added.administrator = address;
}

#[given(expr = "the tournaments cannot be read")]
fn the_tournaments_cannot_be_read(world: &mut HeldTournaments) {
    world.added.unreadable = true;
}

#[given(expr = "email cannot be sent")]
fn email_cannot_be_sent(world: &mut HeldTournaments) {
    world.added.email_fails = true;
}

/// Runs the script in the world the scenario has said.
///
/// # Panics
///
/// Where the scenario has named no moment, where its database cannot be made, or where a lock on
/// what was kept has been poisoned by a panic while it was held.
#[when(expr = "the tournaments added are emailed")]
async fn emailed(world: &mut HeldTournaments) {
    let unit_of_work = Arc::clone(&world.standing().await.unit_of_work);
    let handed = Handed {
        administrator: world.added.administrator.clone(),
        now: world.added.now.expect("No moment has been named."),
        unreadable: world.added.unreadable,
        email_fails: world.added.email_fails,
        tournaments: Tournaments::new(Arc::clone(&unit_of_work)),
        unit_of_work,
        kept: Mutex::new(Kept::default()),
    };
    let exit = run_tournaments_added(&handed).await;
    let kept = handed.kept.into_inner().expect("what was kept");
    world.added.emails = kept.emails;
    world.added.said = kept.said;
    world.added.exit = Some(exit);
}

// What the email lists ----------------------------------------------------------

/// Checks the last email lists the tournament `name`.
///
/// # Panics
///
/// Where no email was sent, or it does not list `name`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the email lists {string}")]
fn lists(world: &mut HeldTournaments, name: String) {
    listed(world, &name);
}

/// Checks the last email does not list the tournament `name`.
///
/// # Panics
///
/// Where no email was sent, or it lists `name`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the email does not list {string}")]
fn does_not_list(world: &mut HeldTournaments, name: String) {
    assert!(line_of(world, &name).is_none(), "{name} is listed.");
}

/// Checks the last email lists the tournament `name` in the place `place`, among every line it has.
///
/// # Panics
///
/// Where no email was sent, or another tournament is in that place.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r#"^the email lists "([^"]*)" (first|second)$"#)]
fn lists_in_place(world: &mut HeldTournaments, name: String, place: String) {
    let at = usize::from(place == "second");
    let names: Vec<String> = lines(world).into_iter().map(|line| line.name).collect();
    assert_eq!(names.get(at), Some(&escaped(&name)), "{names:?}");
}

/// Checks the last email lists the tournament `name` in the section of the website `website`.
///
/// # Panics
///
/// Where no email was sent, it does not list `name`, or lists it under another heading.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the email lists {string} under {string}")]
fn lists_under(world: &mut HeldTournaments, name: String, website: String) {
    assert_eq!(listed(world, &name).section, website);
}

/// Checks whether the last email's line of the tournament `name` says it is `what`, a part of the
/// line of its own.
///
/// # Panics
///
/// Where no email was sent, it does not list `name`, or the line says otherwise.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(
    regex = r#"^the email (lists|does not list) "([^"]*)" as (archived|national|international)$"#
)]
fn lists_as(world: &mut HeldTournaments, said: String, name: String, what: String) {
    let parts = listed(world, &name).parts;
    assert_eq!(parts.contains(&what), said == "lists", "{parts:?}");
}

/// Checks the last email's line of the tournament `name` says the sport whose code is `code`, by
/// its name.
///
/// # Panics
///
/// Where `code` is no sport's, no email was sent, it does not list `name`, or the line does not say
/// it.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the email lists {string} as for the sport {string}")]
fn lists_for_the_sport(world: &mut HeldTournaments, name: String, code: String) {
    let sport = Sport::from_str(&code).expect("a sport").name().to_owned();
    let parts = listed(world, &name).parts;
    assert!(parts.contains(&escaped(&sport)), "{parts:?}");
}

/// Checks the last email's line of the tournament `name` says the country whose code is `code`, by
/// its name.
///
/// # Panics
///
/// Where `code` is no country's, no email was sent, it does not list `name`, or the line does not
/// say it.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the email lists {string} as played in the country {string}")]
fn lists_in_the_country(world: &mut HeldTournaments, name: String, code: String) {
    let country = Countries::there_are()
        .find(&code)
        .expect("a country")
        .name()
        .to_owned();
    let parts = listed(world, &name).parts;
    assert!(parts.contains(&escaped(&country)), "{parts:?}");
}

/// Checks the days the last email's line of the tournament `name` says begin with `day`. The days
/// are the line's second part.
///
/// # Panics
///
/// Where no email was sent, it does not list `name`, or the days begin otherwise.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the email lists {string} as starting on {string}")]
fn lists_as_starting_on(world: &mut HeldTournaments, name: String, day: String) {
    let parts = listed(world, &name).parts;
    assert!(parts[1].starts_with(&day), "{parts:?}");
}

/// Checks the days the last email's line of the tournament `name` says end with `day`.
///
/// # Panics
///
/// Where no email was sent, it does not list `name`, or the days end otherwise.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the email lists {string} as finishing on {string}")]
fn lists_as_finishing_on(world: &mut HeldTournaments, name: String, day: String) {
    let parts = listed(world, &name).parts;
    assert!(parts[1].ends_with(&day), "{parts:?}");
}

/// Checks the last email links the tournament `name` to its page in the admin of the website it was
/// to be created on.
///
/// # Panics
///
/// Where nothing says what `name` was to be, no email was sent, it does not list `name`, or it
/// links elsewhere.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the email links {string} to its admin page")]
fn links_to_its_admin_page(world: &mut HeldTournaments, name: String) {
    let to_be = world.the_to_be_of(&name);
    let page = format!("https://{}/admin/{}", to_be.website(), to_be.address());
    assert_eq!(listed(world, &name).link, page);
}

// The sections ------------------------------------------------------------------

/// Checks the section of the last email in the place `place` is headed `website`.
///
/// # Panics
///
/// Where no email was sent, or another heading is in that place.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r#"^the email's (first|second) section is "([^"]*)"$"#)]
fn section_is(world: &mut HeldTournaments, place: String, website: String) {
    let at = usize::from(place == "second");
    let headings: Vec<String> = sections(world)
        .into_iter()
        .map(|(heading, _)| heading)
        .collect();
    assert_eq!(headings.get(at), Some(&website), "{headings:?}");
}

/// Checks the last email's section of `website` says that none were added on it.
///
/// # Panics
///
/// Where no email was sent, it has no section of `website`, or that section does not say so.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the email says that no tournaments were added on {string}")]
fn none_added_on(world: &mut HeldTournaments, website: String) {
    let (_, under) = sections(world)
        .into_iter()
        .find(|(heading, _)| *heading == website)
        .unwrap_or_else(|| panic!("There is no section of {website}."));
    assert!(
        under.contains(&format!("No tournaments were added on {website}.")),
        "{under}"
    );
}

// The email ---------------------------------------------------------------------

/// Checks the last email the script sent went to `address`.
///
/// # Panics
///
/// Where no email was sent, or the last went to another address.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "an email was sent to {string}")]
fn an_email_was_sent_to(world: &mut HeldTournaments, address: String) {
    assert_eq!(last_email(world).to, address);
}

/// Checks the last email the script sent does not say `words`, in its subject or its body.
///
/// # Panics
///
/// Where no email was sent, or the last says them.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the email does not contain {string}")]
fn the_email_does_not_contain(world: &mut HeldTournaments, words: String) {
    let email = last_email(world);
    let text = format!("{}\n{}", email.subject, email.body);
    assert!(!text.contains(&words), "The email says {text}");
}

/// Checks the last email the script sent says the tournaments could not be read.
///
/// # Panics
///
/// Where no email was sent, or the last does not say it.
#[then(expr = "the email says that the tournaments could not be read")]
fn says_not_read(world: &mut HeldTournaments) {
    let body = &last_email(world).body;
    assert!(
        body.contains("The tournaments could not be read"),
        "The email says {body}"
    );
}

// The count as the end of the subject, so that 1 tournament is not found in 11 tournaments, and the
// word after it as the step says it, so that 1 tournaments is not taken for 1 tournament.
/// Checks the last email's subject counts `count` tournaments, in the word `noun`.
///
/// # Panics
///
/// Where no email was sent, or its subject does not say it.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r"^the email's subject says (\d+) (tournament|tournaments)$")]
fn the_subject_says_so_many(world: &mut HeldTournaments, count: usize, noun: String) {
    let subject = &last_email(world).subject;
    assert!(
        subject.ends_with(&format!(": {count} {noun}")),
        "The subject is {subject}"
    );
}

/// Checks the last email's subject says `words`.
///
/// # Panics
///
/// Where no email was sent, or its subject does not say them.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the email's subject says {string}")]
fn the_subject_says(world: &mut HeldTournaments, words: String) {
    let subject = &last_email(world).subject;
    assert!(subject.contains(&words), "The subject is {subject}");
}

// How it went --------------------------------------------------------------------

/// Checks the script ended in success.
///
/// # Panics
///
/// Where it has not been run, or it ended in failure.
#[then(expr = "the tournaments added script exits with success")]
fn exits_with_success(world: &mut HeldTournaments) {
    assert_eq!(exit(world), Exit::Success, "{:?}", world.added.said);
}

/// Checks the script ended in failure.
///
/// # Panics
///
/// Where it has not been run, or it ended in success.
#[then(expr = "the tournaments added script exits with failure")]
fn exits_with_failure(world: &mut HeldTournaments) {
    assert_eq!(exit(world), Exit::Failure, "{:?}", world.added.said);
}

/// Checks the script said the administrator could not be told.
///
/// # Panics
///
/// Where it did not say so.
#[then(expr = "the tournaments added script says the administrator could not be told")]
fn says_the_administrator_could_not_be_told(world: &mut HeldTournaments) {
    let said = &world.added.said;
    assert!(
        said.iter()
            .any(|line| line == "The administrator could not be told."),
        "{said:?}"
    );
}

/// What the runner carries out of these steps: `cli/tournaments_added.feature`, on the runner's
/// runtime.
pub fn carried_out() -> crate::runner::Carried {
    crate::runner::Carried::with(
        "specs/infrastructure/cli/tournaments_added.feature",
        |features, filter| {
            crate::on_tokio(async move {
                // Run to the end and say what happened, and fail when a step has no definition,
                // since a scenario that quietly did nothing would read as one that passed. Four at
                // a time, each in its own database. A database is dropped once its scenario is
                // over, whether it passed or not.
                let writer = HeldTournaments::cucumber()
                    .with_default_cli()
                    .fail_on_skipped()
                    .max_concurrent_scenarios(4)
                    .after(|_, _, _, _, world| {
                        Box::pin(async move {
                            if let Some(database) = world
                                .and_then(|world| world.standing.take())
                                .map(|standing| standing.database)
                            {
                                database.discard().await;
                            }
                        })
                    })
                    .filter_run(features, filter)
                    .await;
                !cucumber::writer::Stats::execution_has_failed(&writer)
            })
        },
    )
}
