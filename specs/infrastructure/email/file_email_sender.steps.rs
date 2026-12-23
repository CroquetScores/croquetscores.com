//! The steps of `file_email_sender.feature`, carried out against the file email sender writing to a
//! folder of the scenario's own, under the machine's folder for what is not kept, which is taken
//! away once the scenario is over. Not a harness of cargo's: cucumber reads the feature and calls
//! them, and there are no tests besides (AI.md section 1).
use std::path::{Path, PathBuf};
use std::str::FromStr;

use croquetscores_application::ports::email::email_sender::{EmailSender, OutgoingEmail};
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_infrastructure::email::file_email_sender::FileEmailSender;
use cucumber::{World, given, then, when};

#[derive(Debug, Default, World)]
struct FileSending {
    folder: Option<PathBuf>,
    sender: Option<FileEmailSender>,
    moment: Option<ReadOnlyDate>,
    last_to: Option<String>,
}

/// What an email says besides who it is to, where a scenario says it.
#[derive(Default)]
struct Saying {
    subject: Option<String>,
    body: Option<String>,
    reply_to: Option<String>,
}

const DOMAIN: &str = "@example.com";

/// A well-made address exactly `bytes` long, all of it plain letters before the @, so that bytes
/// and characters are the same.
///
/// # Panics
///
/// Where `bytes` is shorter than the domain, which leaves no room for a name before it.
fn address_of(bytes: usize) -> String {
    format!("{}{DOMAIN}", "a".repeat(bytes - DOMAIN.len()))
}

fn unescape(text: &str) -> String {
    text.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&amp;", "&")
}

impl FileSending {
    /// The folder the sender writes to.
    ///
    /// # Panics
    ///
    /// Where no file email sender has been made yet.
    fn folder(&self) -> &Path {
        self.folder
            .as_deref()
            .expect("There is no file email sender.")
    }

    /// Sends an email to `to`, saying what `saying` says, at the moment the scenario named.
    ///
    /// # Panics
    ///
    /// Where no file email sender has been made, where no moment has been named, or where the
    /// sender does not send the email.
    async fn send(&mut self, to: String, saying: Saying) {
        let sender = self
            .sender
            .as_ref()
            .expect("There is no file email sender.");
        self.last_to = Some(to.clone());
        sender
            .send(
                OutgoingEmail {
                    to,
                    from: "croquetscores@example.com".to_owned(),
                    reply_to: saying.reply_to,
                    subject: saying.subject.unwrap_or_else(|| "An email".to_owned()),
                    body: saying.body.unwrap_or_else(|| "<p>An email.</p>".to_owned()),
                },
                self.moment.expect("No moment has been named."),
            )
            .await
            .expect("The email was not sent.");
    }

    /// The names of the files in the sender's folder.
    ///
    /// # Panics
    ///
    /// Where no file email sender has been made, where the folder cannot be read, or where a
    /// file's name is not one that can be read as text.
    fn files(&self) -> Vec<String> {
        std::fs::read_dir(self.folder())
            .expect("the folder")
            .map(|file| {
                file.expect("a file")
                    .file_name()
                    .into_string()
                    .expect("a name that can be read")
            })
            .collect()
    }

    /// The name of the one file in the sender's folder.
    ///
    /// # Panics
    ///
    /// Where the folder does not hold exactly one file, or as `FileSending::files` does.
    fn the_file(&self) -> String {
        let mut files = self.files();
        assert_eq!(files.len(), 1, "The folder holds {} files.", files.len());
        files.remove(0)
    }

    /// What the one file in the sender's folder holds.
    ///
    /// # Panics
    ///
    /// Where the file cannot be read, or as `FileSending::the_file` does.
    fn content(&self) -> String {
        std::fs::read_to_string(self.folder().join(self.the_file())).expect("what the file holds")
    }

    /// What the file says in one of its headings, who the email is to or its subject, as a reader
    /// of the file sees it. A heading with markup inside it is not one.
    ///
    /// # Panics
    ///
    /// Where the file does not say the heading `id`, or says it with markup inside it, or as
    /// `FileSending::content` does.
    fn heading(&self, id: &str) -> String {
        let content = self.content();
        let said = content
            .split_once(&format!("<dd id=\"{id}\">"))
            .and_then(|(_, after)| after.split_once("</dd>"))
            .map(|(said, _)| said)
            .filter(|said| !said.contains('<'))
            .unwrap_or_else(|| panic!("The file does not say its {id}."));
        unescape(said)
    }
}

