// The steps that put entries in the server's log, over the world of the application's features
// about accounts: what the logger's stream wrote is kept through what keeps the accounts, since it
// is the same database, and read back the same way. Included by the steps of reading the log and
// of pruning it.
use cucumber::{given, then};

use crate::accounts::{Accounts, moment};

// An entry, as the logger's stream wrote it: when, what it said, how severe it was where the
// scenario says, and the reference a reader was shown where it carried one.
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
    world
        .keeping()
        .keep_log_line(moment(&written_at), &message, severity, reference)
        .await;
}

#[given(regex = r#"^(\d+) entries written at "([^"]*)"$"#)]
async fn entries(world: &mut Accounts, count: usize, written_at: String) {
    for each in 0..count {
        world
            .keeping()
            .keep_log_line(moment(&written_at), &format!("Entry {each}"), None, None)
            .await;
    }
}

async fn messages(world: &Accounts) -> Vec<String> {
    world.keeping().log_messages().await
}

#[then(expr = "an entry says {string}")]
async fn an_entry_says(world: &mut Accounts, said: String) {
    assert!(messages(world).await.contains(&said), "No entry says it.");
}

#[then(expr = "no entry says {string}")]
async fn no_entry_says(world: &mut Accounts, said: String) {
    assert!(!messages(world).await.contains(&said), "An entry says it.");
}
