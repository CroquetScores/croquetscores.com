//! Every form that is a page's purpose is shown the same way: a title bar saying what it is for,
//! the fields beneath it, and its button beneath them. A reader who has filled in one knows where
//! to look on the next.
//!
//! It is a page region rather than an ARIA dialog. It does not sit over the page, take focus or
//! need dismissing: it is the page. So it is a section named by its title, which is what a screen
//! reader should announce, and "dialog" is what the shape looks like rather than a role it claims.
//!
//! Only what a form needs is here so far (form.rs): fields to type in and fields for a password,
//! a notice, and what is said above the fields. The rest of what `dialog.ts` draws, a box to tick,
//! choices, a list, a way elsewhere, another way to do what the form is for, hidden values and the
//! dialog laid over a page, comes with dialog.feature, which specifies the dialog itself.

use crate::escape::escape;

/// What kind of field it is, and what it holds.
///
/// A password field has nowhere to put what was typed. A password is never sent back to the
/// reader in a page, whoever asks, and it is kept from being handed to the form at all, not only
/// from being written: a field that could hold one is a place for it to leak from, into a page, a
/// log, or whatever holds the dialog next, the day something reads the field without asking what
/// kind it is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Kind {
    /// Text, with what is already in it, such as what was typed before the form was refused.
    Text {
        value: Option<String>,
    },
    Password,
}

/// A field of the form.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Field {
    pub name: String,
    pub label: String,
    pub kind: Kind,
    /// What a browser or password manager should offer to fill in.
    pub autocomplete: String,
    /// What needs the reader's attention about this field, if anything: one sentence for each
    /// rule it broke, since a field wrong in two ways is told both at once.
    pub messages: Vec<String>,
    /// Whether what is in the field is wrong. Separate from the messages, because a message can
    /// say what is wanted before anyone has got it wrong, and a field nobody has touched yet is
    /// not invalid.
    pub invalid: bool,
    /// Whether the reader is taken here when the page arrives.
    pub autofocus: bool,
}

/// What needs saying above the fields, about no one of them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Problems {
    pub messages: Vec<String>,
    /// Whether the reader is taken here when the page arrives.
    pub autofocus: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Dialog {
    pub title: String,
    /// Where the form posts.
    pub action: String,
    pub fields: Vec<Field>,
    /// The label on the button that does what the form is for.
    pub submit: String,
    /// Something the reader needs telling before anything else, if anything.
    pub notice: Option<String>,
    /// What is wrong with the form as a whole, when it has been refused.
    pub problems: Option<Problems>,
}