// The sender ---------------------------------------------------------------

#[given(expr = "a file email sender writing to a folder of the scenario's own")]
fn a_file_email_sender(world: &mut FileSending) {
    // Not made here: the sender makes the folder it is told to write to.
    let folder = std::env::temp_dir().join(format!("file-email-sender-{}", uuid::Uuid::new_v4()));
    world.sender = Some(FileEmailSender::new(&folder));
    world.folder = Some(folder);
}

/// Reads the moment `written`, without its milliseconds, as the moment emails are sent at.
///
/// # Panics
///
/// Where `written`, with milliseconds added, is not a moment.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the moment {string}")]
fn the_moment(world: &mut FileSending, written: String) {
    // The feature writes a moment without the milliseconds.
    world.moment = Some(ReadOnlyDate::from_str(&written.replace('Z', ".000Z")).expect("a moment"));
}

// Sending --------------------------------------------------------------------

/// Sends an email to `to`, saying nothing in particular.
///
/// # Panics
///
/// As `FileSending::send` does: where no file email sender has been made, no moment has been named,
/// or the sender does not send the email.
#[when(expr = "an email to {string} is sent")]
#[when(expr = "another email to {string} is sent")]
async fn an_email_is_sent(world: &mut FileSending, to: String) {
    world.send(to, Saying::default()).await;
}

/// Sends an email to an address `bytes` long.
///
/// # Panics
///
/// Where `bytes` is shorter than the domain, as `address_of` says, or as `FileSending::send` does.
#[when(expr = "an email to an address of {int} bytes is sent")]
async fn an_email_to_a_long_address_is_sent(world: &mut FileSending, bytes: usize) {
    world.send(address_of(bytes), Saying::default()).await;
}

/// Sends an email to `to`, with the subject `subject`.
///
/// # Panics
///
/// As `FileSending::send` does: where no file email sender has been made, no moment has been named,
/// or the sender does not send the email.
#[when(expr = "an email to {string} with the subject {string} is sent")]
async fn an_email_with_the_subject_is_sent(world: &mut FileSending, to: String, subject: String) {
    let saying = Saying {
        subject: Some(subject),
        ..Saying::default()
    };
    world.send(to, saying).await;
}

/// Sends an email to `to`, with replies to `reply_to`.
///
/// # Panics
///
/// As `FileSending::send` does: where no file email sender has been made, no moment has been named,
/// or the sender does not send the email.
#[when(expr = "an email to {string} with replies to {string} is sent")]
async fn an_email_with_replies_is_sent(world: &mut FileSending, to: String, reply_to: String) {
    let saying = Saying {
        reply_to: Some(reply_to),
        ..Saying::default()
    };
    world.send(to, saying).await;
}

/// Sends an email to `to`, with the body `body`.
///
/// # Panics
///
/// As `FileSending::send` does: where no file email sender has been made, no moment has been named,
/// or the sender does not send the email.
#[when(expr = "an email to {string} with the body {string} is sent")]
async fn an_email_with_the_body_is_sent(world: &mut FileSending, to: String, body: String) {
    let saying = Saying {
        body: Some(body),
        ..Saying::default()
    };
    world.send(to, saying).await;
}

// The folder and its files -------------------------------------------------

/// Checks the sender's folder holds `count` files.
///
/// # Panics
///
/// Where the folder holds another number of files, or as `FileSending::files` does.
#[then(expr = "the folder holds {int} file(s)")]
fn the_folder_holds(world: &mut FileSending, count: usize) {
    assert_eq!(world.files().len(), count);
}

/// Checks the one file's name begins with `start`.
///
/// # Panics
///
/// Where the name begins otherwise, or as `FileSending::the_file` does.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the file's name begins {string}")]
fn the_name_begins(world: &mut FileSending, start: String) {
    let name = world.the_file();
    assert!(name.starts_with(&start), "The file is named {name}.");
}

/// Checks the one file's name ends with `end`.
///
/// # Panics
///
/// Where the name ends otherwise, or as `FileSending::the_file` does.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the file's name ends {string}")]
fn the_name_ends(world: &mut FileSending, end: String) {
    let name = world.the_file();
    assert!(name.ends_with(&end), "The file is named {name}.");
}

