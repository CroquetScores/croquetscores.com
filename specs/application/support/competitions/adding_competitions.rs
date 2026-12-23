//! What every feature about adding a competition shares, over the world of the application's
//! features about accounts and tournaments: how the next competition is to be played and counted,
//! where the scenario said; and the tournament's competitions, read back from where the tournament
//! is kept, each found by its name. Included by the steps of adding each kind of competition.
use croquetscores_domain::tournaments::tournament::{
    CompetitionInTournament, CompetitionRulesSaid, CompetitionShape,
};
use cucumber::{given, then};

use crate::accounts::Accounts;

/// A knockout's round as a scenario says it, "first" being the one with index 0.
///
/// # Panics
///
/// Where `ordinal` is not a round a scenario says: "first" to "fifth".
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
    /// The rules the scenario has said the next competition is to be played and counted by.
    fn rules_said(&mut self) -> &mut CompetitionRulesSaid {
        self.tournaments
            .competition_said
            .rules
            .get_or_insert_with(CompetitionRulesSaid::default)
    }

    // Found by name, since that is how a scenario knows it; archived or not, since archiving is
    // not removing.
    /// The competition called `name` of the tournament looked at.
    ///
    /// # Panics
    ///
    /// Where the scenario looks at no tournament, the application's tournaments are not stood up,
    /// nothing is kept of the tournament, or it has no competition called `name`.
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

/// Checks the last adding was answered with the id of the competition `name`.
///
/// # Panics
///
/// Where it was refused or answered with another id, or the tournament looked at has no competition
/// called `name`, as `Accounts::competition_called` says.
#[then(expr = "it is answered with the id of the tournament's competition {string}")]
async fn answered_with_the_id(world: &mut Accounts, name: String) {
    let found = world.competition_called(&name).await.reference.id().clone();
    assert_eq!(world.tournaments.competition_added, Some(found));
}

/// Checks the competition `name` has the slug `slug`.
///
/// # Panics
///
/// Where it has another slug, or the tournament looked at has no competition called `name`, as
/// `Accounts::competition_called` says.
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

/// Checks the tournament's last competition is `name`.
///
/// # Panics
///
/// Where another is last, or it has none, the scenario looks at no tournament, the application's
/// tournaments are not stood up, or nothing is kept of the tournament.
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

/// Checks the competition `name` is not archived.
///
/// # Panics
///
/// Where it is archived, or the tournament looked at has no competition called `name`, as
/// `Accounts::competition_called` says.
#[then(expr = "the tournament's competition {string} is not archived")]
async fn not_archived(world: &mut Accounts, name: String) {
    assert!(!world.competition_called(&name).await.reference.archived());
}

/// Checks the competition `name` is a block.
///
/// # Panics
///
/// Where it is not, or the tournament looked at has no competition called `name`, as
/// `Accounts::competition_called` says.
#[then(expr = "the tournament's competition {string} is a block")]
async fn is_a_block(world: &mut Accounts, name: String) {
    assert!(matches!(
        world.competition_called(&name).await.shape,
        CompetitionShape::Block { .. }
    ));
}

/// Checks the competition `name` is a Swiss.
///
/// # Panics
///
/// Where it is not, or the tournament looked at has no competition called `name`, as
/// `Accounts::competition_called` says.
#[then(expr = "the tournament's competition {string} is a Swiss")]
async fn is_a_swiss(world: &mut Accounts, name: String) {
    assert!(matches!(
        world.competition_called(&name).await.shape,
        CompetitionShape::Swiss { .. }
    ));
}

/// Checks the competition `name` is a knockout.
///
/// # Panics
///
/// Where it is not, or the tournament looked at has no competition called `name`, as
/// `Accounts::competition_called` says.
#[then(expr = "the tournament's competition {string} is a knockout")]
async fn is_a_knockout(world: &mut Accounts, name: String) {
    assert!(matches!(
        world.competition_called(&name).await.shape,
        CompetitionShape::Knockout { .. }
    ));
}

