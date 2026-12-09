//! The panel at the top of the first page of the help, in which a reader types a question and is
//! shown the pages that answer it, as `helpSearchPanel.ts` draws it for the TypeScript site
//! (helpLandingPage.feature).
//!
//! It works without scripting: the form is sent to the help itself, which answers with the page
//! and the results in it. With scripting the results appear beneath the field as the typing
//! pauses, asked of the same search the form uses, so the two cannot give different answers.
//!
//! Only the panel as it is before a question is asked, so far. The answers it shows, to the form
//! and to the script, come with the search itself (helpSearch.feature). Until then a question sent
//! by the form is not read, and the page comes back with the field empty, and the script's question
//! is asked of an address that is not there, so it says the help could not be searched. The script
//! is kept all the same, so that the panel is the one `helpSearchPanel.ts` draws, to the character.

use std::collections::HashMap;

use crate::escape::escape;
use crate::language::Speaking;

/// The longest a question may be, in characters a reader sees: a question is a sentence, and one
/// longer is a page pasted in.
pub const LONGEST_QUESTION: usize = 200;

/// The field a question is typed in, and sent in by the form.
pub const HELP_SEARCH_FIELD: &str = "question";

// Written beside the panel and not in a file of its own, as the header's scripts are (layout.rs):
// there is nothing to fetch, and the panel works the moment it is shown. The words it needs are on
// the panel's own attributes, so that they are the catalogue's and not written here a second time.
// The same, to the character, as `helpSearchPanel.ts` writes it.
const SCRIPT: &str = r#"          <script>
            (function () {
              var panel = document.currentScript.parentElement;
              var form = panel.querySelector("form");
              var field = form.querySelector("input");
              var results = panel.querySelector(".help-search-results");
              var note = panel.querySelector(".help-search-note");
              var timer;
              var latest = 0;
              var show = function (items) {
                results.textContent = "";
                note.textContent = "";
                if (items.length === 0) note.textContent = panel.dataset.none;
                items.forEach(function (item) {
                  var li = document.createElement("li");
                  var link = document.createElement("a");
                  var title = document.createElement("span");
                  var snippet = document.createElement("span");
                  link.href = item.url;
                  title.className = "help-search-result-title";
                  title.textContent = item.title;
                  snippet.className = "help-search-snippet";
                  // Escaped by the site, with the matching words in <mark>.
                  snippet.innerHTML = item.snippet;
                  link.appendChild(title);
                  link.appendChild(snippet);
                  li.appendChild(link);
                  results.appendChild(li);
                });
              };
              var ask = function () {
                var typed = field.value.trim();
                var mine = ++latest;
                if (typed === "") {
                  show([]);
                  note.textContent = "";
                  return;
                }
                fetch("/api/site/help/search", {
                  method: "POST",
                  headers: { "content-type": "application/json" },
                  body: JSON.stringify({ query: typed }),
                }).then(function (response) {
                  if (!response.ok) throw new Error();
                  return response.json();
                }).then(function (body) {
                  if (mine === latest) show(body.results);
                }).catch(function () {
                  if (mine !== latest) return;
                  results.textContent = "";
                  note.textContent = panel.dataset.failed;
                });
              };
              field.addEventListener("input", function () {
                clearTimeout(timer);
                timer = setTimeout(ask, 300);
              });
              form.addEventListener("submit", function (event) {
                event.preventDefault();
                clearTimeout(timer);
                ask();
              });
            })();
          </script>
"#;

/// The panel, in the words of `speaking`, naming the site as `site_name` does.
#[must_use]
pub fn help_search_panel(speaking: &Speaking<'_>, site_name: &str) -> String {
    let nothing = HashMap::new();
    let title = speaking.say(
        "helpSearch.title",
        &HashMap::from([("siteName", site_name)]),
    );
    format!(
        "          <section class=\"help-search\" aria-labelledby=\"help-search-title\" data-none=\"{none}\" data-failed=\"{failed}\">
            <h2 class=\"help-search-title\" id=\"help-search-title\">{title}</h2>
            <form method=\"get\" action=\"/help\" role=\"search\">
              <input id=\"help-search-field\" name=\"{HELP_SEARCH_FIELD}\" type=\"search\" aria-label=\"{label}\" maxlength=\"{LONGEST_QUESTION}\" autocomplete=\"off\" value=\"\" />
              <button type=\"submit\">{submit}</button>
            </form>
            <p class=\"help-search-note\" role=\"status\"></p>
            <ol class=\"help-search-results\"></ol>
{SCRIPT}          </section>
",
        none = escape(&speaking.say("helpSearch.none", &nothing)),
        failed = escape(&speaking.say("helpSearch.failed", &nothing)),
        title = escape(&title),
        label = escape(&speaking.say("helpSearch.label", &nothing)),
        submit = escape(&speaking.say("helpSearch.submit", &nothing)),
    )
}
