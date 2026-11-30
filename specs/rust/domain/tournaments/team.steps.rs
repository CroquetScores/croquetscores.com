// The steps of team.feature, carried out against rust/crates/domain/src/tournaments/team.rs. Not a
// harness of cargo's: cucumber reads the feature and calls these, and there are no tests besides
// (AI.md section 1).
use croquetscores_domain::common::slug::Slug;
use croquetscores_domain::tournaments::team::{Team, TeamDetails, TeamError};
use croquetscores_domain::tournaments::team_id::TeamId;
use croquetscores_domain::tournaments::team_player::{TeamPlayer, TeamPlayerDetails};
use croquetscores_domain::tournaments::team_player_id::TeamPlayerId;
use cucumber::{World, given, then, when};
use unicode_normalization::UnicodeNormalization;

#[path = "../support/unescape.rs"]
mod unescape;
use unescape::unescape;

const A_NAME: &str = "Australia";
const AN_ORDER: f64 = 10_000.0;

// What a team's tests are called by where the scenario says nothing: the first three letters of
// its name, in capitals.
fn short_name_for(name: &str) -> String {
    name.chars().take(3).collect::<String>().to_uppercase()
}

#[derive(Debug, Default, World)]
struct Teams {
    team: Option<Team>,
    before: Option<Team>,
    other: Option<Team>,
    same: Option<bool>,
    // Whether the tournament says the team plays in a test.
    in_a_test: bool,
    // What the scenario says the next team is to be, where it says so one thing at a time.
    to_be_named: Option<String>,
    to_be_known_for_short_as: Option<String>,
    to_fly: Option<String>,
    to_be_in_the_order: Option<f64>,
    // How many of the team's players the scenario has named by their place.
    players_named: usize,
    refusal: Option<TeamError>,
}

// What a team is made of, where the scenario says something of it.
#[derive(Default)]
struct Said<'a> {
    name: Option<&'a str>,
    short_name: Option<&'a str>,
    flag: Option<&'a str>,
}

fn make(id: TeamId, said: &Said<'_>, order: f64) -> Result<Team, TeamError> {
    let name = said.name.unwrap_or(A_NAME);
    let short_name = said
        .short_name
        .map_or_else(|| short_name_for(name), str::to_owned);
    Team::from(
        id,
        &TeamDetails {
            name,
            short_name: &short_name,
            flag: said.flag,
        },
        Slug::read("a-team").expect("a slug"),
        order,
    )
}

impl Teams {
    fn team(&self) -> &Team {
        self.team
            .as_ref()
            .unwrap_or_else(|| panic!("no team was made: {:?}", self.refusal))
    }

    fn try_to_make(&mut self, made: Result<Team, TeamError>) {
        match made {
            Ok(team) => self.team = Some(team),
            Err(refusal) => self.refusal = Some(refusal),
        }
    }

    // Changing a team may be refused, and the scenario says whether it expects that, so a refusal
    // is kept rather than raised.
    fn try_to_change(&mut self, changing: impl FnOnce(&Team) -> Result<Team, TeamError>) {
        let team = self.team().clone();
        let changed = changing(&team);
        self.before = Some(team);
        self.try_to_make(changed);
    }
}

// A team's details as they are, with what the scenario changes.
fn details_changed<'a>(
    team: &'a Team,
    name: Option<&'a str>,
    short_name: Option<&'a str>,
    flag: Option<&'a str>,
) -> TeamDetails<'a> {
    TeamDetails {
        name: name.unwrap_or_else(|| team.name().as_str()),
        short_name: short_name.unwrap_or_else(|| team.short_name().as_str()),
        flag: flag.or_else(|| team.flag().map(|flag| flag.name())),
    }
}

#[given(expr = "a team named {string}")]
fn a_team_named(world: &mut Teams, name: String) {
    let name = unescape(&name);
    let said = Said {
        name: Some(&name),
        ..Said::default()
    };
    world.team = Some(make(TeamId::mint(), &said, AN_ORDER).expect("a team"));
}

#[given(expr = "a team named {string} known for short as {string}")]
fn a_team_named_known_for_short_as(world: &mut Teams, name: String, short_name: String) {
    let (name, short_name) = (unescape(&name), unescape(&short_name));
    let said = Said {
        name: Some(&name),
        short_name: Some(&short_name),
        ..Said::default()
    };
    world.team = Some(make(TeamId::mint(), &said, AN_ORDER).expect("a team"));
}