/// Checks the one file's name is no longer than `bytes`.
///
/// # Panics
///
/// Where the name is longer, or as `FileSending::the_file` does.
#[then(expr = "the file's name is no longer than {int} bytes")]
fn the_name_is_no_longer_than(world: &mut FileSending, bytes: usize) {
    let name = world.the_file();
    assert!(
        name.len() <= bytes,
        "The file's name is {} bytes.",
        name.len()
    );
}

/// Checks the file says the email is to `to`.
///
/// # Panics
///
/// Where the file says it is to someone else, or as `FileSending::heading` does.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the file says it is to {string}")]
fn the_file_says_it_is_to(world: &mut FileSending, to: String) {
    assert_eq!(world.heading("to"), to);
}

/// Checks the file says the email is to the whole of the address it was last sent to.
///
/// # Panics
///
/// Where nothing has been sent, the file says it is to another address, or as
/// `FileSending::heading` does.
#[then(expr = "the file says it is to the whole address")]
fn the_file_says_the_whole_address(world: &mut FileSending) {
    let to = world.last_to.clone().expect("Nothing has been sent.");
    assert_eq!(world.heading("to"), to);
}

/// Checks the file says a reply goes to `reply_to`.
///
/// # Panics
///
/// Where the file says a reply goes elsewhere, or as `FileSending::heading` does.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the file says a reply goes to {string}")]
fn a_reply_goes_to(world: &mut FileSending, reply_to: String) {
    assert_eq!(world.heading("reply-to"), reply_to);
}

/// Checks the file says nothing of where a reply goes.
///
/// # Panics
///
/// Where the file says where a reply goes, or as `FileSending::content` does.
#[then(expr = "the file does not say where a reply goes")]
fn does_not_say_where_a_reply_goes(world: &mut FileSending) {
    assert!(
        !world.content().contains("id=\"reply-to\""),
        "The file says where a reply goes."
    );
}

/// Checks the file says the email's subject is `subject`.
///
/// # Panics
///
/// Where the file says another subject, or as `FileSending::heading` does.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the file says its subject is {string}")]
fn the_subject_is(world: &mut FileSending, subject: String) {
    assert_eq!(world.heading("subject"), subject);
}

/// Checks the file holds `words`.
///
/// # Panics
///
/// Where the file does not hold `words`, or as `FileSending::content` does.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the file holds {string}")]
fn the_file_holds(world: &mut FileSending, words: String) {
    let content = world.content();
    assert!(content.contains(&words), "The file holds {content}.");
}

// An element is a less-than sign, then its name, with only spaces allowed between, and the name
// ending there, in either case, as a browser reads one.
/// Checks the file opens no element named `name`.
///
/// # Panics
///
/// Where the file opens an element named `name`, or as `FileSending::content` does.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the file contains no element named {string}")]
fn contains_no_element_named(world: &mut FileSending, name: String) {
    let content = world.content();
    let lowered = content.to_lowercase();
    let opens_one = lowered.split('<').skip(1).any(|after| {
        after
            .trim_start()
            .strip_prefix(&name.to_lowercase())
            .is_some_and(|rest| {
                !rest.starts_with(|next: char| next.is_alphanumeric() || next == '_')
            })
    });
    assert!(!opens_one, "The file has a {name} element: {content}");
}

/// What the runner carries out of these steps: `file_email_sender.feature`, on the runner's
/// runtime.
pub fn carried_out() -> crate::runner::Carried {
    crate::runner::Carried::with(
        "specs/infrastructure/email/file_email_sender.feature",
        |features, filter| {
            crate::on_tokio(async move {
                // Run to the end and say what happened, and fail when a step has no definition,
                // since a scenario that quietly did nothing would read as one that passed. A
                // scenario's folder is taken away once it is over, whether it passed or not.
                let writer = FileSending::cucumber()
                    .with_default_cli()
                    .fail_on_skipped()
                    .after(|_, _, _, _, world| {
                        Box::pin(async move {
                            if let Some(folder) = world.and_then(|world| world.folder.take()) {
                                let _ = std::fs::remove_dir_all(folder);
                            }
                        })
                    })
                    .filter_run(features, filter)
                    .await;
                !cucumber::writer::Stats::execution_has_failed(&writer)
            })
        },
    )
}
