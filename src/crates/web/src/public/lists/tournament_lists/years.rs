//! What the pages that list a website's tournaments share, in `public/lists/tournament_lists.rs`:
//! the years there are tournaments in, which are the secondary navigation.

use std::collections::HashMap;

use crate::languages::page_words::Speaking;
use crate::public::lists::years_fitted::years_fitted_address;
use crate::writing::escape::escape;

// The years as the secondary navigation, the newest first, with `chosen` marked where it is among
// them, each leading where `leads_to` says. Every year is a tab, and in the drop-down list as well,
// and the rules the page links show each in one or the other, so the year chosen is marked in
// both. With no scripting the drop-down list is a disclosure of links rather than a list to choose
// from, which needs a script to go anywhere.
fn years_bar(
    years: &[i32],
    speaking: &Speaking<'_>,
    chosen: Option<i32>,
    leads_to: &dyn Fn(i32) -> String,
) -> String {
    let nothing = HashMap::new();
    let links: Vec<String> = years
        .iter()
        .map(|year| {
            format!(
                r#"<a href="{}"{}>{year}</a>"#,
                escape(&leads_to(*year)),
                if Some(*year) == chosen {
                    r#" aria-current="page""#
                } else {
                    ""
                }
            )
        })
        .collect();
    let tabs = links
        .iter()
        .map(|link| format!(r#"            <li class="year-tab">{link}</li>"#))
        .collect::<Vec<_>>()
        .join("\n");
    let listed = links
        .iter()
        .map(|link| format!("                  <li>{link}</li>"))
        .collect::<Vec<_>>()
        .join("\n");
    format!(
        r#"
    <nav class="site-sections years" aria-label="{}">
      <div class="page">
        <div class="years-row years-fitted">
          <ul>
{tabs}
            <li class="years-earlier">
              <details class="years-earlier-list">
                <summary>{}</summary>
                <ul>
{listed}
                </ul>
              </details>
            </li>
          </ul>
        </div>
      </div>
    </nav>"#,
        escape(&speaking.say("years.label", &nothing)),
        escape(&speaking.say("years.earlier", &nothing)),
    )
}

/// The years as the page's shell carries them, its secondary navigation and the address of the
/// rules that fit it, or nothing where there are none, with `chosen` marked where it is among
/// them. Each year leads where `leads_to` says.
///
/// # Panics
///
/// Where the reader's language, and the one it falls back to, have no words for a key it says, as
/// `Speaking::say` does.
#[must_use]
pub fn years_of(
    years: &[i32],
    speaking: &Speaking<'_>,
    chosen: Option<i32>,
    leads_to: &dyn Fn(i32) -> String,
) -> Option<(String, String)> {
    if years.is_empty() {
        return None;
    }
    let count = u32::try_from(years.len()).unwrap_or(u32::MAX);
    Some((
        years_bar(years, speaking, chosen, leads_to),
        years_fitted_address(count),
    ))
}
