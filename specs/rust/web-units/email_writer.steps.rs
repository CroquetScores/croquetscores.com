//! The steps of `email_writer.feature`, carried out against `rust/crates/web/src/email_writer.rs`.
//! Not a harness of cargo's: cucumber reads the feature and calls these, and there are no tests
//! besides (`AI.md` section 1).
use std::collections::BTreeMap;
use std::sync::LazyLock;

use croquetscores_application::email_writer::{EmailToWrite, EmailWriter, WrittenEmail};
use croquetscores_application::failure::Failure;
use croquetscores_domain::refused::Refused;
use croquetscores_web::email_writer::{SendingEmails, WebEmailWriter};
use croquetscores_web::language::{Language, words};
use croquetscores_web::languages::english::ENGLISH;
use croquetscores_web::languages::german::GERMAN;
use cucumber::{World, given, then, when};
use regex::Regex;

/// The test locale: English with every phrase marked where it begins and ends, as the TypeScript
/// scenarios' is (`specs/web-units/support/languages.ts`). It is made from the English catalogue
/// rather than written by hand, so a word with no English entry cannot be in it either; a word in
/// an email in the test locale that is not marked came from somewhere other than a catalogue. It
/// is made here, beside the only feature that asks for it yet, and nobody else is offered it.
const TEST_LOCALE_TAG: &str = "en-XA";
const OPENS: &str = "⟦";
const CLOSES: &str = "⟧";

/// The words between one tag and the next, with the whitespace either side of them kept apart, so
/// that it can be put back around the marks rather than inside them.
static BETWEEN_TAGS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r">(\s*)([^<]*?)(\s*)<").expect("The pattern is a regular expression.")
});

/// A value the site holds as markup, an email's body and nothing else, is marked inside its tags
/// rather than around them. What a reader sees is then marked, as it is on a page, while the
/// markup stays markup: marking the whole value would put the marks outside the paragraphs, where
/// no reader sees them, and leave every paragraph looking as though it came from somewhere other
/// than a catalogue.
fn marked(text: &str) -> String {
    if !text.contains('<') {
        return format!("{OPENS}{text}{CLOSES}");
    }
    BETWEEN_TAGS
        .replace_all(text, |found: &regex::Captures| {
            if found[2].is_empty() {
                found[0].to_owned()
            } else {
                format!(">{}{OPENS}{}{CLOSES}{}<", &found[1], &found[2], &found[3])
            }
        })
        .into_owned()
}

/// The test locale, made from the English catalogue with every phrase marked.
///
/// # Panics
///
/// Where the English catalogue has two entries for the same thing, as `ENGLISH` says.
fn test_locale() -> Language {
    Language {
        tag: TEST_LOCALE_TAG,
        name: "⟦English⟧",
        direction: ENGLISH.direction,
        words: words(
            ENGLISH
                .words
                .iter()
                .map(|(key, said)| (key.clone(), marked(said))),
        ),
    }
}

/// English first, which the rest fall back to, and the test locale. German is offered too, unlike
/// in the TypeScript scenarios, so that an email written in English only is asked for in a
/// language the site does offer and has not got its words: asked for in one it does not offer, it
/// would be written in English whatever the writer did with a word a language lacks.
///
/// # Panics
///
/// Where the English or the German catalogue has two entries for the same thing, as `ENGLISH` and
/// `GERMAN` say.
fn scenario_languages() -> Vec<Language> {
    vec![ENGLISH.clone(), test_locale(), GERMAN.clone()]
}

// The name the scenarios' emails are sent from, and what the scenarios' site is called, unless a
// scenario says otherwise.
const SENDING_AS: &str = "Croquet Scores";
const SENDING_AS_THE_SITE: &str = "Croquet Scores";

/// What the site fills into an email about itself, as the writer fills it in: the words are the
/// catalogue's, whoever puts the values in them.
const ABOUT_THE_SITE: [(&str, &str); 4] = [
    ("buttonBackgroundColour", "#066b00"),
    ("buttonTextColour", "#ffffff"),
    ("emailFromName", SENDING_AS),
    ("siteName", SENDING_AS_THE_SITE),
];

