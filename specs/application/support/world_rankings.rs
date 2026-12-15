//! The steps every feature about the world rankings shares, over the world of the application's
//! features about accounts: what the stand-in for the rankings' site holds and how it answers, and
//! the players kept, read back from where anybody would read them through `KeepsWorldRankings`.
//! What the stand-in is and what keeps the players are for the infrastructure's steps to say
//! (`specs/infrastructure/support/world_ranking_site.rs`). Included by the steps of every
//! feature about the world rankings.
use std::sync::Arc;
use std::sync::atomic::Ordering;

use croquetscores_application::world_ranking_lists::WorldRankingSport;
use cucumber::{given, then};

use crate::accounts::{Accounts, KeepsWorldRankings, ListAnswer, Rankings};

/// A sport as the features name it.
///
/// # Panics
///
/// Where `name` is neither association croquet nor golf croquet.
pub fn sport_called(name: &str) -> WorldRankingSport {
    match name {
        "association croquet" => WorldRankingSport::AssociationCroquet,
        "golf croquet" => WorldRankingSport::GolfCroquet,
        _ => panic!("There is no world ranking list for {name}."),
    }
}

impl Accounts {
    /// What stands in for the world rankings' site.
    ///
    /// # Panics
    ///
    /// Where the scenario stood up no stand-in for the world rankings.
    pub fn rankings(&self) -> Arc<dyn Rankings> {
        Arc::clone(
            &self
                .world_rankings
                .rankings
                .as_ref()
                .expect("There is no fake of the world rankings.")
                .0,
        )
    }

    /// What keeps the world ranking players, as the scenarios read them back.
    ///
    /// # Panics
    ///
    /// Where the application's world ranking players are not stood up.
    pub fn world_ranking_players_kept(&self) -> Arc<dyn KeepsWorldRankings> {
        Arc::clone(
            &self
                .world_rankings
                .keeping
                .as_ref()
                .expect("The application's world ranking players are not stood up.")
                .0,
        )
    }
}

// Tying a player to one --------------------------------------------------------------------------

// The id is the one the site keeps, which is minted when the player is first kept, so it is looked
// up by the name the rankings give them: an association croquet player by their name alone, and a
// golf croquet player by their name and the country they are from, since only the two together tell
// golf croquet players apart.
/// Says the player is to be tied to the world ranking player kept as `name`, from `country` where
/// the scenario says one, when added.
///
/// # Panics
///
/// Where the application's world ranking players are not stood up, the database cannot be reached
/// or does not take the query, or the site keeps nobody, or more than one, by that name.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(
    regex = r#"^the player is to be tied to the world ranking player "([^"]*)"(?: from "([^"]*)")?$"#
)]
async fn to_be_tied_to_the_one_called(world: &mut Accounts, name: String, country: String) {
    let kept = world.world_ranking_players_kept();
    let identifiers = if country.is_empty() {
        kept.identifiers(WorldRankingSport::AssociationCroquet, &name)
            .await
    } else {
        kept.identifiers_from(&name, &country).await
    };
    let [identifier] = identifiers.as_slice() else {
        panic!("{name} is kept as {identifiers:?}, not just once.");
    };
    world.tournaments.player_said.world_ranking_player_id = Some(identifier.clone());
}

/// Ties a tournament that cannot be read to the association croquet player called `name`, in the
/// read models of the tournaments' players, beside the tournament's player already tied to them.
///
/// # Panics
///
/// Where the application's world ranking players are not stood up, the database cannot be reached
/// or does not take the change, or no tournament's player is tied to them.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the players' read models tie a tournament that cannot be read to {string}")]
async fn a_tournament_that_cannot_be_read_is_tied_to(world: &mut Accounts, name: String) {
    world
        .world_ranking_players_kept()
        .tie_an_unreadable_tournament_to(&name)
        .await;
}

// The lists ---------------------------------------------------------------------------------------

