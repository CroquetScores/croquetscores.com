//! Every form that is a page's purpose is shown the same way: a title bar saying what it is for,
//! the fields beneath it, and its buttons beneath them, stacked, with the one that does it first.
//! A reader who has filled in one knows where to look on the next.
//!
//! It is a page region rather than an ARIA dialog. It does not sit over the page, take focus or
//! need dismissing: it is the page. So it is a section named by its title, which is what a screen
//! reader should announce, and "dialog" is what the shape looks like rather than a role it claims.
//! A dialog laid over the page it was asked from is the exception (`render_modal_dialog`).

use std::fmt::Write as _;

use crate::escape::escape;

/// One thing a list or a set of choices offers: what is sent, and the words it is shown as.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SelectOption {
    /// What is sent.
    pub value: String,
    /// The words it is shown as.
    pub label: String,
}

/// Words of a label that lead somewhere, found in the label as written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Link {
    /// The words of the label that lead there.
    pub words: String,
    /// Where they lead.
    pub href: String,
}

/// What kind of field it is, and what it holds.
///
/// A password field has nowhere to put what was typed. A password is never sent back to the
/// reader in a page, whoever asks, and it is kept from being handed to the form at all, not only
/// from being written: a field that could hold one is a place for it to leak from, into a page, a
/// log, or whatever holds the dialog next, the day something reads the field without asking what
/// kind it is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Kind {
    /// Text, with what is already in it, such as what was typed before the form was refused, and
    /// words the browser offers to finish what is typed with, as it offers what it remembers.
    /// They are only offered: anything else may be typed.
    Text {
        /// What it holds when the page is drawn.
        value: Option<String>,
        /// What the browser offers to finish what is typed with.
        suggestions: Option<Vec<String>>,
    },
    /// An email address, held and offered as text is.
    EmailAddress {
        /// What it holds when the page is drawn.
        value: Option<String>,
        /// What the browser offers to finish what is typed with.
        suggestions: Option<Vec<String>>,
    },
    /// A password, which is never written back into the page.
    Password,
    /// What can be chosen, one of which is chosen, with the value of the one chosen, as it was
    /// when the form was refused.
    Radio {
        /// What can be chosen.
        options: Vec<SelectOption>,
        /// The value of the one chosen.
        value: Option<String>,
    },
    /// What can be chosen, the first being what stands where nothing was said, with the value of
    /// the one chosen, as it was when the form was refused.
    Select {
        /// What can be chosen.
        options: Vec<SelectOption>,
        /// The value of the one chosen.
        value: Option<String>,
    },
    /// A box to tick.
    Checkbox {
        /// Whether it is ticked, as it was when the form was refused.
        checked: bool,
        /// Words of the label that lead somewhere, such as to the terms a reader is agreeing to
        /// by ticking it.
        link: Option<Link>,
    },
}

/// That a field is for one answer of another field only, such as the tournament's year, which
/// means nothing unless the reader chose to limit a key to one tournament. It is hidden by the
/// stylesheet until that answer is the one chosen, with no scripting, and is sent all the same, so
/// whatever takes the form must leave it alone where the answer is another.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OnlyWhen {
    /// The name of the field whose answer shows this one.
    pub field: String,
    /// The answer of it this field is for.
    pub value: String,
}

/// A field of the form.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Field {
    /// What it is sent as.
    pub name: String,
    /// The words it is labelled with.
    pub label: String,
    /// What kind of field it is, and what it holds.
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
    /// The answer of another field it is for alone, where it is.
    pub only_when: Option<OnlyWhen>,
}

/// What needs saying above the fields, about no one of them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Problems {
    /// One sentence for each.
    pub messages: Vec<String>,
    /// Whether the reader is taken here when the page arrives.
    pub autofocus: bool,
}

/// A box to tick that an alternative needs ticked. Its own, rather than one of the form's fields,
/// because the form's are sent with the form and this one is wanted by the link alone.
///
/// It can only be made of a field that is a box to tick, so that nothing else is drawn where a box
/// is wanted.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Agreeing(Field);

impl Agreeing {
    /// The box `field` is, or nothing where it is not a box to tick.
    #[must_use]
    pub fn new(field: Field) -> Option<Self> {
        matches!(field.kind, Kind::Checkbox { .. }).then_some(Self(field))
    }

    /// The field drawn as the box, which `new` has seen is a box to tick.
    #[must_use]
    pub const fn field(&self) -> &Field {
        &self.0
    }
}

