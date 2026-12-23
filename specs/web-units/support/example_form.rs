// An example form, for the scenarios about how a form behaves once what it sends is refused. It
// asks for the validator's example range, a start, an end and a step, and a passphrase, and sends
// them in an example request of its own. It means nothing: whatever a form does when refused, this
// one does too.
//
// Its fields are named for the request's, so each rule the request breaks goes beneath the field
// the domain says it reads, and every word it shows comes from the reader's language
// (languages.rs).
//
// Opened with ?notice=example, it carries a notice, for the scenario about where a reader is taken
// when a form with a notice is refused; the form posts back to the same address, so the notice is
// still there once it has been. Opened with ?refused=example, it arrives already saying something
// above its fields, without asking for the reader to be taken there, as the sign in page does when
// Google has refused the reader.
//
// It is served by a site put together here from the web tier's own parts, as the composition root
// will put the real one together: who the reader is, the website a request is for, the language
// and the theme it is read in, the moment it arrived, the site's own files, which a page in a
// browser asks for and is drawn with, and the answer to a failure, which is drawn with all of
// them. It serves two example pages that fail beside the form (example_failures.rs). The
// scenarios only ever send it something that breaks a rule, so nothing it sends gets as far as a
// transaction, and no database is needed: its mediator has the application's validation and
// nothing else. This site needs no database, and so has none.
use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;

use async_trait::async_trait;
use axum::Router;
use axum::body::to_bytes;
use axum::extract::Request;
use axum::http::header::CONTENT_TYPE;
use axum::http::request::Parts;
use axum::http::{HeaderValue, StatusCode};
use axum::response::{IntoResponse, Redirect, Response};
use axum::routing::get;
use croquetscores_application::mediator::Mediator;
use croquetscores_application::mediator::broken_rule::{BrokenRule, from_broken};
use croquetscores_application::mediator::command::{Command, Stamp};
use croquetscores_application::mediator::command_handler::CommandHandler;
use croquetscores_application::mediator::command_validator::CommandValidator;
use croquetscores_application::mediator::failure::Failure;
use croquetscores_application::mediator::validation_behaviour::ValidationBehaviour;
use croquetscores_domain::validation::{
    Code, Field as RuleField, FieldRule, SpanningRule, Validator,
};
use croquetscores_web::languages::page_words::{speak_to_requests, speaking_of};
use croquetscores_web::page::dialog::{Dialog, Field, Kind, Problems, render_dialog};
use croquetscores_web::page::form::{Form, Submitted, submit_form, typed_from};
use croquetscores_web::page::layout::{Frame, Shell, render};
use croquetscores_web::page::theme::{read_themes, theme_of};
use croquetscores_web::readers::reader::{
    has_password, know_the_reader, reader_known, reader_of, signed_in,
};
use croquetscores_web::requests::requested_at::{RequestedAt, machine_clock, stamp_requests};
use croquetscores_web::requests::security_headers::register_security_headers;
use croquetscores_web::serving::assets::{
    ASSET_REQUESTS_A_MINUTE, Assets, read_assets, register_assets,
};
use croquetscores_web::serving::errors::{Failed, map_errors};
use croquetscores_web::serving::site::{place_requests, site_name_of, website_of};
use cucumber::{given, when};

use crate::browser::Browsing;
use crate::example_failures::{error_mapping, example_failures};
use crate::example_requests::{ExampleCommand, ExampleCommandValidator, ExampleRange};
use crate::scenario_languages::scenario_languages;
use crate::scenario_reader::ReaderTheScenariosSet;

/// Where the example form is served.
pub const EXAMPLE_FORM_PATH: &str = "/example-form";
/// Where the example form is served carrying a notice.
pub const EXAMPLE_FORM_WITH_NOTICE_PATH: &str = "/example-form?notice=example";
/// Where the example form is served already saying something above its fields.
pub const EXAMPLE_FORM_REFUSED_PATH: &str = "/example-form?refused=example";

// Said by every feature the example form is opened in, so here with the form.
/// Opens the example form in the scenario's browser.
///
/// # Panics
///
/// Where the example form could not be opened, as `Browsing::open` says.
#[given("the example form is open")]
#[when("the example form is opened")]
async fn the_example_form_is_open(browsing: &mut Browsing) {
    browsing.open(EXAMPLE_FORM_PATH).await;
}

