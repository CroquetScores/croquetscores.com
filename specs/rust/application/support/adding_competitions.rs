// What every feature about adding a competition shares, over the world of the application's
// features about accounts and tournaments: how the next competition is to be played and counted,
// where the scenario said; and the tournament's competitions, read back from where the tournament
// is kept, each found by its name. Included by the steps of adding each kind of competition.
use croquetscores_domain::tournaments::tournament::{
    CompetitionInTournament, CompetitionRulesSaid, CompetitionShape,
};
use cucumber::{given, then};

use crate::accounts::Accounts;

// A knockout's round as a scenario says it, "first" being the one with index 0.
pub(crate) fn round_index(ordinal: &str) -> usize {
    match ordinal {
        "first" => 0,
        "second" => 1,
        "third" => 2,
        "fourth" => 3,
        "fifth" => 4,
        _ => panic!("{ordinal} is not a round a scenario says."),
    }
}

impl Accounts {
    // Each rule a scenario does not say is left unsaid, so that the tournament decides it.
    fn rules_said(&mut self) -> &mut CompetitionRulesSaid {
        self.tournaments
            .competition_said
            .rules
            .get_or_insert_with(CompetitionRulesSaid::default)
    }

    // Found by name, since that is how a scenario knows it; archived or not, since archiving is
    // not removing.
    pub(crate) async fn competition_called(&self, name: &str) -> CompetitionInTournament {
        self.the_tournament()
            .await
            .competitions()
            .into_iter()
            .find(|competition| competition.reference.name().as_str() == name)
            .cloned()
            .unwrap_or_else(|| panic!("The tournament has no competition called {name}."))
    }
}

// How the next competition is to be played and counted -------------------------------------------

#[given(expr = "the competition is to be played under handicap")]
fn under_handicap(world: &mut Accounts) {
    world.rules_said().handicap = Some(true);
}

#[given(expr = "the competition is to allow drawn results")]
fn allows_draws(world: &mut Accounts) {
    world.rules_said().draws_allowed = Some(true);
}

#[given(expr = "the competition is to be played to a most of {int} hoops")]
fn to_most_hoops(world: &mut Accounts, hoops: u32) {
    world.rules_said().maximum_hoops = croquetscores_domain::events::Maybe::Value(f64::from(hoops));
}

#[given(expr = "the competition is to be played to no most hoops")]
fn to_no_most_hoops(world: &mut Accounts) {
    world.rules_said().maximum_hoops = croquetscores_domain::events::Maybe::Null;
}

#[given(expr = "the competition is to be Advantage")]
fn to_be_advantage(world: &mut Accounts) {
    world.rules_said().advantage = Some(true);
}

#[given(expr = "the competition is said to count towards the world rankings")]
fn said_to_count(world: &mut Accounts) {
    world.rules_said().world_rankings = Some(true);
}

#[given(expr = "the competition is said not to count towards the world rankings")]
fn said_not_to_count(world: &mut Accounts) {
    world.rules_said().world_rankings = Some(false);
}

// What came of it --------------------------------------------------------------------------------

#[then(expr = "it is answered with the id of the tournament's competition {string}")]
async fn answered_with_the_id(world: &mut Accounts, name: String) {
    let found = world.competition_called(&name).await.reference.id().clone();
    assert_eq!(world.tournaments.competition_added, Some(found));
}

#[then(expr = "the tournament's competition {string} has the slug {string}")]
async fn has_the_slug(world: &mut Accounts, name: String, slug: String) {
    assert_eq!(
        world
            .competition_called(&name)
            .await
            .reference
            .slug()
            .to_string(),
        slug
    );
}

#[then(expr = "the tournament's last competition is {string}")]
async fn last_competition(world: &mut Accounts, name: String) {
    let tournament = world.the_tournament().await;
    let last = tournament
        .competitions()
        .into_iter()
        .max_by_key(|competition| competition.reference.order())
        .map(|competition| competition.reference.name().to_string());
    assert_eq!(last, Some(name));
}

#[then(expr = "the tournament's competition {string} is not archived")]
async fn not_archived(world: &mut Accounts, name: String) {
    assert!(!world.competition_called(&name).await.reference.archived());
}

#[then(expr = "the tournament's competition {string} is a block")]
async fn is_a_block(world: &mut Accounts, name: String) {
    assert!(matches!(
        world.competition_called(&name).await.shape,
        CompetitionShape::Block { .. }
    ));
}

#[then(expr = "the tournament's competition {string} is a Swiss")]
async fn is_a_swiss(world: &mut Accounts, name: String) {
    assert!(matches!(
        world.competition_called(&name).await.shape,
        CompetitionShape::Swiss { .. }
    ));
}

#[then(expr = "the tournament's competition {string} is a knockout")]
async fn is_a_knockout(world: &mut Accounts, name: String) {
    assert!(matches!(
        world.competition_called(&name).await.shape,
        CompetitionShape::Knockout { .. }
    ));
}

#[then(expr = "the tournament's competition {string} has a draw of {int} places")]
async fn has_places(world: &mut Accounts, name: String, places: u64) {
    let CompetitionShape::Knockout { draw, .. } = world.competition_called(&name).await.shape
    else {
        panic!("{name} is not a knockout.");
    };
    assert_eq!(draw.places(), places);
}

