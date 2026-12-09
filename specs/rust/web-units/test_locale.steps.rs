// The steps of test_locale.feature, carried out against rust/crates/web/src/test_locale.rs.
// Not a harness of cargo's: cucumber reads the feature and calls these, and there are no tests
// besides (AI.md section 1).
//
// The marks are written here again rather than read from the site, since a site that changed
// them should fail these scenarios and not follow them, as the scenarios of the website alone
// write them again (specs/web/support/languages.ts).
use croquetscores_web::language::Language;
use croquetscores_web::languages::english::ENGLISH;
use croquetscores_web::test_locale::{TEST_LOCALE, marked};
use cucumber::{World, then, when};

const OPENS: &str = "⟦";
const CLOSES: &str = "⟧";

#[derive(Debug, Default, World)]
struct Marking {
    looked_at: Option<&'static Language>,
    marked: Option<String>,
}

impl Marking {
    fn test_locale(&self) -> &'static Language {
        self.looked_at.expect("The test locale was not looked at.")
    }
}

#[when("the test locale is looked at")]
fn the_test_locale_is_looked_at(world: &mut Marking) {
    world.looked_at = Some(&TEST_LOCALE);
}

#[then(expr = "its tag is {string}")]
fn its_tag_is(world: &mut Marking, tag: String) {
    assert_eq!(world.test_locale().tag, tag);
}

#[then(expr = "its name is {string}")]
fn its_name_is(world: &mut Marking, name: String) {
    assert_eq!(world.test_locale().name, name);
}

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

// Every phrase English has with no markup, marked around it. A phrase of markup is held to the
// second rule, and is asked here only to be marked somewhere and to be English's without its
// marks.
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

#[when(regex = r#"^"(.*)" is marked$"#)]
fn is_marked(world: &mut Marking, written: String) {
    world.marked = Some(marked(&written));
}

#[then(regex = r#"^it reads "(.*)"$"#)]
fn it_reads(world: &mut Marking, expected: String) {
    assert_eq!(world.marked.as_deref(), Some(expected.as_str()));
}

fn main() {
    // Run to the end and say what happened, and fail when a step has no definition, since a
    // scenario that quietly did nothing would read as one that passed.
    futures::executor::block_on(Marking::cucumber().fail_on_skipped().run_and_exit(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../specs/rust/web-units/test_locale.feature"
    )));
}
