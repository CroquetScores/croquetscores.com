//! A form sends what was typed as a request (form.feature). When the request is refused for
//! breaking its rules, the reader is not sent to an error page: the form is shown again, as it
//! was, with each rule broken said beneath the field it is about. Whoever typed it is owed every
//! rule at once, and owed it beside what they typed.
//!
//! Which field a rule is about is not the form's to say. The domain declares it with the rule and
//! the refusal carries it, so a form's fields are named for the request's, and a rule goes beneath
//! the field it reads. A rule reading more than one field is about no one of them, and is said
//! above them all.
//!
//! Nor are the words. A rule is said in the reader's language, looked up by its code, so every
//! form saying a rule says it the same way; a rule with no words is still said, in the catalogue's
//! words for one it cannot name, rather than the form showing itself again as though nothing were
//! wrong. Nothing here says anything in words of its own.
//!
//! A refused form is answered here and not by what answers failures, since what it answers with
//! is the form, which only the route that showed it can draw (SETUP.md section 7.8).

use std::collections::HashMap;
use std::fmt;

use axum::http::header::{CACHE_CONTROL, CONTENT_TYPE};
use axum::http::{HeaderMap, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use croquetscores_application::broken_rule::BrokenRule;
use croquetscores_application::failure::Failure;
use croquetscores_application::validation_behaviour::broken_by;
use serde_json::Value;

use crate::dialog::{Dialog, Kind, Problems};
use crate::language::Speaking;

/// What was typed into each field, by the field's name.
pub type Typed = HashMap<String, String>;

/// What was typed, from the body a form was sent with and the headers that say what it is.
///
/// A browser sends what was typed in each field as text, once, encoded as a form. Anything else
/// under a field's name, the field sent twice or a body that is not a form's at all, was not typed
/// into the form, and counts as nothing typed there rather than as something for the form to fail
/// on when writing it back. The TypeScript site is handed the body as Fastify read it, which reads
/// a body of JSON too and keeps whatever in it is text; here only a form's body is read, since
/// nothing a browser sends from a form is anything else.
#[must_use]
pub fn typed_from(headers: &HeaderMap, body: &[u8]) -> Typed {
    let is_a_form = headers
        .get(CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.split(';').next())
        .is_some_and(|kind| {
            kind.trim()
                .eq_ignore_ascii_case("application/x-www-form-urlencoded")
        });
    if !is_a_form {
        return Typed::new();
    }
    let mut sent: HashMap<String, Vec<String>> = HashMap::new();
    for (name, value) in url::form_urlencoded::parse(body) {
        sent.entry(name.into_owned())
            .or_default()
            .push(value.into_owned());
    }
    sent.into_iter()
        .filter_map(|(name, mut values)| (values.len() == 1).then(|| (name, values.remove(0))))
        .collect()
}

/// What was typed, from what a page's form was sent with as the site's reader of bodies read it
/// (`request_body.rs`): each field sent once as text, as `typedFrom` keeps it for the TypeScript
/// site. A field sent twice is read there as the list of what it was sent, and a body that is not
/// a form's may hold anything, and neither was typed into the form, so they count as nothing typed
/// rather than as something for the form to fail on when writing it back.
#[must_use]
pub fn typed_in(said: &Value) -> Typed {
    said.as_object().map_or_default(|fields| {
        fields
            .iter()
            .filter_map(|(name, value)| Some((name.clone(), value.as_str()?.to_owned())))
            .collect()
    })
}

fn said_once(list: &mut Vec<String>, text: String) {
    if !list.contains(&text) {
        list.push(text);
    }
}

/// The form as it is shown again once refused for breaking `broken`: what was typed back in its
/// fields, each rule beneath the field it reads, and the reader taken to the first field that
/// needs attention, or, when only the form as a whole does, to what is said above the fields.
///
/// # Panics
///
/// Where the reader's language, and the one it falls back to, have no words for a key it says, as
/// `Speaking::say` does.
#[must_use]
pub fn refused_form(
    dialog: &Dialog,
    typed: &Typed,
    broken: &[BrokenRule],
    speaking: &Speaking<'_>,
) -> Dialog {
    let nothing = HashMap::new();
    let mut beneath: HashMap<&str, Vec<String>> = HashMap::new();
    let mut above: Vec<String> = Vec::new();

    for rule in broken {
        let text = if speaking.knows(rule.code) {
            speaking.say(rule.code, &nothing)
        } else {
            speaking.say("form.otherwise", &nothing)
        };
        let only = match rule.fields.as_slice() {
            [only] => dialog
                .fields
                .iter()
                .find(|field| field.name == *only)
                .map(|field| field.name.as_str()),
            _ => None,
        };
        match only {
            Some(name) => said_once(beneath.entry(name).or_default(), text),
            None => said_once(&mut above, text),
        }
    }

    // A field before what is said above them all, where there is one: the reader can put a field
    // right, and it is what a screen reader should start on. What is said above is taken to only
    // when no field needs anything.
    let first = dialog
        .fields
        .iter()
        .position(|field| beneath.contains_key(field.name.as_str()));

    let mut shown = dialog.clone();
    shown.problems = (!above.is_empty()).then(|| Problems {
        messages: above,
        autofocus: first.is_none(),
    });
    for (place, field) in shown.fields.iter_mut().enumerate() {
        field.messages = beneath.remove(field.name.as_str()).unwrap_or_default();
        field.invalid = !field.messages.is_empty();
        field.autofocus = first == Some(place);
        // What was typed or chosen is put back, except into a password field, which has nowhere
        // to hold it: a password is never sent back to the reader. A box that was ticked is sent,
        // and one that was not is not, so it is ticked again where anything was sent for it.
        match &mut field.kind {
            Kind::Text { value, .. }
            | Kind::EmailAddress { value, .. }
            | Kind::Radio { value, .. }
            | Kind::Select { value, .. } => *value = typed.get(&field.name).cloned(),
            Kind::Checkbox { checked, .. } => *checked = typed.contains_key(&field.name),
            Kind::Password => {}
        }
    }
    shown
}

/// A form a route shows, as it is when opened fresh, with what was typed into it and how the
/// whole page around it is drawn.
///
/// Its `Debug` writes out the form, and leaves out what was typed, which may be a password, and how
/// the page is drawn, which is a function.
pub struct Form<'a> {
    /// The form, as it is when opened fresh.
    pub dialog: Dialog,
    /// What was typed into it.
    pub typed: Typed,
    /// The whole page around a dialog, as the route shows it.
    pub show: &'a (dyn Fn(&Dialog) -> String + Send + Sync),
}

