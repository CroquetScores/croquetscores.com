//! Where a reader signs in with their email address and their password, as `signIn.ts` is for the
//! TypeScript site.
//!
//! So far only the page itself, asked for, as unknownHost.feature asks it of each website the site
//! answers for. Signing in, which is what the page is posted to do, comes with signIn.feature,
//! with the sessions and the failed sign ins it stands on: until then a form posted here is
//! answered as an address that is not there. The offer to sign in with Google, and what the page
//! says when Google sent the reader back refused, come with the way in by Google
//! (signingInWithGoogle.feature); the TypeScript site makes the offer only where it is given
//! Google's credentials, which the Rust site does not read yet, and the specs give it none.
//!
//! It needs no scripting and nobody signed in.

use std::collections::HashMap;
use std::sync::Arc;

use axum::Router;
use axum::extract::Request;
use axum::response::Response;
use axum::routing::get;

use crate::dialog::{Dialog, Elsewhere, Field, Kind, render_dialog};
use crate::language::{Speaking, speaking_of};
use crate::layout::{Frame, Shell, encoded_component, render};
use crate::public::register::REGISTER_PATH;
use crate::public::{PublicPages, given_once, sent_as_a_page};
use crate::reader::{has_password, reader_known, signed_in};
use crate::site::{site_name_of, website_of};
use crate::theme::{safe_return_path, theme_of};

/// Where the page is.
pub const SIGN_IN_PATH: &str = "/account/sign-in";

const FORGOT_PASSWORD_PATH: &str = "/account/forgot-password";

const HOME: &str = "/";
const ADMIN: &str = "/admin/";

/// Where to go once signed in: the path that sent the reader here, when it is one of ours, and
/// the admin otherwise. A reader who came to sign in of their own accord came to use the site,
/// and the admin is where that is done.
///
/// Judged by the one guard the site has for this ([`safe_return_path`]), which answers a refusal
/// with the home page. That is right for the pages that share it and wrong here, so an answer of
/// the home page for anything but the home page itself is taken as the refusal it is, and goes to
/// the admin with every other value that names no page.
///
/// Two things are asked of a value before it is handed over, and a reader is sent to the admin
/// rather than either being tidied up. It must begin with a slash, because every page of ours that
/// sends somebody here sends a path, and one that did not was written by somebody else. And it
/// must hold no control character: a browser strips those before reading an address, so a slash,
/// a tab and a slash reach it as two slashes, and what the guard would resolve is not what the
/// browser would follow.
#[must_use]
pub fn go_back_to(given: Option<&str>) -> String {
    let Some(given) = given else {
        return ADMIN.to_owned();
    };
    if !given.starts_with('/') || given.chars().any(|character| character.is_ascii_control()) {
        return ADMIN.to_owned();
    }
    let resolved = safe_return_path(Some(given));
    if resolved == HOME && given != HOME {
        ADMIN.to_owned()
    } else {
        resolved
    }
}

/// The router given, with the page on it.
pub fn register_sign_in_page<S>(router: Router<S>, page: Arc<PublicPages>) -> Router<S>
where
    S: Clone + Send + Sync + 'static,
{
    router.route(
        SIGN_IN_PATH,
        get(move |request: Request| async move { show(&page, &request) }),
    )
}

fn said(speaking: &Speaking<'_>, key: &str) -> String {
    speaking.say(key, &HashMap::new())
}

fn form_for(speaking: &Speaking<'_>, go_back: &str) -> Dialog {
    let field = |name: &str, label: &str, kind: Kind, autocomplete: &str| Field {
        name: name.to_owned(),
        label: said(speaking, label),
        kind,
        autocomplete: autocomplete.to_owned(),
        messages: Vec::new(),
        invalid: false,
        autofocus: false,
        only_when: None,
    };
    Dialog {
        title: said(speaking, "signIn.title"),
        action: format!("{SIGN_IN_PATH}?return={}", encoded_component(go_back)),
        fields: vec![
            field(
                "emailAddress",
                "signIn.emailAddress",
                Kind::EmailAddress {
                    value: None,
                    suggestions: None,
                },
                "email",
            ),
            field(
                "password",
                "signIn.password",
                Kind::Password,
                "current-password",
            ),
        ],
        submit: said(speaking, "signIn.submit"),
        // Beneath signing in, the way back in first, for a reader whose password does not come,
        // and then the way to make an account, for a reader who has none.
        elsewhere: vec![
            Elsewhere {
                label: said(speaking, "signIn.forgotPassword"),
                href: FORGOT_PASSWORD_PATH.to_owned(),
            },
            Elsewhere {
                label: said(speaking, "signIn.register"),
                href: REGISTER_PATH.to_owned(),
            },
        ],
        hidden: Vec::new(),
        notice: None,
        problems: None,
        alternative: None,
    }
}

fn show(page: &PublicPages, request: &Request) -> Response {
    let extensions = request.extensions();
    let speaking = speaking_of(extensions);
    let dialog = form_for(
        &speaking,
        &go_back_to(given_once(request.uri(), "return").as_deref()),
    );
    let title = said(&speaking, "signIn.title");
    let body = render_dialog(&dialog);
    let drawn = render(
        &page.assets,
        &Shell {
            title: &title,
            description: None,
            header_title: None,
            tournament: None,
            sections: None,
            current_section: None,
            secondary: None,
            styles: None,
            current_path: Some(SIGN_IN_PATH),
            theme: theme_of(extensions),
            page_name: None,
            search_text: None,
            signed_in: signed_in(extensions),
            has_password: has_password(extensions),
            reader_known: reader_known(extensions),
            speaking,
            site_name: site_name_of(extensions),
            try_website: website_of(extensions).is_try(),
            path: SIGN_IN_PATH,
            frame: Frame::Bare,
            body: &body,
            without_scripting: None,
            administrator_email_address: &page.administrator_email_address,
            version: page.version,
        },
    );
    sent_as_a_page(drawn)
}
