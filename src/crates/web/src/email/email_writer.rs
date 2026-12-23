//! The site's emails, written from the catalogue of the language each is to be written in, as
//! the site's pages are (`email_writer.feature`). The email queue asks for them as it sends: it
//! holds no words, and knows only what it asks of a writer, which the application declares. This
//! answers it, and whatever puts the site together hands it to the queue.

use std::collections::HashMap;

use croquetscores_application::mediator::failure::Failure;
use croquetscores_application::ports::email::email_writer::{
    EmailToWrite, EmailWriter, WrittenEmail,
};
use croquetscores_domain::refused::Refused;
use croquetscores_domain::tournaments::value_objects::website::Website;

use crate::languages::page_words::{Language, direction_attribute, speaking_in};
use crate::serving::site::site_name_for;
use crate::writing::escape::escape;

/// An email of a kind this does not write.
pub const UNKNOWN_KIND: &str = "EmailWriter.UnknownKind";
/// An email whose subject or body no catalogue has.
pub const MISSING_WORDS: &str = "EmailWriter.MissingWords";
/// An email that carries a link and was given none.
pub const MISSING_FILL: &str = "EmailWriter.MissingFill";

// What a button in an email is painted with: the site's darker green, and the white read on it,
// `--action` and `--action-ink` in `src/assets/site.css`, at their light values.
//
// Written out here rather than named, because a mail program reads neither a custom property
// nor `light-dark()`, and a button whose colours did not arrive would be a line of text where the
// thing to press should be. The light values are used whatever the reader's own theme, since an
// email carries no theme to ask about. Kept in step with the stylesheet by hand; `docs/STYLE.md`
// says what the pairing is for and that it meets WCAG AA.
const BUTTON_BACKGROUND_COLOUR: &str = "#066b00";
const BUTTON_TEXT_COLOUR: &str = "#ffffff";

// The kinds of email this writes. Each is two entries in every catalogue, `<kind>.subject` and
// `<kind>.body`, and the body is the whole of the email's markup: paragraphs, and links offered
// both as a button and as the address itself, for a reader whose mail shows no buttons. The
// email is therefore read where it is written, and translating one is translating a piece of
// writing rather than assembling one out of phrases. A kind is named here so that an email of a
// kind the site does not send is refused as unknown rather than as a catalogue that has lost its
// words.
const KINDS: [&str; 23] = [
    "Email.ConfirmAddress",
    "Email.ConfirmAddressAgain",
    "Email.AlreadyRegistered",
    "Email.SetNewPassword",
    "Email.SetPassword",
    "Email.RegisterInstead",
    "Email.ConfirmForgetting",
    "Email.RegistrationsSuspended",
    "Email.DatabaseUnreachable",
    "Email.UnhandledError",
    "Email.NotableTournament",
    "Email.WorldRankingDuplicateNames",
    "Email.WorldRankingNameTaken",
    "Email.PossibleTestTournament",
    "Email.NationalStatusRemoved",
    "Email.InternationalStatusRemoved",
    "Email.TournamentDeleted",
    "Email.PasswordChanged",
    "Email.PasswordChangedKeysRevoked",
    "Email.ConfirmNewEmailAddress",
    "Email.AlreadyHasAnAccount",
    "Email.EmailAddressChanged",
    "Email.EmergencyAccessAsked",
];

// The language an email was queued in, as the site offers it: that language, or the language it
// is a regional form of, or the site's first where it offers neither, as a browser asking for
// one is answered.
fn language_for<'a>(tag: &str, offered: &'a [Language]) -> Option<&'a Language> {
    let find = |wanted: &str| {
        offered
            .iter()
            .find(|language| language.tag.eq_ignore_ascii_case(wanted))
    };
    let base = tag.split('-').next().unwrap_or_default();
    find(tag).or_else(|| find(base)).or_else(|| offered.first())
}

/// What the site knows about itself, which every email it writes is given.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SendingEmails {
    /// The name the site's emails are sent from, which each is signed off with.
    pub from_name: String,
}

/// Writes the site's emails from the languages it offers, as it says the site sends. What an
/// email calls the site, and where its links go, are the website it is for: one server sends
/// for every website.
#[derive(Debug, Clone)]
pub struct WebEmailWriter {
    offered: Vec<Language>,
    sending: SendingEmails,
}

