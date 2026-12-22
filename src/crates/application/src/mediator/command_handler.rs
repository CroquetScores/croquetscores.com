//! The one thing that deals with a kind of command.
//!
//! A handler names the command it handles by its associated type, so it is registered by what it
//! says and cannot be registered under a command it was not written for.

use async_trait::async_trait;

use crate::mediator::command::Command;
use crate::mediator::failure::Failure;

/// The handler of one kind of command.
#[async_trait]
pub trait CommandHandler: Send + Sync + 'static {
    /// The kind of command this handles.
    type Command: Command;

    /// Deals with `command`, answering with what the command answers, or failing.
    ///
    /// # Errors
    ///
    /// The handler's own failure, which the sender is handed unchanged.
    ///
    /// # Panics
    ///
    /// An implementation may, and says when.
    async fn handle(
        &self,
        command: &Self::Command,
    ) -> Result<<Self::Command as Command>::Answer, Failure>;
}