/// What breaks the rules no catalogue has words for, typed into the passphrase field.
pub const UNWORDED_PASSPHRASE: &str = "unworded passphrase";

/// What the example form sends: a range, which is its own fields, and a passphrase. The example
/// command would do but for the passphrase, and adding one to it would give every feature using it
/// a rule to break.
#[derive(Debug)]
pub struct ExampleFormCommand {
    stamp: Stamp,
    range: ExampleRange,
    passphrase: Option<String>,
}

impl ExampleFormCommand {
    /// The command the form sends with nothing typed into it.
    pub fn nothing_typed(stamp: Stamp) -> Self {
        Self {
            stamp,
            range: ExampleRange::default(),
            passphrase: None,
        }
    }
}

impl Command for ExampleFormCommand {
    type Answer = String;

    fn stamp(&self) -> &Stamp {
        &self.stamp
    }
}

// The example passphrase and its rules, which exist only to exercise a rule written for something
// smaller than the request carrying it. The candidate is the passphrase alone, so its rules know
// nothing of any request and call what they read "value"; whatever validates a request carrying
// one says which of the request's fields it is in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Value;

impl RuleField for Value {
    fn name(self) -> &'static str {
        "value"
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PassphraseCode {
    Missing,
    TooShort,
}

impl Code for PassphraseCode {
    fn as_str(self) -> &'static str {
        match self {
            Self::Missing => "Passphrase.Missing",
            Self::TooShort => "Passphrase.TooShort",
        }
    }
}

/// The fewest characters a passphrase may have.
const SHORTEST_PASSPHRASE: usize = 12;

/// Whether the passphrase was left out or left empty.
#[expect(
    clippy::ref_option,
    reason = "a validator's rule is handed its field by reference, and this field is an `Option`"
)]
fn missing(passphrase: &Option<String>) -> bool {
    passphrase.as_deref().is_none_or(str::is_empty)
}

const PASSPHRASES: Validator<Option<String>, Value, PassphraseCode> = Validator::new(
    &[
        FieldRule {
            field: Value,
            code: PassphraseCode::Missing,
            is_broken_by: missing,
        },
        FieldRule {
            field: Value,
            code: PassphraseCode::TooShort,
            is_broken_by: |passphrase| {
                !missing(passphrase)
                    && passphrase.as_deref().unwrap_or_default().chars().count()
                        < SHORTEST_PASSPHRASE
            },
        },
    ],
    &[],
);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FormField {
    Start,
    End,
    Passphrase,
}

impl RuleField for FormField {
    fn name(self) -> &'static str {
        match self {
            Self::Start => "start",
            Self::End => "end",
            Self::Passphrase => "passphrase",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum UnwordedCode {
    Unworded,
    AlsoUnworded,
    UnwordedRange,
}

impl Code for UnwordedCode {
    fn as_str(self) -> &'static str {
        match self {
            Self::Unworded => "Example.Unworded",
            Self::AlsoUnworded => "Example.AlsoUnworded",
            Self::UnwordedRange => "Example.UnwordedRange",
        }
    }
}

fn is_unworded(command: &ExampleFormCommand) -> bool {
    command.passphrase.as_deref() == Some(UNWORDED_PASSPHRASE)
}

/// Rules that no catalogue anywhere has words for, so that what a form shows for such a rule can be
/// seen. They are the example form's own rather than the example range's or the example
/// passphrase's, because those are asked about the example requests by the validator's feature and
/// the validation behaviour's, which hold them to the rules they have.
///
/// Two of them are broken by the same passphrase, so that one place has two unworded rules to say
/// and the form can be seen saying it once. The passphrase that breaks them is past the length the
/// passphrase's own rules ask for, so nothing else is said beneath that field while they are.
const UNWORDED: Validator<ExampleFormCommand, FormField, UnwordedCode> = Validator::new(
    &[
        FieldRule {
            field: FormField::Passphrase,
            code: UnwordedCode::Unworded,
            is_broken_by: is_unworded,
        },
        FieldRule {
            field: FormField::Passphrase,
            code: UnwordedCode::AlsoUnworded,
            is_broken_by: is_unworded,
        },
    ],
    &[SpanningRule {
        reads: &[FormField::Start, FormField::End],
        code: UnwordedCode::UnwordedRange,
        // Neither one typed is not the same start and end: it is a form sent empty, which the
        // range's own rules are about, and which two of these scenarios send on purpose.
        is_broken_by: |command| {
            command.range.start.is_some() && command.range.start == command.range.end
        },
    }],
);

/// The range's rules, the passphrase's and the form's own, one set after another. The passphrase's
/// are written for a passphrase alone, and say they read its "value"; here, where it is known which
/// of the request's fields holds it, they are said to read that one.
struct ExampleFormCommandValidator;

impl CommandValidator for ExampleFormCommandValidator {
    type Command = ExampleFormCommand;

