//! A question put to the help, and the pages that answer it (`help/search.feature`, and
//! `help_search.feature` against the running site).
//!
//! Asked by the API, for the panel's script, and by the first page of the help, for its form, and
//! answered here once for both, so that the two cannot give different answers.

use std::fmt;
use std::future::Future;

use axum::http::Method;
use croquetscores_application::mediator::failure::Failure;
use croquetscores_application::ports::help_search_index::{
    HelpSearchResult, SNIPPET_END, SNIPPET_START,
};
use url::form_urlencoded;

use crate::help::pages::HELP_PATH;
use crate::help::search_configurations::help_search_rules_of;
use crate::help::synonyms::{expand_question, help_synonyms_of};
use crate::page::layout::encoded_component;
use crate::writing::escape::escape;

/// The longest a question may be, in characters a reader sees. A question is a sentence; one
/// longer is a page pasted in, and is one the index would be asked to look every word of up.
pub const LONGEST_QUESTION: usize = 200;

/// How many questions one address may ask in a minute, by the API or by the form, counted with
/// the site's other limits on what is asked with no session (`requests/anonymous_limit.rs`). Sixty is a
/// question a second, far past anything typed; a page showing results as they are typed asks once
/// the typing pauses, not at each key.
pub const QUESTIONS_A_MINUTE: u32 = 60;

/// The field a question is typed in, and sent in by the form.
pub const HELP_SEARCH_FIELD: &str = "question";

/// Where the API answers a question.
pub const HELP_SEARCH_API_PATH: &str = "/api/site/help/search";

/// Why a question was not answered: there was none, or it was too long to be one. Named by
/// codes, which is what a program is answered with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HelpQuestionRefused {
    /// No question was asked.
    QuestionMissing,
    /// The question was too long to be one.
    QuestionTooLong,
}

impl fmt::Display for HelpQuestionRefused {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.code())
    }
}

impl std::error::Error for HelpQuestionRefused {}

impl HelpQuestionRefused {
    /// What the refusal is named by.
    #[must_use]
    pub fn code(self) -> &'static str {
        match self {
            Self::QuestionMissing => "HelpSearch.QuestionMissing",
            Self::QuestionTooLong => "HelpSearch.QuestionTooLong",
        }
    }
}

/// A page that answers a question, as it is shown.
#[derive(Debug, Clone, PartialEq)]
pub struct HelpAnswer {
    /// What the page is called.
    pub title: String,
    /// Where the page is.
    pub url: String,
    /// Safe to put in a page as it is: the words are escaped and the ones that matched are in
    /// `<mark>`. Done here and not by whoever shows it, which would have to escape the text and
    /// only then put the marks back.
    pub snippet: String,
    /// How well it answers, between 0 and 1: more for a better answer, and only to be compared
    /// with the others answering the same question.
    pub score: f64,
}

/// `text` with JavaScript's `trim` taken to it, which is how a question is read: Unicode's white
/// space and the byte order mark at either end, and not the next line character, which
/// JavaScript does not count as space where Rust does.
#[must_use]
pub fn trimmed_as_javascript_does(text: &str) -> &str {
    text.trim_matches(is_javascript_space)
}

/// A space as JavaScript's `\s` and `trim` read one.
#[must_use]
pub fn is_javascript_space(character: char) -> bool {
    (character.is_whitespace() && character != '\u{85}') || character == '\u{feff}'
}

