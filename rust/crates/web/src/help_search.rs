//! A question put to the help, and the pages that answer it, as `helpSearch.ts` answers it for the
//! TypeScript site (`help_search.feature`, and helpSearch.feature against the running site).
//!
//! Asked by the API, for the panel's script, and by the first page of the help, for its form, and
//! answered here once for both, so that the two cannot give different answers.

use std::fmt;
use std::future::Future;
use std::net::SocketAddr;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use axum::Router;
use axum::extract::{ConnectInfo, Request, State};
use axum::http::header::{CACHE_CONTROL, RETRY_AFTER};
use axum::http::{HeaderValue, Method, StatusCode};
use axum::middleware::{Next, from_fn_with_state};
use axum::response::{IntoResponse, Response};
use croquetscores_application::failure::Failure;
use croquetscores_application::help_search_index::{HelpSearchResult, SNIPPET_END, SNIPPET_START};
use url::form_urlencoded;

use crate::assets::Counts;
use crate::errors::{Failed, WithStatus};
use crate::escape::escape;
use crate::help_pages::HELP_PATH;
use crate::help_search_configurations::help_search_rules_of;
use crate::help_synonyms::{expand_question, help_synonyms_of};
use crate::layout::encoded_component;
use crate::trusted_proxy::{Believed, counted_from};

/// The longest a question may be, in characters a reader sees. A question is a sentence; one
/// longer is a page pasted in, and is one the index would be asked to look every word of up.
pub const LONGEST_QUESTION: usize = 200;

/// How many questions one address may ask in a minute, by the API or by the form. Sixty is a
/// question a second, far past anything typed; a page showing results as they are typed asks once
/// the typing pauses, not at each key.
pub const QUESTIONS_A_MINUTE: u32 = 60;

/// The field a question is typed in, and sent in by the form.
pub const HELP_SEARCH_FIELD: &str = "question";

/// Where the API answers a question.
pub const HELP_SEARCH_API_PATH: &str = "/api/site/help/search";

/// Why a question was not answered: there was none, or it was too long to be one. Named by the
/// codes the TypeScript site names them by, which is what a program is answered with.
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

/// The router given, with the questions an address asks counted, by the API and by the form
/// together, in one count, since two counts would allow twice what is meant; and one past
/// `questions_a_minute` in the minute since its first refused with 429 and how long to wait.
///
/// Only a request that asks something is counted: opening the help is not asking it, and a reader
/// is never turned away from the help for reading it. The address is the one `trusted_proxies` say
/// a request is to be read as coming from (`trusted_proxy.rs`), and the count is kept in this
/// process by the machine's clock, as the site's files are counted (assets.rs) and as the
/// TypeScript site's rate limiter counts these.
///
/// A layer, and so it covers only the routes already on the router: laid once the help and the
/// API are on it.
///
/// # Panics
///
/// Where one of `trusted_proxies` is neither an address nor a range, which the loader of the
/// site's settings refuses before anything is built.
pub fn limit_questions<S>(
    router: Router<S>,
    trusted_proxies: &[String],
    questions_a_minute: u32,
) -> Router<S>
where
    S: Clone + Send + Sync + 'static,
{
    let limit = Arc::new(QuestionLimit {
        believed: Believed::of(trusted_proxies),
        most: questions_a_minute,
        counts: Mutex::new(Counts::default()),
    });
    router.layer(from_fn_with_state(limit, limited))
}

/// The question a request to the first page of the help asks by its form, from the query of its
/// address: nothing where nothing was typed, or where the field was sent more than once, which
/// Fastify reads as a list and the TypeScript site as no question. Read here once, for the page
/// that searches and for the limit that counts the searches, so that they cannot disagree about
/// which requests ask a question.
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
/// the search is run all the same. The TypeScript site's limit counts only GET at /help itself, so
/// that a question asked at /help/ or by HEAD is answered there and not counted; this counts every
/// request that is answered.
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

struct QuestionLimit {
    believed: Option<Believed>,
    most: u32,
    counts: Mutex<Counts>,
}

async fn limited(
    State(limit): State<Arc<QuestionLimit>>,
    request: Request,
    next: Next,
) -> Response {
    if !asks_a_question(
        request.method(),
        request.uri().path(),
        request.uri().query(),
    ) {
        return next.run(request).await;
    }
    // As for the site's files: a request with no address of its connection is a server put
    // together wrongly, and is refused so that it is noticed, since counted as though from one
    // address every reader would share one reader's allowance.
    let Some(ConnectInfo(connection)) = request.extensions().get::<ConnectInfo<SocketAddr>>()
    else {
        return Failed(Failure::from(
            "The help was asked a question over a connection with no address.",
        ))
        .into_response();
    };
    let forwarded: Vec<&str> = request
        .headers()
        .get_all("x-forwarded-for")
        .iter()
        .filter_map(|written| written.to_str().ok())
        .collect();
    let address = counted_from(connection.ip(), &forwarded, limit.believed.as_ref());
    let wait = limit
        .counts
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .ask(address, Instant::now(), limit.most);
    match wait {
        None => next.run(request).await,
        Some(wait) => told_to_wait(wait),
    }
}

// Refused as a failure whose status it chose, so that it is answered as errors.rs answers any
// other, a page with the site's shell or the API's shape, as the TypeScript site's limit is
// answered by its handler of errors; with no code, since the TypeScript site gives it none; and
// logged as information, since an address that has used its allowance is nothing to look at. The
// answer that says to wait is for the one who asked, now, and is kept by nothing.
fn told_to_wait(wait: Duration) -> Response {
    // In whole seconds, rounded up, so that a reader who waits as long as they are told is let
    // through.
    let seconds = wait.as_secs() + u64::from(wait.subsec_nanos() > 0);
    let refusal = WithStatus::new(
        StatusCode::TOO_MANY_REQUESTS,
        format!("Rate limit exceeded, retry in {seconds} seconds"),
    )
    .logged_as_information();
    let mut response = Failed(Box::new(refusal)).into_response();
    let headers = response.headers_mut();
    headers.insert(RETRY_AFTER, HeaderValue::from(seconds));
    headers.insert(CACHE_CONTROL, HeaderValue::from_static("no-store"));
    response
}