/// Has `sport`'s list name `full_name`, from England where the sport says a country.
///
/// # Panics
///
/// Where there is no stand-in for the world rankings, `sport` is not a sport with a world ranking
/// list, or the stand-in's lock on what it was told is poisoned.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(regex = r#"^the (association croquet|golf croquet) list names "([^"]*)"$"#)]
fn the_list_names(world: &mut Accounts, sport: String, full_name: String) {
    let sport = sport_called(&sport);
    // A golf croquet line says where the player is from, which a scenario that does not mind
    // leaves as England, in the three letters that sport writes it in.
    let country = (sport == WorldRankingSport::GolfCroquet).then_some("ENG");
    world.rankings().names(sport, &full_name, country);
}

/// A golf croquet player of the country the scenario says, which is how two players of one name are
/// told apart.
///
/// # Panics
///
/// Where there is no stand-in for the world rankings, or the stand-in's lock on what it was told is
/// poisoned.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(regex = r#"^the golf croquet list names "([^"]*)" from "([^"]*)"$"#)]
fn the_golf_croquet_list_names_from(world: &mut Accounts, full_name: String, country: String) {
    world
        .rankings()
        .names(WorldRankingSport::GolfCroquet, &full_name, Some(&country));
}

/// A second player of the same name, with a number of its own, which is what a list that gives one
/// name to two players is.
///
/// # Panics
///
/// As `the_list_names` does: where there is no stand-in for the world rankings, `sport` is not a
/// sport with a world ranking list, or the stand-in's lock on what it was told is poisoned.
#[given(
    regex = r#"^the (association croquet|golf croquet) list names "([^"]*)" again with another world ranking number$"#
)]
fn the_list_names_again(world: &mut Accounts, sport: String, full_name: String) {
    the_list_names(world, sport, full_name);
}

/// Has `sport`'s list name the player who was `was` as `now`.
///
/// # Panics
///
/// Where there is no stand-in for the world rankings, `sport` is not a sport with a world ranking
/// list, or the stand-in's lock on what it was told is poisoned.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(
    regex = r#"^the (association croquet|golf croquet) list names the player who was "([^"]*)" as "([^"]*)"$"#
)]
fn the_list_renames(world: &mut Accounts, sport: String, was: String, now: String) {
    world.rankings().renames(sport_called(&sport), &was, &now);
}

/// Takes `full_name` off `sport`'s list.
///
/// # Panics
///
/// Where there is no stand-in for the world rankings, `sport` is not a sport with a world ranking
/// list, or the stand-in's lock on what it was told is poisoned.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(regex = r#"^the (association croquet|golf croquet) list no longer names "([^"]*)"$"#)]
fn the_list_no_longer_names(world: &mut Accounts, sport: String, full_name: String) {
    world
        .rankings()
        .no_longer_names(sport_called(&sport), &full_name);
}

/// Adds `line` to `sport`'s list as it is written.
///
/// # Panics
///
/// Where there is no stand-in for the world rankings, `sport` is not a sport with a world ranking
/// list, or the stand-in's lock on what it was told is poisoned.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(regex = r#"^the (association croquet|golf croquet) list has the line "([^"]*)"$"#)]
fn the_list_has_the_line(world: &mut Accounts, sport: String, line: String) {
    world.rankings().has(sport_called(&sport), line.as_bytes());
}

/// Adds an empty line to `sport`'s list.
///
/// # Panics
///
/// Where there is no stand-in for the world rankings, `sport` is not a sport with a world ranking
/// list, or the stand-in's lock on what it was told is poisoned.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(regex = r"^the (association croquet|golf croquet) list has an empty line$")]
fn the_list_has_an_empty_line(world: &mut Accounts, sport: String) {
    world.rankings().has(sport_called(&sport), b"");
}

/// Nothing like either sport's lines, so that it is refused whichever list it is on.
///
/// # Panics
///
/// Where there is no stand-in for the world rankings, `sport` is not a sport with a world ranking
/// list, or the stand-in's lock on what it was told is poisoned.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(regex = r"^the (association croquet|golf croquet) list has a line that cannot be read$")]
fn the_list_has_a_line_that_cannot_be_read(world: &mut Accounts, sport: String) {
    world
        .rankings()
        .has(sport_called(&sport), b"not a line of the list");
}

