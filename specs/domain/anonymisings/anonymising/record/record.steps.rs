//! The steps of recording an anonymising, carried out against
//! `src/crates/domain/src/anonymisings/anonymising.rs`. Not a harness of cargo's: cucumber reads
//! the feature and calls these, and there are no tests besides (`AI.md` section 1).
#[path = "../../../support/aggregate_steps.rs"]
#[expect(
    dead_code,
    reason = "nothing is asked of an anonymising once it is recorded, so what asks goes unused"
)]
mod aggregate_steps;
use std::str::FromStr;

use croquetscores_domain::anonymisings::anonymising::{
    AnonymisedChoice, AnonymisedWriting, Anonymising, AnonymisingId, AnonymisingState,
};
use croquetscores_domain::events::Event;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::tournaments::commentary::CommentaryId;
use croquetscores_domain::tournaments::manager_note::ManagerNoteId;
use croquetscores_domain::tournaments::team::TeamId;
use croquetscores_domain::tournaments::team_player::TeamPlayerId;
use croquetscores_domain::tournaments::tournament::TournamentId;
use croquetscores_domain::tournaments::tournament_player::TournamentPlayerId;
use cucumber::{World, given, then, when};

use aggregate_steps::{Rebuildable, Scenario};

impl Rebuildable for AnonymisingState {
    const CALLED: &'static str = "anonymising";

    /// The anonymising `stream` makes, or the code of what refused it.
    ///
    /// # Errors
    ///
    /// The code of what refused it, where the stream does not make an anonymising.
    fn from_stream(id: AnonymisingId, stream: &[Event]) -> Result<Anonymising, String> {
        Anonymising::from_stream(id, stream).map_err(|refusal| refusal.code().to_owned())
    }
}

/// What a scenario says of an anonymising and its stream, and the anonymising it makes.
#[derive(Debug, Default, World)]
struct Anonymisings {
    /// Who asks and when, the id it is recorded as, its stream, and the anonymising.
    scenario: Scenario<AnonymisingState>,
    /// The players the scenario chose, in the order it chose them.
    players: Vec<AnonymisedChoice>,
    /// The commentaries and notes the scenario chose to have the name taken out of.
    writing: AnonymisedWriting,
}

impl Anonymisings {
    /// The anonymising the scenario recorded or rebuilt.
    ///
    /// # Panics
    ///
    /// Where there is none.
    fn anonymising(&self) -> &Anonymising {
        self.scenario.made()
    }

    /// The anonymising of the players chosen, recorded with `comment`.
    ///
    /// # Panics
    ///
    /// Where the scenario named no account or no moment.
    fn recorded(&mut self, comment: &str) -> Anonymising {
        let id = self.scenario.id();
        Anonymising::recording(
            id,
            &self.players,
            &self.writing,
            &written(comment),
            &self.scenario.by(),
            self.scenario.at(),
        )
    }
}

// A feature's text cannot hold a line break, so a comment of more than one line says each as `\n`.
fn written(said: &str) -> String {
    said.replace("\\n", "\n")
}

aggregate_steps::asking_steps!(Anonymisings);

/// Names the id the anonymising is recorded as.
///
/// # Panics
///
/// Where `written` is not an anonymising's id.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the anonymising id {string}")]
fn the_anonymising_id(world: &mut Anonymisings, written: String) {
    world.scenario.id = Some(AnonymisingId::from_str(&written).expect("an anonymising id"));
}

/// Chooses a tournament's own player.
///
/// # Panics
///
/// Where `player` or `tournament` is not the id of one.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the player {string} of the tournament {string} is to be anonymised")]
fn the_player_of_the_tournament_is_to_be_anonymised(
    world: &mut Anonymisings,
    player: String,
    tournament: String,
) {
    world.players.push(AnonymisedChoice::OfTournament {
        tournament: TournamentId::from_str(&tournament).expect("a tournament id"),
        player: TournamentPlayerId::from_str(&player).expect("a player id"),
    });
}

