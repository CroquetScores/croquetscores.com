//! The steps of `help/search.feature`, carried out against `src/crates/web/src/help/search.rs`,
//! with an index whose findings each scenario says, and which notes what it was asked, and against
//! what the form sends and which requests are counted. Not a harness of cargo's: cucumber reads the
//! feature and calls these, and there are no tests besides (`AI.md` section 1).
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use axum::http::Method;
use croquetscores_application::mediator::failure::Failure;
use croquetscores_application::ports::help_search_index::{
    HelpSearchResult, SNIPPET_END, SNIPPET_START,
};
use croquetscores_web::help::search::{
    HelpAnswer, HelpQuestionRefused, answer_help_question, asks_a_question, question_asked,
};
use croquetscores_web::public::site_pages::help::help_address_of;
use cucumber::{World, given, then, when};
use url::form_urlencoded;

/// What the index was asked: the language's tag, the rules and the words, in the order asked.
type Asked = Arc<Mutex<Vec<(String, String, String)>>>;

/// The question a scenario asked, what the index found and was asked, and what was answered.
#[derive(Debug, Default, World)]
struct HelpAsked {
    reads: String,
    question: Option<String>,
    /// What the index finds in each language, whatever it is asked.
    finds: HashMap<String, Vec<HelpSearchResult>>,
    asked: Asked,
    answered: Option<Result<Vec<HelpAnswer>, HelpQuestionRefused>>,
    /// What the form's question was read as.
    read: Option<String>,
    /// How a request was sent, and to which address.
    request: Option<(Method, String)>,
}

impl HelpAsked {
    /// The answers to the question.
    ///
    /// # Panics
    ///
    /// Where no question has been answered, or it was refused.
    fn answers(&self) -> &[HelpAnswer] {
        match self.answered.as_ref().expect("No question was answered.") {
            Ok(answers) => answers,
            Err(refused) => panic!("The question was refused with {}.", refused.code()),
        }
    }

    /// The first answer to the question.
    ///
    /// # Panics
    ///
    /// Where there is no answer, or no question has been answered, or it was refused.
    fn first(&self) -> &HelpAnswer {
        self.answers().first().expect("There is no answer.")
    }

    /// What the index was asked in the language with `tag`, in the order asked.
    ///
    /// # Panics
    ///
    /// Where what was asked cannot be read, which is only where noting it failed part way.
    fn asked_of(&self, tag: &str) -> Vec<(String, String, String)> {
        self.asked
            .lock()
            .expect("What was asked could be read.")
            .iter()
            .filter(|(asked, _, _)| asked == tag)
            .cloned()
            .collect()
    }
}

/// A snippet as the index writes one, the words in square brackets being those that matched.
fn snippet_of(said: &str) -> String {
    said.replace('[', SNIPPET_START).replace(']', SNIPPET_END)
}

#[given(expr = "the reader reads {string}")]
fn the_reader_reads(world: &mut HelpAsked, tag: String) {
    world.reads = tag;
}

#[given(expr = "the reader's question {string}")]
fn the_readers_question(world: &mut HelpAsked, question: String) {
    world.question = Some(question);
}

#[given("no question")]
fn no_question(world: &mut HelpAsked) {
    world.question = None;
}

#[given(expr = "a question of {int} characters")]
fn a_question_of(world: &mut HelpAsked, length: usize) {
    world.question = Some("a".repeat(length));
}

#[given(expr = "a question of {int} characters each written in two bytes")]
fn a_question_of_two_byte_characters(world: &mut HelpAsked, length: usize) {
    world.question = Some("é".repeat(length));
}

#[given(expr = "a question of {int} characters with spaces around it")]
fn a_question_with_spaces(world: &mut HelpAsked, length: usize) {
    world.question = Some(format!("  {}  ", "a".repeat(length)));
}

fn found(world: &mut HelpAsked, tag: String, name: String, title: String, snippet: &str) {
    world.finds.entry(tag).or_default().push(HelpSearchResult {
        name,
        title,
        score: 1.0,
        snippet: snippet_of(snippet),
    });
}