fn filled_in(words: &str) -> String {
    ABOUT_THE_SITE
        .iter()
        .fold(words.to_owned(), |said, (name, value)| {
            said.replace(&format!("{{{name}}}"), value)
        })
}

/// The English words for `key`, as the catalogue holds them.
///
/// # Panics
///
/// Where English has no words for `key`.
fn words_for(key: &str) -> &'static str {
    ENGLISH
        .words
        .get(key)
        .unwrap_or_else(|| panic!("English has no words for {key}."))
}

// Whatever each kind of email is filled in with, so that any of them can be written. A scenario
// that cares about one of them says so.
const EVERY_LINK: &str = "https://croquetscores.com/account/confirm-email-address?link=abc123";
const EVERY_FILL: [(&str, &str); 3] = [
    ("link", EVERY_LINK),
    ("service", "Have I Been Pwned"),
    ("when", "2026-09-19T10:00:00Z"),
];

/// What a scenario has: the writer, the email it last wrote or the failure in writing it, and the
/// address of the button it last looked at.
#[derive(Debug, Default, World)]
struct Writing {
    writer: Option<WebEmailWriter>,
    written: Option<WrittenEmail>,
    failure: Option<Failure>,
    address: Option<String>,
}

impl Writing {
    /// The email the scenario last wrote.
    ///
    /// # Panics
    ///
    /// Where no email has been written, which is where none was asked for or the last was refused.
    fn written(&self) -> &WrittenEmail {
        self.written
            .as_ref()
            .unwrap_or_else(|| panic!("No email has been written: {:?}", self.failure))
    }

    /// A scenario about an email given nothing says so, with `only`, and gets nothing: every other
    /// one is given whatever its kind is filled in with, and what it names over that.
    ///
    /// # Panics
    ///
    /// Where the scenario has no email writer.
    fn write(
        &mut self,
        kind: &str,
        language: &str,
        fill: &[(&str, &str)],
        website: &str,
        only: bool,
    ) {
        let writer = self.writer.as_ref().expect("There is no email writer.");
        let given = if only { &[][..] } else { &EVERY_FILL[..] };
        let fill: BTreeMap<String, String> = given
            .iter()
            .chain(fill)
            .map(|(name, value)| ((*name).to_owned(), (*value).to_owned()))
            .collect();
        match writer.write(&EmailToWrite {
            kind: kind.to_owned(),
            language: language.to_owned(),
            website: website.to_owned(),
            fill,
        }) {
            Ok(written) => self.written = Some(written),
            Err(failure) => self.failure = Some(failure),
        }
    }
}

const THE_WEBSITE: &str = "croquetscores.com";

static TAG: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"<[^>]*>").expect("The pattern is a regular expression."));
static DOCTYPE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)<!doctype[^>]*>").expect("The pattern is a regular expression.")
});
static PARAGRAPH: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?s)<p>(.*?)</p>").expect("The pattern is a regular expression.")
});
static STYLE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"<a [^>]*style="([^"]*)""#).expect("The pattern is a regular expression.")
});

/// The writer's HTML read the simple way: it is markup this writer made, of paragraphs and links,
/// and nothing else. Its text is what lies between tags; the text of a head's title counts as the
/// body's, since a mail program shows it.
fn texts_of(html: &str) -> Vec<String> {
    TAG.split(&DOCTYPE.replace(html, ""))
        .map(str::trim)
        .filter(|text| !text.is_empty())
        .map(str::to_owned)
        .collect()
}

/// The email's paragraphs, rather than anywhere in what was written: the head's title says the
/// subject, so a document asked whether it holds something says yes to whatever the subject says,
/// whatever the email's own words are.
fn paragraphs_of(html: &str) -> Vec<&str> {
    PARAGRAPH
        .captures_iter(html)
        .map(|found| found.get(1).map_or("", |words| words.as_str()))
        .collect()
}

/// A button's words, by where it goes. The anchor carries what it is painted with as well as where
/// it points, so anything else on it is stepped over, and the words are taken without the markup's
/// own spacing around them, which is how a reader sees them.
fn button_to(html: &str, link: &str) -> Option<String> {
    let escaped = link.replace('&', "&amp;");
    Regex::new(&format!(
        r#"<a href="{}"[^>]*>([^<]*)</a>"#,
        regex::escape(&escaped)
    ))
    .expect("The pattern is a regular expression.")
    .captures(html)
    .map(|found| found[1].trim().to_owned())
}