// The label rests inside the field's border, where the typing will go, and lifts to the border's
// top edge once the field is in use. It is still a <label>: what a screen reader announces for
// the field, and what a click on it focuses. It is not a placeholder, which would vanish the
// moment anyone typed.
//
// The input does carry a placeholder, of a single space, which nobody sees and nothing announces.
// It is there because whether a placeholder is shown is how the stylesheet knows the field is
// empty, the one thing CSS cannot otherwise ask of an input, and so when the label comes back
// down, with no scripting.
//
// The input comes before the label's words, because the stylesheet can only ask about an input on
// behalf of what follows it. Asking on behalf of the box around it needs :has(), and a browser
// without :has() would leave the label lying over whatever was typed.
//
// The box around the label and the input is itself that label, so a press anywhere inside the
// border reaches the input, with no scripting.
//
// A message is tied to its field by aria-describedby, so it is read out with the field rather than
// left for someone to find by looking beneath it. It says aria-invalid only when the field is
// actually wrong: a form that announces "invalid entry" on a field nobody has typed in yet has
// cried wolf before the reader has done anything.
//
// What was typed is written back, so a refused form need not be typed twice, except a password,
// which has nowhere to be held (`Kind`).
//
// Autofocus takes the reader to the field when the page arrives, which works with scripting
// switched off, and is how a refused form starts a screen reader at the first thing that needs
// attention.
fn field(given: &Field) -> String {
    // Escaped, because these are attribute values like any other and a field's name is the
    // caller's. The same escaping on both ends of a reference keeps the two spellings identical,
    // which is what makes the reference hold.
    let id = format!("field-{}", escape(&given.name));
    let message_id = format!("{id}-message");
    let described = if given.messages.is_empty() {
        String::new()
    } else {
        format!(r#" aria-describedby="{message_id}""#)
    };
    let wrong = if given.invalid {
        r#" aria-invalid="true""#
    } else {
        ""
    };
    let (kind, kept) = match &given.kind {
        Kind::Text { value: Some(value) } => ("text", format!(r#" value="{}""#, escape(value))),
        Kind::Text { value: None } => ("text", String::new()),
        Kind::Password => ("password", String::new()),
    };
    let focused = if given.autofocus { " autofocus" } else { "" };
    // One element beneath the field, holding a line for each rule, so that the field is described
    // by it once and a screen reader reads every rule with it.
    let beneath = if given.messages.is_empty() {
        String::new()
    } else {
        let lines = given
            .messages
            .iter()
            .map(|text| format!("<span>{}</span>", escape(text)))
            .collect::<Vec<_>>()
            .join(" ");
        format!(
            r#"
                <p class="field-message" id="{message_id}">{lines}</p>"#
        )
    };
    format!(
        r#"              <div class="field">
                <label class="field-box" for="{id}">
                  <input id="{id}" name="{}" type="{kind}" autocomplete="{}" placeholder=" "{kept}{described}{wrong}{focused} />
                  <span class="field-label">{}</span>
                </label>{beneath}
              </div>"#,
        escape(&given.name),
        escape(&given.autocomplete),
        escape(&given.label),
    )
}

/// The id of the notice, which a reader is taken to by it.
pub const NOTICE_ID: &str = "dialog-notice";

// A notice arrives with the page rather than appearing on one already being read, and a live
// region only announces what changes after it exists, so role="status" here would say nothing to
// anyone. It is made focusable instead, and autofocus takes the reader to it on arrival, so a
// screen reader reads it out; it is what the reader needs telling before anything else, unless
// something on the form needs attention, which is what the reader is taken to instead. A browser
// honours only the first autofocus on a page, and the notice comes first, so it does not ask when
// something further down does.
fn notice(text: Option<&str>, attention_elsewhere: bool) -> String {
    text.map_or_else(String::new, |text| {
        let focused = if attention_elsewhere {
            ""
        } else {
            " autofocus"
        };
        format!(
            r#"              <p class="notice" id="{NOTICE_ID}" tabindex="-1"{focused}>{}</p>
"#,
            escape(text)
        )
    })
}

/// The id of what is said above the fields, which a reader is taken to by it.
pub const PROBLEMS_ID: &str = "dialog-problems";

// Above the fields, because it is about more than one of them. Like the notice, it arrives with
// the page, so it is made focusable and the reader is taken to it by autofocus rather than
// announced by a live region that would say nothing.
fn problems(said: Option<&Problems>) -> String {
    let Some(said) = said.filter(|said| !said.messages.is_empty()) else {
        return String::new();
    };
    let focused = if said.autofocus { " autofocus" } else { "" };
    let lines = said
        .messages
        .iter()
        .map(|text| format!("                <p>{}</p>", escape(text)))
        .collect::<Vec<_>>()
        .join("\n");
    format!(
        r#"              <div class="dialog-problems" id="{PROBLEMS_ID}" tabindex="-1"{focused}>
{lines}
              </div>
"#
    )
}

// Whether the reader is being taken to something that needs attention.
fn attention_asked_for(dialog: &Dialog) -> bool {
    dialog
        .problems
        .as_ref()
        .is_some_and(|problems| problems.autofocus)
        || dialog.fields.iter().any(|field| field.autofocus)
}

// A form opened fresh has nothing needing attention, so the reader is taken to where the typing
// starts, unless there is a notice, which is what they need telling first and which takes them
// itself, or a message above the fields, which a form arrives with when it has been refused before
// anything was typed. Such a message does not always ask for the reader to be taken to it, and
// taking them past it to a field would leave them never told why the form came back; left at the
// top of the page, they read it on the way down. Worked out here rather than asked of each page,
// so that no form can be written that leaves the reader at the top of the page to find its first
// field.
fn with_first_field_focused(dialog: &Dialog) -> Dialog {
    let mut focused = dialog.clone();
    let said_above = dialog
        .problems
        .as_ref()
        .is_some_and(|problems| !problems.messages.is_empty());
    if dialog.notice.is_none()
        && !said_above
        && !attention_asked_for(dialog)
        && let Some(first) = focused.fields.first_mut()
    {
        first.autofocus = true;
    }
    focused
}

/// The dialog, as the HTML of the page's body.
#[must_use]
pub fn render_dialog(dialog: &Dialog) -> String {
    let dialog = with_first_field_focused(dialog);
    let fields = dialog
        .fields
        .iter()
        .map(field)
        .collect::<Vec<_>>()
        .join("\n");
    format!(
        r#"        <section class="dialog" aria-labelledby="dialog-title">
          <h1 class="dialog-title" id="dialog-title">{}</h1>
          <form class="dialog-form" method="post" action="{}">
            <div class="dialog-content stack">
{}{}{fields}
            </div>
            <div class="dialog-buttons">
              <button class="button button-submit" type="submit">{}</button>
            </div>
          </form>
        </section>"#,
        escape(&dialog.title),
        escape(&dialog.action),
        notice(dialog.notice.as_deref(), attention_asked_for(&dialog)),
        problems(dialog.problems.as_ref()),
        escape(&dialog.submit),
    )
}
