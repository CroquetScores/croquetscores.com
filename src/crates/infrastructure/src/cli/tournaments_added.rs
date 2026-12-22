//! The tournaments added in the last day, emailed to the administrator each morning
//! (`cli/tournaments_added.feature`).
//!
//! The script is told nothing. It reads the tournaments created in the 24 hours before it runs and
//! emails them to the administrator, a section to each of the two websites. It is given the world
//! it runs in, as the other scripts are, so that what reads the tournaments and what sends the
//! email are whatever runs it says, and the scenarios their own.
//!
//! The email is written here, in English, and not by the email writer from the language
//! catalogues: the writer fills an email in with text, and this one is a list.

use async_trait::async_trait;
use croquetscores_application::mediator::failure::Failure;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::tournaments::value_objects::countries::Countries;
use croquetscores_domain::tournaments::value_objects::sport::Sport;
use croquetscores_domain::tournaments::value_objects::website::Website;

use crate::cli::backup::{EmailToSend, escaped};
use crate::maintenance::Exit;
use crate::read_models::tournaments::TournamentAdded;

/// What the script is given of the world it runs in.
#[async_trait]
pub trait TournamentsAddedWorld: Send + Sync {
    /// Who the list is sent to.
    fn administrator(&self) -> String;

    /// Now, from which the last day is counted.
    fn now(&self) -> ReadOnlyDate;

    /// Every tournament of every website created at or after `since` and before `until`, the first
    /// created first.
    ///
    /// # Errors
    ///
    /// Where the tournaments cannot be read.
    async fn read(
        &self,
        since: ReadOnlyDate,
        until: ReadOnlyDate,
    ) -> Result<Vec<TournamentAdded>, Failure>;

    /// Sends the email.
    ///
    /// # Errors
    ///
    /// Where it cannot.
    async fn send(&self, email: &EmailToSend) -> Result<(), Failure>;

    /// Says a line to whoever ran the script.
    fn say(&self, line: &str);
}

const LAST_DAY: i64 = 24 * 60 * 60 * 1000;

// The websites listed, in the order of their sections. A try website is left out, since what is
// entered there is practice, and development is nobody's but whoever is running it.
const LISTED: [Website; 2] = [Website::CroquetScores, Website::GateballScores];

// What a line says of a tournament after its name, each part apart, so that "national" is never
// found in "international" and a country's name may have a comma in it.
const BETWEEN_PARTS: &str = "; ";

// The name of the sport whose code is `code`, or the code where no sport has it, since a code
// nobody knows is still worth seeing.
fn sport_name(code: &str) -> String {
    code.parse::<Sport>()
        .map_or_else(|_| code.to_owned(), |sport| sport.name().to_owned())
}

// The name of the country whose code is `code`, or the code where no country has it.
fn country_name(code: &str) -> String {
    Countries::there_are()
        .find(code)
        .map_or_else(|| code.to_owned(), |country| country.name().to_owned())
}

// A line of the list: the name linked to the tournament's admin page, then what it is. The name is
// what its managers typed, so it is escaped, and the address with it, which is the site's own but
// is in an attribute.
fn line_of(website: Website, tournament: &TournamentAdded) -> String {
    let link = format!("{}/admin/{}", website.address(), tournament.address);
    let days = if tournament.starts == tournament.finishes {
        tournament.starts.clone()
    } else {
        format!("{} to {}", tournament.starts, tournament.finishes)
    };
    let mut parts = vec![
        sport_name(&tournament.sport),
        days,
        country_name(&tournament.country),
    ];
    if tournament.national {
        parts.push("national".to_owned());
    }
    if tournament.international {
        parts.push("international".to_owned());
    }
    if tournament.archived {
        parts.push("archived".to_owned());
    }
    format!(
        "<li><a href=\"{}\">{}</a>: {}</li>",
        escaped(&link).replace('"', "&quot;"),
        escaped(&tournament.name),
        escaped(&parts.join(BETWEEN_PARTS)),
    )
}

fn section_of(website: Website, added: &[&TournamentAdded]) -> String {
    let host = website.host();
    if added.is_empty() {
        return format!("<h2>{host}</h2><p>No tournaments were added on {host}.</p>");
    }
    let lines: String = added
        .iter()
        .map(|tournament| line_of(website, tournament))
        .collect();
    format!("<h2>{host}</h2><ul>{lines}</ul>")
}

// Whoever is told is told by the same route, and not being able to tell is the one thing there is
// nobody to be told of.
async fn tell(
    world: &dyn TournamentsAddedWorld,
    subject: String,
    body: String,
    exit: Exit,
) -> Exit {
    let email = EmailToSend {
        to: world.administrator(),
        subject,
        body,
    };
    match world.send(&email).await {
        Ok(()) => exit,
        Err(failure) => {
            world.say("The administrator could not be told.");
            world.say(&format!("Why: {failure}"));
            Exit::Failure
        }
    }
}

/// Reads the tournaments created in the last day, and emails them to the administrator.
pub async fn run_tournaments_added(world: &dyn TournamentsAddedWorld) -> Exit {
    let now = world.now();
    let iso = now.to_iso_string();
    let day = iso.get(..10).unwrap_or(&iso).to_owned();
    // A moment a day before any that can be written is not one: the day is then from the first.
    let since = ReadOnlyDate::from_millis(now.to_millis() - LAST_DAY).unwrap_or(now);

    let found = match world.read(since, now).await {
        Ok(found) => found,
        Err(failure) => {
            world.say("The tournaments could not be read.");
            world.say(&format!("Why: {failure}"));
            return tell(
                world,
                "WARNING: Croquet Scores tournaments added FAILED".to_owned(),
                "<p>The tournaments could not be read, so there is no list.</p>".to_owned(),
                Exit::Failure,
            )
            .await;
        }
    };

    let mut count = 0;
    let mut body = String::new();
    for website in LISTED {
        let added: Vec<&TournamentAdded> = found
            .iter()
            .filter(|tournament| tournament.website == website.host())
            .collect();
        count += added.len();
        body.push_str(&section_of(website, &added));
    }
    let noun = if count == 1 {
        "tournament"
    } else {
        "tournaments"
    };
    world.say(&format!("{count} {noun} added."));
    tell(
        world,
        format!("Croquet Scores tournaments added for {day}: {count} {noun}"),
        body,
        Exit::Success,
    )
    .await
}
