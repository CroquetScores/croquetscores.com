//! What the pages that list a website's tournaments share, in `public/lists/tournament_lists.rs`:
//! the filter every list on a page is narrowed by together: a country, a region of it, a sport and
//! the days.

use std::collections::HashMap;

use croquetscores_domain::tournaments::value_objects::countries::Countries;
use croquetscores_domain::tournaments::value_objects::country::Country;
use croquetscores_domain::tournaments::value_objects::sports::sports_offered;
use croquetscores_domain::tournaments::value_objects::website::Website;

use crate::languages::page_words::Speaking;
use crate::readers::remembered_filter::FILTER_LIST;
use crate::readers::remembered_sorting::KEEP;
use crate::writing::country_order::CountryToChoose;
use crate::writing::escape::escape;

use super::asked::{Asked, carried};
use super::table::{country_field, sortings_kept};

// A choice in a list to choose from: what is sent, and what the reader is shown.
pub(super) struct Choice {
    pub(super) value: String,
    pub(super) words: String,
}

impl CountryToChoose for Choice {
    fn code(&self) -> &str {
        &self.value
    }

    fn name(&self) -> &str {
        &self.words
    }
}

// Groups are told apart by a line, which a browser draws in its list.
pub(super) fn options(groups: &[Vec<Choice>], any: &str, chosen: Option<&str>) -> String {
    let mut lines = vec![format!(
        r#"                <option value="">{}</option>"#,
        escape(any)
    )];
    for (at, choices) in groups.iter().enumerate() {
        if at > 0 {
            lines.push("                <hr>".to_owned());
        }
        for choice in choices {
            lines.push(format!(
                r#"                <option value="{}"{}>{}</option>"#,
                escape(&choice.value),
                if Some(choice.value.as_str()) == chosen {
                    " selected"
                } else {
                    ""
                },
                escape(&choice.words)
            ));
        }
    }
    lines.join("\n")
}

// A country that is not divided into regions is its own one region, coded as the country is, and
// offers nothing to narrow it further by.
fn is_divided(country: &Country) -> bool {
    country.regions().len() > 1
        || country
            .regions()
            .first()
            .is_none_or(|region| region.code() != country.code())
}

// Labelled by a label of its own rather than one wrapped round it, which would name the list by
// what it has chosen as well as by what it is.
pub(super) fn field(name: &str, label: &str, choices: &str) -> String {
    format!(
        r#"            <span class="tournament-filter-field">
              <label for="filter-{name}">{}</label>
              <select id="filter-{name}" name="{name}">
{choices}
              </select>
            </span>"#,
        escape(label)
    )
}

// A day to choose, in the control a browser draws for one, which sends it as the year, the month
// and the day that the page's address says it in, opening on `day` where the page carries one.
fn day_field(name: &str, label: &str, day: Option<&str>) -> String {
    format!(
        r#"<span class="tournament-filter-field">
              <label for="filter-{name}">{}</label>
              <input id="filter-{name}" name="{name}" type="date" value="{}" />
            </span>"#,
        escape(label),
        escape(day.unwrap_or_default())
    )
}

// The script of the region list following the country, the same on every page, so that the policy
// for what a page may run can name it by its hash (requests/security_headers.rs). The words it shows are
// given beside it, on its element.
pub(crate) const REGIONS_SCRIPT: &str = r#"
            (function () {
              // The words, in the reader's language, given beside the script rather than in it,
              // so that the script is the same on every page and the policy can name it.
              var said = document.currentScript.dataset;
              var country = document.getElementById("filter-country");
              if (!country || !window.fetch) return;
              var known = null;
              var show = function (regions) {
                var old = document.getElementById("filter-region");
                if (old) old.parentNode.remove();
                if (!regions) return;
                var span = document.createElement("span");
                span.className = "tournament-filter-field";
                var words = document.createElement("label");
                words.htmlFor = "filter-region";
                words.textContent = said.label;
                var select = document.createElement("select");
                select.id = "filter-region";
                select.name = "region";
                var any = document.createElement("option");
                any.value = "";
                any.textContent = said.anyRegion;
                select.appendChild(any);
                regions.forEach(function (region) {
                  var option = document.createElement("option");
                  option.value = region.code;
                  option.textContent = region.name;
                  select.appendChild(option);
                });
                span.appendChild(words);
                span.appendChild(select);
                country.parentNode.parentNode.insertBefore(span, country.parentNode.nextSibling);
              };
              country.addEventListener("change", function () {
                var code = country.value;
                // The old regions are the old country's, so they go at once.
                show(null);
                // The notice is about the region chosen, which has just gone.
                var notice = document.querySelector(".tournament-filter-notice");
                if (notice) notice.remove();
                if (!code) return;
                var load = known
                  ? Promise.resolve(known)
                  : fetch("/api/v1/countries")
                      .then(function (response) { return response.json(); })
                      .then(function (said) { known = said.countries; return known; });
                load.then(function (countries) {
                  // Another country may have been chosen while this loaded.
                  if (country.value !== code) return;
                  var chosen = countries.filter(function (each) { return each.code === code; })[0];
                  if (chosen && (chosen.regions.length > 1 || (chosen.regions[0] && chosen.regions[0].code !== code))) {
                    show(chosen.regions);
                  }
                }).catch(function () {});
              });
            })();
          "#;

