//! The pages of the help's library that have addresses of their own, as `help.ts` draws them for
//! the TypeScript site: the privacy statement, the data deletion policy and the two sets of terms
//! of use (privacy.feature, dataDeletionPolicy.feature, termsOfUse.feature). Each is prose of some
//! length, better read whole than assembled from words, so it is written once for each language
//! as the help is, and shown in the site's first language where the reader's has none: a reader
//! asking what is kept of them has little use for an answer that says there is none.
//!
//! Only these pages so far. The rest of the help, beneath /help, with its first page, its search
//! and its pictures, and the alert of what's new, comes with the help's own features (#1178,
//! group 3). Until then every address beneath /help is one that is not there, which these pages
//! are there too once the help is served, since each has one address and not two.

use std::collections::HashMap;
use std::sync::Arc;

use axum::Router;
use axum::extract::Request;
use axum::http::Extensions;
use axum::response::Response;
use axum::routing::get;

use crate::errors::{Failed, not_there};
use crate::escape::escape;
use crate::help_pages::HELP_IMAGES_PATH;
use crate::language::{direction_attribute, speaking_of};
use crate::public::{PublicPages, words_in_the_shell};

/// Where the privacy statement is, linked to from every page.
pub const PRIVACY_PATH: &str = "/privacy";
/// Where the data deletion policy is, which Facebook asks an app to give before it may sign
/// anybody in.
pub const DATA_DELETION_POLICY_PATH: &str = "/data-deletion-policy";
/// Where the terms for readers are.
pub const TERMS_OF_USE_PATH: &str = "/terms-of-use";
/// Where the terms for those who write are: beneath the admin, where most of the writing is
/// done, but not the admin's, since they are read before an account is registered.
pub const WRITERS_TERMS_OF_USE_PATH: &str = "/admin/terms-of-use";

// Each page with an address of its own, by its name in the library, with the words it ends on
// saying who to ask, where it ends on any: the privacy statement, about what is kept, the data
// deletion policy, about having it forgotten, and the terms for those who write, which is who
// something written is reported to.
const OWN_ADDRESSES: [(&str, &str, Option<&str>); 4] = [
    ("privacy", PRIVACY_PATH, Some("privacy.contact")),
    (
        "data-deletion-policy",
        DATA_DELETION_POLICY_PATH,
        Some("privacy.contact"),
    ),
    ("terms-of-use", TERMS_OF_USE_PATH, None),
    (
        "admin/terms-of-use",
        WRITERS_TERMS_OF_USE_PATH,
        Some("termsOfUse.report"),
    ),
];

/// The router given, with each page of the help that has an address of its own at that address.
pub fn register_own_help_pages<S>(router: Router<S>, pages: &Arc<PublicPages>) -> Router<S>
where
    S: Clone + Send + Sync + 'static,
{
    OWN_ADDRESSES
        .into_iter()
        .fold(router, |router, (name, path, contact)| {
            let pages = Arc::clone(pages);
            router.route(
                path,
                get(move |request: Request| async move {
                    show(&pages, request.extensions(), name, path, contact).await
                }),
            )
        })
}

async fn show(
    pages: &PublicPages,
    extensions: &Extensions,
    name: &str,
    path: &str,
    contact: Option<&str>,
) -> Result<Response, Failed> {
    let speaking = speaking_of(extensions);
    // The reader's own language's page, and the first language's where theirs has none.
    let mut written_in = speaking.language;
    let mut page = pages
        .help
        .page(written_in.tag, name)
        .await
        .map_err(failed)?;
    if page.is_none()
        && let Some(first) = speaking.offered.first()
    {
        written_in = first;
        page = pages.help.page(first.tag, name).await.map_err(failed)?;
    }
    let Some(page) = page else {
        return Ok(not_there());
    };
    // The article says which language it is in and which page it is, so that a reader's browser
    // and screen reader read it in the language it is written in even where the site around it
    // is in another.
    let mut body = format!(
        "          <article class=\"help\" lang=\"{}\"{} data-page=\"{}\">\n{}\n          </article>",
        escape(written_in.tag),
        direction_attribute(written_in),
        escape(name),
        pictured(&page.html, written_in.tag),
    );
    if let Some(contact) = contact {
        let administrator = &pages.administrator_email_address;
        let said = speaking.say(
            contact,
            &HashMap::from([("emailAddress", administrator.as_str())]),
        );
        body.push_str(&format!(
            "\n          <p>{}</p>",
            asking(&said, administrator)
        ));
    }
    Ok(words_in_the_shell(
        pages,
        extensions,
        path,
        &page.title,
        &body,
    ))
}

fn failed(failure: std::io::Error) -> Failed {
    Failed(Box::new(failure))
}

// The pictures of a page, named by the language the page was written in: a picture shows the site
// in a language, so an English page shown to a Welsh reader shows English buttons.
fn pictured(html: &str, tag: &str) -> String {
    html.replace(
        &format!("src=\"{HELP_IMAGES_PATH}/"),
        &format!("src=\"{HELP_IMAGES_PATH}/{tag}/"),
    )
}

// The sentence that says who to ask, with the address in it made a link that opens a new message
// to it. The words are the catalogue's, so the address is found in them after they are escaped,
// which is how it was put there; only where it is first found, as the TypeScript site replaces it.
fn asking(said: &str, email_address: &str) -> String {
    let address = escape(email_address);
    escape(said).replacen(
        &address,
        &format!("<a href=\"mailto:{address}\">{address}</a>"),
        1,
    )
}