/// What a button is painted with, from the style on the anchor the scenarios' emails carry: the
/// value of one property, by its name.
fn painted_with(html: &str, property: &str) -> Option<String> {
    let style = STYLE.captures(html)?.get(1)?.as_str();
    style.split(';').find_map(|declaration| {
        let mut parts = declaration.split(':').map(str::trim);
        (parts.next() == Some(property)).then(|| parts.next().unwrap_or_default().to_owned())
    })
}

// The writer -------------------------------------------------------------------------------------

fn sending_as(name: &str) -> SendingEmails {
    SendingEmails {
        from_name: name.to_owned(),
    }
}

/// Gives the scenario a writer in the scenario's languages, sending as the site does.
///
/// # Panics
///
/// Where the English or the German catalogue has two entries for the same thing, as
/// `scenario_languages` says.
#[given("an email writer")]
fn an_email_writer(world: &mut Writing) {
    world.writer = Some(WebEmailWriter::new(
        scenario_languages(),
        sending_as(SENDING_AS),
    ));
}

/// Gives the scenario a writer in the scenario's languages, sending as `name`.
///
/// # Panics
///
/// Where the English or the German catalogue has two entries for the same thing, as
/// `scenario_languages` says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "an email writer sending as {string}")]
fn an_email_writer_sending_as(world: &mut Writing, name: String) {
    world.writer = Some(WebEmailWriter::new(scenario_languages(), sending_as(&name)));
}

/// Gives the scenario a writer whose languages have no words for `key`, sending as the site does.
///
/// # Panics
///
/// Where the English or the German catalogue has two entries for the same thing, as
/// `scenario_languages` says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "an email writer whose catalogues have no words for {string}")]
fn an_email_writer_without(world: &mut Writing, key: String) {
    let without = scenario_languages()
        .into_iter()
        .map(|mut language| {
            language.words.remove(&key);
            language
        })
        .collect();
    world.writer = Some(WebEmailWriter::new(without, sending_as(SENDING_AS)));
}

/// Writes an email of `kind` in `language`, filled in with whatever its kind is.
///
/// # Panics
///
/// Where the scenario has no email writer.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "the email {string} is written in {string}")]
fn written_in(world: &mut Writing, kind: String, language: String) {
    world.write(&kind, &language, &[], THE_WEBSITE, false);
}

/// Writes an email of `kind` in `language` with nothing at all filling it in.
///
/// # Panics
///
/// Where the scenario has no email writer.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "the email {string} is written in {string} with nothing filling it in")]
fn written_with_nothing(world: &mut Writing, kind: String, language: String) {
    world.write(&kind, &language, &[], THE_WEBSITE, true);
}

/// Writes an email of `kind` in `language` for `website` rather than the site's own.
///
/// # Panics
///
/// Where the scenario has no email writer.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "the email {string} is written in {string} for the website {string}")]
fn written_for_the_website(world: &mut Writing, kind: String, language: String, website: String) {
    world.write(&kind, &language, &[], &website, false);
}

/// Writes an email of `kind` in `language` whose link is `link`.
///
/// # Panics
///
/// Where the scenario has no email writer.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "the email {string} is written in {string} with the link {string}")]
fn written_with_the_link(world: &mut Writing, kind: String, language: String, link: String) {
    world.write(&kind, &language, &[("link", &link)], THE_WEBSITE, false);
}

/// Writes an email of `kind` in `language` given `name` as the site's name, which the site's own
/// name is put in over.
///
/// # Panics
///
/// Where the scenario has no email writer.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "the email {string} is written in {string} with the site name {string}")]
fn written_with_the_site_name(world: &mut Writing, kind: String, language: String, name: String) {
    world.write(&kind, &language, &[("siteName", &name)], THE_WEBSITE, false);
}

/// Writes an email of `kind` in `language` naming `service`.
///
/// # Panics
///
/// Where the scenario has no email writer.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "the email {string} is written in {string} with the service {string}")]
fn written_with_the_service(world: &mut Writing, kind: String, language: String, service: String) {
    world.write(
        &kind,
        &language,
        &[("service", &service)],
        THE_WEBSITE,
        false,
    );
}