// Makes the region list follow the country as it is chosen, so that a reader is not made to send
// the form to see the regions of the country. The form still works without it, sending the country
// and offering the regions on the page that comes back, so this is only a shortcut and nothing
// depends on it. The regions are fetched from the countries the public API lists, once and on the
// first choice, rather than written into every page, since they run to hundreds. Built with the DOM
// and never as markup, since a region is a name somebody typed.
fn regions_follow_country(label: &str, any_region: &str) -> String {
    format!(
        r#"
          <script data-label="{}" data-any-region="{}">{REGIONS_SCRIPT}</script>"#,
        escape(label),
        escape(any_region)
    )
}

// Tells the browser that To may not be before From, so that it stops the form where the reader is
// and says so beside To, in its own words and the reader's language. Without it the form is sent
// and the page of the days refuses it (TournamentFilter.FirstDayAfterLastDay), so that much is only
// a shortcut. The earliest To is set as either day is changed, and not written into the page or set
// as it opens: days nobody has touched are the ones the page was opened with, which were let
// through already, and a From that an address said and that is not a day would be an earliest day
// that is not one.
pub(crate) const TO_FOLLOWS_FROM: &str = r#"
          <script>
            (function () {
              var from = document.getElementById("filter-from");
              var to = document.getElementById("filter-to");
              if (!from || !to) return;
              from.form.addEventListener("input", function () {
                to.min = from.value;
              });
            })();
          </script>"#;

// Tournaments were given regions from November 2026, so a region chosen leaves out every earlier
// one. Below this many shown, the reader is more likely to be missing tournaments than to have
// found the few there are. The notice's words say when regions began in every language
// (tournamentList.filter.noRegionsBefore), so moving that date means changing them as well.
const FEW_TO_SHOW: usize = 20;

// Tournaments were given regions from this year, in November, which the notice's words say too.
const REGIONS_BEGAN_IN_YEAR: i32 = 2026;

/// How many tournaments a year's page tells the filter it shows: none in the year regions began and
/// the one after, as the page's owner asked, where a reader is likeliest to be looking for a
/// tournament that was added before them, and too many to matter in any other. The page's lists
/// are not counted, since they are made of months and not rows, so the notice is shown on those
/// two whenever a region is chosen, and never on another year's, where it would only mislead.
#[must_use]
pub fn shown_on_year_page(year: i32) -> usize {
    if year == REGIONS_BEGAN_IN_YEAR || year == REGIONS_BEGAN_IN_YEAR + 1 {
        0
    } else {
        usize::MAX
    }
}

/// The form that narrows every list on the page, sent back to the page, for `asked` on `website`
/// in the reader's language. With a region chosen and fewer than twenty tournaments shown across
/// the page's lists, `shown`, it is followed by a note on why there are so few.
///
/// # Panics
///
/// Where the reader's language, and the one it falls back to, have no words for a key it says, as
/// `Speaking::say` does. Where the domain's tables of countries are at fault, as
/// `Countries::there_are` says, which is never so in practice. Nor where `by_name` does, and it
/// says why it does not.
#[must_use]
pub fn filter(website: Website, asked: &Asked, speaking: &Speaking<'_>, shown: usize) -> String {
    let nothing = HashMap::new();
    let say = |key: &str| speaking.say(key, &nothing);
    let country = asked
        .chose
        .country
        .as_deref()
        .and_then(|code| Countries::there_are().find(code));
    let mut fields = sortings_kept(asked);
    fields.push(format!(
        r#"            <input type="hidden" name="{KEEP}" value="{FILTER_LIST}" />"#
    ));
    fields.push(country_field(asked, speaking));
    if let Some(country) = country.filter(|country| is_divided(country)) {
        let regions: Vec<Choice> = country
            .regions()
            .iter()
            .map(|region| Choice {
                value: region.code().to_owned(),
                words: region.name().to_owned(),
            })
            .collect();
        fields.push(field(
            "region",
            &say("tournamentList.filter.region"),
            &options(
                &[regions],
                &say("tournamentList.filter.anyRegion"),
                asked.chose.region.as_deref(),
            ),
        ));
    }
    if asked.offers_sport {
        let sports: Vec<Choice> = sports_offered(website.site())
            .iter()
            .map(|sport| Choice {
                value: sport.code().to_owned(),
                words: say(&format!("sport.{}", sport.code())),
            })
            .collect();
        fields.push(field(
            "sport",
            &say("tournamentList.filter.sport"),
            &options(
                &[sports],
                &say("tournamentList.filter.anySport"),
                asked.chose.sport.as_deref(),
            ),
        ));
    }
    let notice = if asked.chose.region.is_some() && shown < FEW_TO_SHOW {
        format!(
            r#"
          <p class="notice tournament-filter-notice">{}</p>"#,
            escape(&say("tournamentList.filter.noRegionsBefore"))
        )
    } else {
        String::new()
    };
    format!(
        r#"          <form class="tournament-filter" method="get" action="{}">
{}
            {}
            {}
            <button type="submit">{}</button>
          </form>{}{TO_FOLLOWS_FROM}{notice}"#,
        escape(&asked.path),
        fields.join("\n"),
        day_field(
            "from",
            &say("tournamentList.filter.from"),
            carried(asked, "from").as_deref()
        ),
        day_field(
            "to",
            &say("tournamentList.filter.to"),
            carried(asked, "to").as_deref()
        ),
        escape(&say("tournamentList.filter.submit")),
        regions_follow_country(
            &say("tournamentList.filter.region"),
            &say("tournamentList.filter.anyRegion")
        ),
    )
}