/// Chooses a player of one of a tournament's teams.
///
/// # Panics
///
/// Where `player`, `team` or `tournament` is not the id of one.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(
    expr = "the player {string} of the team {string} of the tournament {string} is to be anonymised"
)]
fn the_player_of_the_team_is_to_be_anonymised(
    world: &mut Anonymisings,
    player: String,
    team: String,
    tournament: String,
) {
    world.players.push(AnonymisedChoice::OfTeam {
        tournament: TournamentId::from_str(&tournament).expect("a tournament id"),
        team: TeamId::from_str(&team).expect("a team id"),
        player: TeamPlayerId::from_str(&player).expect("a team player id"),
    });
}

/// Keeps in the stream the anonymising being recorded with `comment`.
///
/// # Panics
///
/// As `recorded` says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the anonymising was recorded with the comment {string}")]
fn the_anonymising_was_recorded(world: &mut Anonymisings, comment: String) {
    let mut anonymising = world.recorded(&comment);
    world.scenario.stream.extend(anonymising.hand_over());
}

/// Records the anonymising with `comment`.
///
/// # Panics
///
/// As `recorded` says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "the anonymising is recorded with the comment {string}")]
fn the_anonymising_is_recorded(world: &mut Anonymisings, comment: String) {
    let made = world.recorded(&comment);
    world.scenario.keep(Ok(made));
}

/// Rebuilds the anonymising from its stream, keeping what refuses it.
///
/// # Panics
///
/// As `Scenario::rebuilt` says.
#[when("the anonymising is rebuilt from its stream")]
fn the_anonymising_is_rebuilt_from_its_stream(world: &mut Anonymisings) {
    let made = world.scenario.rebuilt();
    world.scenario.keep(made);
}

/// Checks the anonymising has recorded `count` events.
///
/// # Panics
///
/// Where there is no anonymising, or it has recorded some other number of events.
#[then(expr = "it has recorded {int} event(s)")]
fn it_has_recorded_events(world: &mut Anonymisings, count: usize) {
    assert_eq!(world.anonymising().recorded().len(), count);
}

/// Checks the first thing the anonymising recorded is players being anonymised.
///
/// # Panics
///
/// Where there is no anonymising, or the first thing it recorded is something else.
#[then("the first thing it recorded is players being anonymised")]
fn the_first_thing_it_recorded_is_players_being_anonymised(world: &mut Anonymisings) {
    world
        .scenario
        .first_recorded_is(|event| matches!(event, Event::PlayersAnonymised(_)));
}

/// Checks the first thing the anonymising recorded was caused by the account `id`.
///
/// # Panics
///
/// Where there is no anonymising, or the first thing it recorded was caused by another.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the first thing it recorded was caused by {string}")]
fn the_first_thing_it_recorded_was_caused_by(world: &mut Anonymisings, id: String) {
    world
        .scenario
        .first_recorded_is(|event| event.created_by() == Some(id.as_str()));
}

/// Checks the first thing the anonymising recorded happened `count` milliseconds after the start
/// of 1970.
///
/// # Panics
///
/// Where there is no anonymising, or the first thing it recorded happened at another moment, or
/// `count` milliseconds is further from the start of 1970 than a moment can be.
#[then(expr = "the first thing it recorded happened {int} milliseconds after the start of 1970")]
fn the_first_thing_it_recorded_happened(world: &mut Anonymisings, count: i64) {
    let moment = ReadOnlyDate::from_millis(count)
        .expect("a moment")
        .to_iso_string();
    world.scenario.first_recorded_is(
        |event| matches!(event, Event::PlayersAnonymised(said) if said.occurred_at == moment),
    );
}

/// Checks the anonymising is known by `id`.
///
/// # Panics
///
/// Where there is no anonymising, or it is known by another.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the anonymising is known by {string}")]
fn the_anonymising_is_known_by(world: &mut Anonymisings, id: String) {
    assert_eq!(world.anonymising().id().value(), id);
}

/// Checks the anonymising's comment is `comment`, exactly.
///
/// # Panics
///
/// Where there is no anonymising, or its comment is anything else.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the anonymising's comment is {string}")]
fn the_anonymisings_comment_is(world: &mut Anonymisings, comment: String) {
    assert_eq!(world.anonymising().comment(), written(&comment));
}

/// Checks the anonymising was recorded by the account `id`.
///
/// # Panics
///
/// Where there is no anonymising, or another account recorded it.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the anonymising was recorded by {string}")]
fn the_anonymising_was_recorded_by(world: &mut Anonymisings, id: String) {
    assert_eq!(world.anonymising().recorded_by().value(), id);
}