// Its words --------------------------------------------------------------------------------------

fn in_the_test_locale(text: &str) -> bool {
    text.starts_with(OPENS) && text.ends_with(CLOSES)
}

/// Checks that the whole subject is marked as words of the test locale.
///
/// # Panics
///
/// Where no email has been written, or its subject is not marked as words of the test locale.
#[then("every word of its subject is in the test locale")]
fn every_word_of_its_subject(world: &mut Writing) {
    let subject = &world.written().subject;
    assert!(
        in_the_test_locale(subject),
        "The subject came from elsewhere: {subject}"
    );
}

/// Checks that the body has words, and that every one of them is marked as words of the test
/// locale.
///
/// # Panics
///
/// Where no email has been written, its body has no words, or some of them are not marked as words
/// of the test locale.
#[then("every word of its body is in the test locale")]
fn every_word_of_its_body(world: &mut Writing) {
    let texts = texts_of(&world.written().body);
    assert!(!texts.is_empty(), "There are no words in the body.");
    let stray: Vec<&String> = texts
        .iter()
        .filter(|text| !in_the_test_locale(text))
        .collect();
    assert!(
        stray.is_empty(),
        "Words in the body came from elsewhere: {stray:?}"
    );
}

/// Checks that the subject is the English words for `key`, with what the site says about itself
/// filled in.
///
/// # Panics
///
/// Where no email has been written, English has no words for `key`, or the subject is not those
/// words.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "its subject is the words for {string} in English")]
fn its_subject_is_the_words_for(world: &mut Writing, key: String) {
    assert_eq!(world.written().subject, filled_in(words_for(&key)));
}

/// Checks that one of the email's paragraphs holds `words`.
///
/// # Panics
///
/// Where no email has been written, its body has no paragraph, or no paragraph holds `words`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "its words contain {string}")]
fn its_words_contain(world: &mut Writing, words: String) {
    let paragraphs = paragraphs_of(&world.written().body);
    assert!(!paragraphs.is_empty(), "The body has no paragraph.");
    assert!(
        paragraphs
            .iter()
            .any(|paragraph| paragraph.contains(&words)),
        "Its words are {}.",
        paragraphs.join(" ")
    );
}

/// Checks that the subject holds `words`.
///
/// # Panics
///
/// Where no email has been written, or its subject does not hold `words`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "its subject contains {string}")]
fn its_subject_contains(world: &mut Writing, words: String) {
    let subject = &world.written().subject;
    assert!(subject.contains(&words), "The subject is {subject}.");
}

// Its links --------------------------------------------------------------------------------------

/// Checks that the body has a button to `link`, and keeps `link` for the steps about the button.
///
/// # Panics
///
/// Where no email has been written, or its body has no button to `link`.
#[then(expr = "its body has a button to {string}")]
fn its_body_has_a_button_to(world: &mut Writing, link: String) {
    assert!(
        button_to(&world.written().body, &link).is_some(),
        "No button to {link}."
    );
    world.address = Some(link);
}

/// Checks that `link` is in the body's text, for a reader whose mail program shows no button.
///
/// # Panics
///
/// Where no email has been written, or `link` is not in its body's text.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "its body shows the address {string} as text")]
fn its_body_shows_the_address(world: &mut Writing, link: String) {
    let escaped = link.replace('&', "&amp;");
    assert!(
        texts_of(&world.written().body)
            .iter()
            .any(|text| text.contains(&escaped)),
        "The address {link} is not in the body's text."
    );
}

/// Checks that the body holds the English markup for `key`, filled in as the scenario's emails
/// are.
///
/// # Panics
///
/// Where no email has been written, English has no words for `key`, or the body does not hold its
/// markup.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "its body holds the markup for {string}")]
fn its_body_holds_the_markup_for(world: &mut Writing, key: String) {
    // The markup as the catalogue holds it, with what filled it in put where it says: the same
    // email the catalogue was written to say, not one the writer made out of pieces of it.
    let markup = filled_in(&words_for(&key).replace("{link}", &EVERY_LINK.replace('&', "&amp;")));
    let body = &world.written().body;
    assert!(
        body.contains(markup.trim()),
        "The body is not the markup for {key}: {body}"
    );
}

