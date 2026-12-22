//! The rules for what one kind of command may carry.
//!
//! A validator names the command it validates by its associated type, so the validation behaviour
//! needs nothing but the validator to ask the right command's rules, and never asks any other.

use crate::mediator::broken_rule::BrokenRule;
use crate::mediator::command::Command;

/// The rules for one kind of command.
pub trait CommandValidator: Send + Sync + 'static {
    /// The kind of command this validates.
    type Command: Command;

    /// Every rule `command` breaks, in the order the rules are declared, each with the fields it
    /// reads. Empty means it breaks none.
    ///
    /// # Panics
    ///
    /// An implementation may, and says when.
    fn validate(&self, command: &Self::Command) -> Vec<BrokenRule>;
}
