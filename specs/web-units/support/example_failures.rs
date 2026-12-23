//! Two example pages that fail, for the scenarios about what a page saying something went wrong
//! shows the reader (`language.feature`), and what answers their failures as the site answers
//! one.
//!
//! Neither is reachable any other way. A form never comes here: what a form sends that breaks a
//! rule is answered with the form shown again (`form.rs`), so the page for a broken rule only
//! appears where something that is not a form sends one. And nothing in the site is written to fail
//! on purpose, which is the point of the page that says it did.
//!
//! Served by the example form's site, beside the form, since that site already has everything a
//! page is drawn with. A request that breaks a rule is refused in front of any transaction, and a
//! request that fails here never reaches one, so neither needs a database.
use std::num::NonZeroU32;
use std::sync::Arc;

use async_trait::async_trait;
use axum::Router;
use axum::extract::{Request, State};
use axum::routing::get;
use croquetscores_application::mediator::Mediator;
use croquetscores_application::mediator::command::Stamp;
use croquetscores_application::mediator::failure::Failure;
use croquetscores_application::ports::email::email_sender::{EmailSender, OutgoingEmail};
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_web::alerts::database_outage::{DatabaseOutage, Log, TellingTheAdministrator};
use croquetscores_web::email::email_writer::{SendingEmails, WebEmailWriter};
use croquetscores_web::readers::reader::reader_of;
use croquetscores_web::requests::requested_at::RequestedAt;
use croquetscores_web::serving::assets::Assets;
use croquetscores_web::serving::errors::{
    ErrorMapping, ErrorReport, Failed, FailedRequest, ServerLogger,
};

use crate::example_form::ExampleFormCommand;
use crate::scenario_languages::scenario_languages;

/// Where the example page whose request breaks a rule is served.
pub const EXAMPLE_REFUSED_PATH: &str = "/example-refused";
/// Where the example page that fails is served.
pub const EXAMPLE_FAILED_PATH: &str = "/example-failed";

/// The two example pages, sending what they send to `mediator`, the example form's.
pub fn example_failures(mediator: Arc<Mediator>) -> Router {
    Router::new()
        .route(EXAMPLE_REFUSED_PATH, get(refused))
        .route(EXAMPLE_FAILED_PATH, get(failed))
        .with_state(mediator)
}

/// Nothing filled in, so the example form's rules refuse it: a page whose request breaks its rules,
/// arriving at the error mapping because there is no form here to show again. Stamped with the
/// moment and the reader as the form stamps what it sends.
///
/// # Panics
///
/// As `Mediator::send` does: where a behaviour of `mediator`, or the handler it sends to, panics,
/// which neither of the example form's does.
async fn refused(
    State(mediator): State<Arc<Mediator>>,
    at: RequestedAt,
    request: Request,
) -> Result<String, Failed> {
    let stamp = Stamp::new(at.moment(), reader_of(request.extensions()));
    mediator
        .send(ExampleFormCommand::nothing_typed(stamp))
        .await
        .map_err(Failed)
}

/// Ours, and nothing the reader did: the failure the site has no answer for but a reference to find
/// it in the log by.
async fn failed() -> Result<String, Failed> {
    Err(Failed(Failure::from("The example page failed on purpose.")))
}

/// Nobody is told of a failure here, since nobody would read what they were told: what the
/// scenarios ask is what the reader is shown. The error report's telling is its own feature's.
struct TellNobody;

impl ErrorReport for TellNobody {
    fn tell(&self, _failed: &FailedRequest<'_>, _reference: &str, _log: Arc<dyn Log>) {}
}

/// Handed what nothing here ever sends: the site has no administrator to tell of an outage, and no
/// database to be out of reach of.
struct SendNothing;

#[async_trait]
impl EmailSender for SendNothing {
    async fn send(&self, _email: OutgoingEmail, _at: ReadOnlyDate) -> Result<(), Failure> {
        Ok(())
    }
}

/// What the example form's site answers a failure with, drawing its pages with `assets`.
pub fn error_mapping(assets: Arc<Assets>) -> ErrorMapping {
    let writer = WebEmailWriter::new(
        scenario_languages(),
        SendingEmails {
            from_name: "Croquet Scores".to_owned(),
        },
    );
    ErrorMapping {
        assets,
        database_outage: Arc::new(DatabaseOutage::new(TellingTheAdministrator {
            administrator: None,
            from: "site@example.com".to_owned(),
            interval_minutes: NonZeroU32::MIN,
            writer: Arc::new(writer),
            sender: Arc::new(SendNothing),
        })),
        error_report: Arc::new(TellNobody),
        administrator: "administrator@example.com".to_owned(),
        version: None,
        logger: Arc::new(ServerLogger),
    }
}
