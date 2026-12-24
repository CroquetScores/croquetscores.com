//! The composition root, in `serving/server.rs`: what judges whoever is registering or asking
//! for a way back in.

use crate::readers::reader_check::{GuardedForm, Judgement, ReaderCheck};
use async_trait::async_trait;
use croquetscores_application::mediator::failure::Failure;
use croquetscores_domain::refused::Refused;
use croquetscores_infrastructure::config::RecaptchaKeys;
use croquetscores_infrastructure::outside::recaptcha_reader_check::{
    self, RECAPTCHA_SITE_VERIFY, RecaptchaReaderCheck,
};
use std::sync::Arc;

// reCAPTCHA where the settings give its keys. Where they do not, development among them, every
// reader is taken for a person, which is what the page did before there was a check at all; a
// deployment without the keys has an open form, so they belong on its checklist.
pub(super) fn judging_readers(
    keys: Option<&RecaptchaKeys>,
) -> Result<Arc<dyn ReaderCheck>, Failure> {
    Ok(match keys {
        Some(keys) => Arc::new(Recaptcha {
            check: RecaptchaReaderCheck::new(
                &keys.secret_key,
                RECAPTCHA_SITE_VERIFY,
                recaptcha_reader_check::DEFAULT_WAIT,
            )?,
            site_key: keys.site_key.clone(),
        }),
        None => Arc::new(EveryReaderAPerson),
    })
}

// The check the page wants, over the one the infrastructure offers: the page asks what a reader
// is and shows the key, and reCAPTCHA answers the first and the settings hold the second.
pub(super) struct Recaptcha {
    pub(super) check: RecaptchaReaderCheck,
    site_key: String,
}

#[async_trait]
impl ReaderCheck for Recaptcha {
    async fn judge(&self, form: GuardedForm, token: Option<&str>) -> Result<Judgement, Refused> {
        use recaptcha_reader_check::Judgement as Judged;
        Ok(match self.check.judge(token, form.action()).await? {
            Judged::APerson => Judgement::APerson,
            Judged::NotAPerson => Judgement::NotAPerson,
            Judged::NoJudgement => Judgement::NoJudgement,
        })
    }

    fn site_key(&self) -> Option<&str> {
        Some(&self.site_key)
    }
}

// What a site with no keys for reCAPTCHA judges with: every reader a person, and no key to show,
// so that a page asks for no script from Google.
pub(super) struct EveryReaderAPerson;

#[async_trait]
impl ReaderCheck for EveryReaderAPerson {
    async fn judge(&self, _form: GuardedForm, _token: Option<&str>) -> Result<Judgement, Refused> {
        Ok(Judgement::APerson)
    }

    fn site_key(&self) -> Option<&str> {
        None
    }
}
