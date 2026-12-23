//! The shape of every page, in `page/layout.rs`: the bars beneath the site's own, of the section,
//! the title and the names of the tournament and the page.

use crate::languages::page_words::Speaking;
use crate::writing::escape::escape;
use crate::writing::markdown::markdown_without_html;

use super::{PageName, Section, Tournament, new_mark, said};

// What a page names its sections is the page's own words; the bar's own word is the one it is
// announced by to a reader who cannot see it.
pub(super) fn section_bar(
    speaking: &Speaking<'_>,
    sections: Option<&[Section]>,
    current: Option<&str>,
) -> String {
    let Some(sections) = sections.filter(|sections| !sections.is_empty()) else {
        return String::new();
    };
    let items = sections
        .iter()
        .map(|section| {
            let here = if current == Some(section.href.as_str()) {
                r#" aria-current="page""#
            } else {
                ""
            };
            let tile = if section.competition {
                r#" class="section-competition""#
            } else {
                ""
            };
            // Beside the link rather than in it, so that the link is named by its words alone,
            // as every section is.
            let mark = if section.is_new {
                new_mark(speaking)
            } else {
                String::new()
            };
            format!(
                r#"          <li{tile}><a href="{}"{here}>{}</a>{mark}</li>"#,
                escape(&section.href),
                escape(&section.label)
            )
        })
        .collect::<Vec<_>>()
        .join("\n");

    format!(
        r#"
    <nav class="site-sections" aria-label="{}">
      <div class="page">
        <ul>
{items}
        </ul>
      </div>
    </nav>"#,
        said(speaking, "sections.label")
    )
}

pub(super) fn title_bar(title: Option<&str>) -> String {
    title.map_or_else(String::new, |title| {
        format!(
            r#"
    <div class="site-title-bar">
      <div class="page">
        <h1 class="page-title">{}</h1>
      </div>
    </div>"#,
            escape(title)
        )
    })
}

// The tournament's name, or the page's, with the tournament's subtitle beneath it, on a strip of
// the header's green beneath the pinned bar. Not in the bar itself, so that a name or a subtitle
// of several lines scrolls away with the page rather than keeping a phone's screen from what the
// page says, and the bar is the same one row on every page. One strip rather than one for each,
// so that the gap between the name and the subtitle is set in one place. A subtitle is kept with
// its markup taken out, and is drawn by a Markdown that draws none besides (markdown.rs), in case
// any was missed.
pub(super) fn names_bar(
    tournament: Option<&Tournament<'_>>,
    page_name: Option<&PageName<'_>>,
) -> String {
    if tournament.is_none() && page_name.is_none() {
        return String::new();
    }
    let tournament_name = tournament.map_or_else(String::new, |tournament| {
        format!(
            "          <a class=\"site-tournament\" href=\"/{}\">{}</a>\n",
            escape(tournament.address),
            escape(tournament.name)
        )
    });
    let page_name = page_name.map_or_else(String::new, |page| {
        format!(
            "          <a class=\"site-page\" href=\"{}\">{}</a>\n",
            escape(page.href),
            escape(page.name)
        )
    });
    let subtitle = tournament
        .and_then(|tournament| tournament.subtitle)
        .map_or_else(String::new, |subtitle| {
            format!(
                "          <div class=\"tournament-subtitle\">\n{}          </div>\n",
                markdown_without_html(subtitle)
            )
        });
    format!(
        r#"
    <div class="site-names-bar">
      <div class="page">
        <div class="site-names-bar-inner">
{tournament_name}{page_name}{subtitle}        </div>
      </div>
    </div>"#
    )
}