#[then(expr = "the tournament's competition {string} has its {word} round the best of {int}")]
async fn has_round_best_of(world: &mut Accounts, name: String, ordinal: String, games: u64) {
    let CompetitionShape::Knockout { draw, .. } = world.competition_called(&name).await.shape
    else {
        panic!("{name} is not a knockout.");
    };
    assert_eq!(
        draw.rounds()
            .get(round_index(&ordinal))
            .map(|best_of| best_of.count()),
        Some(games)
    );
}

#[then(
    expr = "the tournament's competition {string} takes the losers of the {word} round of {string}"
)]
async fn takes_the_losers(world: &mut Accounts, name: String, ordinal: String, source: String) {
    let from = world
        .competition_called(&source)
        .await
        .reference
        .id()
        .clone();
    let CompetitionShape::Knockout { losers_of, .. } = world.competition_called(&name).await.shape
    else {
        panic!("{name} is not a knockout.");
    };
    let losers_of = losers_of.unwrap_or_else(|| panic!("{name} takes nobody's losers."));
    assert_eq!(
        (losers_of.competition_id, losers_of.round),
        (from, round_index(&ordinal) as f64)
    );
}

#[then(expr = "the tournament's competition {string} is the best of {int}")]
async fn is_the_best_of(world: &mut Accounts, name: String, games: u64) {
    let best_of = match world.competition_called(&name).await.shape {
        CompetitionShape::Block { best_of, .. }
        | CompetitionShape::Swiss { best_of }
        | CompetitionShape::Test { best_of, .. } => best_of,
        CompetitionShape::Knockout { .. } => panic!("A knockout is the best of a number by round."),
    };
    assert_eq!(best_of.count(), games);
}

#[then(expr = "the tournament's competition {string} is played in {int} rounds")]
async fn is_played_in(world: &mut Accounts, name: String, rounds: u64) {
    let CompetitionShape::Block { rounds: kept, .. } = world.competition_called(&name).await.shape
    else {
        panic!("{name} is not a block.");
    };
    assert_eq!(kept.count(), rounds);
}

#[then(expr = "the tournament's competition {string} goes by the tie break {string}")]
async fn goes_by(world: &mut Accounts, name: String, code: String) {
    let CompetitionShape::Block { tie_break, .. } = world.competition_called(&name).await.shape
    else {
        panic!("{name} is not a block.");
    };
    assert_eq!(tie_break.code(), code);
}

#[then(expr = "the tournament's competition {string} is played under handicap")]
async fn is_under_handicap(world: &mut Accounts, name: String) {
    assert!(world.competition_called(&name).await.rules.handicap);
}

#[then(expr = "the tournament's competition {string} is not played under handicap")]
async fn is_not_under_handicap(world: &mut Accounts, name: String) {
    assert!(!world.competition_called(&name).await.rules.handicap);
}

#[then(expr = "the tournament's competition {string} allows drawn results")]
async fn allows_drawn_results(world: &mut Accounts, name: String) {
    assert!(world.competition_called(&name).await.rules.draws_allowed);
}

#[then(expr = "the tournament's competition {string} does not allow drawn results")]
async fn does_not_allow_drawn_results(world: &mut Accounts, name: String) {
    assert!(!world.competition_called(&name).await.rules.draws_allowed);
}

#[then(expr = "the tournament's competition {string} counts towards the world rankings")]
async fn counts(world: &mut Accounts, name: String) {
    assert!(world.competition_called(&name).await.rules.world_rankings);
}

#[then(expr = "the tournament's competition {string} does not count towards the world rankings")]
async fn does_not_count(world: &mut Accounts, name: String) {
    assert!(!world.competition_called(&name).await.rules.world_rankings);
}

#[then(expr = "the tournament's competition {string} is Advantage")]
async fn is_advantage(world: &mut Accounts, name: String) {
    assert!(world.competition_called(&name).await.rules.advantage);
}

#[then(expr = "the tournament has no competitions")]
async fn no_competitions(world: &mut Accounts) {
    assert!(world.the_tournament().await.competitions().is_empty());
}

// Where a page shows the rule last named: beside the field it is about.
pub(crate) fn about(world: &Accounts, field: &str) {
    assert!(world.rules_checked > 0, "No rule has been named yet.");
    assert_eq!(world.broken[world.rules_checked - 1].fields, vec![field]);
}

#[then(expr = "that rule is about the competition's name")]
fn about_the_name(world: &mut Accounts) {
    about(world, "name");
}

#[then(expr = "that rule is about what each match is the best of")]
fn about_the_best_of(world: &mut Accounts) {
    about(world, "bestOf");
}

#[then(expr = "that rule is about the rounds")]
fn about_the_rounds(world: &mut Accounts) {
    about(world, "rounds");
}

#[then(expr = "that rule is about the draw")]
fn about_the_draw(world: &mut Accounts) {
    about(world, "draw");
}

#[then(expr = "that rule is about the losers knockouts")]
fn about_the_losers(world: &mut Accounts) {
    about(world, "losers");
}

#[then(expr = "that rule is about the knockout losers are taken from")]
fn about_where_losers_are_taken_from(world: &mut Accounts) {
    about(world, "from");
}

#[then(expr = "that rule is about the tie break")]
fn about_the_tie_break(world: &mut Accounts) {
    about(world, "tieBreak");
}
