//! The steps of what keeps accounts, in `support/postgres/keeping_accounts.rs`, about the email
//! queue: what is queued, how it is sent, and what is held of it.

use std::sync::Arc;
use std::sync::atomic::Ordering;

use croquetscores_application::ports::email::email_queue::{EmailQueue, EmailToQueue};
use croquetscores_infrastructure::postgres::email_queue::QueuedEmail;
use cucumber::{given, then, when};
use sqlx::Row;

use super::{KeepingAccounts, code_of, moment};

#[given(expr = "a command that queues the email {string} for {string}")]
fn a_command_that_queues(world: &mut KeepingAccounts, kind: String, to: String) {
    world.command = Some((kind, to, false));
}

/// Makes the command fail once it has queued its email.
///
/// # Panics
///
/// Where there is no command.
#[given(expr = "the command fails after queueing it")]
fn the_command_fails(world: &mut KeepingAccounts) {
    world.command.as_mut().expect("There is no command.").2 = true;
}

/// Sends the command in a request of its own, keeping the code of its failure.
///
/// # Panics
///
/// Where there is no command, or nothing keeps accounts yet.
#[when(expr = "the command is sent")]
async fn the_command_is_sent(world: &mut KeepingAccounts) {
    let (kind, to, fails) = world.command.clone().expect("There is no command.");
    let email = world.email(&kind, &to);
    let queue = Arc::clone(&world.keeping().queue);
    let outcome = world
        .request(|| async {
            queue.queue(email.clone()).await?;
            if fails {
                return Err("The command failed after queueing.".into());
            }
            Ok(())
        })
        .await;
    world.failure = outcome.err().map(|failure| code_of(&failure));
}

/// Queues an email of `kind` to `to`, keeping the code of a refusal.
///
/// # Panics
///
/// Where the scenario's database cannot be made, as `KeepingAccounts::queue_email` says.
#[given(expr = "the email {string} has been queued for {string}")]
#[when(expr = "the email {string} has been queued for {string}")]
#[given(expr = "the email {string} is queued for {string}")]
#[when(expr = "the email {string} is queued for {string}")]
async fn queued_for(world: &mut KeepingAccounts, kind: String, to: String) {
    let email = world.email(&kind, &to);
    world.queue_email(email).await;
}

/// Queues an email of `kind` to `to` at `at`, keeping the code of a refusal.
///
/// # Panics
///
/// Where `at` is not a moment, or the scenario's database cannot be made, as
/// `KeepingAccounts::queue_email` says.
#[given(expr = "the email {string} is queued for {string} at {string}")]
#[when(expr = "the email {string} is queued for {string} at {string}")]
async fn queued_for_at(world: &mut KeepingAccounts, kind: String, to: String, at: String) {
    let email = EmailToQueue {
        queued_at: moment(&at),
        ..world.email(&kind, &to)
    };
    world.queue_email(email).await;
}

/// Queues an email of `kind` to `to` at `at`, with a link that works until `until`, keeping the
/// code of a refusal.
///
/// # Panics
///
/// Where `at` or `until` is not a moment, or the scenario's database cannot be made, as
/// `KeepingAccounts::queue_email` says.
#[given(
    expr = "the email {string} is queued for {string} at {string} with a link that works until {string}"
)]
async fn queued_with_a_link_until(
    world: &mut KeepingAccounts,
    kind: String,
    to: String,
    at: String,
    until: String,
) {
    let mut email = EmailToQueue {
        queued_at: moment(&at),
        link_works_until: Some(moment(&until)),
        ..world.email(&kind, &to)
    };
    email.fill.insert(
        "link".to_owned(),
        "https://croquetscores.com/a-link".to_owned(),
    );
    world.queue_email(email).await;
}