/// A whole golf croquet line, with its surname spelled in Latin-1, as a list saved in the wrong
/// encoding would spell it: "Méndez", whose é is one byte that UTF-8 never begins a character with.
///
/// # Panics
///
/// Where there is no stand-in for the world rankings, `sport` is not a sport with a world ranking
/// list, or the stand-in's lock on what it was told is poisoned.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(regex = r"^the (association croquet|golf croquet) list has a line that is not UTF-8$")]
fn the_list_has_a_line_that_is_not_utf8(world: &mut Accounts, sport: String) {
    let line: Vec<u8> = "1,Méndez,Ana,Ana,f,ESP,ESP,,1300,1300,,,,,0,0,0"
        .chars()
        .map(|character| u8::try_from(u32::from(character)).expect("a Latin-1 character"))
        .collect();
    world.rankings().has(sport_called(&sport), &line);
}

/// Empties `sport`'s list.
///
/// # Panics
///
/// Where there is no stand-in for the world rankings, `sport` is not a sport with a world ranking
/// list, or the stand-in's lock on what it was told is poisoned.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(regex = r"^the (association croquet|golf croquet) list is empty$")]
fn the_list_is_empty(world: &mut Accounts, sport: String) {
    world.rankings().empties(sport_called(&sport));
}

/// Has the world rankings answer `sport`'s list with a failure.
///
/// # Panics
///
/// Where there is no stand-in for the world rankings, `sport` is not a sport with a world ranking
/// list, or the stand-in's lock on what it was told is poisoned.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(
    regex = r"^the world rankings answer the (association croquet|golf croquet) list with a failure$"
)]
fn the_rankings_answer_with_a_failure(world: &mut Accounts, sport: String) {
    world
        .rankings()
        .answers(sport_called(&sport), ListAnswer::Failure);
}

/// As it was before a scenario had it answer with a failure.
///
/// # Panics
///
/// Where there is no stand-in for the world rankings, `sport` is not a sport with a world ranking
/// list, or the stand-in's lock on what it was told is poisoned.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(
    regex = r"^the world rankings answer the (association croquet|golf croquet) list with the list$"
)]
fn the_rankings_answer_with_the_list(world: &mut Accounts, sport: String) {
    world
        .rankings()
        .answers(sport_called(&sport), ListAnswer::List);
}

/// Has the world rankings answer `sport`'s list only after the reading has stopped waiting.
///
/// # Panics
///
/// Where there is no stand-in for the world rankings, `sport` is not a sport with a world ranking
/// list, or the stand-in's lock on what it was told is poisoned.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(
    regex = r"^the world rankings answer the (association croquet|golf croquet) list only after the reading has stopped waiting$"
)]
fn the_rankings_answer_late(world: &mut Accounts, sport: String) {
    world
        .rankings()
        .answers(sport_called(&sport), ListAnswer::Late);
}

// Nothing listening is as unreachable as a site gets.
/// Stops the stand-in for the world rankings listening.
///
/// # Panics
///
/// Where there is no stand-in for the world rankings.
#[given(expr = "the world rankings cannot be reached")]
fn the_rankings_cannot_be_reached(world: &mut Accounts) {
    world.rankings().cannot_be_reached();
}

// Read from the stand-in rather than from the reading in front of it, because what is asked is
// whether the site was asked anything at all.
/// Checks nothing was asked of the stand-in for the world rankings.
///
/// # Panics
///
/// Where something was, there is no stand-in for the world rankings, or its lock on what it was
/// told is poisoned.
#[then(expr = "nothing was asked of the world rankings")]
fn nothing_was_asked(world: &mut Accounts) {
    assert_eq!(world.rankings().asked(), Vec::<String>::new());
}

// Read from the stand-in, as above, and by the path the list is served at, since another sport's
// list is served at another.
/// Checks `sport`'s list was not asked for.
///
/// # Panics
///
/// Where it was, there is no stand-in for the world rankings, `sport` is not a sport with a world
/// ranking list, or the stand-in's lock on what it was told is poisoned.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r"^the (association croquet|golf croquet) list was not asked for$")]
fn the_list_was_not_asked_for(world: &mut Accounts, sport: String) {
    let rankings = world.rankings();
    let path = rankings.path_of(sport_called(&sport));
    assert!(
        !rankings.asked().contains(&path),
        "Asked for {:?}.",
        rankings.asked()
    );
}

