// The steps the application's features about tournaments share, over the world of its features
// about accounts, since a tournament is run by accounts: what the scenario says the next tournament
// is to be, tournaments made before the request the scenario is about, and what a tournament is
// afterwards, read back from where it is kept through `KeepsTournaments`. Each operation's own
// steps are beside this, in support/creating_tournaments.rs and the rest. Included by the steps of
// every feature of the application about tournaments.
use std::sync::Arc;

use croquetscores_application::operations::tournaments::create_tournament::CreateTournament;
use croquetscores_application::operations::tournaments::tournament_operations::TournamentRequest;
use croquetscores_domain::accounts::account::AccountId;
use croquetscores_domain::accounts::asker::Asker;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::tournaments::tournament::{Tournament, TournamentDetails, TournamentId};
use croquetscores_domain::tournaments::value_objects::countries::Countries;
use croquetscores_domain::tournaments::value_objects::sport::Sport;
use croquetscores_domain::tournaments::value_objects::tournament_address::TournamentAddress;
use croquetscores_domain::tournaments::value_objects::website::{Site, Website};
use cucumber::{given, then};

use crate::accounts::{Accounts, KeepsTournaments, SeenEmail};

impl Accounts {
    pub fn tournaments_keeping(&self) -> Arc<dyn KeepsTournaments> {
        Arc::clone(
            &self
                .tournaments
                .keeping
                .as_ref()
                .expect(
                    "Nothing keeps tournaments: the application's tournaments are not stood up.",
                )
                .0,
        )
    }

    // The id of the account registered at `address`, which is the one the scenario means even once
    // it is forgotten and no longer found there.
    pub fn account_id_for(&self, address: &str) -> AccountId {
        self.registered_for(address)
            .last()
            .cloned()
            .unwrap_or_else(|| panic!("No account was registered for {address}."))
    }

    pub fn tournament_named(&self, name: &str) -> TournamentId {
        self.tournaments
            .by_name
            .iter()
            .find(|(called, _)| called == name)
            .map(|(_, id)| id.clone())
            .unwrap_or_else(|| panic!("No tournament called {name} was created."))
    }

    pub fn tournament_looked_at(&self) -> TournamentId {
        self.tournaments
            .looking
            .clone()
            .expect("The scenario looks at no tournament.")
    }

    // The tournament the scenario looks at, read back afresh, as a command would load it.
    pub async fn the_tournament(&self) -> Tournament {
        let id = self.tournament_looked_at();
        self.tournaments_keeping()
            .tournament(&id)
            .await
            .unwrap_or_else(|| panic!("Nothing is kept of {}.", id.value()))
    }

    // Notes a tournament the scenario created as `name`, and looks at it.
    pub fn created_tournament(&mut self, id: TournamentId, name: &str) {
        let tournaments = &mut self.tournaments;
        tournaments.created.push(id.clone());
        if !tournaments.by_name.iter().any(|(called, _)| called == name) {
            tournaments.by_name.push((name.to_owned(), id.clone()));
        }
        tournaments.looking = Some(id);
    }

    // The request to create the tournament the scenario describes, with anything it says a request
    // says put in as typed, where `as_typed`. What it leaves unsaid is a tournament that is well
    // made: the Spring Open, in the first sport its site offers, played Standard, from 3 to 5
    // October 2026, in Victoria. A start said with no finish is a tournament of one day, and a
    // country said with no region is a tournament in none of its regions, so that saying one never
    // makes the other wrong.
    pub fn tournament_to_create(&self, as_typed: bool) -> TournamentRequest {
        let said = &self.tournaments.creating;
        let says = |field: &str| {
            as_typed
                .then(|| self.tournaments.says.get(field).cloned())
                .flatten()
        };
        let website = self.website_asked_from();
        let starts = said
            .starts
            .clone()
            .unwrap_or_else(|| "2026-10-03T00:00:00Z".to_owned());
        let first_sport = match Website::addressed_to(&website).map(Website::site) {
            Ok(Site::GateballScores) => "gb",
            _ => "ac",
        };
        TournamentRequest {
            name: says("name")
                .or_else(|| said.name.clone())
                .unwrap_or_else(|| "Spring Open".to_owned()),
            starts: says("starts").unwrap_or_else(|| starts.clone()),
            finishes: says("finishes")
                .or_else(|| said.finishes.clone())
                .unwrap_or_else(|| {
                    if said.starts.is_some() {
                        starts.clone()
                    } else {
                        "2026-10-05T00:00:00Z".to_owned()
                    }
                }),
            format: says("format")
                .or_else(|| said.format.clone())
                .unwrap_or_else(|| "Standard".to_owned()),
            sport: says("sport")
                .or_else(|| said.sport.clone())
                .unwrap_or_else(|| first_sport.to_owned()),
            country: says("country")
                .or_else(|| said.country.clone())
                .unwrap_or_else(|| "au".to_owned()),
            region: said
                .region
                .clone()
                .or_else(|| said.country.is_none().then(|| "vic".to_owned())),
            subtitle: says("subtitle"),
            level_tests_drawn: said.level_tests_drawn,
            national: said.national,
            international: said.international,
        }
    }

