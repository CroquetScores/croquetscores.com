// The steps of tournament_subtitle.feature, carried out against
// rust/crates/domain/src/tournaments/value_objects/tournament_subtitle.rs. Not a harness of cargo's: cucumber reads the feature
// and calls these, and there are no tests besides (AI.md section 1).
use croquetscores_domain::common::validation::{Code, ValidationError};
use croquetscores_domain::tournaments::value_objects::tournament_subtitle::{
    TournamentSubtitle, TournamentSubtitleCode,
};
use cucumber::{World, given, then, when};
use unicode_normalization::UnicodeNormalization;

#[path = "../../support/unescape.rs"]
mod unescape;
use unescape::unescape;

type Made = Result<Option<TournamentSubtitle>, ValidationError<TournamentSubtitleCode>>;

#[derive(Debug, Default, World)]
struct Worlds {
    // What the subtitle is to be, built up by the scenario.
    text: String,
    made: Option<Made>,
}

impl Worlds {
    fn subtitle(&self) -> Option<&TournamentSubtitle> {
        match self.made.as_ref().expect("no subtitle was made") {
            Ok(subtitle) => subtitle.as_ref(),
            Err(refusal) => panic!("it was refused for breaking {}", refusal.code().as_str()),
        }
    }
}

// The lines of a doc string as they were written: the indent they are set under taken off,
// and nothing else of them.
fn lines_of(step: &cucumber::gherkin::Step) -> String {
    let written = step.docstring.as_deref().expect("a doc string");
    let written = written.strip_prefix('\n').unwrap_or(written);
    written.strip_suffix('\n').unwrap_or(written).to_owned()
}

#[when(expr = "the subtitle {string} is made")]
fn the_subtitle_is_made(world: &mut Worlds, written: String) {
    world.made = Some(TournamentSubtitle::from(&unescape(&written)));
}

#[when("the subtitle is made from:")]
fn the_subtitle_is_made_from(world: &mut Worlds, step: &cucumber::gherkin::Step) {
    world.made = Some(TournamentSubtitle::from(&lines_of(step)));
}

// What the scenario has said of the subtitle so far, which is made when it says to.
#[given(expr = "a subtitle of {int} characters")]
fn a_subtitle_of_characters(world: &mut Worlds, length: usize) {
    world.text = "a".repeat(length);
}

#[given(expr = "a subtitle of {int} letters, each with an accent")]
fn a_subtitle_of_letters_each_with_an_accent(world: &mut Worlds, length: usize) {
    world.text = "\u{e9}".repeat(length);
}

// Each accented letter written as the letter and then its accent, which is how some keyboards
// type it.
#[given("each accent is typed after its letter")]
fn each_accent_is_typed_after_its_letter(world: &mut Worlds) {
    world.text = world.text.nfd().collect();
}

#[given("it has spaces around it")]
fn it_has_spaces_around_it(world: &mut Worlds) {
    world.text = format!("  {}  ", world.text);
}

#[given(expr = "{string} follows it")]
fn follows_it(world: &mut Worlds, then: String) {
    world.text.push_str(&unescape(&then));
}

#[when("the subtitle is made")]
fn the_subtitle_is_made_as_said(world: &mut Worlds) {
    world.made = Some(TournamentSubtitle::from(&world.text));
}

#[then(expr = "the subtitle is {string}")]
fn the_subtitle_is(world: &mut Worlds, written: String) {
    let subtitle = world.subtitle().expect("there is no subtitle");
    assert_eq!(subtitle.markdown(), unescape(&written));
}

#[then("the subtitle reads:")]
fn the_subtitle_reads(world: &mut Worlds, step: &cucumber::gherkin::Step) {
    let subtitle = world.subtitle().expect("there is no subtitle");
    assert_eq!(subtitle.markdown(), lines_of(step));
}

#[then("there is no subtitle")]
fn there_is_no_subtitle(world: &mut Worlds) {
    assert!(world.subtitle().is_none());
}

#[then("it is not refused")]
fn it_is_not_refused(world: &mut Worlds) {
    let _ = world.subtitle();
}

#[then(expr = "it is refused for breaking {string}")]
fn it_is_refused_for_breaking(world: &mut Worlds, code: String) {
    match world.made.as_ref().expect("no subtitle was made") {
        Ok(_) => panic!("it was made"),
        Err(refusal) => assert_eq!(refusal.code().as_str(), code),
    }
}

fn main() {
    // Run to the end and say what happened, and fail when a step has no
    // definition, since a scenario that quietly did nothing would read as one
    // that passed.
    futures::executor::block_on(Worlds::cucumber().fail_on_skipped().run_and_exit(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../specs/rust/domain/tournaments/value_objects/tournament_subtitle.feature"
    )));
}
