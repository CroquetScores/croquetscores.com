//! The steps of `maintenance.feature`, in `serving/maintenance.steps.rs`: the example page and
//! command.

use crate::example_requests;
use axum::extract::{Request, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use croquetscores_application::mediator::Mediator;
use croquetscores_application::mediator::command::Stamp;
use croquetscores_application::mediator::failure::Failure;
use croquetscores_infrastructure::database::unit_of_work::UnitOfWork;
use croquetscores_web::alerts::database_outage::DatabaseOutage;
use croquetscores_web::requests::requested_at::RequestedAt;
use example_requests::{ExampleCommand, ExampleRange};
use std::sync::Arc;

use super::stand_ins::LogNothing;

/// What the example page is handed: what it reads with, and what tells the administrator when what
/// it reads with cannot reach the database, as the answer to a failure will (`errors.rs`).
#[derive(Clone)]
pub(super) struct ExamplePage {
    pub(super) unit_of_work: Arc<UnitOfWork>,
    pub(super) outage: Arc<DatabaseOutage>,
}

pub(super) async fn the_example_page(
    State(page): State<ExamplePage>,
    request: Request,
) -> Response {
    let read = page
        .unit_of_work
        .in_read_only_transaction(|| async {
            let mut connection = page.unit_of_work.connection()?;
            sqlx::query("select 1").execute(connection.get()).await?;
            Ok::<_, Failure>(())
        })
        .await;
    if read.is_ok() {
        "<p>The example page.</p>".into_response()
    } else {
        page.outage.tell(request.extensions(), Arc::new(LogNothing));
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            "The example page could not read the database.",
        )
            .into_response()
    }
}

// The range is given after the question mark, as start and end, since nothing here reads a form.
/// A route that sends the example command for the range it is given after the question mark.
///
/// # Panics
///
/// As `Mediator::send` does: where a behaviour or the example command's handler panics.
pub(super) async fn the_example_command(
    State(mediator): State<Arc<Mediator>>,
    requested_at: RequestedAt,
    request: Request,
) -> Response {
    let mut range = ExampleRange::default();
    for (name, value) in request
        .uri()
        .query()
        .unwrap_or_default()
        .split('&')
        .filter_map(|pair| pair.split_once('='))
    {
        let value = value.parse().ok();
        match name {
            "start" => range.start = value,
            "end" => range.end = value,
            _ => {}
        }
    }
    let stamp = Stamp::new(requested_at.moment(), None);
    match mediator.send(ExampleCommand::new(stamp, range)).await {
        Ok(answer) => answer.into_response(),
        Err(failure) => (StatusCode::INTERNAL_SERVER_ERROR, failure.to_string()).into_response(),
    }
}
