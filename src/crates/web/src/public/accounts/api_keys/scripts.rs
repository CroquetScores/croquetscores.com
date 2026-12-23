//! The pages of a reader's API keys, in `public/accounts/api_keys.rs`: what scripting adds to the
//! list and to the form on a page of its own.

use crate::languages::page_words::Speaking;
use crate::writing::escape::escape;

use super::form::said;

// What scripting adds to the list. The copy button is there only where scripting is, since it does
// nothing without; where the clipboard refuses, the key is selected so that the reader's own copy
// finishes it. The two dialogs are laid over the list where there is a <dialog> to lay; where there
// is not, the links they replace lead to pages that ask the same. Focus goes back to whatever
// opened one when it closes. The same on every page, so that the policy for what a page may run
// can name it by its hash (requests/security_headers.rs): the words, and whether there is a key to copy and
// names to suggest, are given beside it, on its element.
pub(crate) const LIST_SCRIPT: &str = concat!(
    r#"
            (function () {
              // What differs from page to page and reader to reader is given beside the script, on
              // its element, so that the script is the same on every page and the policy can name it.
              var given = document.currentScript.dataset;
              var times = document.querySelectorAll("time[datetime]");
              for (var each = 0; each < times.length; each += 1) {
                var moment = new Date(times[each].getAttribute("datetime"));
                if (!isNaN(moment.getTime())) {
                  times[each].textContent = moment.toLocaleDateString();
                }
              }
              if (given.copy !== undefined) {
              var button = document.getElementById("api-key-copy");
              var key = document.getElementById("api-key-new");
              if (button && key) {
                button.hidden = false;
                var said = function (words) {
                  button.textContent = words;
                  window.setTimeout(function () {
                    button.textContent = given.copy;
                  }, 2000);
                };
                var select = function () {
                  var range = document.createRange();
                  range.selectNodeContents(key);
                  var selection = window.getSelection();
                  selection.removeAllRanges();
                  selection.addRange(range);
                  said(given.copyManually);
                };
                button.addEventListener("click", function () {
                  if (!navigator.clipboard || !navigator.clipboard.writeText) {
                    select();
                    return;
                  }
                  navigator.clipboard.writeText(key.textContent).then(
                    function () {
                      said(given.copied);
                    },
                    select,
                  );
                });
              }
              }
              var adding = document.getElementById("api-key-dialog");
              var revoking = document.getElementById("api-key-revoke-dialog");
              var opener;
              var wire = function (dialog) {
                dialog.querySelector(".dialog-cancel").addEventListener("click", function () {
                  dialog.close();
                });
                dialog.addEventListener("close", function () {
                  if (opener) opener.focus();
                });
              };
              if (given.suggest !== undefined) {"#,
    suggesting!("#api-key-dialog"),
    r#"
              }
              if (adding && typeof adding.showModal === "function") {
                wire(adding);
                document.getElementById("api-keys-add").addEventListener("click", function (event) {
                  event.preventDefault();
                  opener = event.currentTarget;
                  adding.showModal();
                });
                if (adding.hasAttribute("data-reopen")) adding.showModal();
              }
              if (revoking && typeof revoking.showModal === "function") {
                wire(revoking);
                document.addEventListener("click", function (event) {
                  var trash = event.target.closest && event.target.closest(".api-key-revoke");
                  if (!trash) return;
                  event.preventDefault();
                  opener = trash;
                  revoking.querySelector('input[name="keyId"]').value = trash.getAttribute("data-key");
                  revoking.querySelector(".api-key-revoking").textContent =
                    trash.closest(".api-key").querySelector(".api-key-label").textContent;
                  revoking.showModal();
                });
              }
            })();
          "#
);

// The script of the list, with what it is to do on this page given on its element.
pub(super) fn scripting(speaking: &Speaking<'_>, has_new_key: bool, has_limit: bool) -> String {
    let copying = if has_new_key {
        format!(
            r#" data-copy="{}" data-copy-manually="{}" data-copied="{}""#,
            escape(&said(speaking, "apiKeys.copy")),
            escape(&said(speaking, "apiKeys.copyManually")),
            escape(&said(speaking, "apiKeys.copied")),
        )
    } else {
        String::new()
    };
    let names = if has_limit {
        " data-suggest".to_owned()
    } else {
        String::new()
    };
    format!(
        r"
          <script{copying}{names}>{LIST_SCRIPT}</script>"
    )
}

// What suggests the names on the page of its own. The same on every page, so that the policy for
// what a page may run can name it by its hash (requests/security_headers.rs).
pub(crate) const DIALOG_SCRIPT: &str = concat!(
    r#"
          (function () {"#,
    suggesting!("section.dialog"),
    r#"
          })();
        "#
);