/// Queues an email of `kind` to `to` in `language`, keeping the code of a refusal.
///
/// # Panics
///
/// Where the scenario's database cannot be made, as `KeepingAccounts::queue_email` says.
#[given(expr = "the email {string} is queued for {string} in {string}")]
#[when(expr = "the email {string} is queued for {string} in {string}")]
async fn queued_in(world: &mut KeepingAccounts, kind: String, to: String, language: String) {
    let email = EmailToQueue {
        language,
        ..world.email(&kind, &to)
    };
    world.queue_email(email).await;
}

/// Queues an email of `kind` to `to`, with replies going to `reply_to`, keeping the code of a
/// refusal.
///
/// # Panics
///
/// Where the scenario's database cannot be made, as `KeepingAccounts::queue_email` says.
#[given(expr = "the email {string} is queued for {string} with replies to {string}")]
#[when(expr = "the email {string} is queued for {string} with replies to {string}")]
async fn queued_with_replies(
    world: &mut KeepingAccounts,
    kind: String,
    to: String,
    reply_to: String,
) {
    let email = EmailToQueue {
        reply_to: Some(reply_to),
        ..world.email(&kind, &to)
    };
    world.queue_email(email).await;
}

/// Queues an email of `kind` to `to` with the link `link`, keeping the code of a refusal.
///
/// # Panics
///
/// Where the scenario's database cannot be made, as `KeepingAccounts::queue_email` says.
#[given(expr = "the email {string} is queued for {string} with the link {string}")]
#[when(expr = "the email {string} is queued for {string} with the link {string}")]
async fn queued_with_the_link(world: &mut KeepingAccounts, kind: String, to: String, link: String) {
    let mut email = world.email(&kind, &to);
    email.fill.insert("link".to_owned(), link);
    world.queue_email(email).await;
}

impl KeepingAccounts {
    /// An email of `kind` for the account the scenario is doing things to, at its address.
    ///
    /// # Panics
    ///
    /// Where no account has been registered. Otherwise never in practice: only where
    /// `Account::email_address` does, and it says why it does not.
    pub fn email_for_the_account(&self, kind: &str) -> EmailToQueue {
        let account = self.account.as_ref().expect("No account.");
        EmailToQueue {
            account: Some(account.id().clone()),
            ..self.email(kind, account.email_address().as_str())
        }
    }
}

/// Queues an email of `kind` for the account, at its address, keeping the code of a refusal.
///
/// # Panics
///
/// Where no account has been registered, or the scenario's database cannot be made, as
/// `KeepingAccounts::queue_email` says. Where `KeepingAccounts::email_for_the_account` does, as it
/// says.
#[given(expr = "the email {string} is queued for the account")]
#[when(expr = "the email {string} is queued for the account")]
async fn queued_for_the_account(world: &mut KeepingAccounts, kind: String) {
    let email = world.email_for_the_account(&kind);
    world.queue_email(email).await;
}

/// Queues an email asking the account to confirm its address, keeping the code of a refusal.
///
/// # Panics
///
/// Where no account has been registered, or the scenario's database cannot be made, as
/// `KeepingAccounts::queue_email` says. Where `KeepingAccounts::email_for_the_account` does, as it
/// says.
#[when(expr = "an email is queued for the account")]
async fn an_email_for_the_account(world: &mut KeepingAccounts) {
    let email = world.email_for_the_account("Email.ConfirmAddress");
    world.queue_email(email).await;
}

/// Queues an email of `kind` for the account with the link `link`, keeping the code of a refusal.
///
/// # Panics
///
/// Where no account has been registered, or the scenario's database cannot be made, as
/// `KeepingAccounts::queue_email` says. Where `KeepingAccounts::email_for_the_account` does, as it
/// says.
#[when(expr = "the email {string} is queued for the account with the link {string}")]
async fn queued_for_the_account_with_a_link(
    world: &mut KeepingAccounts,
    kind: String,
    link: String,
) {
    let mut email = world.email_for_the_account(&kind);
    email.fill.insert("link".to_owned(), link);
    world.queue_email(email).await;
}