#[given(expr = "a team named {string} in the order {int}")]
fn a_team_named_in_the_order(world: &mut Teams, name: String, order: f64) {
    let name = unescape(&name);
    let said = Said {
        name: Some(&name),
        ..Said::default()
    };
    world.team = Some(make(TeamId::mint(), &said, order).expect("a team"));
}

#[given(expr = "a team named {string} that is archived")]
fn a_team_named_that_is_archived(world: &mut Teams, name: String) {
    let name = unescape(&name);
    let said = Said {
        name: Some(&name),
        ..Said::default()
    };
    let team = make(TeamId::mint(), &said, AN_ORDER).expect("a team");
    world.team = Some(team.archive(false).expect("an archived team"));
}

#[given(expr = "the player {string} is one of the team's")]
fn the_player_is_one_of_the_teams(world: &mut Teams, name: String) {
    let player = TeamPlayer::from(
        TeamPlayerId::mint(),
        &TeamPlayerDetails {
            name: &unescape(&name),
            world_ranking_name: None,
        },
        Slug::read("a-player").expect("a slug"),
        AN_ORDER,
    )
    .expect("a team player");
    world.team = Some(world.team().with_player(player));
}

fn a_team_player(name: &str, order: f64, archived: bool) -> TeamPlayer {
    let player = TeamPlayer::from(
        TeamPlayerId::mint(),
        &TeamPlayerDetails {
            name: &unescape(name),
            world_ranking_name: None,
        },
        Slug::read("a-player").expect("a slug"),
        order,
    )
    .expect("a team player");
    if archived {
        player.archive(false).expect("an archived player")
    } else {
        player
    }
}

#[given(expr = "the player {string} is one of the team's in the order {int}")]
fn the_player_is_one_of_the_teams_in_the_order(world: &mut Teams, name: String, order: f64) {
    world.team = Some(world.team().with_player(a_team_player(&name, order, false)));
}

#[given(expr = "the player {string} who is archived is one of the team's in the order {int}")]
fn the_archived_player_is_one_of_the_teams_in_the_order(
    world: &mut Teams,
    name: String,
    order: f64,
) {
    world.team = Some(world.team().with_player(a_team_player(&name, order, true)));
}

#[given(expr = "another team with the same id named {string}")]
fn another_team_with_the_same_id(world: &mut Teams, name: String) {
    let name = unescape(&name);
    let said = Said {
        name: Some(&name),
        ..Said::default()
    };
    let id = world.team().id().clone();
    world.other = Some(make(id, &said, AN_ORDER).expect("a team"));
}

#[given(expr = "another team named {string}")]
fn another_team_named(world: &mut Teams, name: String) {
    let name = unescape(&name);
    let said = Said {
        name: Some(&name),
        ..Said::default()
    };
    world.other = Some(make(TeamId::mint(), &said, AN_ORDER).expect("a team"));
}

#[given("the tournament says the team is in a test")]
fn the_tournament_says_the_team_is_in_a_test(world: &mut Teams) {
    world.in_a_test = true;
}

#[given("the tournament says the team is in no test")]
fn the_tournament_says_the_team_is_in_no_test(world: &mut Teams) {
    world.in_a_test = false;
}

#[given(expr = "the team is to be named {string}")]
fn the_team_is_to_be_named(world: &mut Teams, name: String) {
    world.to_be_named = Some(unescape(&name));
}

#[given(expr = "the team is to be known for short as {string}")]
fn the_team_is_to_be_known_for_short_as(world: &mut Teams, short_name: String) {
    world.to_be_known_for_short_as = Some(unescape(&short_name));
}

#[given(expr = "the team is to fly the flag {string}")]
fn the_team_is_to_fly_the_flag(world: &mut Teams, flag: String) {
    world.to_fly = Some(flag);
}

#[given(expr = "the team is to be in the order {float}")]
fn the_team_is_to_be_in_the_order(world: &mut Teams, order: f64) {
    world.to_be_in_the_order = Some(order);
}

#[when("the team is made")]
fn the_team_is_made(world: &mut Teams) {
    let said = Said {
        name: world.to_be_named.as_deref(),
        short_name: world.to_be_known_for_short_as.as_deref(),
        flag: world.to_fly.as_deref(),
    };
    let made = make(
        TeamId::mint(),
        &said,
        world.to_be_in_the_order.unwrap_or(AN_ORDER),
    );
    world.try_to_make(made);
}

#[when(expr = "a team named {string} is made")]
fn a_team_named_is_made(world: &mut Teams, name: String) {
    let name = unescape(&name);
    let made = make(
        TeamId::mint(),
        &Said {
            name: Some(&name),
            ..Said::default()
        },
        AN_ORDER,
    );
    world.try_to_make(made);
}