#[given(expr = "the {string} help finds the page {string} titled {string}")]
fn the_help_finds_the_page(world: &mut HelpAsked, tag: String, name: String, title: String) {
    found(world, tag, name, title, "");
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the {string} help finds the page {string} saying {string}")]
fn the_help_finds_the_page_saying(world: &mut HelpAsked, tag: String, name: String, said: String) {
    found(world, tag, name, "A page".to_owned(), &said);
}

/// Answers the question as the site does, with an index that finds what the scenario said.
///
/// # Panics
///
/// Where what was asked cannot be noted, or answering fails, which the index here never does.
#[when("the question is answered")]
async fn the_question_is_answered(world: &mut HelpAsked) {
    let finds = world.finds.clone();
    let asked = Arc::clone(&world.asked);
    let answered = answer_help_question(
        world.question.as_deref(),
        &world.reads,
        Some("en"),
        |tag: String, rules: String, query: String| {
            asked
                .lock()
                .expect("What was asked could be noted.")
                .push((tag.clone(), rules, query));
            let found = finds.get(&tag).cloned().unwrap_or_default();
            async move { Ok::<_, Failure>(found) }
        },
        help_address_of,
    )
    .await
    .expect("The index did not fail.");
    world.answered = Some(answered);
}

/// Checks that the question was refused, and with which code.
///
/// # Panics
///
/// Where the question was answered, or refused with a code other than `code`, or no question has
/// been answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the question is refused with {string}")]
fn the_question_is_refused_with(world: &mut HelpAsked, code: String) {
    match world.answered.as_ref().expect("No question was answered.") {
        Ok(_) => panic!("The question was answered."),
        Err(refused) => assert_eq!(refused.code(), code),
    }
}

/// Checks that the question was answered rather than refused.
///
/// # Panics
///
/// Where the question was refused, or no question has been answered.
#[then("the question is answered")]
fn the_question_is_answered_with_something(world: &mut HelpAsked) {
    let _ = world.answers();
}

/// Checks that the help in the language with `tag` was searched, and only by `rules`.
///
/// # Panics
///
/// Where that help was not searched, or was searched by other rules, or what was asked cannot be
/// read.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the {string} help was searched by the rules {string}")]
fn the_help_was_searched_by(world: &mut HelpAsked, tag: String, rules: String) {
    let asked = world.asked_of(&tag);
    assert!(!asked.is_empty(), "The {tag} help was not searched.");
    assert!(asked.iter().all(|(_, by, _)| *by == rules), "{asked:?}");
}

/// Checks that the help in the language with `tag` was not searched.
///
/// # Panics
///
/// Where that help was searched, or what was asked cannot be read.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the {string} help was not searched")]
fn the_help_was_not_searched(world: &mut HelpAsked, tag: String) {
    assert_eq!(world.asked_of(&tag), Vec::new());
}

/// Checks that the help in the language with `tag` was searched once and only once.
///
/// # Panics
///
/// Where that help was not searched once, or what was asked cannot be read.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the {string} help was searched once")]
fn the_help_was_searched_once(world: &mut HelpAsked, tag: String) {
    assert_eq!(world.asked_of(&tag).len(), 1);
}

/// Checks that the help in the language with `tag` was searched for `searched`.
///
/// # Panics
///
/// Where that help was not searched for `searched`, or what was asked cannot be read.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the {string} help was searched for {string}")]
fn the_help_was_searched_for(world: &mut HelpAsked, tag: String, searched: String) {
    let quoted = format!("'{searched}'");
    let asked = world.asked_of(&tag);
    assert!(
        asked.iter().any(|(_, _, query)| query.contains(&quoted)),
        "{asked:?}"
    );
}

/// Checks that the question was answered with nothing.
///
/// # Panics
///
/// Where there are answers, or the question was refused, or no question has been answered.
#[then("there are no answers")]
fn there_are_no_answers(world: &mut HelpAsked) {
    assert_eq!(world.answers(), &[]);
}

/// Checks the title of the first answer.
///
/// # Panics
///
/// Where the first answer is not titled `title`, or there is no answer, or the question was
/// refused or not answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the first answer is titled {string}")]
fn the_first_answer_is_titled(world: &mut HelpAsked, title: String) {
    assert_eq!(world.first().title, title);
}

/// Checks the address the first answer leads to.
///
/// # Panics
///
/// Where the first answer does not lead to `address`, or there is no answer, or the question was
/// refused or not answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the first answer leads to {string}")]
fn the_first_answer_leads_to(world: &mut HelpAsked, address: String) {
    assert_eq!(world.first().url, address);
}

/// Checks what the first answer says of the page it found.
///
/// # Panics
///
/// Where the first answer does not say `said`, or there is no answer, or the question was refused
/// or not answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the first answer says {string}")]
fn the_first_answer_says(world: &mut HelpAsked, said: String) {
    assert_eq!(world.first().snippet, said);
}

/// The form's field, written as a browser writes it: spaces as pluses, the rest as codes.
fn sent(questions: &[&str]) -> String {
    let mut query = form_urlencoded::Serializer::new(String::new());
    for question in questions {
        query.append_pair("question", question);
    }
    query.finish()
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "the form sends the question {string}")]
fn the_form_sends_the_question(world: &mut HelpAsked, question: String) {
    world.read = Some(question_asked(Some(&sent(&[&question]))));
}