/// Checks the anonymising names a tournament's own player.
///
/// # Panics
///
/// Where there is no anonymising, or it names no such player.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the anonymising names the player {string} of the tournament {string}")]
fn the_anonymising_names_the_player_of_the_tournament(
    world: &mut Anonymisings,
    player: String,
    tournament: String,
) {
    let players = world.anonymising().players();
    assert!(
        players.iter().any(|chosen| chosen.team().is_none()
            && chosen.tournament().value() == tournament
            && chosen.player() == player),
        "{players:?}"
    );
}

/// Checks the anonymising names a player of one of a tournament's teams.
///
/// # Panics
///
/// Where there is no anonymising, or it names no such player.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(
    expr = "the anonymising names the player {string} of the team {string} of the tournament {string}"
)]
fn the_anonymising_names_the_player_of_the_team(
    world: &mut Anonymisings,
    player: String,
    team: String,
    tournament: String,
) {
    let players = world.anonymising().players();
    assert!(
        players.iter().any(
            |chosen| chosen.team().is_some_and(|kept| kept.value() == team)
                && chosen.tournament().value() == tournament
                && chosen.player() == player
        ),
        "{players:?}"
    );
}

/// Checks the anonymising's second player is `player`.
///
/// # Panics
///
/// Where there is no anonymising, or its second player is another, or it has fewer than two.
#[then(expr = "the anonymising's second player is {string}")]
fn the_anonymisings_second_player_is(world: &mut Anonymisings, player: String) {
    assert_eq!(
        world
            .anonymising()
            .players()
            .get(1)
            .map(AnonymisedChoice::player),
        Some(player)
    );
}

fn main() {
    // Run to the end and say what happened, and fail when a step has no definition, since a
    // scenario that quietly did nothing would read as one that passed.
    let features = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../specs/domain/anonymisings/anonymising/record"
    );
    futures::executor::block_on(
        Anonymisings::cucumber()
            .fail_on_skipped()
            .run_and_exit(features),
    );
}

/// Chooses the commentary `id` to have the name taken out of it.
///
/// # Panics
///
/// Where `id` is not a commentary's.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the commentary {string} is to have the name taken out")]
fn the_commentary_is_chosen(world: &mut Anonymisings, id: String) {
    world
        .writing
        .commentaries
        .push(CommentaryId::from_str(&id).expect("a commentary's id"));
}

/// Chooses the note `id` to have the name taken out of it.
///
/// # Panics
///
/// Where `id` is not a note's.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the note {string} is to have the name taken out")]
fn the_note_is_chosen(world: &mut Anonymisings, id: String) {
    world
        .writing
        .notes
        .push(ManagerNoteId::from_str(&id).expect("a note's id"));
}

/// Checks the second thing the anonymising recorded is the writing chosen being anonymised.
///
/// # Panics
///
/// Where there is no anonymising, or the second thing it recorded is something else or nothing.
#[then("the second thing it recorded is writing being anonymised")]
fn the_second_thing_it_recorded_is_writing(world: &mut Anonymisings) {
    let recorded = world.anonymising().recorded();
    assert!(
        matches!(recorded.get(1), Some(Event::WritingAnonymised(_))),
        "{recorded:?}"
    );
}

/// Checks the anonymising names the commentary `id`.
///
/// # Panics
///
/// Where there is no anonymising, or it names no such commentary.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the anonymising names the commentary {string}")]
fn the_anonymising_names_the_commentary(world: &mut Anonymisings, id: String) {
    let writing = world.anonymising().writing();
    assert!(
        writing
            .commentaries
            .iter()
            .any(|chosen| chosen.value() == id),
        "{writing:?}"
    );
}

/// Checks the anonymising names the note `id`.
///
/// # Panics
///
/// Where there is no anonymising, or it names no such note.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the anonymising names the note {string}")]
fn the_anonymising_names_the_note(world: &mut Anonymisings, id: String) {
    let writing = world.anonymising().writing();
    assert!(
        writing.notes.iter().any(|chosen| chosen.value() == id),
        "{writing:?}"
    );
}