    // The website the scenario's requests come to: croquetscores.com, unless it said another.
    pub fn website_asked_from(&self) -> String {
        self.tournaments
            .website
            .clone()
            .unwrap_or_else(|| "croquetscores.com".to_owned())
    }

    // The tournament the scenario looks at, changed by `change` as its first manager, who created
    // it, would change it, and kept as a command would keep it. For what was done before the
    // request the scenario is about: whether it could be done is for that change's own feature to
    // say, so it is not refused.
    pub async fn change_the_tournament(
        &mut self,
        change: impl FnOnce(&mut Tournament, &Asker, ReadOnlyDate),
    ) {
        let mut tournament = self.the_tournament().await;
        let by = Asker::Account(
            tournament
                .managers()
                .first()
                .cloned()
                .expect("a tournament has a manager"),
        );
        change(&mut tournament, &by, self.moment());
        self.tournaments_keeping()
            .append_tournament(
                tournament.id(),
                tournament.expected_version(),
                tournament.recorded(),
            )
            .await
            .expect("kept");
    }

    // The one email queued for `address`.
    pub async fn the_email_to(&self, address: &str) -> SeenEmail {
        let queued: Vec<SeenEmail> = self
            .emails()
            .await
            .into_iter()
            .filter(|email| email.to.as_deref() == Some(address))
            .collect();
        assert_eq!(
            queued.len(),
            1,
            "{} emails are queued for {address}.",
            queued.len()
        );
        queued.into_iter().next().expect("an email")
    }
}

// What the next tournament is to be ---------------------------------------------------------------

#[given(expr = "the tournament name {string}")]
fn the_tournament_name(world: &mut Accounts, name: String) {
    world.tournaments.creating.name = Some(name);
}

#[given(expr = "the tournament is to start at {string}")]
fn to_start_at(world: &mut Accounts, starts: String) {
    world.tournaments.creating.starts = Some(starts);
}

#[given(expr = "the tournament is to finish at {string}")]
fn to_finish_at(world: &mut Accounts, finishes: String) {
    world.tournaments.creating.finishes = Some(finishes);
}

#[given(expr = "the tournament is to be played as {string}")]
fn to_be_played_as(world: &mut Accounts, format: String) {
    world.tournaments.creating.format = Some(format);
}

#[given(expr = "the tournament is to draw level tests")]
fn to_draw_level_tests(world: &mut Accounts) {
    world.tournaments.creating.level_tests_drawn = Some(true);
}

#[given(expr = "the tournament is to be played in the country {string}")]
fn to_be_played_in_the_country(world: &mut Accounts, country: String) {
    world.tournaments.creating.country = Some(country);
}

#[given(expr = "the tournament is to be played in the region {string}")]
fn to_be_played_in_the_region(world: &mut Accounts, region: String) {
    world.tournaments.creating.region = Some(region);
}

#[given(expr = "the sport {string}")]
fn the_sport(world: &mut Accounts, sport: String) {
    world.tournaments.creating.sport = Some(sport);
}

// Never both, as the form never lets a reader tick both.
#[given(expr = "the tournament is to be national")]
fn to_be_national(world: &mut Accounts) {
    world.tournaments.creating.national = Some(true);
    world.tournaments.creating.international = Some(false);
}

#[given(expr = "the tournament is to be international")]
fn to_be_international(world: &mut Accounts) {
    world.tournaments.creating.national = Some(false);
    world.tournaments.creating.international = Some(true);
}

#[given(expr = "the request came to {string}")]
fn the_request_came_to(world: &mut Accounts, website: String) {
    world.tournaments.website = Some(website);
}

// A value as typed, where the scenario says something none of the other steps could make.
#[given(expr = "the request says the {word} is {string}")]
fn the_request_says(world: &mut Accounts, field: String, value: String) {
    world.tournaments.says.insert(field, value);
}

#[given(expr = "the request says the subtitle is {int} characters long")]
fn the_subtitle_is_long(world: &mut Accounts, length: usize) {
    world
        .tournaments
        .says
        .insert("subtitle".to_owned(), "n".repeat(length));
}

// What was done before -------------------------------------------------------------------------

// As the scenario has said the next tournament is to be, on the website its requests come to, and
// not refused: a scenario that says it was done is not about whether it could be.
#[given(expr = "{string} has created the tournament {string}")]
async fn has_created_the_tournament(world: &mut Accounts, address: String, name: String) {
    let account = world.account_id_for(&address);
    let request = TournamentRequest {
        name: name.clone(),
        ..world.tournament_to_create(false)
    };
    let command = CreateTournament::new(
        account.value(),
        &world.website_asked_from(),
        request,
        Some(world.moment()),
    )
    .expect("a creating");
    let created = world.mediator().send(command).await.expect("created");
    world.created_tournament(created.id, &name);
}