/// Checks the knockout `name` has a draw of `places` places.
///
/// # Panics
///
/// Where it is not a knockout or its draw has another number of places, or the tournament looked at
/// has no competition called `name`, as `Accounts::competition_called` says.
#[then(expr = "the tournament's competition {string} has a draw of {int} places")]
async fn has_places(world: &mut Accounts, name: String, places: u64) {
    let CompetitionShape::Knockout { draw, .. } = world.competition_called(&name).await.shape
    else {
        panic!("{name} is not a knockout.");
    };
    assert_eq!(draw.places(), places);
}

/// Checks the knockout `name` has its `ordinal` round the best of `games`.
///
/// # Panics
///
/// Where it is not a knockout, `ordinal` is not a round a scenario says, or the round is the best
/// of another number or not there, or the tournament looked at has no competition called `name`, as
/// `Accounts::competition_called` says.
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

/// Checks the knockout `name` takes the losers of the `ordinal` round of `source`.
///
/// # Panics
///
/// Where it is not a knockout, takes nobody's losers or another's, `ordinal` is not a round a
/// scenario says, or the tournament looked at has no competition called `name` or `source`, as
/// `Accounts::competition_called` says.
#[expect(
    clippy::cast_precision_loss,
    reason = "a round's index is at most 4, which a float holds exactly"
)]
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

/// Checks the competition `name` is the best of `games`.
///
/// # Panics
///
/// Where it is a knockout, which is the best of a number by round, or it is the best of another
/// number, or the tournament looked at has no competition called `name`, as
/// `Accounts::competition_called` says.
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

/// Checks the block `name` is played in `rounds` rounds.
///
/// # Panics
///
/// Where it is not a block, or is played in another number of rounds, or the tournament looked at
/// has no competition called `name`, as `Accounts::competition_called` says.
#[then(expr = "the tournament's competition {string} is played in {int} rounds")]
async fn is_played_in(world: &mut Accounts, name: String, rounds: u64) {
    let CompetitionShape::Block { rounds: kept, .. } = world.competition_called(&name).await.shape
    else {
        panic!("{name} is not a block.");
    };
    assert_eq!(kept.count(), rounds);
}

/// Checks the block `name` goes by the tie break `code`.
///
/// # Panics
///
/// Where it is not a block, or goes by another tie break, or the tournament looked at has no
/// competition called `name`, as `Accounts::competition_called` says.
#[then(expr = "the tournament's competition {string} goes by the tie break {string}")]
async fn goes_by(world: &mut Accounts, name: String, code: String) {
    let CompetitionShape::Block { tie_break, .. } = world.competition_called(&name).await.shape
    else {
        panic!("{name} is not a block.");
    };
    assert_eq!(tie_break.code(), code);
}

/// Checks the competition `name` is played under handicap.
///
/// # Panics
///
/// Where it is not, or the tournament looked at has no competition called `name`, as
/// `Accounts::competition_called` says.
#[then(expr = "the tournament's competition {string} is played under handicap")]
async fn is_under_handicap(world: &mut Accounts, name: String) {
    assert!(world.competition_called(&name).await.rules.handicap);
}

/// Checks the competition `name` is not played under handicap.
///
/// # Panics
///
/// Where it is, or the tournament looked at has no competition called `name`, as
/// `Accounts::competition_called` says.
#[then(expr = "the tournament's competition {string} is not played under handicap")]
async fn is_not_under_handicap(world: &mut Accounts, name: String) {
    assert!(!world.competition_called(&name).await.rules.handicap);
}

/// Checks the competition `name` allows drawn results.
///
/// # Panics
///
/// Where it does not, or the tournament looked at has no competition called `name`, as
/// `Accounts::competition_called` says.
#[then(expr = "the tournament's competition {string} allows drawn results")]
async fn allows_drawn_results(world: &mut Accounts, name: String) {
    assert!(world.competition_called(&name).await.rules.draws_allowed);
}

/// Checks the competition `name` does not allow drawn results.
///
/// # Panics
///
/// Where it does, or the tournament looked at has no competition called `name`, as
/// `Accounts::competition_called` says.
#[then(expr = "the tournament's competition {string} does not allow drawn results")]
async fn does_not_allow_drawn_results(world: &mut Accounts, name: String) {
    assert!(!world.competition_called(&name).await.rules.draws_allowed);
}