// Each numbered in what fills it, in the order it was queued, so that the order it is listed or
// written in can be read off it.
/// Queues `count` emails to `to`, one after another.
///
/// # Panics
///
/// Where the scenario's database cannot be made, as `KeepingAccounts::queue_email` says.
#[given(
    expr = "{int} emails have been queued for {string}, one after another, due at the same moment"
)]
async fn many_queued(world: &mut KeepingAccounts, count: usize, to: String) {
    for number in 1..=count {
        let mut email = world.email("Email.ConfirmAddress", &to);
        email.fill.insert("number".to_owned(), number.to_string());
        world.queue_email(email).await;
        world.queued_in_order.push(number.to_string());
    }
}

/// Alters one letter of what the queue keeps sealed of its one email, where the queue cannot see.
///
/// # Panics
///
/// Where nothing keeps accounts yet, the database cannot be reached or does not take the change,
/// the queue does not hold exactly one email, what is kept is shorter than five bytes, or the
/// letter changed is not one byte.
#[given(expr = "what is kept of the email has been altered in the database")]
async fn the_email_is_altered(world: &mut KeepingAccounts) {
    let database = world.database();
    let mut connection = database.connect().await;
    let rows = sqlx::query("select id, sealed from email_queue")
        .fetch_all(&mut connection)
        .await
        .expect("the queue");
    assert_eq!(
        rows.len(),
        1,
        "The queue holds {} emails, not the one to alter.",
        rows.len()
    );
    let id: String = rows[0].get("id");
    let sealed: String = rows[0].get("sealed");
    let at = sealed.len() - 5;
    let changed = if &sealed[at..=at] == "A" { "B" } else { "A" };
    let altered = format!("{}{changed}{}", &sealed[..at], &sealed[at + 1..]);
    sqlx::query("update email_queue set sealed = $2 where id = $1")
        .bind(id)
        .bind(altered)
        .execute(&mut connection)
        .await
        .expect("altered");
}

#[given(expr = "sending will fail")]
fn sending_will_fail(world: &mut KeepingAccounts) {
    world.sender.failing.store(true, Ordering::Relaxed);
}

#[given(expr = "sending will succeed")]
fn sending_will_succeed(world: &mut KeepingAccounts) {
    world.sender.failing.store(false, Ordering::Relaxed);
}

#[given(expr = "the writer cannot write it")]
fn the_writer_cannot(world: &mut KeepingAccounts) {
    world.writer.cannot.store(true, Ordering::Relaxed);
}

/// Sends every email due at the scenario's moment, keeping the code of a failure.
///
/// # Panics
///
/// Where nothing keeps accounts yet, as `KeepingAccounts::send_at` says.
#[given(expr = "what is queued is sent")]
#[when(expr = "what is queued is sent")]
async fn what_is_queued_is_sent(world: &mut KeepingAccounts) {
    world.send_at(world.moment()).await;
}

/// Sends every email due at the scenario's moment, keeping the code of a failure.
///
/// # Panics
///
/// Where nothing keeps accounts yet, as `KeepingAccounts::send_at` says.
#[when(expr = "what is queued is sent with the new site's key")]
async fn sent_with_the_new_key(world: &mut KeepingAccounts) {
    world.send_at(world.moment()).await;
}

/// Sends every email due at `at`, keeping the code of a failure.
///
/// # Panics
///
/// Where `at` is not a moment, or nothing keeps accounts yet, as `KeepingAccounts::send_at` says.
#[given(expr = "what is queued is sent at {string}")]
#[when(expr = "what is queued is sent at {string}")]
async fn sent_at(world: &mut KeepingAccounts, at: String) {
    world.send_at(moment(&at)).await;
}