/// Checks the colour the button is painted on.
///
/// # Panics
///
/// Where no email has been written, or its button is not painted on `colour`.
#[then(expr = "its button is on {string}")]
fn its_button_is_on(world: &mut Writing, colour: String) {
    assert_eq!(
        painted_with(&world.written().body, "background-color"),
        Some(colour)
    );
}

/// Checks the colour the button's words are painted in.
///
/// # Panics
///
/// Where no email has been written, or its button's words are not painted in `colour`.
#[then(expr = "its button's words are {string}")]
fn its_buttons_words_are(world: &mut Writing, colour: String) {
    assert_eq!(painted_with(&world.written().body, "color"), Some(colour));
}

/// Checks that the body has a paragraph.
///
/// # Panics
///
/// Where no email has been written, or its body has no paragraph.
#[then("its body has a paragraph")]
fn its_body_has_a_paragraph(world: &mut Writing) {
    assert!(
        world.written().body.contains("<p>"),
        "The body has no paragraph."
    );
}

// An email signs off in its last paragraph, and signs off with two things: the name it is sent
// from and what it calls the site. So the step asks what that paragraph says rather than what the
// very last word of the body is, which is only ever the second of the two.
/// Checks that the last paragraph has `words` among its text.
///
/// # Panics
///
/// Where no email has been written, its body has no paragraph, or its last paragraph does not say
/// `words`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "its sign off says {string}")]
fn its_sign_off_says(world: &mut Writing, words: String) {
    let paragraphs = paragraphs_of(&world.written().body);
    let sign_off = paragraphs.last().expect("The body has no paragraph.");
    assert!(
        texts_of(sign_off).contains(&words),
        "It signs off {sign_off}."
    );
}

/// Checks that the last paragraph does not hold `words`.
///
/// # Panics
///
/// Where no email has been written, its body has no paragraph, or its last paragraph holds `words`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "its sign off does not say {string}")]
fn its_sign_off_does_not_say(world: &mut Writing, words: String) {
    let paragraphs = paragraphs_of(&world.written().body);
    let sign_off = paragraphs.last().expect("The body has no paragraph.");
    assert!(!sign_off.contains(&words), "It signs off {sign_off}.");
}

/// Checks the words on the button an earlier step found.
///
/// # Panics
///
/// Where no button has been found by an earlier step, no email has been written, or the button
/// does not say `words`.
#[then(expr = "the button says {string}")]
fn the_button_says(world: &mut Writing, words: String) {
    let link = world.address.as_ref().expect("No button has been named.");
    assert_eq!(button_to(&world.written().body, link), Some(words));
}

/// Checks that the body has no element called `name`, in any case.
///
/// # Panics
///
/// Where no email has been written, or its body has an element called `name`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "its body contains no element named {string}")]
fn its_body_contains_no_element_named(world: &mut Writing, name: String) {
    let element = Regex::new(&format!(r"(?i)<\s*{}\b", regex::escape(&name)))
        .expect("The pattern is a regular expression.");
    assert!(
        !element.is_match(&world.written().body),
        "The body has a {name} element."
    );
}

// Its refusal ------------------------------------------------------------------------------------

/// Checks that writing the email was refused, and with `code`.
///
/// # Panics
///
/// Where the email was not refused, failed in some other way, or was refused with another code.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "it is refused with {string}")]
fn it_is_refused_with(world: &mut Writing, code: String) {
    let failure = world.failure.as_ref().expect("The email was not refused.");
    let refused = failure
        .downcast_ref::<Refused>()
        .unwrap_or_else(|| panic!("It failed, and was not refused: {failure}"));
    assert_eq!(refused.code(), code);
}

/// Checks that writing the email did not fail.
///
/// # Panics
///
/// Where writing the email failed.
#[then("it is not refused")]
fn it_is_not_refused(world: &mut Writing) {
    assert!(
        world.failure.is_none(),
        "It was refused: {:?}",
        world.failure
    );
}

fn main() {
    // Run to the end and say what happened, and fail when a step has no definition, since a
    // scenario that quietly did nothing would read as one that passed.
    futures::executor::block_on(Writing::cucumber().fail_on_skipped().run_and_exit(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../specs/rust/web-units/email_writer.feature"
    )));
}