    fn validate(&self, command: &ExampleFormCommand) -> Vec<BrokenRule> {
        let stamp = Stamp::new(command.stamp.requested_at(), None);
        let mut broken =
            ExampleCommandValidator.validate(&ExampleCommand::new(stamp, command.range));
        broken.extend(
            from_broken(PASSPHRASES.check(&command.passphrase))
                .into_iter()
                .map(|rule| BrokenRule {
                    fields: vec!["passphrase".into()],
                    ..rule
                }),
        );
        broken.extend(from_broken(UNWORDED.check(command)));
        broken
    }
}

struct Recorded;

#[async_trait]
impl CommandHandler for Recorded {
    type Command = ExampleFormCommand;

    async fn handle(&self, _command: &ExampleFormCommand) -> Result<String, Failure> {
        Ok("recorded".to_owned())
    }
}

/// How the form was opened, which its address says.
fn opened_with(parts: &Parts, name: &str) -> bool {
    url::form_urlencoded::parse(parts.uri.query().unwrap_or_default().as_bytes())
        .any(|(key, value)| key == name && value == "example")
}

/// The example form as the reader of the request with `parts` is shown it, nothing typed in yet.
///
/// # Panics
///
/// Where the request was never spoken to, as `speaking_of` says, or where the reader's language,
/// and the one it falls back to, have no words for one of the form's keys.
fn dialog_for(parts: &Parts) -> Dialog {
    let speaking = speaking_of(&parts.extensions);
    let nothing = HashMap::new();
    let say = |key: &str| speaking.say(key, &nothing);
    let field = |name: &str, kind: Kind| Field {
        name: name.to_owned(),
        label: say(&format!("example.{name}")),
        kind,
        autocomplete: "off".to_owned(),
        messages: Vec::new(),
        invalid: false,
        autofocus: false,
        only_when: None,
    };
    let text = || Kind::Text {
        value: None,
        suggestions: None,
    };
    let with_notice = opened_with(parts, "notice");
    Dialog {
        title: say("example.title"),
        action: if with_notice {
            EXAMPLE_FORM_WITH_NOTICE_PATH
        } else {
            EXAMPLE_FORM_PATH
        }
        .to_owned(),
        notice: with_notice.then(|| say("example.notice")),
        problems: opened_with(parts, "refused").then(|| Problems {
            messages: vec![say("example.refused")],
            autofocus: false,
        }),
        fields: vec![
            field("start", text()),
            field("end", text()),
            field("step", text()),
            field("passphrase", Kind::Password),
        ],
        submit: say("example.submit"),
        elsewhere: Vec::new(),
        hidden: Vec::new(),
        alternative: None,
    }
}

/// The whole page around a dialog, as a page of the site is drawn.
///
/// # Panics
///
/// As `render` does: where the request was never spoken to or never placed on a website, where
/// the reader's language, and the one it falls back to, have no words for a key the page says, or
/// where a file the page names is not among the site's.
fn page_of(assets: &Assets, parts: &Parts, shown: &Dialog) -> String {
    let speaking = speaking_of(&parts.extensions);
    let nothing = HashMap::new();
    let title = speaking.say("example.title", &nothing);
    let path = parts.uri.to_string();
    let body = render_dialog(shown);
    render(
        assets,
        &Shell {
            title: &title,
            description: None,
            header_title: None,
            tournament: None,
            sections: None,
            current_section: None,
            secondary: None,
            stylesheet: None,
            current_path: Some(EXAMPLE_FORM_PATH),
            this_year: croquetscores_web::requests::requested_at::this_year_of(&parts.extensions),
            theme: theme_of(&parts.extensions),
            page_name: None,
            search_text: None,
            signed_in: signed_in(&parts.extensions),
            has_password: has_password(&parts.extensions),
            reader_known: reader_known(&parts.extensions),
            speaking,
            site_name: site_name_of(&parts.extensions),
            try_website: website_of(&parts.extensions).is_try(),
            path: &path,
            frame: Frame::Bare,
            body: &body,
            without_scripting: None,
            administrator_email_address: "administrator@example.com",
            version: None,
        },
    )
}

fn html(page: String) -> Response {
    (
        [(
            CONTENT_TYPE,
            HeaderValue::from_static("text/html; charset=utf-8"),
        )],
        page,
    )
        .into_response()
}

/// Answers what the example form sends: the form shown again where what it sends is refused, and
/// the reader taken back to the form where it is not.
///
/// # Panics
///
/// - Where the request was never stamped with the moment it arrived.
/// - Where the request was never spoken to, or never placed on a website.
/// - Where the reader's language, and the one it falls back to, have no words for a key the page
///   says.
/// - Where a file the page names is not among the site's.
async fn sent(mediator: &Mediator, assets: &Assets, request: Request) -> Response {
    let (parts, body) = request.into_parts();
    let Ok(body) = to_bytes(body, usize::MAX).await else {
        return StatusCode::BAD_REQUEST.into_response();
    };
    let typed = typed_from(&parts.headers, &body);
    // Nothing typed is nothing asked for; anything else is read as a whole number, and what
    // cannot be read as one is nothing asked for too. No scenario types one.
    let number_of = |name: &str| {
        typed
            .get(name)
            .map(|text| text.trim())
            .filter(|text| !text.is_empty())
            .and_then(|text| text.parse().ok())
    };
    let requested_at = parts
        .extensions
        .get::<RequestedAt>()
        .expect("every request is stamped")
        .moment();
    let command = ExampleFormCommand {
        stamp: Stamp::new(requested_at, reader_of(&parts.extensions)),
        range: ExampleRange {
            start: number_of("start"),
            end: number_of("end"),
            step: number_of("step"),
        },
        passphrase: typed.get("passphrase").cloned(),
    };
    let show = |shown: &Dialog| page_of(assets, &parts, shown);
    let form = Form {
        dialog: dialog_for(&parts),
        typed: typed.clone(),
        show: &show,
    };
    match submit_form(
        form,
        &speaking_of(&parts.extensions),
        mediator.send(command),
    )
    .await
    {
        Ok(Submitted::Refused(answer)) => answer,
        Ok(Submitted::Sent(_)) => Redirect::to(EXAMPLE_FORM_PATH).into_response(),
        Err(failure) => Failed(failure).into_response(),
    }
}

/// The site the example form is served by.
///
/// # Panics
///
/// Where the site's own files, in the repository's assets folder, cannot be read.
pub fn example_site() -> Router {
    let validation = ValidationBehaviour::default();
    validation
        .register_command(ExampleFormCommandValidator)
        .expect("the example form's validator registered");
    let mut mediator = Mediator::default();
    mediator.add_command_behaviour(validation);
    mediator
        .handle_command(Recorded)
        .expect("the example form's handler registered");
    let mediator = Arc::new(mediator);
    let assets = Arc::new(
        read_assets(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets"))
            .expect("the site's files read"),
    );

    let shown = Arc::clone(&assets);
    let posted = Arc::clone(&assets);
    let failing = example_failures(Arc::clone(&mediator));
    let pages = Router::new().route(
        EXAMPLE_FORM_PATH,
        get(move |request: Request| async move {
            let (parts, _) = request.into_parts();
            html(page_of(&shown, &parts, &dialog_for(&parts)))
        })
        .post(move |request: Request| async move { sent(&mediator, &posted, request).await }),
    );
    let pages = pages.merge(failing);

    // Each part is laid over those beneath it, as the composition root lays them: the reader,
    // the language and the theme over the pages that ask for them, the site's files beside them,
    // the placing of each request on its website over all of that, the answer to a failure over
    // everything it is drawn with, then the moment it arrived, and the security headers over
    // everything.
    let site = know_the_reader(pages, Arc::new(ReaderTheScenariosSet));
    let site = speak_to_requests(read_themes(site), scenario_languages());
    let site = register_assets(site, Arc::clone(&assets), &[], ASSET_REQUESTS_A_MINUTE);
    let site = map_errors(place_requests(site, &[]), error_mapping(assets));
    register_security_headers(stamp_requests(site, machine_clock()))
}