#[when(expr = "a team known for short as {string} is made")]
fn a_team_known_for_short_as_is_made(world: &mut Teams, short_name: String) {
    let short_name = unescape(&short_name);
    let made = make(
        TeamId::mint(),
        &Said {
            short_name: Some(&short_name),
            ..Said::default()
        },
        AN_ORDER,
    );
    world.try_to_make(made);
}

#[when(expr = "a team named {string} known for short as {string} is made")]
fn a_team_named_known_for_short_as_is_made(world: &mut Teams, name: String, short_name: String) {
    let (name, short_name) = (unescape(&name), unescape(&short_name));
    let made = make(
        TeamId::mint(),
        &Said {
            name: Some(&name),
            short_name: Some(&short_name),
            ..Said::default()
        },
        AN_ORDER,
    );
    world.try_to_make(made);
}

// Each accent typed after its letter, which is how some keyboards type it.
#[when(
    expr = "a team named {string} known for short as {string} is made with each accent typed after its letter"
)]
fn a_team_is_made_with_each_accent_typed_after_its_letter(
    world: &mut Teams,
    name: String,
    short_name: String,
) {
    let name: String = unescape(&name).nfd().collect();
    let short_name: String = unescape(&short_name).nfd().collect();
    let made = make(
        TeamId::mint(),
        &Said {
            name: Some(&name),
            short_name: Some(&short_name),
            ..Said::default()
        },
        AN_ORDER,
    );
    world.try_to_make(made);
}

#[when(expr = "a team flying the flag {string} is made")]
fn a_team_flying_the_flag_is_made(world: &mut Teams, flag: String) {
    let made = make(
        TeamId::mint(),
        &Said {
            flag: Some(&flag),
            ..Said::default()
        },
        AN_ORDER,
    );
    world.try_to_make(made);
}

#[when("a team flying no flag is made")]
fn a_team_flying_no_flag_is_made(world: &mut Teams) {
    let made = make(TeamId::mint(), &Said::default(), AN_ORDER);
    world.try_to_make(made);
}

#[when(expr = "a team in the order {float} is made")]
fn a_team_in_the_order_is_made(world: &mut Teams, order: f64) {
    let made = make(TeamId::mint(), &Said::default(), order);
    world.try_to_make(made);
}

// The team's player, said again with another name, as the tournament gives a team a player that
// was changed.
#[when(expr = "the team's player {string} is given the name {string}")]
fn the_teams_player_is_given_the_name(world: &mut Teams, name: String, renamed: String) {
    let team = world.team().clone();
    let player = team
        .players()
        .into_iter()
        .find(|player| player.name().as_str() == unescape(&name))
        .expect("the team has no such player")
        .clone();
    let changed = player
        .update(&TeamPlayerDetails {
            name: &unescape(&renamed),
            world_ranking_name: None,
        })
        .expect("an updated player");
    world.team = Some(team.with_player(changed));
}

#[when(expr = "the team is given the order {int}")]
fn the_team_is_given_the_order(world: &mut Teams, order: f64) {
    world.try_to_change(|team| team.with_order(order));
}

#[when(expr = "the team is updated to be called {string}")]
fn the_team_is_updated_to_be_called(world: &mut Teams, name: String) {
    let name = unescape(&name);
    world.try_to_change(|team| team.update(&details_changed(team, Some(&name), None, None)));
}

#[when(expr = "the team is updated to be known for short as {string}")]
fn the_team_is_updated_to_be_known_for_short_as(world: &mut Teams, short_name: String) {
    let short_name = unescape(&short_name);
    world.try_to_change(|team| team.update(&details_changed(team, None, Some(&short_name), None)));
}

#[when(expr = "the team is updated to fly the flag {string}")]
fn the_team_is_updated_to_fly_the_flag(world: &mut Teams, flag: String) {
    world.try_to_change(|team| team.update(&details_changed(team, None, None, Some(&flag))));
}

#[when("the tournament archives the team")]
fn the_tournament_archives_the_team(world: &mut Teams) {
    let in_a_test = world.in_a_test;
    world.try_to_change(|team| team.archive(in_a_test));
}

#[when("the tournament restores the team")]
fn the_tournament_restores_the_team(world: &mut Teams) {
    world.try_to_change(|team| Ok(team.restore()));
}

