//! What the pages for registering and for asking for a way back in ask about whoever filled their
//! form in, and what they show them with: whether they are a person, and the key Google's script is
//! asked for with.
//!
//! It is the web tier's, and not the application's, because it is what a page wants: the
//! application is never asked whether a reader is a person. The composition root hands the site
//! one (server.rs): reCAPTCHA, where the site has its keys, the test control's stand-in, on a site
//! given a token (`test_control/reader_check.rs`), and on any other a check that takes every reader
//! for a person.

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

/// The forms a reader is judged on. A token is minted for one of them and is worth nothing on the
/// other, so what judges is told which form it came with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GuardedForm {
    /// The form for registering.
    Registering,
    /// The form for asking for a way back in.
    AskingForAWayBackIn,
}

impl GuardedForm {
    /// What Google is told the form is, when its token is minted and when it is judged. Google
    /// takes letters, slashes and underscores here and nothing else.
    #[must_use]
    pub const fn action(self) -> &'static str {
        match self {
            Self::Registering => "register",
            Self::AskingForAWayBackIn => "forgot_password",
        }
    }
}

/// What judges whoever filled the form in.
#[async_trait]
pub trait ReaderCheck: Send + Sync + 'static {
    /// What to make of `form` sent carrying `token`.
    ///
    /// # Errors
    ///
    /// When nobody could judge, such as `RecaptchaReaderCheck.Unreachable`, so that a reader
    /// nobody judged is neither let through nor turned away here.
    async fn judge(&self, form: GuardedForm, token: Option<&str>) -> Result<Judgement, Refused>;

    /// The key the page asks Google's script for with, or nothing where there is no check to run.
    fn site_key(&self) -> Option<&str>;
}