// The second begins once the first is part way through sending, after it has taken the email and
// before it has taken it out of the queue, which is when two senders could both take it.
/// Sends every email due at the scenario's moment with two senders at once.
///
/// # Panics
///
/// Where nothing keeps accounts yet, or either sender fails.
#[when(expr = "what is queued is sent by two senders at once")]
async fn two_senders(world: &mut KeepingAccounts) {
    let queue = Arc::clone(&world.keeping().queue);
    let at = world.moment();
    let second = async {
        world.sender.started.notified().await;
        queue.send_due(at).await
    };
    let (first, second) = tokio::join!(queue.send_due(at), second);
    first.expect("sent");
    second.expect("sent");
}

/// Tries sending the queue's one email `times` times, each as soon as it is due.
///
/// # Panics
///
/// Where the queue does not hold exactly one email, the email is given up before it has been tried
/// `times` times, or nothing keeps accounts yet, or the queue cannot be read.
#[given(expr = "sending the email has been tried {int} times, each as soon as it was due")]
#[when(expr = "sending the email has been tried {int} times, each as soon as it was due")]
async fn tried_times(world: &mut KeepingAccounts, times: usize) {
    for tried in 0..times {
        let email = world.the_email().await;
        assert!(!email.given_up, "It was given up after {tried} tries.");
        world.send_at(email.due_at).await;
    }
}

/// Lists every email in the queue.
///
/// # Panics
///
/// Where nothing keeps accounts yet, or the queue cannot be read.
#[when(expr = "what is queued is listed")]
async fn what_is_listed(world: &mut KeepingAccounts) {
    world.listed = world.emails().await;
}

/// Checks the emails listed are in the order they were queued.
///
/// # Panics
///
/// Where they are listed in another order.
#[then(expr = "the emails are listed in the order they were queued")]
fn listed_in_order(world: &mut KeepingAccounts) {
    let numbers: Vec<String> = world
        .listed
        .iter()
        .map(|email| {
            email
                .fill
                .as_ref()
                .and_then(|fill| fill.get("number").cloned())
                .unwrap_or_default()
        })
        .collect();
    assert_eq!(numbers, world.queued_in_order);
}

/// Checks every email queued was sent, written in the order they were queued.
///
/// # Panics
///
/// Where another number was sent, they were written in another order, or a lock on what was sent or
/// what was asked has been poisoned by a panic while it was held.
#[then(expr = "the emails were sent in the order they were queued")]
fn sent_in_order(world: &mut KeepingAccounts) {
    assert_eq!(world.sent().len(), world.queued_in_order.len());
    let numbers: Vec<String> = world
        .asked()
        .iter()
        .map(|email| email.fill.get("number").cloned().unwrap_or_default())
        .collect();
    assert_eq!(numbers, world.queued_in_order);
}

/// Checks an email of `kind` to `to` is in the queue.
///
/// # Panics
///
/// Where nothing keeps accounts yet, the queue cannot be read, or no such email is in it.
#[then(expr = "the email {string} is queued for {string}")]
async fn the_email_is_queued(world: &mut KeepingAccounts, kind: String, to: String) {
    let emails = world.emails().await;
    assert!(
        emails
            .iter()
            .any(|email| email.kind == kind && email.to.as_deref() == Some(to.as_str())),
        "It is not queued: {emails:?}"
    );
}

// An email given up is kept a while, to be looked into, and is not waiting to be sent.
/// Checks nothing in the queue is waiting to be sent.
///
/// # Panics
///
/// Where nothing keeps accounts yet, the queue cannot be read, or an email in it has not been
/// given up.
#[then(expr = "nothing is queued to be sent")]
async fn nothing_is_queued(world: &mut KeepingAccounts) {
    let waiting: Vec<QueuedEmail> = world
        .emails()
        .await
        .into_iter()
        .filter(|email| !email.given_up)
        .collect();
    assert!(
        waiting.is_empty(),
        "Something is queued to be sent: {waiting:?}"
    );
}

