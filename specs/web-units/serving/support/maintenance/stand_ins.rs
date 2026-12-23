//! The steps of `maintenance.feature`, in `serving/maintenance.steps.rs`: what stands in for the
//! database's switch, the readers, the claiming and the mail.

use crate::example_requests;
use async_trait::async_trait;
use axum::http::HeaderMap;
use axum::http::header::COOKIE;
use axum::http::request::Parts;
use croquetscores_application::mediator::Mediator;
use croquetscores_application::mediator::command_handler::CommandHandler;
use croquetscores_application::mediator::failure::Failure;
use croquetscores_application::operations::accounts::signing_in::signed_in_account::SignedInAccount;
use croquetscores_application::ports::database::database_access::{
    DatabaseAccess, DatabaseAccessState,
};
use croquetscores_application::ports::database::handled_requests::HandledRequests;
use croquetscores_application::ports::email::email_sender::{EmailSender, OutgoingEmail};
use croquetscores_domain::accounts::account::AccountId;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_infrastructure::database::unit_of_work::UnitOfWork;
use croquetscores_infrastructure::postgres::handled_requests::PostgresHandledRequests;
use croquetscores_web::alerts::database_outage::Log;
use croquetscores_web::readers::reader::{Reader, SignedInReader};
use example_requests::ExampleCommand;
use std::str::FromStr;
use std::sync::{Arc, Mutex, PoisonError};

use super::SIGNED_IN_AS;

/// The switch, held in memory, and as the script leaves it: turned off at a moment, with the return
/// expected some minutes after.
#[derive(Debug)]
pub(super) struct HeldInMemory(Mutex<DatabaseAccessState>);

impl Default for HeldInMemory {
    fn default() -> Self {
        Self(Mutex::new(DatabaseAccessState::On))
    }
}

#[async_trait]
impl DatabaseAccess for HeldInMemory {
    async fn current(&self) -> DatabaseAccessState {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    /// Turns the switch off at `at`, with the return expected `minutes` after.
    ///
    /// # Panics
    ///
    /// Where `minutes` are so many that the moment of the return cannot be counted in milliseconds.
    async fn turn_off(
        &self,
        minutes: f64,
        at: ReadOnlyDate,
        words: Option<&str>,
    ) -> Result<(), Failure> {
        #[expect(
            clippy::cast_possible_truncation,
            reason = "the scenarios give whole minutes; what else may be given is the switch's own \
                      feature's"
        )]
        let back = ReadOnlyDate::from_millis(at.to_millis() + (minutes as i64) * 60 * 1000)?;
        *self.0.lock().unwrap_or_else(PoisonError::into_inner) = DatabaseAccessState::Off {
            turned_off_at: at,
            expected_back_at: back,
            words: words.map(str::to_owned),
        };
        Ok(())
    }

    /// Turns the switch off as `turn_off` does, whether it was on or not.
    ///
    /// # Panics
    ///
    /// As `turn_off` does: where `minutes` are so many that the moment of the return cannot be
    /// counted in milliseconds.
    async fn turn_off_if_on(
        &self,
        minutes: f64,
        at: ReadOnlyDate,
        words: Option<&str>,
    ) -> Result<(), Failure> {
        self.turn_off(minutes, at, words).await
    }

    async fn move_return(
        &self,
        _minutes: f64,
        _at: ReadOnlyDate,
        _words: Option<&str>,
    ) -> Result<(), Failure> {
        Err("No scenario here moves the return.".into())
    }

    async fn turn_on(&self) -> Result<(), Failure> {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner) = DatabaseAccessState::On;
        Ok(())
    }
}

/// Says who the reader is as the sessions will: the account named by the scenarios' cookie, asked
/// of the application, which asks the database.
pub(super) struct AccountNamed(pub(super) Arc<Mediator>);

#[async_trait]
impl Reader for AccountNamed {
    /// The reader signed in to the account the scenarios' cookie names, where it can be signed in
    /// to.
    ///
    /// # Panics
    ///
    /// Where the account the cookie names can be signed in to and yet is not written as an
    /// account's id, or as `Mediator::query` does: where a behaviour or the query's handler panics.
    async fn reader_of(
        &self,
        asked: &Parts,
        _said_back: &mut HeaderMap,
    ) -> Result<Option<SignedInReader>, Failure> {
        let Some(account) = cookie(&asked.headers, SIGNED_IN_AS) else {
            return Ok(None);
        };
        let signed_in = self
            .0
            .query(SignedInAccount {
                account: account.to_owned(),
            })
            .await?;
        Ok(signed_in.map(|signed_in| SignedInReader {
            account: AccountId::from_str(account).expect("an account's id"),
            has_password: signed_in.has_password,
            is_administrator: signed_in.is_administrator,
        }))
    }
}

pub(super) fn cookie<'a>(headers: &'a HeaderMap, name: &str) -> Option<&'a str> {
    headers
        .get_all(COOKIE)
        .iter()
        .filter_map(|value| value.to_str().ok())
        .flat_map(|cookies| cookies.split(';'))
        .filter_map(|pair| pair.trim().split_once('='))
        .find_map(|(named, value)| (named == name).then_some(value))
}

/// A handler of the example command that remembers it as handled, as a command that mints something
/// does, so that a command carried out leaves a row behind.
pub(super) struct ClaimsTheRequest(pub(super) Arc<UnitOfWork>);

#[async_trait]
impl CommandHandler for ClaimsTheRequest {
    type Command = ExampleCommand;

    async fn handle(&self, command: &ExampleCommand) -> Result<String, Failure> {
        use croquetscores_application::mediator::command::Command;
        let at = command.stamp().requested_at();
        PostgresHandledRequests::new(Arc::clone(&self.0))
            .claim("an example request", at)
            .await?;
        Ok("handled".to_owned())
    }
}

/// Sends nothing anywhere: it keeps what it is handed.
#[derive(Debug, Default)]
pub(super) struct KeptSender(pub(super) Mutex<Vec<OutgoingEmail>>);

#[async_trait]
impl EmailSender for KeptSender {
    async fn send(&self, email: OutgoingEmail, _at: ReadOnlyDate) -> Result<(), Failure> {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(email);
        Ok(())
    }
}

// What goes wrong with telling the administrator is not what these scenarios are about.
pub(super) struct LogNothing;

impl Log for LogNothing {
    fn error(&self, _failure: &Failure, _message: &str) {}
}
