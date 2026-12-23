//! The steps every language's own feature shares, which hold its catalogue to English's. A
//! language's steps, in `web-units/languages`, hand `carried` their own catalogue and what it is
//! called in English, which is how the steps say it. So a language's feature can name its own
//! catalogue and English's and no other, and nothing here changes when a language is added: its
//! catalogue, its feature and its steps are files of its own, and beside them it takes one line in
//! `src/crates/web/src/languages.rs` and a line in the runner, `web_units.rs`, which refuses to
//! start while a feature has steps it does not carry out.
use std::collections::{BTreeSet, HashMap};
use std::sync::{LazyLock, Mutex, PoisonError};

use croquetscores_web::languages::english::ENGLISH;
use croquetscores_web::languages::page_words::Language;
use croquetscores_web::languages::written_in_english_only::is_written_in_english_only;
use cucumber::{World, given, then};
use regex::Regex;

/// The catalogue of the language whose feature is being run, by its name in English. One runner
/// carries out every language's feature, one after another, so each sets it before its own runs.
static OWN: Mutex<Option<(&'static str, &'static Language)>> = Mutex::new(None);

fn known(name: &str) -> Option<&'static Language> {
    if name == "English" {
        return Some(&ENGLISH);
    }
    let own = *OWN.lock().unwrap_or_else(PoisonError::into_inner);
    own.filter(|(own, _)| *own == name)
        .map(|(_, language)| language)
}

/// The catalogues a scenario has in hand, by what they are called in its steps.
#[derive(Debug, Default, World)]
pub struct Catalogues {
    in_hand: HashMap<String, &'static Language>,
}

impl Catalogues {
    /// The catalogue in hand as `name`.
    ///
    /// # Panics
    ///
    /// Where no catalogue called `name` is in hand.
    fn catalogue(&self, name: &str) -> &'static Language {
        self.in_hand
            .get(name)
            .unwrap_or_else(|| panic!("No {name} catalogue is in hand."))
    }
}

/// Takes the catalogue called `name` into hand, by the name the steps call it.
///
/// # Panics
///
/// Where `name` is neither English nor the language whose feature is being run.
#[given(expr = "the {word} catalogue")]
fn the_catalogue(world: &mut Catalogues, name: String) {
    let language = known(&name).unwrap_or_else(|| panic!("No {name} catalogue is known."));
    world.in_hand.insert(name, language);
}

/// Every entry missing, named, so that a failure says which to write rather than only that some
/// are.
fn missing_from<'a>(from: &'a Language, to: &Language) -> BTreeSet<&'a str> {
    from.words
        .keys()
        .filter(|key| !to.words.contains_key(*key))
        .map(String::as_str)
        .collect()
}

/// Checks that every entry in English, other than an email written in English only, has one in
/// `name`.
///
/// # Panics
///
/// Where English or `name` is not in hand, or where an entry in English that is not written in
/// English only has none in `name`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "every entry in English has one in {word}")]
fn every_entry_in_english_has_one_in(world: &mut Catalogues, name: String) {
    // Except the emails written in English only, which no other catalogue holds
    // (written_in_english_only.rs).
    let mut missing = missing_from(world.catalogue("English"), world.catalogue(&name));
    missing.retain(|key| !is_written_in_english_only(key));
    assert_eq!(missing, BTreeSet::new());
}

/// Checks that `name` has no entry English does not have.
///
/// # Panics
///
/// Where English or `name` is not in hand, or where an entry in `name` has none in English.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "every entry in {word} has one in English")]
fn every_entry_has_one_in_english(world: &mut Catalogues, name: String) {
    let missing = missing_from(world.catalogue(&name), world.catalogue("English"));
    assert_eq!(missing, BTreeSet::new());
}

/// A name in braces, in the plain letters: `\w` here would take in every alphabet's, and a Greek
/// word in braces is not something filled in.
static FILLED_IN: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\{[A-Za-z0-9_]+\}").expect("The pattern is a regular expression.")
});

/// What an entry fills in, as a set: how often, and in what order, is each language's own
/// business.
fn fills_in(words: &str) -> BTreeSet<&str> {
    FILLED_IN
        .find_iter(words)
        .map(|found| found.as_str())
        .collect()
}

/// Checks that every entry in `name` fills in the same names in braces as its English one does.
///
/// # Panics
///
/// Where English or `name` is not in hand, or where an entry in `name` fills in something its
/// English one does not, or leaves out something its English one fills in.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "every entry in {word} fills in the same things as its English one")]
fn every_entry_fills_in_the_same_things_as_its_english_one(world: &mut Catalogues, name: String) {
    let english = &world.catalogue("English").words;
    let differing: BTreeSet<&str> = world
        .catalogue(&name)
        .words
        .iter()
        .filter(|(key, words)| {
            english
                .get(*key)
                .is_some_and(|in_english| fills_in(words) != fills_in(in_english))
        })
        .map(|(key, _)| key.as_str())
        .collect();
    assert_eq!(differing, BTreeSet::new());
}

/// What the runner carries out for the language called `name` in English, whose catalogue is
/// `language`: its feature, beside its steps, named for the language as its catalogue is.
pub fn carried(name: &'static str, language: &'static Language) -> crate::runner::Carried {
    let feature = format!("specs/web-units/languages/{}.feature", name.to_lowercase());
    crate::runner::Carried::with(&feature, move |features, filter| {
        *OWN.lock().unwrap_or_else(PoisonError::into_inner) = Some((name, language));
        // Run to the end and say what happened, and fail when a step has no definition, since a
        // scenario that quietly did nothing would read as one that passed.
        let writer = futures::executor::block_on(
            Catalogues::cucumber()
                .with_default_cli()
                .fail_on_skipped()
                .filter_run(features, filter),
        );
        !cucumber::writer::Stats::execution_has_failed(&writer)
    })
}