/// Checks the queue holds `count` emails.
///
/// # Panics
///
/// Where nothing keeps accounts yet, the queue cannot be read, or it holds another number.
#[then(expr = "the queue holds {int} email(s)")]
async fn the_queue_holds(world: &mut KeepingAccounts, count: usize) {
    assert_eq!(world.emails().await.len(), count);
}

/// Checks `to` was sent an email, and the writer was asked to write `kind`.
///
/// # Panics
///
/// Where `to` was sent nothing, the writer was not asked to write `kind`, or a lock on what was
/// sent or what was asked has been poisoned by a panic while it was held.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "{string} was sent the email {string}")]
fn was_sent_the_email(world: &mut KeepingAccounts, to: String, kind: String) {
    let sent = world.sent();
    assert!(
        sent.iter().any(|email| email.to == to),
        "{to} was sent nothing: {sent:?}"
    );
    assert!(
        world.asked().iter().any(|email| email.kind == kind),
        "The writer was not asked to write {kind}."
    );
}

/// Checks `to` was sent `count` emails.
///
/// # Panics
///
/// Where `to` was sent another number, or a lock on what was sent has been poisoned by a panic
/// while it was held.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "{string} was sent {int} email(s)")]
fn was_sent_count(world: &mut KeepingAccounts, to: String, count: usize) {
    assert_eq!(
        world.sent().iter().filter(|email| email.to == to).count(),
        count
    );
}

/// Checks the queue holds something, and no row of it holds `words`.
///
/// # Panics
///
/// Where nothing keeps accounts yet, the database cannot be read, the queue holds nothing, or a row
/// holds them.
#[then(expr = "no row of the queue contains {string}")]
async fn no_queue_row_contains(world: &mut KeepingAccounts, words: String) {
    let rows = world
        .rows("select row_to_json(email_queue)::text from email_queue")
        .await;
    assert!(!rows.is_empty(), "The queue holds nothing to look in.");
    for row in rows {
        assert!(!row.contains(&words), "A row holds it: {row}");
    }
}

/// Checks the email sent to `to` has replies going to `reply_to`.
///
/// # Panics
///
/// Where nothing was sent to `to`, its replies go elsewhere or nowhere, or a lock on what was sent
/// has been poisoned by a panic while it was held.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the email sent to {string} has replies going to {string}")]
fn replies_going_to(world: &mut KeepingAccounts, to: String, reply_to: String) {
    let sent = world
        .sent()
        .into_iter()
        .find(|email| email.to == to)
        .expect("sent");
    assert_eq!(sent.reply_to.as_deref(), Some(reply_to.as_str()));
}

/// Checks the email sent to `to` has no reply address.
///
/// # Panics
///
/// Where nothing was sent to `to`, it has a reply address, or a lock on what was sent has been
/// poisoned by a panic while it was held.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the email sent to {string} has no reply address")]
fn no_reply_address(world: &mut KeepingAccounts, to: String) {
    let sent = world
        .sent()
        .into_iter()
        .find(|email| email.to == to)
        .expect("sent");
    assert_eq!(sent.reply_to, None);
}

/// Checks the email sent to `to` has the subject the writer wrote for the first email it was asked
/// to write.
///
/// # Panics
///
/// Where nothing was sent to `to`, the writer was asked nothing, the subject is another, or
/// a lock on what was sent or what was asked has been poisoned by a panic while it was held.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the email sent to {string} has the subject the writer wrote")]
fn the_subject(world: &mut KeepingAccounts, to: String) {
    let sent = world
        .sent()
        .into_iter()
        .find(|email| email.to == to)
        .expect("sent");
    let asked = world.asked().into_iter().next().expect("asked");
    assert_eq!(sent.subject, format!("The subject of {}", asked.kind));
}

