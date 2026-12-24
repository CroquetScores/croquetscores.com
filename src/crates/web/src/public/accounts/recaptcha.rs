//! What a form guarded by reCAPTCHA carries and runs, shared by the pages that are: registering
//! (`register.rs`) and asking for a way back in (`forgot_password.rs`). What each makes of the
//! judgement is its own.

use std::collections::HashMap;

use crate::languages::page_words::Speaking;
use crate::page::dialog::{Dialog, Problems};
use crate::readers::reader_check::GuardedForm;
use crate::writing::escape::escape;

/// The field reCAPTCHA's script fills in, and the form sends back.
pub(crate) const TOKEN_FIELD: &str = "recaptchaToken";

/// The name reCAPTCHA is told to the administrator by, as their email says it.
pub(crate) const RECAPTCHA: &str = "reCAPTCHA";

/// The token's field, as the form is shown: empty until the script fills it in, and sent empty by a
/// browser that has no script to fill it. What arrives with nothing in it is a reader nobody
/// judged, which is not the same as one judged not to be a person.
pub(crate) fn token_field() -> (String, String) {
    (TOKEN_FIELD.to_owned(), String::new())
}

/// `dialog` shown again to a reader judged not to be a person.
pub(crate) fn not_a_person(dialog: Dialog, speaking: &Speaking<'_>) -> Dialog {
    Dialog {
        problems: Some(Problems {
            messages: vec![speaking.say("Registration.NotAPerson", &HashMap::new())],
            autofocus: true,
        }),
        ..dialog
    }
}

/// Google's script, asked for by the page when there is a key to ask it with. It is the one script
/// from Google the public side loads, and a page works without it in every way but this: a reader
/// who does not run it is told so.
///
/// The token is asked for as the form is sent, not as the page opens. A token lasts two minutes and
/// is good once, so one asked for on arrival would be stale for a reader who took their time, and
/// missing for one who sent the form before it came. A browser in which Google's script never
/// arrived sends the form as it is, with no token, and is told the page needs scripting.
///
/// The form is held while the token is asked for, and a second press in that time does nothing:
/// sending it again would ask for a second token. It is held for 10 seconds at most and then sent
/// with no token, since Google's script can load and never answer: it fetches the rest of itself
/// from another host, which a content blocker or a poor connection can stop, and the button would
/// do nothing for ever. An answer that comes after that is not acted on, or the form would be sent
/// twice.
pub(crate) fn recaptcha_script(site_key: Option<&str>, form: GuardedForm) -> String {
    let Some(site_key) = site_key else {
        return String::new();
    };
    format!(
        r#"
    <script src="https://www.google.com/recaptcha/api.js?render={}"></script>
    <script data-token-field="{}" data-site-key="{}" data-action="{}">{RECAPTCHA_SCRIPT}</script>"#,
        escape(site_key),
        escape(TOKEN_FIELD),
        escape(site_key),
        escape(form.action()),
    )
}

/// What asks Google for a token as the form is sent. The same on every page, so that the policy for
/// what a page may run can name it by its hash (`requests/security_headers.rs`): the field, the key
/// and which form is asking are given beside it, on its element.
pub(crate) const RECAPTCHA_SCRIPT: &str = r#"
      (function () {
        var said = document.currentScript.dataset;
        var token = document.getElementsByName(said.tokenField)[0];
        var form = token.form;
        var asking = false;
        form.addEventListener("submit", function (event) {
          if (typeof grecaptcha === "undefined") return;
          event.preventDefault();
          if (asking) return;
          asking = true;
          var sent = false;
          function send(made) {
            if (sent) return;
            sent = true;
            clearTimeout(waiting);
            asking = false;
            token.value = made;
            form.submit();
          }
          var waiting = setTimeout(function () { send(""); }, 10000);
          grecaptcha.ready(function () {
            grecaptcha
              .execute(said.siteKey, { action: said.action })
              .then(send, function () { send(""); });
          });
        });
      })();
    "#;
