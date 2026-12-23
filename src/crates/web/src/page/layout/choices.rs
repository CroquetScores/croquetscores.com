//! The shape of every page, in `page/layout.rs`: the choices of a theme and of a language.

use crate::languages::page_words::{Speaking, name_direction_attribute};
use crate::page::theme::{THEMES, Theme};
use crate::writing::escape::escape;

use super::said;

pub(super) const fn theme_words(theme: Theme) -> &'static str {
    match theme {
        Theme::Light => "theme.light",
        Theme::Dark => "theme.dark",
        Theme::System => "theme.system",
    }
}

// Three submit buttons rather than a list and a Go: one press, no scripting, and the choice that
// is in force is announced rather than only shaded.
pub(super) fn theme_choice(speaking: &Speaking<'_>, chosen: Theme, path: &str) -> String {
    let buttons = THEMES
        .iter()
        .map(|theme| {
            let current = if *theme == chosen {
                r#" aria-current="true""#
            } else {
                ""
            };
            format!(
                r#"            <button type="submit" name="theme" value="{}"{current}>{}</button>"#,
                theme.name(),
                said(speaking, theme_words(*theme))
            )
        })
        .collect::<Vec<_>>()
        .join("\n");

    format!(
        r#"          <form class="theme" method="post" action="/theme">
            <span id="theme-label">{}</span>
            <input type="hidden" name="return" value="{}" />
            <span class="theme-options" role="group" aria-labelledby="theme-label">
{buttons}
            </span>
          </form>"#,
        said(speaking, "theme.label"),
        escape(path)
    )
}

// A list in the footer, and a button beside it that makes the choice. Without scripting a list
// cannot send itself when it changes, and one that did would leave a keyboard reader choosing
// whatever they passed on the way down.
//
// Each language is listed by its own name, in its own language, because that is how a reader
// looks for theirs; the lang on each says so to a screen reader. The list opens on the language
// in force. Only where there is a choice to make: a site in one language offers nothing.
//
// The label sits on the list's top border, where a field's label goes once something is typed in
// it: a list always holds a choice, so its label is never anywhere else.
pub(super) fn language_choice(speaking: &Speaking<'_>, path: &str) -> String {
    if speaking.offered.len() < 2 {
        return String::new();
    }
    let options = speaking
        .offered
        .iter()
        .map(|language| {
            let current = if language.tag == speaking.language.tag {
                " selected"
            } else {
                ""
            };
            format!(
                r#"              <option value="{tag}" lang="{tag}"{}{current}>{}</option>"#,
                name_direction_attribute(language),
                escape(language.name),
                tag = escape(language.tag),
            )
        })
        .collect::<Vec<_>>()
        .join("\n");

    format!(
        r#"
          <form class="language" method="post" action="/language">
            <input type="hidden" name="return" value="{}" />
            <span class="language-box">
              <label for="language-choice">{}</label>
              <select id="language-choice" name="language">
{options}
              </select>
            </span>
            <button type="submit">{}</button>
          </form>"#,
        escape(path),
        said(speaking, "language.label"),
        said(speaking, "language.choose")
    )
}
