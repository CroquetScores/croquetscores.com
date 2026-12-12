//! How a scenario with no database of its own says that its reader is signed in.
//!
//! The site is given what says who a request's reader is (`rust/crates/web/src/reader.rs`). In
//! life that reads the session cookie; a scenario that keeps no sessions is given this instead,
//! which reads a cookie of its own. It is a cookie, as it is for the TypeScript site
//! (`specs/web-units/support/reader.ts`), because it says who is asking in the request itself:
//! when one site serves every scenario that has no database, as it does there for the scenarios
//! in a browser, anything the scenario set on the site would be one answer shared by all of them.
//!
//! Nothing in `rust/crates/web` reads this cookie. Only what `reader.feature` uses is here: signing
//! in for real, with a session or with Google, comes with the items that bring those.
use std::sync::LazyLock;

use async_trait::async_trait;
use axum::http::header::COOKIE;
use axum::http::request::Parts;
use axum::http::{HeaderMap, HeaderValue};
use croquetscores_application::failure::Failure;
use croquetscores_domain::accounts::account::AccountId;
use croquetscores_web::reader::{Reader, SignedInReader};

const SIGNED_IN_AS: &str = "spec-signed-in-as";
/// Set beside it for a reader whose account has no password, which the menu asks as well as
/// whether anybody is signed in.
const NO_PASSWORD: &str = "spec-has-no-password";

/// An account of its own for the scenarios' reader, since a scenario that has no database has no
/// account either: what the menu asks is whether anybody is signed in, and this says so without
/// there being anyone.
static SOMEBODY: LazyLock<AccountId> = LazyLock::new(AccountId::mint);

/// The account the scenarios' reader is signed in to.
pub fn somebody() -> AccountId {
    SOMEBODY.clone()
}

/// What the scenarios' site is given: a reader the scenarios set.
#[derive(Debug, Clone, Copy, Default)]
pub struct ReaderTheScenariosSet;

#[async_trait]
impl Reader for ReaderTheScenariosSet {
    async fn reader_of(
        &self,
        asked: &Parts,
        _said_back: &mut HeaderMap,
    ) -> Result<Option<SignedInReader>, Failure> {
        if cookie(&asked.headers, SIGNED_IN_AS).is_empty() {
            return Ok(None);
        }
        Ok(Some(SignedInReader {
            account: somebody(),
            has_password: cookie(&asked.headers, NO_PASSWORD).is_empty(),
            // A role is given to an account, and a scenario with no database has none to give it
            // to: one about an administrator signs in for real.
            is_administrator: false,
        }))
    }
}

/// The value of the cookie `name` among those the request carries, or nothing where it carries
/// none of that name. Read by hand, since nothing else of the specs reads a cookie yet.
fn cookie<'a>(headers: &'a HeaderMap, name: &str) -> &'a str {
    headers
        .get_all(COOKIE)
        .iter()
        .filter_map(|value| value.to_str().ok())
        .flat_map(|cookies| cookies.split(';'))
        .filter_map(|pair| pair.trim().split_once('='))
        .find_map(|(named, value)| (named == name).then_some(value))
        .unwrap_or("")
}

/// The cookies a request carries to ask as the scenarios' reader, whose account has no password
/// where `without_password` says so. Who the reader is is not said, since every scenario's
/// reader is signed in to the one account.
pub fn signed_in(without_password: bool) -> HeaderValue {
    let cookies = if without_password {
        format!("{SIGNED_IN_AS}=yes; {NO_PASSWORD}=yes")
    } else {
        format!("{SIGNED_IN_AS}=yes")
    };
    HeaderValue::from_str(&cookies).expect("The cookies are a header's value.")
}
