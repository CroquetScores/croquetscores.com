//! What lets a reader put the site on their phone's home screen. Only the offer in the footer is
//! here, the link to the help that says how and the button that installs the site, which every
//! page drawn in the shell has (layout.rs). The manifest a browser reads, and the links to it
//! and to the website's pictures that go into every page's head, come with the item that serves
//! them.

use std::collections::HashMap;

use crate::escape::escape;
use crate::language::Speaking;

/// Where the help says how the site is put on a home screen.
pub const HOME_SCREEN_HELP_PATH: &str = "/help/readers/home-screen";

// The link to the help that says how the site is put on the home screen, which every reader is
// offered and not only one whose browser can install the site: a browser that never says it
// can, such as Safari on an iPhone, is the one that has most need of being told how
// (homeScreenLink.feature). It is not worked out from which phone the reader has, which goes
// wrong each time a phone or a browser changes, and misses the reader it matters most to.
fn home_screen_help(speaking: &Speaking<'_>) -> String {
    format!(
        r#"<a class="home-screen-help" href="{HOME_SCREEN_HELP_PATH}">{}</a>"#,
        escape(&speaking.say("footer.addToHomeScreen", &HashMap::new()))
    )
}

// Shows the button in place of the link once the browser says the site can be installed, and
// puts the link back where the offer is turned down. Written without arrow functions, const or
// template strings, like the other scripts on the page, for the older tablets the site is still
// read on; the TypeScript site's to the letter.
const INSTALL_SCRIPT: &str = r#"          <script>
            (function () {
              var button = document.currentScript.previousElementSibling;
              var link = button.parentElement.querySelector(".home-screen-help");
              var offer = null;
              var settled = false;
              var showLink = function (shown) {
                if (link) link.hidden = !shown;
              };
              var installed =
                (window.matchMedia &&
                  window.matchMedia("(display-mode: standalone)").matches) ||
                window.navigator.standalone === true;
              if (installed) {
                showLink(false);
                return;
              }
              window.addEventListener("beforeinstallprompt", function (event) {
                // Without this the browser shows its own prompt at once,
                // and the button is the reader's to press instead.
                event.preventDefault();
                offer = event;
                button.hidden = false;
                showLink(false);
              });
              window.addEventListener("appinstalled", function () {
                settled = true;
                offer = null;
                button.hidden = true;
                showLink(false);
              });
              var turnedDown = function () {
                if (!settled) showLink(true);
              };
              button.addEventListener("click", function () {
                var given = offer;
                if (given === null) return;
                offer = null;
                button.hidden = true;
                // A browser may refuse even for a press, by throwing or by
                // refusing what it gives back, and a refusal is the offer turned
                // down and not an error to leave for the console. The link is
                // what is left, so a refusal that is not seen leaves nothing.
                var shown;
                try {
                  shown = given.prompt();
                } catch (refused) {
                  turnedDown();
                  return;
                }
                if (shown && shown.catch) shown.catch(turnedDown);
                if (given.userChoice && given.userChoice.then) {
                  given.userChoice.then(function (choice) {
                    if (choice.outcome !== "accepted") turnedDown();
                  }, turnedDown);
                }
              });
            })();
          </script>"#;

/// The link, the button that offers to install the site, and the script that shows the one in
/// place of the other.
///
/// The button is hidden until the browser says the site can be installed, so that it is never a
/// button that does nothing, and it takes the link's place while it is there, since a link
/// beside a button that already does it would be a second way to the same place and a longer
/// one. It is an addition to the page as the text size is: without scripting there is no button,
/// and the link is what there is. It is used once, since a browser lets an offer be used once. A
/// reader who turns the offer down has still not put the site there and the browser will not
/// offer again at once, so the link comes back; one who accepts has, and has neither. A site
/// already open as an installed app has nothing to offer.
#[must_use]
pub fn install_offer(speaking: &Speaking<'_>) -> String {
    format!(
        r#"
          {}
          <button type="button" class="install-site" hidden>{}</button>
{INSTALL_SCRIPT}"#,
        home_screen_help(speaking),
        escape(&speaking.say("footer.installSite", &HashMap::new())),
    )
}
