//! The steps of `test_locale.feature`, carried out against
//! `src/crates/web/src/languages/test_locale.rs`. Not a harness of cargo's: cucumber reads the
//! feature and calls these, and there are no tests besides (`AI.md` section 1).
//!
//! The marks are written here again rather than read from the site, since a site that changed
//! them should fail these scenarios and not follow them, as the scenarios of the website alone
//! write them again (`specs/web/support/languages.rs`).
use croquetscores_web::languages::english::ENGLISH;
use croquetscores_web::languages::page_words::Language;
use croquetscores_web::languages::test_locale::{TEST_LOCALE, marked};
use cucumber::{World, then, when};

const OPENS: &str = "⟦";
const CLOSES: &str = "⟧";

/// The language a scenario looked at, and what was marked.
#[derive(Debug, Default, World)]
struct Marking {
    looked_at: Option<&'static Language>,
    marked: Option<String>,
}

impl Marking {
    /// The test locale, once the scenario has looked at it.
    ///
    /// # Panics
    ///
    /// Where the scenario has not looked at the test locale.
    fn test_locale(&self) -> &'static Language {
        self.looked_at.expect("The test locale was not looked at.")
    }
}

#[when("the test locale is looked at")]
fn the_test_locale_is_looked_at(world: &mut Marking) {
    world.looked_at = Some(&TEST_LOCALE);
}

/// Checks the tag of the test locale.
///
/// # Panics
///
/// Where the tag is not `tag`, or the scenario has not looked at the test locale.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "its tag is {string}")]
fn its_tag_is(world: &mut Marking, tag: String) {
    assert_eq!(world.test_locale().tag, tag);
}

/// Checks the name of the test locale.
///
/// # Panics
///
/// Where the name is not `name`, or the scenario has not looked at the test locale.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "its name is {string}")]
fn its_name_is(world: &mut Marking, name: String) {
    assert_eq!(world.test_locale().name, name);
}

/// Checks that the test locale has a phrase for every phrase English has, and no more.
///
/// # Panics
///
/// Where a phrase of English's is missing, or the test locale has phrases English has not, or
/// the scenario has not looked at the test locale.
#[then("it has every phrase English has")]
fn it_has_every_phrase_english_has(world: &mut Marking) {
    let mut missing: Vec<&String> = ENGLISH
        .words
        .keys()
        .filter(|key| !world.test_locale().words.contains_key(*key))
        .collect();
    missing.sort();
    assert!(missing.is_empty(), "It has nothing for {missing:?}.");
    assert_eq!(world.test_locale().words.len(), ENGLISH.words.len());
}

/// Every phrase English has with no markup, marked around it. A phrase of markup is held to the
/// second rule, and is asked here only to be marked somewhere and to be English's without its
/// marks.
///
/// # Panics
///
/// Where a phrase is not English's marked as the scenario expects, or the test locale has no
/// phrase for one of English's, or the scenario has not looked at the test locale.
#[then("each of its phrases is English's, marked")]
fn each_of_its_phrases_is_englishs_marked(world: &mut Marking) {
    for (key, english) in &ENGLISH.words {
        let said = &world.test_locale().words[key];
        if english.contains('<') {
            assert!(said.contains(OPENS), "{key} is not marked: {said}");
            assert_eq!(&said.replace(OPENS, "").replace(CLOSES, ""), english);
        } else {
            assert_eq!(said, &format!("{OPENS}{english}{CLOSES}"), "{key}");
        }
    }
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(regex = r#"^"(.*)" is marked$"#)]
fn is_marked(world: &mut Marking, written: String) {
    world.marked = Some(marked(&written));
}

/// Checks what the written phrase reads once marked.
///
/// # Panics
///
/// Where it does not read `expected`, or nothing has been marked.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r#"^it reads "(.*)"$"#)]
fn it_reads(world: &mut Marking, expected: String) {
    assert_eq!(world.marked.as_deref(), Some(expected.as_str()));
}

/// What the runner carries out of these steps: `test_locale.feature`, by a world that needs no
/// runtime.
pub fn carried_out() -> crate::runner::Carried {
    // Run to the end and say what happened, and fail when a step has no definition, since a
    // scenario that quietly did nothing would read as one that passed.
    crate::runner::Carried::of::<Marking>("specs/web-units/languages/test_locale.feature")
}