impl WebEmailWriter {
    /// A writer in `offered`, the first being the one it falls back to, sending as `sending`
    /// says.
    #[must_use]
    pub fn new(offered: Vec<Language>, sending: SendingEmails) -> Self {
        Self { offered, sending }
    }
}

impl EmailWriter for WebEmailWriter {
    fn write(&self, email: &EmailToWrite) -> Result<WrittenEmail, Failure> {
        // Refused by the code the domain gives, as every other way this fails is, so that the
        // log names which of the two it was.
        let addressed = Website::addressed_to(&email.website).map_err(|error| {
            Refused::because(
                error.code(),
                format!("{} is not a website the site answers for.", email.website),
                error,
            )
        })?;
        let address = addressed.address();
        let site_name = site_name_for(addressed);
        let kind = email.kind.as_str();
        if !KINDS.contains(&kind) {
            return Err(Refused::new(
                UNKNOWN_KIND,
                format!("{kind} is not a kind of email this writes."),
            )
            .into());
        }
        // A writer with no languages at all is a mistake in putting the application together,
        // not an email anybody could have written, so it is no refusal with a code of its own.
        let chosen = language_for(&email.language, &self.offered)
            .ok_or("The email writer was given no languages to write in.")?;
        let speaking = speaking_in(chosen, &self.offered);

        // Both of the email's entries, before a word of it is written: an email with no body, or
        // with a subject line saying nothing, is a mistake in the site, and one that never goes
        // is better than one that does.
        let subject_key = format!("{kind}.subject");
        let body_key = format!("{kind}.body");
        for key in [&subject_key, &body_key] {
            if !speaking.knows(key) {
                return Err(Refused::new(
                    MISSING_WORDS,
                    format!(
                        "There are no words for {key} in {}, nor in the language the site falls back to.",
                        chosen.tag
                    ),
                )
                .into());
            }
        }
        // The markup as the catalogue holds it, so that what it asks to be filled in can be seen
        // before anything is: an email whose markup carries a link and was given none would go
        // out with a dead button and an address to copy that is not there, which is worse than
        // not going.
        let markup = speaking.say(&body_key, &HashMap::new());
        if markup.contains("{link}") && !email.fill.contains_key("link") {
            return Err(Refused::new(
                MISSING_FILL,
                format!("An email of the kind {kind} carries a link, and was given none."),
            )
            .into());
        }

        // A subject is text wherever it lands, so nothing in it is escaped; the body's markup is
        // where escaping matters. What the site knows about itself is put in after what the
        // queue gave, in this and in the body, so that nothing an email is queued with can sign
        // it as somebody else.
        let mut subject_fill: HashMap<&str, &str> = email
            .fill
            .iter()
            .map(|(name, value)| (name.as_str(), value.as_str()))
            .collect();
        subject_fill.insert("emailFromName", &self.sending.from_name);
        subject_fill.insert("siteName", site_name);
        let subject = speaking.say(&subject_key, &subject_fill);

        // Escaped before it is filled in, the other way round from a page, because here the
        // words themselves are markup and are meant to stay markup. Only what fills them in is
        // escaped, so that nothing given to an email, a link or the name of a service, can
        // become markup of its own.
        let escaped: Vec<(&str, String)> = email
            .fill
            .iter()
            .map(|(name, value)| (name.as_str(), escape(value)))
            .chain([
                // The website's address, for a link to one of its own pages: it is the website's
                // own and is written into the markup as {site} and a path. It is escaped with the
                // rest, since it lands inside an href.
                ("site", escape(&address)),
                (
                    "buttonBackgroundColour",
                    BUTTON_BACKGROUND_COLOUR.to_owned(),
                ),
                ("buttonTextColour", BUTTON_TEXT_COLOUR.to_owned()),
                ("emailFromName", escape(&self.sending.from_name)),
                ("siteName", escape(site_name)),
            ])
            .collect();
        // Collected in order, so that each of the site's own names, coming last, is the one kept.
        let body_fill: HashMap<&str, &str> = escaped
            .iter()
            .map(|(name, value)| (*name, value.as_str()))
            .collect();
        let body = speaking.say(&body_key, &body_fill);

        Ok(WrittenEmail {
            body: format!(
                r#"<!doctype html>
<html lang="{}"{}>
  <head>
    <meta charset="utf-8">
    <title>{}</title>
  </head>
  <body>
{body}
  </body>
</html>
"#,
                escape(chosen.tag),
                direction_attribute(chosen),
                escape(&subject),
            ),
            subject,
        })
    }
}
