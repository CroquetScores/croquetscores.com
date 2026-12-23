//! A flag as a reader sees it, which a team's and a player's lists carry, whether the website's own
//! interface lists them or the API does.

use std::collections::HashMap;

use axum::http::Extensions;
use croquetscores_domain::tournaments::value_objects::flags::Flags;

use crate::api::v1::conditional::{object, text};
use crate::languages::page_words::speaking_of;
use crate::serving::assets::Assets;

/// A flag, as a reader sees it: its picture among `assets`, and the name of the place it is the
/// flag of, in the language of the reader the request's `extensions` say. Nothing where there is
/// no such flag, which leaves it out of what is listed.
#[must_use]
pub fn flag_as_seen(extensions: &Extensions, assets: &Assets, code: &str) -> Option<String> {
    let flag = Flags::there_are().find(code)?;
    let name = speaking_of(extensions).say(&format!("country.{}", flag.name()), &HashMap::new());
    Some(object(&[
        ("code", text(flag.name())),
        ("name", text(&name)),
        (
            "image",
            text(&assets.url(&format!("images/{}", flag.relative_path()))),
        ),
    ]))
}
