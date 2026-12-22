//! The rules for what one kind of query may carry.
//!
//! A validator names the query it validates by its associated type, so the validation behaviour
//! needs nothing but the validator to ask the right query's rules, and never asks any other.

use crate::mediator::broken_rule::BrokenRule;
use crate::mediator::query::Query;

/// The rules for one kind of query.
pub trait QueryValidator: Send + Sync + 'static {
    /// The kind of query this validates.
    type Query: Query;

    /// Every rule `query` breaks, in the order the rules are declared, each with the fields it
    /// reads. Empty means it breaks none.
    fn validate(&self, query: &Self::Query) -> Vec<BrokenRule>;
}
