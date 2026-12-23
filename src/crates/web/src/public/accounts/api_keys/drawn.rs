//! The pages of a reader's API keys, in `public/accounts/api_keys.rs`: a key as its owner sees it,
//! and the question asked before one is revoked.

use crate::languages::page_words::Speaking;
use crate::page::layout::encoded_component;
use crate::writing::escape::escape;
use croquetscores_application::operations::accounts::api_keys::api_keys_of_account::ApiKeyShown;
use croquetscores_application::operations::tournaments::websites::tournaments_named::TournamentNamed;
use std::collections::HashMap;

use super::form::{said, tournament_words};
use super::{REVOKE_API_KEY_PATH, TRASH_CAN_PATH};

fn revoke_url(key: &ApiKeyShown) -> String {
    format!("{REVOKE_API_KEY_PATH}?keyId={}", encoded_component(&key.id))
}

// One key as its owner sees it: a trash can that asks to revoke it, then what it is called, what
// it may do and when it was made. Never the key, which the list does not have. The trash can is a
// link to the page that asks, which the page's script turns into the dialog over the list. It is
// drawn here rather than fetched, and hidden from anyone reading the page aloud, since the link
// says in words what it is for.
pub(super) fn key_shown(
    speaking: &Speaking<'_>,
    key: &ApiKeyShown,
    at: usize,
    named: &[TournamentNamed],
) -> String {
    // A key limited to a tournament says so, by name, and as one tournament where the tournament
    // has gone, which is all that is known of it.
    let limit = key
        .tournament
        .as_ref()
        .map_or_else(String::new, |tournament| {
            let words = named
                .iter()
                .find(|each| &each.id == tournament)
                .map_or_else(
                    || said(speaking, "apiKeys.limitedToOne"),
                    |found| {
                        let name = tournament_words(found);
                        speaking.say(
                            "apiKeys.limitedTo",
                            &HashMap::from([("name", name.as_str())]),
                        )
                    },
                );
            format!(
                "\n              <span class=\"api-key-limit\">{}</span>",
                escape(&words)
            )
        });
    let revoke = escape(&said(speaking, "apiKeys.revoke"));
    let scope = if key.may_write {
        "apiKeys.mayReadAndWrite"
    } else {
        "apiKeys.mayRead"
    };
    let day: String = key.made_at.chars().take(10).collect();
    format!(
        r#"            <li class="api-key" id="api-key-{}">
              <a class="api-key-revoke" href="{}" data-key="{}" aria-label="{revoke}" title="{revoke}"><svg class="icon icon-trash-can" viewBox="0 0 24 24" aria-hidden="true" focusable="false"><path d="{TRASH_CAN_PATH}" /></svg></a>
              <span class="api-key-label">{}</span>
              <span class="api-key-scope">{}</span>{limit}
              <span class="api-key-made">{} <time datetime="{}">{}</time></span>
            </li>"#,
        at + 1,
        escape(&revoke_url(key)),
        escape(&key.id),
        escape(&key.label),
        escape(&said(speaking, scope)),
        escape(&said(speaking, "apiKeys.made")),
        escape(&key.made_at),
        escape(&day),
    )
}

// What the reader is asked before a key is revoked, in words a page and the dialog share.
pub(super) fn revoke_question(speaking: &Speaking<'_>, label: &str) -> String {
    speaking.say(
        "apiKeys.revoke.question",
        &HashMap::from([("label", label)]),
    )
}

// The label's place in the question is marked, so that the dialog can have the key's label
// written into it by the script as it opens.
const LABEL_MARK: &str = "\u{0}";

pub(super) fn revoke_dialog(speaking: &Speaking<'_>) -> String {
    let question = revoke_question(speaking, LABEL_MARK);
    let (before, after) = question.split_once(LABEL_MARK).unwrap_or((&question, ""));
    format!(
        r#"
        <dialog class="modal-dialog dialog" id="api-key-revoke-dialog" aria-labelledby="api-key-revoke-dialog-title">
          <h2 class="dialog-title" id="api-key-revoke-dialog-title">{}</h2>
          <form class="dialog-form" method="post" action="{REVOKE_API_KEY_PATH}">
            <div class="dialog-content stack">
              <p>{}<strong class="api-key-revoking"></strong>{}</p>
            </div>
            <div class="dialog-buttons">
              <button class="button button-submit" type="submit">{}</button>
              <button class="button dialog-cancel" type="button">{}</button>
            </div>
            <input type="hidden" name="keyId" value="">
          </form>
        </dialog>"#,
        escape(&said(speaking, "apiKeys.revoke.title")),
        escape(before),
        escape(after),
        escape(&said(speaking, "apiKeys.revoke.confirm")),
        escape(&said(speaking, "admin.modal.cancel")),
    )
}
