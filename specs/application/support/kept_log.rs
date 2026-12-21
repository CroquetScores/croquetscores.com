//! The steps that put entries in the server's log, over the world of the application's features
//! about accounts: what the logger wrote is put in the journal through what keeps the accounts,
//! which stands the log up beside them. Included by the steps of reading the log.
use cucumber::given;

use crate::accounts::{Accounts, moment};

/// An entry, as the logger wrote it: when, what it said, how severe it was where the
/// scenario says, and the reference a reader was shown where it carried one.
///
/// # Panics
///
/// Where no part of the application has been stood up, `written_at` cannot be read as a moment,
/// or the scenario's database cannot be reached or does not keep the entry.
#[given(
    regex = r#"^an entry written at "([^"]*)" saying "([^"]*)"(?: at the severity (\w+))?(?: with the reference "([^"]*)")?$"#
)]
async fn an_entry(
    world: &mut Accounts,
    written_at: String,
    message: String,
    severity: String,
    reference: String,
) {
    // A group that took no part is read as empty, which a message and a severity never are.
    let severity = Some(severity.as_str()).filter(|written| !written.is_empty());
    let reference = Some(reference.as_str()).filter(|written| !written.is_empty());
    let id = world
        .keeping()
        .keep_log_line(moment(&written_at), &message, severity, reference)
        .await;
    world.log_kept.insert(message, id);
}

/// Puts `count` entries in the server's log, all written at the moment `written_at`, at the
/// severity the step says, or Info.
///
/// # Panics
///
/// Where no part of the application has been stood up, `written_at` cannot be read as a moment,
/// or the scenario's database cannot be reached or does not keep an entry.
#[given(regex = r#"^(\d+) entries written at "([^"]*)"(?: at the severity (\w+))?$"#)]
async fn entries(world: &mut Accounts, count: usize, written_at: String, severity: String) {
    let severity = Some(severity.as_str()).filter(|written| !written.is_empty());
    for each in 0..count {
        world
            .keeping()
            .keep_log_line(
                moment(&written_at),
                &format!("Entry {each}"),
                severity,
                None,
            )
            .await;
    }
}

/// Has the server's log refuse to be read.
///
/// # Panics
///
/// Where no part of the application has been stood up, or the log cannot be made unreadable.
#[given(expr = "the server log cannot be read")]
async fn the_server_log_cannot_be_read(world: &mut Accounts) {
    world.keeping().make_the_log_unreadable().await;
}