/// The pages of the help that answer `asked`, best first, from the language with `tag`, and from
/// `fallback_tag` where that has none: a reader asking for help has little use for an answer that
/// says there is none, which is how the pages themselves are shown. `search` is the index, asked
/// with a language's tag, the rules it is searched by and the words of the question as Postgres is
/// asked for them; `address_of` is where the help puts a page. A question that is not text, or
/// nothing but space, is no question.
///
/// Answered as a refusal within the answer, since a refused question is an answer to the reader
/// and not a fault: the outer failure is only the index's.
///
/// # Errors
///
/// The index's own failure.
pub async fn answer_help_question<Search, Searched>(
    asked: Option<&str>,
    tag: &str,
    fallback_tag: Option<&str>,
    search: Search,
    address_of: impl Fn(&str) -> String,
) -> Result<Result<Vec<HelpAnswer>, HelpQuestionRefused>, Failure>
where
    Search: Fn(String, String, String) -> Searched,
    Searched: Future<Output = Result<Vec<HelpSearchResult>, Failure>>,
{
    let question = asked.map_or_default(trimmed_as_javascript_does);
    if question.is_empty() {
        return Ok(Err(HelpQuestionRefused::QuestionMissing));
    }
    // In characters and not in bytes, as JavaScript counts a string spread into its code points.
    if question.chars().count() > LONGEST_QUESTION {
        return Ok(Err(HelpQuestionRefused::QuestionTooLong));
    }
    let mut found = searched_in(tag, question, &search).await?;
    if found.is_empty()
        && let Some(fallback_tag) = fallback_tag.filter(|fallback| *fallback != tag)
    {
        found = searched_in(fallback_tag, question, &search).await?;
    }
    Ok(Ok(found
        .into_iter()
        .map(|result| HelpAnswer {
            url: address_of(&result.name),
            snippet: marked(&result.snippet),
            title: result.title,
            score: result.score,
        })
        .collect()))
}

// A language with no rules to be searched by has nothing to say, rather than being searched by
// another's.
async fn searched_in<Search, Searched>(
    tag: &str,
    question: &str,
    search: &Search,
) -> Result<Vec<HelpSearchResult>, Failure>
where
    Search: Fn(String, String, String) -> Searched,
    Searched: Future<Output = Result<Vec<HelpSearchResult>, Failure>>,
{
    let Some(rules) = help_search_rules_of(tag) else {
        return Ok(Vec::new());
    };
    let expanded = expand_question(question, help_synonyms_of(tag).unwrap_or_default());
    search(tag.to_owned(), rules.as_str().to_owned(), expanded.query).await
}

fn marked(snippet: &str) -> String {
    escape(snippet)
        .replace(SNIPPET_START, "<mark>")
        .replace(SNIPPET_END, "</mark>")
}

/// Where the help puts the page called `name`, which has no address of its own: each step of the
/// name written as a part of an address is, so that a name with a space or a # in it is still one
/// that can be followed.
#[must_use]
pub fn help_address(name: &str) -> String {
    if name.is_empty() {
        return HELP_PATH.to_owned();
    }
    let steps: Vec<String> = name.split('/').map(encoded_component).collect();
    format!("{HELP_PATH}/{}", steps.join("/"))
}

/// The question a request to the first page of the help asks by its form, from the query of its
/// address: nothing where nothing was typed, or where the field was sent more than once. Read
/// here once, for the page that searches and for the limit that counts the searches, so that
/// they cannot disagree about which requests ask a question.
#[must_use]
pub fn question_asked(query: Option<&str>) -> String {
    let mut typed = form_urlencoded::parse(query.unwrap_or_default().as_bytes())
        .filter(|(field, _)| field == HELP_SEARCH_FIELD)
        .map(|(_, typed)| typed);
    match (typed.next(), typed.next()) {
        (Some(typed), None) => trimmed_as_javascript_does(&typed).to_owned(),
        _ => String::new(),
    }
}

/// Whether a request by `method` to `path`, with `query` after it, asks the help a question: by the
/// API, or by the form on the first page, which answers it at /help with any number of slashes
/// after it, written as they are or as codes, and when asked only for its headers as well, since
/// the search is run all the same. This counts every request that is answered.
#[must_use]
pub fn asks_a_question(method: &Method, path: &str, query: Option<&str>) -> bool {
    (method == Method::POST && path == HELP_SEARCH_API_PATH)
        || ((method == Method::GET || method == Method::HEAD)
            && is_the_first_page(path)
            && !question_asked(query).is_empty())
}

// Whether `path` is the help's first page: /help, or /help with nothing but slashes after it. The
// route reads the name beneath /help decoded and with its last slashes trimmed, so that a slash
// written as a code is one too, and the path is read here as the route reads it.
fn is_the_first_page(path: &str) -> bool {
    let Some(mut after) = path.strip_prefix(HELP_PATH) else {
        return false;
    };
    if !(after.is_empty() || after.starts_with('/')) {
        return false;
    }
    loop {
        if let Some(rest) = after.strip_prefix('/') {
            after = rest;
        } else if after
            .get(..3)
            .is_some_and(|code| code.eq_ignore_ascii_case("%2F"))
        {
            after = &after[3..];
        } else {
            return after.is_empty();
        }
    }
}