/// Checks the email sent to `to` has the body the writer wrote for the first email it was asked to
/// write.
///
/// # Panics
///
/// Where nothing was sent to `to`, the writer was asked nothing, the body is another, or a lock on
/// what was sent or what was asked has been poisoned by a panic while it was held.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the email sent to {string} has the body the writer wrote")]
fn the_body(world: &mut KeepingAccounts, to: String) {
    let sent = world
        .sent()
        .into_iter()
        .find(|email| email.to == to)
        .expect("sent");
    let asked = world.asked().into_iter().next().expect("asked");
    assert_eq!(
        sent.body,
        format!("The body of {}, {:?}", asked.kind, asked.fill)
    );
}

/// Checks the writer was asked to write an email of `kind`.
///
/// # Panics
///
/// Where it was not, or a lock on what was asked has been poisoned by a panic while it was held.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the writer was asked to write {string}")]
fn asked_to_write(world: &mut KeepingAccounts, kind: String) {
    assert!(world.asked().iter().any(|email| email.kind == kind));
}

/// Checks the writer was asked to write an email in `language`.
///
/// # Panics
///
/// Where it was not, or a lock on what was asked has been poisoned by a panic while it was held.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the writer was asked to write it in {string}")]
fn asked_in(world: &mut KeepingAccounts, language: String) {
    assert!(world.asked().iter().any(|email| email.language == language));
}

/// Checks the writer was given `link` to fill an email with.
///
/// # Panics
///
/// Where it was not, or a lock on what was asked has been poisoned by a panic while it was held.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the writer was given the link {string}")]
fn given_the_link(world: &mut KeepingAccounts, link: String) {
    assert!(
        world
            .asked()
            .iter()
            .any(|email| email.fill.get("link") == Some(&link))
    );
}

/// Checks sending the queue's one email has been tried `times` times.
///
/// # Panics
///
/// Where the queue does not hold exactly one email, nothing keeps accounts yet, the queue cannot be
/// read, or it has been tried another number of times.
#[then(expr = "sending the email has been tried {int} time(s)")]
async fn tried(world: &mut KeepingAccounts, times: i32) {
    assert_eq!(world.the_email().await.tries, times);
}

/// Checks the queue's one email is to `to`, and sending it has been tried `times` times.
///
/// # Panics
///
/// Where the queue does not hold exactly one email, nothing keeps accounts yet, the queue cannot be
/// read, or the email is to someone else or has been tried another number of times.
#[then(expr = "sending the email to {string} has been tried {int} time(s)")]
async fn tried_to(world: &mut KeepingAccounts, to: String, times: i32) {
    let email = world.the_email().await;
    assert_eq!(email.to.as_deref(), Some(to.as_str()));
    assert_eq!(email.tries, times);
}

/// Checks the queue's one email is due again `minutes` minutes after it was last tried.
///
/// # Panics
///
/// Where the queue does not hold exactly one email, nothing keeps accounts yet, or the queue cannot
/// be read, the email has not been tried, or it is due at another moment.
#[then(expr = "the email is due again {int} minute(s) after it last failed")]
async fn due_again(world: &mut KeepingAccounts, minutes: i64) {
    let email = world.the_email().await;
    let last = email.last_tried_at.expect("It has not been tried.");
    assert_eq!(
        email.due_at.to_millis() - last.to_millis(),
        minutes * 60_000
    );
}

/// Checks exactly one email of `kind` to `to` is in the queue, given up.
///
/// # Panics
///
/// Where nothing keeps accounts yet, the queue cannot be read, or there is not exactly one such
/// email given up.
#[then(expr = "the email {string} for {string} is given up")]
async fn given_up(world: &mut KeepingAccounts, kind: String, to: String) {
    let emails = world.emails().await;
    let given_up = emails
        .iter()
        .filter(|email| {
            email.given_up && email.kind == kind && email.to.as_deref() == Some(to.as_str())
        })
        .count();
    assert_eq!(given_up, 1, "{kind} for {to} is not given up: {emails:?}");
}
