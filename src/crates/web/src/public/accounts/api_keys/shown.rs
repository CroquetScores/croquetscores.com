//! The pages of a reader's API keys, in `public/accounts/api_keys.rs`: the list and the form on a
//! page of its own, drawn and answered with.

use crate::languages::page_words::speaking_of;
use crate::page::dialog::{Dialog, Modal, render_dialog, render_modal_dialog};
use crate::page::form::Typed;
use crate::page::layout::{Frame, Shell, render};
use crate::page::theme::theme_of;
use crate::public::PublicPages;
use crate::readers::reader::{has_password, reader_known};
use crate::serving::errors::Failed;
use crate::serving::site::{site_name_of, website_of};
use crate::writing::escape::escape;
use axum::http::header::{CACHE_CONTROL, CONTENT_TYPE, VARY};
use axum::http::{Extensions, StatusCode};
use axum::response::{IntoResponse, Response};
use croquetscores_application::mediator::Mediator;
use croquetscores_application::operations::tournaments::websites::tournaments_named::TournamentsNamed;

use super::asked::{keys_of, years_of};
use super::drawn::{key_shown, revoke_dialog};
use super::form::{form_for, said};
use super::scripts::{DIALOG_SCRIPT, scripting};
use super::{ADD_API_KEY_PATH, API_KEYS_PATH};

// `body` under `title` at `path`, drawn in `frame` for a reader signed in, which is the only reader
// the pages are drawn for, and answered with `status`. Somebody's own, and where a key is shown,
// shown once: kept for nobody, and not for this reader again.
pub(super) fn send(
    pages: &PublicPages,
    extensions: &Extensions,
    title: &str,
    path: &str,
    body: &str,
    frame: Frame,
    status: StatusCode,
) -> Response {
    let drawn = render(
        &pages.assets,
        &Shell {
            title,
            description: None,
            header_title: None,
            tournament: None,
            sections: None,
            current_section: None,
            secondary: None,
            stylesheet: None,
            current_path: Some(path),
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
            path,
            frame,
            body,
            without_scripting: None,
            administrator_email_address: &pages.administrator_email_address,
            version: pages.version,
        },
    );
    (
        status,
        [
            (CACHE_CONTROL, "no-store"),
            (VARY, "Cookie, Accept-Language"),
            (CONTENT_TYPE, "text/html; charset=utf-8"),
        ],
        drawn,
    )
        .into_response()
}

/// What the list is shown with besides the keys.
#[derive(Default)]
pub(super) struct Shown {
    /// The key just made, to be shown once.
    pub(super) made: Option<String>,
    /// The dialog to add a key, as it is to be, and with it, that it is open.
    pub(super) adding: Option<Dialog>,
}

pub(super) async fn show_keys(
    pages: &PublicPages,
    mediator: &Mediator,
    extensions: &Extensions,
    account: &str,
    shown: Shown,
    status: StatusCode,
) -> Result<Response, Failed> {
    let speaking = speaking_of(extensions);
    let keys = keys_of(mediator, account).await?;
    let years = years_of(mediator, extensions).await?;
    // What the keys name, by name, for their rows.
    let named = mediator
        .query(TournamentsNamed {
            tournaments: keys
                .iter()
                .filter_map(|key| key.tournament.clone())
                .collect(),
        })
        .await
        .map_err(Failed)?;
    let new_key = shown.made.as_ref().map_or_else(String::new, |made| {
        format!(
            r#"
          <section class="api-key-new" aria-labelledby="api-key-new-title">
            <p><strong id="api-key-new-title">{}</strong></p>
            <p><code id="api-key-new">{}</code> <button type="button" id="api-key-copy" class="button button-submit api-key-copy" hidden>{}</button></p>
          </section>"#,
            escape(&said(&speaking, "apiKeys.shown")),
            escape(made),
            escape(&said(&speaking, "apiKeys.copy")),
        )
    });
    let list = if keys.is_empty() {
        format!(
            r#"          <p id="api-keys-none">{}</p>"#,
            escape(&said(&speaking, "apiKeys.none"))
        )
    } else {
        format!(
            "          <ul class=\"api-keys\" id=\"api-keys\">\n{}\n          </ul>",
            keys.iter()
                .enumerate()
                .map(|(at, key)| key_shown(&speaking, key, at, &named))
                .collect::<Vec<_>>()
                .join("\n")
        )
    };
    let reopen = shown.adding.is_some();
    let adding = shown
        .adding
        .unwrap_or_else(|| form_for(&speaking, &Typed::new(), true, &years));
    let modal = render_modal_dialog(
        &adding,
        &Modal {
            id: "api-key-dialog".to_owned(),
            cancel: said(&speaking, "admin.modal.cancel"),
            reopen,
        },
    );
    let revoking = if keys.is_empty() {
        String::new()
    } else {
        revoke_dialog(&speaking)
    };
    let title = said(&speaking, "apiKeys.title");
    let body = format!(
        r#"          <div class="api-keys-page">
          <h1>{}</h1>
          <p>{}</p>{new_key}
          <p class="api-keys-add"><a class="button" id="api-keys-add" href="{ADD_API_KEY_PATH}">{}</a></p>
{list}
          </div>
{modal}{revoking}{}"#,
        escape(&title),
        escape(&said(&speaking, "apiKeys.intro")),
        escape(&said(&speaking, "apiKeys.add")),
        scripting(&speaking, shown.made.is_some(), !years.is_empty()),
    );
    Ok(send(
        pages,
        extensions,
        &title,
        API_KEYS_PATH,
        &body,
        Frame::Panel,
        status,
    ))
}

// The form to add a key on a page of its own, where there is no scripting to lay it over the list.
pub(super) fn show_dialog(
    pages: &PublicPages,
    extensions: &Extensions,
    dialog: &Dialog,
    has_limit: bool,
    status: StatusCode,
) -> Response {
    let names = if has_limit {
        format!(
            r"
        <script>{DIALOG_SCRIPT}</script>"
        )
    } else {
        String::new()
    };
    let body = format!("{}{names}", render_dialog(dialog));
    send(
        pages,
        extensions,
        &dialog.title,
        ADD_API_KEY_PATH,
        &body,
        Frame::Bare,
        status,
    )
}
