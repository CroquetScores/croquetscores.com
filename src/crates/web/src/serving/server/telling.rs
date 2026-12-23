//! The composition root, in `serving/server.rs`: what tells the administrator of a failure and of
//! an outage, and the queue of email to send.

use crate::alerts::database_outage::{DatabaseOutage, TellingTheAdministrator};
use crate::alerts::error_report::{EmailedErrorReport, TellingOfFailures};
use crate::email::email_queue_sending::QueueToSend;
use async_trait::async_trait;
use croquetscores_application::mediator::failure::Failure;
use croquetscores_application::ports::email::email_sender::EmailSender;
use croquetscores_application::ports::email::email_writer::EmailWriter;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_infrastructure::config::Config;
use croquetscores_infrastructure::postgres::email_queue::PostgresEmailQueue;
use std::sync::Arc;

use super::application::Application;

/// What tells the administrator of a failure of the server's own (`error_report.rs`): the
/// administrator the settings name is told, from that same address, as the database outage tells
/// them, in an email written by `writer` and handed straight to `sender`, which is whatever sends
/// the site's email, without the queue. What serves the site hands it to the error mapping
/// ([`ErrorMapping`]) with the rest of what a failure is answered with.
#[must_use]
pub fn report_failures(
    config: &Config,
    writer: Arc<dyn EmailWriter>,
    sender: Arc<dyn EmailSender>,
) -> EmailedErrorReport {
    EmailedErrorReport::new(TellingOfFailures {
        administrator: config.administrator_email_address.clone(),
        from: config.administrator_email_address.clone(),
        writer,
        sender,
    })
}

/// What tells the administrator that the database cannot be reached (`database_outage.rs`): the
/// administrator the settings name is told, from that same address, at most once in each interval
/// the settings say, in an email written by `writer` and handed straight to `sender`, without the
/// queue, which is in the database and so is down with it. What serves the site hands it to the
/// error mapping ([`ErrorMapping`]) beside the error report.
#[must_use]
pub fn tell_of_outages(
    config: &Config,
    writer: Arc<dyn EmailWriter>,
    sender: Arc<dyn EmailSender>,
) -> DatabaseOutage {
    DatabaseOutage::new(TellingTheAdministrator {
        administrator: Some(config.administrator_email_address.clone()),
        from: config.administrator_email_address.clone(),
        interval_minutes: config.database_unreachable_email_interval_minutes,
        writer,
        sender,
    })
}

/// What the sending of the email queue sends (`email_queue_sending.rs`), on a site given no token:
/// the queue every operation queues to, writing with `writer` and sending with `sender`, and
/// sealing and opening with the accounts' keys. Whatever serves the site starts the sending once
/// it is listening, and stops it before it closes the pool.
///
/// Nothing on a site given a token: what such a site has queued is what a scenario reads from
/// the queue through the control, and an email sent is an email taken out of the queue before
/// the scenario read it.
#[must_use]
pub fn the_email_queue_to_send(
    application: &Application,
    writer: Arc<dyn EmailWriter>,
    sender: Arc<dyn EmailSender>,
) -> Option<Arc<dyn QueueToSend>> {
    if application.test_control.is_some() {
        return None;
    }
    Some(Arc::new(PostgresEmailQueue::new(
        Arc::clone(&application.unit_of_work),
        Arc::clone(&application.account_keys),
        writer,
        sender,
        &application.config.administrator_email_address,
    )))
}

// The queue in Postgres, as the sending asks of a queue. Here, since this is the one place outside
// the infrastructure that names it.
#[async_trait]
impl QueueToSend for PostgresEmailQueue {
    async fn send_due(&self, at: ReadOnlyDate) -> Result<(), Failure> {
        Self::send_due(self, at).await
    }
}