/// Another way to do what the form is for, offered above its fields: registering with Google
/// rather than by email address, say.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Alternative {
    /// The words of its link.
    pub label: String,
    /// Where its link leads.
    pub href: String,
    /// Drawn before the label. Markup, written into the page as it is, so it is only ever the
    /// page's own and never anything a reader sent.
    pub icon: String,
    /// The word that stands between it and the fields.
    pub or: String,
    /// Drawn directly beneath it and above the word.
    pub agreeing: Option<Agreeing>,
}

/// Somewhere else to go instead of filling the form in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Elsewhere {
    /// The words of its link.
    pub label: String,
    /// Where its link leads.
    pub href: String,
}

/// A form that is a page's purpose, as every one is shown.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Dialog {
    /// What the title bar says it is for.
    pub title: String,
    /// Where the form posts.
    pub action: String,
    /// The fields, in the order they are shown.
    pub fields: Vec<Field>,
    /// The label on the button that does what the form is for.
    pub submit: String,
    /// Somewhere else to go instead of filling the form in, such as the forgot password page from
    /// signing in, drawn beneath the submit button in the order given. There is no way out that
    /// goes nowhere: leaving a form changes nothing and goes nowhere the site's own bars do not,
    /// so a cancel button did nothing for a reader, and is not offered.
    pub elsewhere: Vec<Elsewhere>,
    /// What the form sends that the reader never fills in, by the name it is sent under, in the
    /// order given: the token reCAPTCHA's script hands the register page, say. They travel inside
    /// the form, because that is what a browser sends, and nothing outside it would be sent at
    /// all.
    pub hidden: Vec<(String, String)>,
    /// Something the reader needs telling before anything else, if anything.
    pub notice: Option<String>,
    /// What is wrong with the form as a whole, when it has been refused.
    pub problems: Option<Problems>,
    /// Another way to do what the form is for, when there is one.
    pub alternative: Option<Alternative>,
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
// without :has() would leave the label lying over whatever was typed. The words are placed by the
// stylesheet, so where they come in the markup changes nothing a reader sees or hears.
//
// The box around the label and the input is itself that label, so a press anywhere inside the
// border, the padding included, reaches the input. A div with a text cursor drawn on it would
// promise the same thing and, without scripting, do nothing.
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

// The words beside a box, with those that lead somewhere made a link. Where the words are not
// found in the label, a translation that put them some other way, the whole label is the link
// rather than none of it: the reader is still taken to what they are agreeing to. The link opens
// beside the form rather than in its place, so that what has been typed is still there when the
// reader comes back to tick the box.
fn label_of(label: &str, link: Option<&Link>) -> String {
    let written = escape(label);
    let Some(link) = link else {
        return written;
    };
    let words = escape(&link.words);
    let anchor = |inside: &str| {
        format!(
            r#"<a href="{}" target="_blank" rel="noopener">{inside}</a>"#,
            escape(&link.href)
        )
    };
    // Only the first place the words are found, as the TypeScript site's replace does.
    if written.contains(&words) {
        written.replacen(&words, &anchor(&words), 1)
    } else {
        anchor(&written)
    }
}

// What every kind of field but a box to tick is wrapped in: the class that says it is a field,
// and where it is for one answer only, the attribute the stylesheet hides it by.
fn wrapper(given: &Field) -> String {
    given.only_when.as_ref().map_or_else(
        || r#"<div class="field">"#.to_owned(),
        |only| {
            format!(
                r#"<div class="field" data-only-when="{}={}">"#,
                escape(&only.field),
                escape(&only.value)
            )
        },
    )
}

// Each choice of a set, side by side with its words, the one chosen ticked.
fn radio_choices(id: &str, name: &str, options: &[SelectOption], value: Option<&String>) -> String {
    options
        .iter()
        .enumerate()
        .map(|(place, option)| {
            let choice = format!("{id}-{}", place + 1);
            let chosen = if value == Some(&option.value) {
                " checked"
            } else {
                ""
            };
            format!(
                r#"                  <div class="field-tick-row">
                    <input id="{choice}" name="{name}" type="radio" value="{}"{chosen} />
                    <label class="field-tick-label" for="{choice}">{}</label>
                  </div>"#,
                escape(&option.value),
                escape(&option.label)
            )
        })
        .collect::<Vec<_>>()
        .join("\n")
}

