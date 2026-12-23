//! Where a reader signed in changes what their account is called. It opens with the name the
//! account has now, and sends the reader back to their profile once it is changed. Nothing is
//! emailed: what an account is called says nothing about who can reach it.
//!
//! It needs no scripting.

use std::collections::HashMap;
use std::sync::Arc;

use axum::Router;
use axum::extract::{Request, State};
use axum::http::header::{CACHE_CONTROL, CONTENT_TYPE, LOCATION, VARY};
use axum::http::{Extensions, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use croquetscores_application::mediator::Mediator;
use croquetscores_application::mediator::validation_behaviour::broken_by;
use croquetscores_application::operations::accounts::profile::account_profile::AccountProfile;
use croquetscores_application::operations::accounts::profile::change_name::ChangeName;

use crate::languages::page_words::{Speaking, speaking_of};
use crate::page::dialog::{Dialog, Field, Kind, render_dialog};
use crate::page::form::{Typed, refused_form, typed_in};
use crate::page::layout::{Frame, Shell, render};
use crate::page::theme::theme_of;
use crate::public::PublicPages;
use crate::public::accounts::profile::{PROFILE_PATH, account_forgotten, to_sign_in};
use crate::readers::reader::{has_password, reader_known, reader_of};
use crate::requests::body::said_in;
use crate::requests::requested_at::RequestedAt;
use crate::serving::errors::Failed;
use crate::serving::site::{site_name_of, website_of};

/// Where the page is.
pub const CHANGE_NAME_PATH: &str = "/account/change-name";

fn form_for(speaking: &Speaking<'_>, typed: &Typed) -> Dialog {
    let say = |key: &str| speaking.say(key, &HashMap::new());
    Dialog {
        title: say("changeName.title"),
        action: CHANGE_NAME_PATH.to_owned(),
        fields: vec![Field {
            name: "name".to_owned(),
            label: say("changeName.name"),
            kind: Kind::Text {
                value: typed.get("name").cloned(),
                suggestions: None,
            },
            autocomplete: "name".to_owned(),
            messages: Vec::new(),
            invalid: false,
            autofocus: false,
            only_when: None,
        }],
        submit: say("changeName.submit"),
        elsewhere: Vec::new(),
        hidden: Vec::new(),
        notice: None,
        problems: None,
        alternative: None,
    }
}

// `dialog` answered with `status`, for a reader signed in, which is the only reader it is drawn
// for. Somebody's own, so kept for nobody else.
fn show(
    pages: &PublicPages,
    extensions: &Extensions,
    dialog: &Dialog,
    status: StatusCode,
) -> Response {
    let body = render_dialog(dialog);
    let drawn = render(
        &pages.assets,
        &Shell {
            title: &dialog.title,
            description: None,
            header_title: None,
            tournament: None,
            sections: None,
            current_section: None,
            secondary: None,
            stylesheet: None,
            current_path: Some(CHANGE_NAME_PATH),
            this_year: crate::requests::requested_at::this_year_of(extensions),
            theme: theme_of(extensions),
            page_name: None,
            search_text: None,
            signed_in: true,
            has_password: has_password(extensions),
            reader_known: reader_known(extensions),
            speaking: speaking_of(extensions),
            site_name: site_name_of(extensions),
            try_website: website_of(extensions).is_try(),
            path: CHANGE_NAME_PATH,
            frame: Frame::Bare,
            body: &body,
            without_scripting: None,
            administrator_email_address: &pages.administrator_email_address,
            version: pages.version,
        },
    );
    let kept = if status == StatusCode::OK {
        "private, no-cache"
    } else {
        "no-store"
    };
    (
        status,
        [
            (CACHE_CONTROL, kept),
            (VARY, "Cookie, Accept-Language"),
            (CONTENT_TYPE, "text/html; charset=utf-8"),
        ],
        drawn,
    )
        .into_response()
}

/// The router given, with the page on it: shown, and sent.
///
/// # Panics
///
/// Never in practice: only where a route it adds is at an address already on the router, as
/// `Router::route` says, and no two of the site's routes share one.
pub fn register_change_name_page(
    router: Router<Arc<Mediator>>,
    pages: Arc<PublicPages>,
) -> Router<Arc<Mediator>> {
    let shown = Arc::clone(&pages);
    router.route(
        CHANGE_NAME_PATH,
        get(
            move |State(mediator): State<Arc<Mediator>>, request: Request| async move {
                opened(&shown, &mediator, request).await
            },
        )
        .post(
            move |State(mediator): State<Arc<Mediator>>,
                  requested_at: RequestedAt,
                  request: Request| async move {
                change(&pages, &mediator, requested_at, request).await
            },
        ),
    )
}

async fn opened(
    pages: &PublicPages,
    mediator: &Mediator,
    request: Request,
) -> Result<Response, Failed> {
    let (asked, _) = request.into_parts();
    let extensions = &asked.extensions;
    let Some(account) = reader_of(extensions) else {
        return Ok(to_sign_in(&asked));
    };
    let Some(profile) = mediator
        .query(AccountProfile {
            account: account.value().to_owned(),
        })
        .await
        .map_err(Failed)?
    else {
        return Ok(to_sign_in(&asked));
    };
    let typed = Typed::from([("name".to_owned(), profile.name)]);
    Ok(show(
        pages,
        extensions,
        &form_for(&speaking_of(extensions), &typed),
        StatusCode::OK,
    ))
}

async fn change(
    pages: &PublicPages,
    mediator: &Mediator,
    requested_at: RequestedAt,
    request: Request,
) -> Result<Response, Failed> {
    let (asked, body) = request.into_parts();
    let extensions = &asked.extensions;
    let Some(account) = reader_of(extensions) else {
        return Ok(to_sign_in(&asked));
    };
    let speaking = speaking_of(extensions);
    let typed = typed_in(&said_in(&asked.headers, body).await?);
    let name = typed.get("name").cloned().unwrap_or_default();
    let Err(failure) = mediator
        .send(ChangeName::new(
            account.value(),
            name,
            requested_at.moment(),
        ))
        .await
    else {
        return Ok((StatusCode::SEE_OTHER, [(LOCATION, PROFILE_PATH)]).into_response());
    };
    // Forgetting an account ends its sessions afterwards, not with it, so a form sent in between
    // comes from a reader signed in to nothing, and is answered as the page itself answers one.
    if account_forgotten(&failure) {
        return Ok(to_sign_in(&asked));
    }
    let Some(broken) = broken_by(&failure) else {
        return Err(Failed(failure));
    };
    let refused = refused_form(&form_for(&speaking, &typed), &typed, broken, &speaking);
    Ok(show(
        pages,
        extensions,
        &refused,
        StatusCode::UNPROCESSABLE_ENTITY,
    ))
}
