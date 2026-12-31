//! Passes over a second press of a form's button until the first has been answered, on every page
//! that is drawn with the shared layout (`sent_once.feature`).
//!
//! The browser sends these forms itself, and sends one again for every press until the next page
//! comes, so a double click asked the site twice for what was wanted once. The press is refused
//! as the form is sent rather than by disabling its button, since a disabled button is left out
//! of what is sent, and the theme's buttons and the news's are the choice being made.
//!
//! One listener on the document, so that no form has to ask for it. It hears of a form after the
//! form's own script has, and leaves alone one that script has held back to send itself. A form
//! that only asks, as a search does, can be asked again as often as a reader likes.
//!
//! What is passed over is the same thing asked for again, and not the same form: the theme's
//! buttons are one form, and so is the question asked of whichever comment or key is to go. So
//! what a form was last sent with is kept, and it is sent again with anything else. An older
//! browser does not say which button was pressed, and there a second theme chosen before the
//! first is answered is passed over too, which the reader puts right by choosing it again.
//!
//! A button with no name sends nothing of its own, so a form sent from the keyboard, which names
//! no button, is the same as one sent by it.
//!
//! A form is let go when the page is shown again, since a browser can keep a page as it was left
//! and bring it back with its scripts where they had got to. A browser says a page is shown as it
//! first finishes loading too, which can be after a form was sent, and lets nothing go.
//!
//! Written without arrow functions, const or template strings, like the other scripts on the
//! page, for the older tablets the site is still read on.

/// The script, as it is written into the head of every page drawn in the shell (layout.rs).
pub const SENT_ONCE_SCRIPT: &str = r#"    <script>
      (function () {
        // The forms sent from this page, each with what it was last sent with.
        var forms = [];
        var sentWith = [];
        // Asked of the attributes, since a field named "method" or "action" would stand in for
        // the property.
        var asked = function (form, button) {
          var said = [form.getAttribute("action")];
          for (var at = 0; at < form.elements.length; at += 1) {
            var field = form.elements[at];
            var choice = field.type === "checkbox" || field.type === "radio";
            said.push(field.name, choice && !field.checked ? null : field.value);
          }
          if (button && button.name) said.push(button.name, button.value);
          return JSON.stringify(said);
        };
        document.addEventListener("submit", function (event) {
          var form = event.target;
          var method = form.getAttribute("method") || "get";
          if (event.defaultPrevented || method.toLowerCase() !== "post") return;
          var wanted = asked(form, event.submitter);
          var at = forms.indexOf(form);
          if (at === -1) at = forms.push(form) - 1;
          else if (sentWith[at] === wanted) event.preventDefault();
          sentWith[at] = wanted;
        });
        window.addEventListener("pageshow", function (event) {
          if (!event.persisted) return;
          forms = [];
          sentWith = [];
        });
      })();
    </script>
"#;