// Each option of a list, the one chosen selected.
fn select_options(options: &[SelectOption], value: Option<&String>) -> String {
    options.iter().fold(String::new(), |mut listed, option| {
        let chosen = if value == Some(&option.value) {
            " selected"
        } else {
            ""
        };
        let _ = write!(
            listed,
            r#"<option value="{}"{chosen}>{}</option>"#,
            escape(&option.value),
            escape(&option.label)
        );
        listed
    })
}

fn field(given: &Field) -> String {
    // Escaped, because these are attribute values like any other and a field's name is the
    // caller's. The same escaping on both ends of a reference keeps the two spellings identical,
    // which is what makes the reference hold.
    let id = format!("field-{}", escape(&given.name));
    let name = escape(&given.name);
    let label = escape(&given.label);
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
    let wrapper = wrapper(given);

    let (kind, value, offered) = match &given.kind {
        // A box to tick sits before its words, as boxes do everywhere, rather than inside a border
        // the way a field to type in does: there is nothing to type, and a border around a box and
        // a line of words would look like somewhere to type. Its label is beside it and not around
        // it, because the words may hold a link, and a link inside a label is pressed as both.
        // What needs attention is said beneath it, as it is beneath any field.
        Kind::Checkbox { checked, link } => {
            let ticked = if *checked { " checked" } else { "" };
            return format!(
                r#"              <div class="field field-tick">
                <div class="field-tick-row">
                  <input id="{id}" name="{name}" type="checkbox"{ticked}{described}{wrong}{focused} />
                  <label class="field-tick-label" for="{id}">{}</label>
                </div>{beneath}
              </div>"#,
                label_of(&given.label, link.as_ref())
            );
        }
        // Choices side by side with their words, as a box to tick is: a group named by its legend,
        // which is what a screen reader announces with each.
        Kind::Radio { options, value } => {
            let choices = radio_choices(&id, &name, options, value.as_ref());
            return format!(
                r#"              {wrapper}
                <fieldset class="field-radios"{described}>
                  <legend>{label}</legend>
{choices}
                </fieldset>{beneath}
              </div>"#
            );
        }
        // A list is never empty to look at, so its label is always on the border, as a field's is
        // once it holds something; the stylesheet lifts it for the class, where an input would be
        // asked whether its placeholder is shown.
        Kind::Select { options, value } => {
            let options = select_options(options, value.as_ref());
            return format!(
                r#"              {wrapper}
                <label class="field-box field-box-select" for="{id}">
                  <select id="{id}" name="{name}"{described}{wrong}{focused}>{options}</select>
                  <span class="field-label">{label}</span>
                </label>{beneath}
              </div>"#
            );
        }
        Kind::Text { value, suggestions } => ("text", value.as_ref(), suggestions.as_ref()),
        Kind::EmailAddress { value, suggestions } => {
            ("email", value.as_ref(), suggestions.as_ref())
        }
        // A password is never offered words to finish it with, and has nothing to write back.
        Kind::Password => ("password", None, None),
    };
    let kept = value.map_or_else(String::new, |value| {
        format!(r#" value="{}""#, escape(value))
    });
    let listed = if offered.is_some() {
        format!(r#" list="{id}-suggestions""#)
    } else {
        String::new()
    };
    let suggestions = offered.map_or_else(String::new, |offered| {
        let options = offered.iter().fold(String::new(), |mut options, each| {
            let _ = write!(options, r#"<option value="{}"></option>"#, escape(each));
            options
        });
        format!(
            r#"
                <datalist id="{id}-suggestions">{options}</datalist>"#
        )
    });
    format!(
        r#"              {wrapper}
                <label class="field-box" for="{id}">
                  <input id="{id}" name="{name}" type="{kind}" autocomplete="{}" placeholder=" "{kept}{listed}{described}{wrong}{focused} />
                  <span class="field-label">{label}</span>
                </label>{suggestions}{beneath}
              </div>"#,
        escape(&given.autocomplete),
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

// Beneath whatever the reader needs telling, which comes first in every dialog, and above the
// fields, so that it is seen before any typing starts. A link that looks like a button, since what
// it does is go somewhere else. The word beneath it is written in lower case and drawn in capitals
// by the stylesheet, because a screen reader can spell out a word written in capitals letter by
// letter.
fn alternative(other: Option<&Alternative>) -> String {
    let Some(other) = other else {
        return String::new();
    };
    let agreeing = other
        .agreeing
        .as_ref()
        .map_or_else(String::new, |agreeing| {
            format!("\n{}", field(agreeing.field()))
        });
    format!(
        r#"              <a class="button dialog-alternative" href="{}">{}<span>{}</span></a>{agreeing}
              <p class="dialog-or">{}</p>
"#,
        escape(&other.href),
        other.icon,
        escape(&other.label),
        escape(&other.or),
    )
}

// Stacked, each as wide as the fields, so that however many buttons a form has and however long
// their words, none is pushed onto a line of its own. The submit button is first, at the top where
// the eye starts, and first in reading and tab order too. The ways elsewhere are links drawn as
// buttons, so that they work with scripting off.
fn buttons(dialog: &Dialog) -> String {
    let elsewhere = dialog
        .elsewhere
        .iter()
        .fold(String::new(), |mut elsewhere, link| {
            let _ = write!(
                elsewhere,
                r#"
              <a class="button" href="{}">{}</a>"#,
                escape(&link.href),
                escape(&link.label)
            );
            elsewhere
        });
    format!(
        r#"              <button class="button button-submit" type="submit">{}</button>{elsewhere}"#,
        escape(&dialog.submit)
    )
}

// Whether the reader is being taken to something that needs attention.
fn attention_asked_for(dialog: &Dialog) -> bool {
    dialog
        .problems
        .as_ref()
        .is_some_and(|problems| problems.autofocus)
        || dialog
            .alternative
            .as_ref()
            .and_then(|other| other.agreeing.as_ref())
            .is_some_and(|agreeing| agreeing.field().autofocus)
        || dialog.fields.iter().any(|field| field.autofocus)
}

// Written last, inside the form and after everything a reader sees: a hidden field has no label,
// no message and no place in the reading order, and nothing looking for the form's first field
// should find one nobody can see.
fn hidden(values: &[(String, String)]) -> String {
    values
        .iter()
        .fold(String::new(), |mut hidden, (name, value)| {
            let _ = write!(
                hidden,
                r#"
            <input type="hidden" name="{}" value="{}" />"#,
                escape(name),
                escape(value)
            );
            hidden
        })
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
    render_focused(&with_first_field_focused(dialog), None)
}

/// A dialog laid over the page it was asked from rather than being a page (STYLE.md section 5c):
/// a `<dialog>` that the page's own script opens with `showModal()`, and that stays out of sight
/// where there is none. It has a Cancel button of its own, since the page's ways out cannot be
/// reached while it is open.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Modal {
    /// The id the page's script opens it by.
    pub id: String,
    /// The words on the button that closes it.
    pub cancel: String,
    /// That it was answered by the page again, with what was wrong, and so is to be open as soon
    /// as the page is.
    pub reopen: bool,
}

/// The dialog, laid over the page as `modal` says, as the HTML of the page's body.
#[must_use]
pub fn render_modal_dialog(dialog: &Dialog, modal: &Modal) -> String {
    render_focused(&with_first_field_focused(dialog), Some(modal))
}

fn render_focused(dialog: &Dialog, modal: Option<&Modal>) -> String {
    let title_id = modal.map_or_else(
        || "dialog-title".to_owned(),
        |modal| format!("{}-title", modal.id),
    );
    let title = escape(&dialog.title);
    let cancel = modal.map_or_else(String::new, |modal| {
        format!(
            r#"
              <button class="button dialog-cancel" type="button">{}</button>"#,
            escape(&modal.cancel)
        )
    });
    let fields = dialog
        .fields
        .iter()
        .map(field)
        .collect::<Vec<_>>()
        .join("\n");
    let form = format!(
        r#"          <form class="dialog-form" method="post" action="{}">
            <div class="dialog-content stack">
{}{}{}{fields}
            </div>
            <div class="dialog-buttons">
{}{cancel}
            </div>{}
          </form>"#,
        escape(&dialog.action),
        notice(dialog.notice.as_deref(), attention_asked_for(dialog)),
        problems(dialog.problems.as_ref()),
        alternative(dialog.alternative.as_ref()),
        buttons(dialog),
        hidden(&dialog.hidden),
    );
    match modal {
        None => format!(
            r#"        <section class="dialog" aria-labelledby="{title_id}">
          <h1 class="dialog-title" id="{title_id}">{title}</h1>
{form}
        </section>"#
        ),
        Some(modal) => {
            let reopen = if modal.reopen { " data-reopen" } else { "" };
            let title_id = escape(&title_id);
            format!(
                r#"        <dialog class="modal-dialog dialog" id="{}" aria-labelledby="{title_id}"{reopen}>
          <h2 class="dialog-title" id="{title_id}">{title}</h2>
{form}
        </dialog>"#,
                escape(&modal.id)
            )
        }
    }
}
