//! What the page for registering will ask about whoever filled its form in, and what it shows them
//! with, as `ReaderCheck` in the TypeScript site's `register.ts` is: whether they are a person, and
//! the key Google's script is asked for with.
//!
//! It is the web tier's, and not the application's, because it is what a page wants: the
//! application is never asked whether a reader is a person. The composition root hands the site
//! one (server.rs): reCAPTCHA, where the site has its keys, the test control's stand-in, on a site
//! given a token (test_control_reader_check.rs), and on any other a check that takes every reader
//! for a person. No page of the Rust site asks it yet; the page for registering will.

use async_trait::async_trait;
use croquetscores_domain::refused::Refused;

/// What is made of whoever filled the form in. The same three as the reCAPTCHA check's own, so
/// that what stands in for it answers what it answers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Judgement {
    /// A person filled the form in.
    APerson,
    /// A program did, or the token was not one to stand behind.
    NotAPerson,
    /// The form carried no token, from a browser that did not run Google's script.
    NoJudgement,
}

/// What judges whoever filled the form in.
#[async_trait]
pub trait ReaderCheck: Send + Sync + 'static {
    /// What to make of a form carrying `token`.
    ///
    /// # Errors
    ///
    /// When nobody could judge, such as `RecaptchaReaderCheck.Unreachable`, so that a reader
    /// nobody judged is neither let through nor turned away here.
    async fn judge(&self, token: Option<&str>) -> Result<Judgement, Refused>;

    /// The key the page asks Google's script for with, or nothing where there is no check to run.
    fn site_key(&self) -> Option<&str>;
}