/// Checks the competition `name` counts towards the world rankings.
///
/// # Panics
///
/// Where it does not, or the tournament looked at has no competition called `name`, as
/// `Accounts::competition_called` says.
#[then(expr = "the tournament's competition {string} counts towards the world rankings")]
async fn counts(world: &mut Accounts, name: String) {
    assert!(world.competition_called(&name).await.rules.world_rankings);
}

/// Checks the competition `name` does not count towards the world rankings.
///
/// # Panics
///
/// Where it does, or the tournament looked at has no competition called `name`, as
/// `Accounts::competition_called` says.
#[then(expr = "the tournament's competition {string} does not count towards the world rankings")]
async fn does_not_count(world: &mut Accounts, name: String) {
    assert!(!world.competition_called(&name).await.rules.world_rankings);
}

/// Checks the competition `name` is Advantage.
///
/// # Panics
///
/// Where it is not, or the tournament looked at has no competition called `name`, as
/// `Accounts::competition_called` says.
#[then(expr = "the tournament's competition {string} is Advantage")]
async fn is_advantage(world: &mut Accounts, name: String) {
    assert!(world.competition_called(&name).await.rules.advantage);
}

/// Checks the tournament looked at has no competitions.
///
/// # Panics
///
/// Where it has one, the scenario looks at no tournament, the application's tournaments are not
/// stood up, or nothing is kept of the tournament.
#[then(expr = "the tournament has no competitions")]
async fn no_competitions(world: &mut Accounts) {
    assert!(world.the_tournament().await.competitions().is_empty());
}

/// Where a page shows the rule last named: beside the field it is about.
///
/// # Panics
///
/// Where no rule has been named yet, or the rule last named is not about `field` alone.
pub(crate) fn about(world: &Accounts, field: &str) {
    assert!(world.rules_checked > 0, "No rule has been named yet.");
    assert_eq!(world.broken[world.rules_checked - 1].fields, vec![field]);
}

/// Checks the rule last named is about the competition's name.
///
/// # Panics
///
/// Where it is about something else, or no rule has been named yet.
#[then(expr = "that rule is about the competition's name")]
fn about_the_name(world: &mut Accounts) {
    about(world, "name");
}

/// Checks the rule last named is about what each match is the best of.
///
/// # Panics
///
/// Where it is about something else, or no rule has been named yet.
#[then(expr = "that rule is about what each match is the best of")]
fn about_the_best_of(world: &mut Accounts) {
    about(world, "bestOf");
}

/// Checks the rule last named is about the rounds.
///
/// # Panics
///
/// Where it is about something else, or no rule has been named yet.
#[then(expr = "that rule is about the rounds")]
fn about_the_rounds(world: &mut Accounts) {
    about(world, "rounds");
}

/// Checks the rule last named is about the draw.
///
/// # Panics
///
/// Where it is about something else, or no rule has been named yet.
#[then(expr = "that rule is about the draw")]
fn about_the_draw(world: &mut Accounts) {
    about(world, "draw");
}

/// Checks the rule last named is about the losers knockouts.
///
/// # Panics
///
/// Where it is about something else, or no rule has been named yet.
#[then(expr = "that rule is about the losers knockouts")]
fn about_the_losers(world: &mut Accounts) {
    about(world, "losers");
}

/// Checks the rule last named is about the knockout losers are taken from.
///
/// # Panics
///
/// Where it is about something else, or no rule has been named yet.
#[then(expr = "that rule is about the knockout losers are taken from")]
fn about_where_losers_are_taken_from(world: &mut Accounts) {
    about(world, "from");
}

/// Checks the rule last named is about the tie break.
///
/// # Panics
///
/// Where it is about something else, or no rule has been named yet.
#[then(expr = "that rule is about the tie break")]
fn about_the_tie_break(world: &mut Accounts) {
    about(world, "tieBreak");
}