#[when("the form sends no question")]
fn the_form_sends_no_question(world: &mut HelpAsked) {
    world.read = Some(question_asked(Some("page=2")));
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "the form sends the questions {string} and {string}")]
fn the_form_sends_the_questions(world: &mut HelpAsked, first: String, second: String) {
    world.read = Some(question_asked(Some(&sent(&[&first, &second]))));
}

/// What the form's question was read as.
///
/// # Panics
///
/// Where nothing has been sent by the form.
fn read(world: &HelpAsked) -> &str {
    world
        .read
        .as_deref()
        .expect("Nothing was sent by the form.")
}

/// Checks what the form's question was read as.
///
/// # Panics
///
/// Where the question read is not `question`, or nothing has been sent by the form.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the question read is {string}")]
fn the_question_read_is(world: &mut HelpAsked, question: String) {
    assert_eq!(read(world), question);
}

/// Checks that the form's question was read as nothing.
///
/// # Panics
///
/// Where a question was read, or nothing has been sent by the form.
#[then("no question is read")]
fn no_question_is_read(world: &mut HelpAsked) {
    assert_eq!(read(world), "");
}

fn requested(world: &mut HelpAsked, method: Method, address: &str) {
    world.request = Some((method, address.to_owned()));
}

#[given("a question to the API")]
fn a_question_to_the_api(world: &mut HelpAsked) {
    requested(world, Method::POST, "/api/site/help/search");
}

#[given("a question by the form")]
fn a_question_by_the_form(world: &mut HelpAsked) {
    requested(world, Method::GET, "/help?question=player");
}

#[given("a question by the form, at the help with a slash after")]
fn a_question_after_a_slash(world: &mut HelpAsked) {
    requested(world, Method::GET, "/help/?question=player");
}

// A slash written as a code is a slash to the route, which reads the name decoded, so that this is
// the first page as /help/ is.
#[given("a question by the form, at the help with slashes written as codes after")]
fn a_question_after_coded_slashes(world: &mut HelpAsked) {
    requested(world, Method::GET, "/help/%2F%2f/?question=player");
}

#[given("a question by the form, asked for its headers only")]
fn a_question_for_its_headers(world: &mut HelpAsked) {
    requested(world, Method::HEAD, "/help?question=player");
}

#[given("the help opened")]
fn the_help_opened(world: &mut HelpAsked) {
    requested(world, Method::GET, "/help");
}

#[given("the help opened with an empty question")]
fn the_help_opened_with_an_empty_question(world: &mut HelpAsked) {
    requested(world, Method::GET, "/help?question=+");
}

#[given("a page beneath the help opened with a question")]
fn a_page_beneath_the_help(world: &mut HelpAsked) {
    requested(world, Method::GET, "/help/readers?question=x");
}

#[given("the API's address read")]
fn the_apis_address_read(world: &mut HelpAsked) {
    requested(world, Method::GET, "/api/site/help/search");
}

/// Whether the request is one that asks a question, and so is counted.
///
/// # Panics
///
/// Where the scenario has made no request.
fn asks(world: &HelpAsked) -> bool {
    let (method, address) = world.request.as_ref().expect("No request was made.");
    let (path, query) = match address.split_once('?') {
        Some((path, query)) => (path, Some(query)),
        None => (address.as_str(), None),
    };
    asks_a_question(method, path, query)
}

/// Checks that the request asks a question.
///
/// # Panics
///
/// Where the request asks no question, or the scenario has made no request.
#[then("the request asks a question")]
fn the_request_asks_a_question(world: &mut HelpAsked) {
    assert!(asks(world));
}

/// Checks that the request asks no question.
///
/// # Panics
///
/// Where the request asks a question, or the scenario has made no request.
#[then("the request asks no question")]
fn the_request_asks_no_question(world: &mut HelpAsked) {
    assert!(!asks(world));
}

/// What the runner carries out of these steps: `help/search.feature`, on a runtime of its own.
pub fn carried_out() -> crate::runner::Carried {
    crate::runner::Carried::with("specs/web-units/help/search.feature", |features, filter| {
        // On a runtime of tokio's, as the site answers a question. Run to the end and say what
        // happened, and fail when a step has no definition, since a scenario that quietly did
        // nothing would read as one that passed.
        let writer = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .expect("a runtime")
            .block_on(
                HelpAsked::cucumber()
                    .with_default_cli()
                    .fail_on_skipped()
                    .filter_run(features, filter),
            );
        !cucumber::writer::Stats::execution_has_failed(&writer)
    })
}
