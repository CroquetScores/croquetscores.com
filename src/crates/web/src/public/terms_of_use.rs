//! The box a reader ticks to agree to the terms of use for those who write, on the forms where
//! writing begins, as `termsOfUse.ts` is for the TypeScript site. The pages of the terms are the
//! help's (help.rs).
//!
//! Nothing is kept of the agreement. The box is asked about as the form is sent, and a form sent
//! without it does nothing, so whatever was written was written by somebody who had just agreed.

use std::borrow::Cow;
use std::collections::HashMap;

use croquetscores_application::broken_rule::BrokenRule;

use crate::dialog::{Field, Kind, Link};
use crate::form::Typed;
use crate::language::Speaking;

/// The terms for those who write: tournament managers, scorers and commentators. Beneath the
/// admin, where most of that writing is done.
pub const WRITERS_TERMS_OF_USE_PATH: &str = "/admin/terms-of-use";

/// The name the box is sent under.
pub const TERMS_OF_USE_FIELD: &str = "termsOfUse";

/// The name of the box beneath the offer to register with Google. Its own and not the form's,
/// since each box belongs to the way in it sits with (google.feature).
pub const TERMS_OF_USE_FOR_GOOGLE_FIELD: &str = "termsOfUseForGoogle";

/// The code of the box not ticked, said beneath it as a rule the form broke.
pub const NOT_AGREED: &str = "TermsOfUse.NotAgreed";

/// The box, ticked again where it was ticked when the form was refused.
///
/// # Panics
///
/// Where the reader's language, and the one it falls back to, have no words for a key it says, as
/// `Speaking::say` does.
#[must_use]
pub fn agreeing_to(speaking: &Speaking<'_>, typed: &Typed) -> Field {
    agreeing_to_as(speaking, typed, TERMS_OF_USE_FIELD)
}

/// The box, sent under `name`, ticked again where the form's own box was ticked when the form was
/// refused.
///
/// # Panics
///
/// Where the reader's language, and the one it falls back to, have no words for a key it says, as
/// `Speaking::say` does.
#[must_use]
pub fn agreeing_to_as(speaking: &Speaking<'_>, typed: &Typed, name: &str) -> Field {
    let nothing = HashMap::new();
    Field {
        name: name.to_owned(),
        label: speaking.say("termsOfUse.agree", &nothing),
        kind: Kind::Checkbox {
            checked: agreed(typed),
            link: Some(Link {
                words: speaking.say("termsOfUse.link", &nothing),
                href: WRITERS_TERMS_OF_USE_PATH.to_owned(),
            }),
        },
        autocomplete: "off".to_owned(),
        messages: Vec::new(),
        invalid: false,
        autofocus: false,
        only_when: None,
    }
}

/// Whether the box was ticked: a browser sends a box only when it is.
#[must_use]
pub fn agreed(typed: &Typed) -> bool {
    typed.contains_key(TERMS_OF_USE_FIELD)
}

/// The box not ticked, as a rule the form broke, so that it is said beneath the box as any rule is
/// said beneath its field.
#[must_use]
pub fn not_agreed() -> BrokenRule {
    BrokenRule {
        code: NOT_AGREED,
        fields: vec![Cow::Borrowed(TERMS_OF_USE_FIELD)],
    }
}