// Said again as it is, with its sport changed, as an update says everything again.
#[given(expr = "the tournament has been moved to the sport {string}")]
async fn moved_to_the_sport(world: &mut Accounts, sport: String) {
    let sport = Sport::from(&sport).expect("a sport");
    let id = world.tournament_looked_at();
    let tournament = world.the_tournament().await;
    let starts = tournament.starts();
    let taken = world
        .tournaments_keeping()
        .taken_from(TournamentAddress::year_of(starts), sport, &id)
        .await;
    let name = tournament.name().clone();
    let country = Countries::there_are()
        .find(tournament.country().code())
        .expect("a country there is");
    let region = tournament.region().map(|region| region.code().to_owned());
    let subtitle = tournament.subtitle().cloned();
    let details = TournamentDetails {
        name: &name,
        starts,
        finishes: tournament.finishes(),
        format: tournament.format(),
        sport,
        country,
        region: region.as_deref(),
        subtitle: subtitle.as_ref(),
        level_tests_drawn: Some(tournament.level_tests_drawn()),
        national: Some(tournament.national()),
        international: Some(tournament.international()),
    };
    world
        .change_the_tournament(|tournament, by, at| {
            tournament
                .update(
                    &details,
                    &|address| taken.contains(&address.to_string()),
                    by,
                    at,
                )
                .expect("moved");
        })
        .await;
}

// What a tournament is afterwards -----------------------------------------------------------------

#[then(expr = "the tournament is called {string}")]
async fn is_called(world: &mut Accounts, name: String) {
    assert_eq!(world.the_tournament().await.name().as_str(), name);
}

#[then(expr = "the tournament starts at {string}")]
async fn starts_at(world: &mut Accounts, moment: String) {
    assert_eq!(
        world.the_tournament().await.starts().to_iso_string(),
        moment
    );
}

#[then(expr = "the tournament finishes at {string}")]
async fn finishes_at(world: &mut Accounts, moment: String) {
    assert_eq!(
        world.the_tournament().await.finishes().to_iso_string(),
        moment
    );
}

#[then(expr = "the tournament is played as {string}")]
async fn played_as(world: &mut Accounts, format: String) {
    assert_eq!(world.the_tournament().await.format().name(), format);
}

#[then(expr = "the tournament draws level tests")]
async fn draws_level_tests(world: &mut Accounts) {
    assert!(world.the_tournament().await.level_tests_drawn());
}

#[then(expr = "the tournament is played in the country {string}")]
async fn played_in_the_country(world: &mut Accounts, country: String) {
    assert_eq!(world.the_tournament().await.country().code(), country);
}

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

#[then(expr = "the tournament is on the website {string}")]
async fn is_on_the_website(world: &mut Accounts, website: String) {
    assert_eq!(world.the_tournament().await.website().host(), website);
}

#[then(expr = "the account for {string} manages the tournament")]
async fn manages(world: &mut Accounts, address: String) {
    let account = world.account_id_for(&address);
    assert!(world.the_tournament().await.manages(&account));
}

#[then(expr = "no tournament is kept")]
async fn no_tournament_is_kept(world: &mut Accounts) {
    assert_eq!(world.tournaments_keeping().tournaments_kept().await, 0);
}

// What the administrator was told -------------------------------------------------------------------
//
// Read from what the email is filled with, since how it is worded and what it links to are the
// writer's, which is not yet ported.

#[then(expr = "the email queued for {string} is written in English")]
async fn written_in_english(world: &mut Accounts, address: String) {
    assert_eq!(world.the_email_to(&address).await.language, "en");
}

#[then(expr = "the email queued for {string} names the tournament {string}")]
async fn names_the_tournament(world: &mut Accounts, address: String, name: String) {
    let email = world.the_email_to(&address).await;
    assert_eq!(email.fill.get("tournament"), Some(&name));
}

#[then(expr = "the email queued for {string} is about the tournament at {string}")]
async fn about_the_tournament_at(world: &mut Accounts, address: String, found: String) {
    let email = world.the_email_to(&address).await;
    assert_eq!(email.fill.get("address"), Some(&found));
}

#[then(expr = "the email queued for {string} says the tournament was {word}")]
async fn says_the_tournament_was(world: &mut Accounts, address: String, change: String) {
    let email = world.the_email_to(&address).await;
    assert_eq!(email.fill.get("change"), Some(&change));
}

#[then(expr = "the email queued for {string} says the tournament is {word}")]
async fn says_the_tournament_is(world: &mut Accounts, address: String, level: String) {
    let email = world.the_email_to(&address).await;
    assert_eq!(email.fill.get("level"), Some(&level));
}
