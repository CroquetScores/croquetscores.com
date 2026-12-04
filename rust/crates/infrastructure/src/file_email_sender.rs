//! Sending an email by writing it to a file, where whoever is working on the site can open it in a
//! browser and follow its links. It stands in for a mail provider until there is one, and always
//! in development and the scenarios: nothing leaves the machine. The files are named and written
//! as the TypeScript site names and writes them, so that whatever reads one site's reads the
//! other's.

use std::path::PathBuf;

use async_trait::async_trait;
use croquetscores_application::email_sender::{EmailSender, OutgoingEmail};
use croquetscores_application::failure::Failure;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use tokio::io::AsyncWriteExt;

// The most of an address a file's name holds, in bytes. A name may be 255 bytes on most file
// systems and an address 254 on its own, so the whole of one would not fit beside the moment and
// the id; the start of it still says whose it is.
const MOST_ADDRESS_BYTES: usize = 100;

// Whether a file's name can hold `character` on every system it might be written on: not the
// separators, not the characters Windows keeps for itself, and nothing that is not printable.
fn nameable(character: char) -> bool {
    !r#"/\:*?"<>|"#.contains(character) && character > '\u{1f}'
}

fn escape(text: &str) -> String {
    let mut escaped = String::with_capacity(text.len());
    for character in text.chars() {
        match character {
            '&' => escaped.push_str("&amp;"),
            '<' => escaped.push_str("&lt;"),
            '>' => escaped.push_str("&gt;"),
            '"' => escaped.push_str("&quot;"),
            '\'' => escaped.push_str("&#39;"),
            other => escaped.push(other),
        }
    }
    escaped
}

// The moment in UTC, as 20260919T100000Z, so that the files sort in the order they were sent, to
// the second.
fn written_moment(at: ReadOnlyDate) -> String {
    let written = at.to_iso_string().replace(['-', ':'], "");
    match written.split_once('.') {
        Some((to_the_second, _)) => format!("{to_the_second}Z"),
        None => written,
    }
}

// The address as a file's name can hold it: every character a name cannot hold replaced, and cut
// to its first bytes between characters, never through one.
fn nameable_address(address: &str) -> String {
    let mut name = String::new();
    for character in address.chars() {
        let kept = if nameable(character) { character } else { '_' };
        if name.len() + kept.len_utf8() > MOST_ADDRESS_BYTES {
            break;
        }
        name.push(kept);
    }
    name
}

/// The sender, writing each email to a file of its own in `folder`.
#[derive(Debug, Clone)]
pub struct FileEmailSender {
    folder: PathBuf,
}

impl FileEmailSender {
    /// A sender writing to `folder`, which is made when the first email is sent if it is not
    /// there.
    #[must_use]
    pub fn new(folder: impl Into<PathBuf>) -> Self {
        Self {
            folder: folder.into(),
        }
    }
}

#[async_trait]
impl EmailSender for FileEmailSender {
    async fn send(&self, email: OutgoingEmail, at: ReadOnlyDate) -> Result<(), Failure> {
        tokio::fs::create_dir_all(&self.folder).await?;
        let name = format!(
            "email-{}-{}-{}.html",
            written_moment(at),
            nameable_address(&email.to),
            uuid::Uuid::new_v4()
        );
        // Who it is to and from, and its subject, are written as text: an address can hold what
        // HTML reads as markup, and a subject is filled in from outside the site, so either could
        // otherwise put a script in a file that runs when it is opened. The body is HTML already,
        // written by the email writer, which makes whatever fills it in text, and goes in as it is.
        let reply_to = email
            .reply_to
            .as_deref()
            .map_or_else(String::new, |reply_to| {
                format!(
                    "  <dt>Reply to</dt><dd id=\"reply-to\">{}</dd>\n",
                    escape(reply_to)
                )
            });
        let file = format!(
            "<!doctype html>\n\
             <meta charset=\"utf-8\">\n\
             <title>{subject}</title>\n\
             <dl>\n\
             \x20 <dt>To</dt><dd id=\"to\">{to}</dd>\n\
             \x20 <dt>From</dt><dd id=\"from\">{from}</dd>\n\
             {reply_to}\
             \x20 <dt>Subject</dt><dd id=\"subject\">{subject}</dd>\n\
             </dl>\n\
             <hr>\n\
             {body}",
            subject = escape(&email.subject),
            to = escape(&email.to),
            from = escape(&email.from),
            body = email.body,
        );
        // Never over a file already there: the id makes that a file of another email, and one
        // email is not to take another's place.
        let mut written = tokio::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(self.folder.join(name))
            .await?;
        written.write_all(file.as_bytes()).await?;
        written.flush().await?;
        Ok(())
    }
}
