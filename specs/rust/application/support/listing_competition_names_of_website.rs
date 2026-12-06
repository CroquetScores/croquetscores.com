// The steps of asking for the names of a website's competitions, to suggest one from, over the
// world of the application's features about accounts and tournaments: askings sent through the
// mediator the application's tournaments are stood up in, with nobody signed in, and what they
// answered. Included by the steps of asking for the names.
use croquetscores_application::operations::tournaments::competition_names_of_website::CompetitionNamesOfWebsite;
use croquetscores_domain::tournaments::tournament::TournamentId;
use cucumber::{then, when};

use crate::accounts::Accounts;

impl Accounts {
    // Of the website the request came to.
    async fn ask_for_the_competition_names(&mut self, tournament: &TournamentId) {
        let outcome = self
            .mediator()
            .query(CompetitionNamesOfWebsite {
                website: self.website_asked_from(),
                tournament: tournament.value().to_owned(),
            })
            .await;
        self.tournaments.competition_names_answered = self.answered_or_refused(outcome);
    }

    // The names answered, once asking was not refused: a step reading them from a refused request
    // would say there are none when the truth is that nobody was told.
    fn the_competition_names_answered(&self) -> &[String] {
        self.tournaments
            .competition_names_answered
            .as_deref()
            .unwrap_or_else(|| panic!("Nothing was answered: {:?}", self.failure))
    }
}

#[when(expr = "the names of competitions are asked for, to name one in {string}")]
async fn asked_for(world: &mut Accounts, name: String) {
    let tournament = world.tournament_named(&name);
    world.ask_for_the_competition_names(&tournament).await;
}

#[when(expr = "the names of competitions are asked for, to name one in a tournament there is not")]
async fn asked_for_in_none(world: &mut Accounts) {
    world
        .ask_for_the_competition_names(&TournamentId::mint())
        .await;
}

#[then(expr = "the name {string} is answered")]
fn is_answered(world: &mut Accounts, name: String) {
    assert!(
        world.the_competition_names_answered().contains(&name),
        "The names answered are {:?}.",
        world.the_competition_names_answered()
    );
}

#[then(expr = "the name {string} is not answered")]
fn is_not_answered(world: &mut Accounts, name: String) {
    assert!(
        !world.the_competition_names_answered().contains(&name),
        "The names answered are {:?}.",
        world.the_competition_names_answered()
    );
}

#[then(regex = r#"^the (first|second|third) name answered is "([^"]*)"$"#)]
fn the_place_answered_is(world: &mut Accounts, place: String, name: String) {
    let at = ["first", "second", "third"]
        .iter()
        .position(|each| *each == place)
        .expect("a place");
    assert_eq!(world.the_competition_names_answered().get(at), Some(&name));
}

#[then(regex = r"^(\d+) names? (?:is|are) answered$")]
fn so_many_answered(world: &mut Accounts, count: usize) {
    assert_eq!(world.the_competition_names_answered().len(), count);
}

#[then(expr = "no name is answered")]
fn none_answered(world: &mut Accounts) {
    assert_eq!(world.the_competition_names_answered(), &[] as &[String]);
}
