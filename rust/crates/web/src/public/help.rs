//! The help, read in the language the rest of the site is in, as `help.ts` draws it for the
//! TypeScript site (helpPages.feature). The pages are written once for each language and built by
//! scripts/build-help.mjs; the address of a page is the same in every language, so which one a
//! reader is shown is decided by what they chose or their browser asks for, as it is on every
//! other page, and not by the address. A page its language has not got is shown in the site's
//! first language rather than not at all: a reader asking for help has little use for an answer
//! that says there is none.
//!
//! Four pages of the help's library have addresses of their own, outside /help, and are not at one
//! beneath it as well, so that each has one address and not two: the privacy statement, the data
//! deletion policy and the two sets of terms of use (privacy.feature, dataDeletionPolicy.feature,
//! termsOfUse.feature), which are linked to from outside the help.
//!
//! Only the pages so far. The pictures, the first page's panel and its search, and the alert of
//! what's new going quiet when its page is read, come with the features of the help that ask them
//! (#1178, group 3). Until then an address beneath /help/images is a page of the help, which is
//! not there, so a page's pictures are not shown; and the first page keeps its title in its
//! article, where `help.ts` lifts it out to stand hidden above the panel, since there is no panel
//! yet for it to stand above.

use std::collections::HashMap;
use std::sync::Arc;

use axum::Router;
use axum::extract::rejection::PathRejection;
use axum::extract::{Path, Request};
use axum::http::Extensions;
use axum::response::Response;
use axum::routing::get;

use crate::errors::{Failed, not_there};
use crate::escape::escape;
use crate::help_pages::{HELP_IMAGES_PATH, HELP_PATH};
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

/// The router given, with the help on it: each page that has an address of its own at that
/// address, and every other beneath /help.
pub fn register_help_pages<S>(router: Router<S>, pages: &Arc<PublicPages>) -> Router<S>
where
    S: Clone + Send + Sync + 'static,
{
    let router = OWN_ADDRESSES
        .into_iter()
        .fold(router, |router, (name, path, contact)| {
            let pages = Arc::clone(pages);
            router.route(
                path,
                get(move |request: Request| async move {
                    show(&pages, request.extensions(), name, path, contact).await
                }),
            )
        });
    let first = Arc::clone(pages);
    let bare = Arc::clone(pages);
    let beneath = Arc::clone(pages);
    router
        .route(
            HELP_PATH,
            get(move |request: Request| async move {
                show_beneath(&first, request.extensions(), "").await
            }),
        )
        // The address with nothing after the slash is the first page, as Fastify's wildcard reads
        // it for the TypeScript site, where axum's reads nothing at all.
        .route(
            &format!("{HELP_PATH}/"),
            get(move |request: Request| async move {
                show_beneath(&bare, request.extensions(), "").await
            }),
        )
        .route(
            &format!("{HELP_PATH}/{{*name}}"),
            // A name that is not text once decoded, such as one holding a lone %FF, is a page the
            // help cannot have, and is answered as one, in the site's own page for it, rather than
            // with axum's bare refusal. The TypeScript site answers it with Fastify's refusal of
            // the address, a 400 in JSON sent before any route of the site's is reached, which is
            // not the site speaking and not worth copying; no feature asks either.
            get(
                move |name: Result<Path<String>, PathRejection>, request: Request| async move {
                    match name {
                        Ok(Path(name)) => show_beneath(&beneath, request.extensions(), &name).await,
                        Err(_) => Ok(not_there()),
                    }
                },
            ),
        )
}

// The page called `name` beneath the help's own address. Trailing slashes are no part of a page's
// name, so the page is the same with them or without; and a page with an address of its own is
// not here as well, since it is linked to by that one.
//
// A name with a step that is empty, or is a dot or two, is a page at a second address: the
// library takes the dots out as it reads (help_library.rs), so "readers/../privacy" would be the
// privacy statement beneath /help, and "../en/readers" an English page said to be in the reader's
// language. No page is named so, and axum has decoded a slash or a dot written in percents by
// here, so such a name is refused here, where it is still the name the reader asked for. The
// TypeScript site does not refuse them, which no feature asks it to; this is the stricter.
async fn show_beneath(
    pages: &PublicPages,
    extensions: &Extensions,
    name: &str,
) -> Result<Response, Failed> {
    let name = name.trim_end_matches('/');
    let wandering = !name.is_empty()
        && name
            .split('/')
            .any(|step| step.is_empty() || step == "." || step == "..");
    if wandering || OWN_ADDRESSES.iter().any(|(own, _, _)| *own == name) {
        return Ok(not_there());
    }
    show(pages, extensions, name, HELP_PATH, None).await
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