impl fmt::Debug for Form<'_> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Form")
            .field("dialog", &self.dialog)
            .finish_non_exhaustive()
    }
}

/// What became of a form sent: what the request answered, or the form shown again, refused.
#[derive(Debug)]
pub enum Submitted<T> {
    /// What the request answered.
    Sent(T),
    /// The answer to send the reader: the form, shown again with what was wrong.
    Refused(Response),
}

/// Sends what the form asked for, which `send` does. A request refused for breaking its rules is
/// answered with the form shown again, and `Refused` says so, so the route does nothing more but
/// send it; any other failure is handed back, to be answered as it would be from any route.
///
/// # Errors
///
/// Whatever `send` failed with, other than the refusal of a request that broke its rules.
///
/// # Panics
///
/// Where the reader's language, and the one it falls back to, have no words for a key it says, as
/// `Speaking::say` does.
pub async fn submit_form<T>(
    form: Form<'_>,
    speaking: &Speaking<'_>,
    send: impl Future<Output = Result<T, Failure>>,
) -> Result<Submitted<T>, Failure> {
    let failure = match send.await {
        Ok(answer) => return Ok(Submitted::Sent(answer)),
        Err(failure) => failure,
    };
    let Some(broken) = broken_by(&failure) else {
        return Err(failure);
    };
    let page = (form.show)(&refused_form(&form.dialog, &form.typed, broken, speaking));
    // 422 rather than 200, because the request was not carried out, and rather than 400, because
    // it was understood and refused for what it said. Never kept by anything in between: it holds
    // what the reader typed.
    Ok(Submitted::Refused(
        (
            StatusCode::UNPROCESSABLE_ENTITY,
            [
                (CACHE_CONTROL, HeaderValue::from_static("no-store")),
                (
                    CONTENT_TYPE,
                    HeaderValue::from_static("text/html; charset=utf-8"),
                ),
            ],
            page,
        )
            .into_response(),
    ))
}