/// Checks `sport`'s list was asked for once, by the path it is served at.
///
/// # Panics
///
/// Where it was asked for another number of times, there is no stand-in for the world rankings,
/// `sport` is not a sport with a world ranking list, or the stand-in's lock on what it was told is
/// poisoned.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r"^the (association croquet|golf croquet) list was asked for once$")]
fn the_list_was_asked_for_once(world: &mut Accounts, sport: String) {
    let rankings = world.rankings();
    let path = rankings.path_of(sport_called(&sport));
    let asked = rankings.asked();
    assert_eq!(
        asked.iter().filter(|each| **each == path).count(),
        1,
        "Asked for {asked:?}."
    );
}

/// The reading failing as the site itself fails, which is not a list refused.
#[given(expr = "the reading of the rankings' lists breaks")]
fn the_reading_breaks(world: &mut Accounts) {
    world
        .world_rankings
        .reading_broken
        .store(true, Ordering::SeqCst);
}

#[given(expr = "the reading of the rankings' lists is mended")]
fn the_reading_is_mended(world: &mut Accounts) {
    world
        .world_rankings
        .reading_broken
        .store(false, Ordering::SeqCst);
}

// The players kept ---------------------------------------------------------------------------------

/// Checks a player called `name` is kept among `sport`'s players.
///
/// # Panics
///
/// Where none is, or the application's world ranking players are not stood up, `sport` is not a
/// sport with a world ranking list, or the database they are kept in cannot be reached or does not
/// take the query.
#[then(regex = r#"^"([^"]*)" is kept among the (association croquet|golf croquet) players$"#)]
async fn is_kept(world: &mut Accounts, name: String, sport: String) {
    let kept = world
        .world_ranking_players_kept()
        .names_kept(sport_called(&sport))
        .await;
    assert!(kept.contains(&name), "Kept {kept:?}.");
}

/// Checks no player called `name` is kept among `sport`'s players.
///
/// # Panics
///
/// Where one is, or the application's world ranking players are not stood up, `sport` is not a
/// sport with a world ranking list, or the database they are kept in cannot be reached or does not
/// take the query.
#[then(regex = r#"^"([^"]*)" is not kept among the (association croquet|golf croquet) players$"#)]
async fn is_not_kept(world: &mut Accounts, name: String, sport: String) {
    let kept = world
        .world_ranking_players_kept()
        .names_kept(sport_called(&sport))
        .await;
    assert!(!kept.contains(&name), "Kept {kept:?}.");
}

/// Checks the player of `sport` called `name` is kept and archived.
///
/// # Panics
///
/// Where they are not archived or not kept, or the application's world ranking players are not
/// stood up, `sport` is not a sport with a world ranking list, or the database they are kept in
/// cannot be reached or does not take the query.
#[then(regex = r#"^"([^"]*)" is archived among the (association croquet|golf croquet) players$"#)]
async fn is_archived(world: &mut Accounts, name: String, sport: String) {
    let archived = world
        .world_ranking_players_kept()
        .archived(sport_called(&sport), &name)
        .await;
    assert_eq!(archived, Some(true));
}

// A player not kept at all is neither archived nor not archived.
/// Checks the player of `sport` called `name` is kept and not archived.
///
/// # Panics
///
/// Where they are archived or not kept, or the application's world ranking players are not stood
/// up, `sport` is not a sport with a world ranking list, or the database they are kept in cannot be
/// reached or does not take the query.
#[then(
    regex = r#"^"([^"]*)" is not archived among the (association croquet|golf croquet) players$"#
)]
async fn is_not_archived(world: &mut Accounts, name: String, sport: String) {
    let archived = world
        .world_ranking_players_kept()
        .archived(sport_called(&sport), &name)
        .await;
    assert_eq!(archived, Some(false));
}

/// Checks `count` players of `sport` are kept.
///
/// # Panics
///
/// Where another number are kept, or the application's world ranking players are not stood up,
/// `sport` is not a sport with a world ranking list, or the database they are kept in cannot be
/// reached or does not take the query.
#[then(regex = r"^(\d+) (association croquet|golf croquet) players? (?:is|are) kept$")]
async fn so_many_are_kept(world: &mut Accounts, count: usize, sport: String) {
    let kept = world
        .world_ranking_players_kept()
        .names_kept(sport_called(&sport))
        .await;
    assert_eq!(kept.len(), count, "Kept {kept:?}.");
}