#[when("the tournament asks whether the team can be moved")]
fn the_tournament_asks_whether_the_team_can_be_moved(world: &mut Teams) {
    world.try_to_change(|team| team.ensure_movable().map(|()| team.clone()));
}

#[when("the tournament asks whether the team's players can be changed")]
fn the_tournament_asks_whether_the_teams_players_can_be_changed(world: &mut Teams) {
    world.try_to_change(|team| team.ensure_in_use().map(|()| team.clone()));
}

#[when("the teams are compared")]
fn the_teams_are_compared(world: &mut Teams) {
    let other = world.other.as_ref().expect("no other team was made");
    world.same = Some(world.team() == other);
}

#[then(expr = "the team's name is {string}")]
fn the_teams_name_is(world: &mut Teams, name: String) {
    assert_eq!(world.team().name().as_str(), unescape(&name));
}

#[then(expr = "the team's short name is {string}")]
fn the_teams_short_name_is(world: &mut Teams, short_name: String) {
    assert_eq!(world.team().short_name().as_str(), unescape(&short_name));
}

#[then(expr = "the team flies the flag {string}")]
fn the_team_flies_the_flag(world: &mut Teams, flag: String) {
    assert_eq!(
        world.team().flag().map(|flag| flag.name()),
        Some(flag.as_str())
    );
}

#[then("the team flies no flag")]
fn the_team_flies_no_flag(world: &mut Teams) {
    assert!(world.team().flag().is_none());
}

#[then("the team has no players")]
fn the_team_has_no_players(world: &mut Teams) {
    assert!(world.team().players().is_empty());
}

#[then(expr = "the team has the player {string}")]
fn the_team_has_the_player(world: &mut Teams, name: String) {
    let names: Vec<String> = world
        .team()
        .players()
        .iter()
        .map(|player| player.name().to_string())
        .collect();
    assert!(names.contains(&unescape(&name)), "it has {names:?}");
}

fn player_at(world: &mut Teams, place: usize, name: &str) {
    let players = world.team().players();
    let found = players.get(place).map(|player| player.name().to_string());
    assert_eq!(found.as_deref(), Some(name));
    world.players_named = place + 1;
}

#[then(expr = "the team's first player is {string}")]
fn the_teams_first_player_is(world: &mut Teams, name: String) {
    player_at(world, 0, &unescape(&name));
}

#[then(expr = "the team's second player is {string}")]
fn the_teams_second_player_is(world: &mut Teams, name: String) {
    player_at(world, 1, &unescape(&name));
}

#[then(expr = "the team's third player is {string}")]
fn the_teams_third_player_is(world: &mut Teams, name: String) {
    player_at(world, 2, &unescape(&name));
}

#[then("there are no more players")]
fn there_are_no_more_players(world: &mut Teams) {
    assert_eq!(world.team().players().len(), world.players_named);
}

#[then(expr = "the team's slug is {string}")]
fn the_teams_slug_is(world: &mut Teams, slug: String) {
    assert_eq!(world.team().slug().as_str(), slug);
}

#[then("the team is archived")]
fn the_team_is_archived(world: &mut Teams) {
    assert!(world.team().archived());
}

#[then("the team is not archived")]
fn the_team_is_not_archived(world: &mut Teams) {
    assert!(!world.team().archived());
}

#[then(expr = "the team's order is {int}")]
fn the_teams_order_is(world: &mut Teams, order: i64) {
    assert_eq!(world.team().order(), order);
}

#[then("the team is the same team it was")]
fn the_team_is_the_same_team_it_was(world: &mut Teams) {
    let before = world.before.as_ref().expect("the team was not changed");
    assert_eq!(world.team(), before);
}

#[then("they are the same team")]
fn they_are_the_same_team(world: &mut Teams) {
    assert_eq!(world.same, Some(true));
}

#[then("they are different teams")]
fn they_are_different_teams(world: &mut Teams) {
    assert_eq!(world.same, Some(false));
}

#[then("it is not refused")]
fn it_is_not_refused(world: &mut Teams) {
    assert_eq!(world.refusal, None);
}

#[then(expr = "it is refused for breaking {string}")]
fn it_is_refused_for_breaking(world: &mut Teams, code: String) {
    let refusal = world.refusal.as_ref().expect("it was not refused");
    assert_eq!(refusal.code(), code);
}

fn main() {
    // Run to the end and say what happened, and fail when a step has no
    // definition, since a scenario that quietly did nothing would read as one
    // that passed.
    futures::executor::block_on(Teams::cucumber().fail_on_skipped().run_and_exit(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../specs/rust/domain/tournaments/team.feature"
    )));
}
