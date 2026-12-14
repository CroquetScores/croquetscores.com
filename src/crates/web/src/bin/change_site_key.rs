//! `npm run db:change-site-key`, with the new key in `NEW_ACCOUNT_ENCRYPTION_KEY` and the key the
//! site is using now in `ACCOUNT_ENCRYPTION_KEY`, as it is for the site: keeps every account's key,
//! and every email waiting with no account, with the new key, in one transaction, so that a change
//! that fails leaves every key as it was (`changing_the_site_key.feature`), as
//! `scripts/change-site-key.mjs` does for the TypeScript site. It rewrites no event.
//!
//! The new key comes from the environment and not from an argument, which would be kept in the
//! shell's history and shown to anyone listing processes.
//!
//! Stop the site first, and afterwards set `ACCOUNT_ENCRYPTION_KEY` to the new key before starting
//! it: a site started with the old one is refused every account's key as another site's.
//! `ACCOUNT_EMAIL_ADDRESS_HASH_KEY` is not changed this way, and is never changed (SETUP.md,
//! section 7.6).
//!
//! The npm script runs this through cargo (`scripts/rust-program.mjs`), and on the server it is run
//! by its own name from `rust/target/release`, where a deploy puts it.

use std::process::ExitCode;

use croquetscores_domain::text::trim;
use croquetscores_web::server::build_application;

#[path = "support/mod.rs"]
mod support;

fn main() -> ExitCode {
    // Read as it is written, as the site reads ACCOUNT_ENCRYPTION_KEY; only a key of nothing but
    // spaces is none.
    let Some(new_key) = std::env::var("NEW_ACCOUNT_ENCRYPTION_KEY")
        .ok()
        .filter(|key| !trim(key).is_empty())
    else {
        eprintln!("Set NEW_ACCOUNT_ENCRYPTION_KEY to the key to change to. Nothing was changed.");
        return ExitCode::FAILURE;
    };
    let config = match support::settings() {
        Ok(config) => config,
        Err(refusal) => {
            eprintln!("The key could not be changed: {refusal}");
            return ExitCode::FAILURE;
        }
    };
    support::runtime().block_on(async {
        let application = match build_application(config) {
            Ok(application) => application,
            Err(failure) => {
                eprintln!("The key could not be changed: {failure}");
                return ExitCode::FAILURE;
            }
        };
        let changed = application.change_site_key(&new_key).await;
        application.pool.close().await;
        match changed {
            Ok(()) => {
                support::say(
                    "Every account's key is encrypted with the new key. Set ACCOUNT_ENCRYPTION_KEY to it before the site is started again.",
                );
                ExitCode::SUCCESS
            }
            Err(failure) => {
                eprintln!("The key could not be changed, and nothing was: {failure}");
                ExitCode::FAILURE
            }
        }
    })
}
