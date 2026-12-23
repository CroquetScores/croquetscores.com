//! Setting a new password: what the link carries, and the password twice.
//!
//! Asked for by nobody signed in. Whoever has the link has shown they can read mail at the address,
//! and that is the whole of what they are asked to show.
//!
//! It answers with the account the password was set on, so that whoever asked can end every
//! session that account has: a reader may be setting a password because somebody else got in.

use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::accounts::account::{Account, AccountId, AccountState};
use croquetscores_domain::accounts::value_objects::password::Password;
use croquetscores_domain::events::Event;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::refused::Refused;
use croquetscores_domain::text::trim;
use croquetscores_domain::validation::Code;

use crate::aggregate_repository::AggregateRepository;
use crate::mediator::broken_rule::BrokenRule;
use crate::mediator::command::{Command, Stamp};
use crate::mediator::command_handler::CommandHandler;
use crate::mediator::command_validator::CommandValidator;
use crate::mediator::failure::{Failure, as_refusal};
use crate::operations::accounts::passwords::set_new_password_links::{
    SetNewPasswordLinkJudged, SetNewPasswordLinkRefusal, spent, worth_of_set_new_password_link,
};
use crate::operations::accounts::passwords::unless_breached::unless_breached;
use crate::ports::accounts::breached_passwords::BreachedPasswords;
use crate::ports::accounts::password_hasher::PasswordHasher;
use crate::ports::database::handled_requests::HandledRequests;
use crate::ports::database::transactions::Transactions;
use crate::ports::events::event_store::EventStore;
use crate::ports::links::{LinkPurpose, Links};

/// Setting a new password with the link that was emailed, and the password typed twice. Its
/// `Debug` leaves the link and the passwords out, since each is a way in.
pub struct SetNewPassword {
    stamp: Stamp,
    request_id: String,
    /// What the link carries.
    pub link: String,
    /// The password, as it was typed.
    pub password: String,
    /// The password typed again.
    pub password_confirmation: String,
}

impl std::fmt::Debug for SetNewPassword {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("SetNewPassword")
            .field("stamp", &self.stamp)
            .field("request_id", &self.request_id)
            .finish_non_exhaustive()
    }
}

impl SetNewPassword {
    /// A setting with the id `request_id` whoever asked gave it, asked for at `requested_at`.
    ///
    /// # Errors
    ///
    /// `SetNewPassword.RequestIdMissing` where there is no request id, for the reason a
    /// registration without one is refused.
    pub fn new(
        request_id: &str,
        link: impl Into<String>,
        password: &str,
        password_confirmation: impl Into<String>,
        requested_at: ReadOnlyDate,
    ) -> Result<Self, Refused> {
        let stamp = Stamp::new(requested_at, None);
        if request_id.trim().is_empty() {
            return Err(Refused::new(
                "SetNewPassword.RequestIdMissing",
                "Setting a new password has to carry the id of the request it was sent in.",
            ));
        }
        Ok(Self {
            stamp,
            request_id: request_id.to_owned(),
            link: link.into(),
            password: password.to_owned(),
            password_confirmation: password_confirmation.into(),
        })
    }

    /// The id whoever asked gave the request.
    #[must_use]
    pub fn request_id(&self) -> &str {
        &self.request_id
    }
}

/// What setting a new password answers with: the account it was set on, and how many of its keys
/// setting it revoked, which a password in place of one the account had does to every key it has
/// (the domain's `set_new_password.feature`), so that the page can tell the reader their apps
/// have stopped. A setting answered again, as one sent twice is, revoked nothing the second time.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewPasswordSet {
    /// The account the password was set on, whose sessions are to be ended.
    pub account: AccountId,
    /// How many of its keys setting the password revoked.
    pub keys_revoked: usize,
}

impl NewPasswordSet {
    // A setting already kept, answered as it was without saying again what it revoked.
    fn kept(account: AccountId) -> Self {
        Self {
            account,
            keys_revoked: 0,
        }
    }
}

impl Command for SetNewPassword {
    type Answer = NewPasswordSet;

    fn stamp(&self) -> &Stamp {
        &self.stamp
    }

    // Its handler has to ask Have I Been Pwned about the password partway through, and a
    // transaction held open across that holds a connection with it. The handler reads what it
    // needs, lets go, asks, and opens the transaction it writes in only then, none of which it could
    // do inside a transaction opened around it.
    fn runs_its_own_transactions(&self) -> bool {
        true
    }
}

/// What setting a new password must carry: a password that breaks none of its own rules, typed the
/// same twice.
///
/// The same rules confirming asks, because it is the same password. Nothing about the link is
/// asked here: whether one works needs the account it names, which a validator cannot read.
#[derive(Debug, Default)]
pub struct SetNewPasswordValidator;

impl CommandValidator for SetNewPasswordValidator {
    type Command = SetNewPassword;

    fn validate(&self, command: &SetNewPassword) -> Vec<BrokenRule> {
        match Password::new(&command.password) {
            Err(failure) => vec![BrokenRule {
                code: failure.code().as_str(),
                fields: vec!["password".into()],
            }],
            // Asked only once the password itself is sound: told both that it is too short and
            // that it was typed differently, a reader has two messages about one piece of typing,
            // and the second is not the one to act on. Compared as the password will be kept,
            // which is trimmed.
            Ok(password) if password.reveal() != trim(&command.password_confirmation) => {
                vec![BrokenRule {
                    code: "Password.ConfirmationDiffers",
                    fields: vec!["passwordConfirmation".into()],
                }]
            }
            Ok(_) => Vec::new(),
        }
    }
}

/// What setting a new password is done by.
pub struct SetNewPasswordHandler<E: EventStore<Event = Event>> {
    accounts: Arc<AggregateRepository<AccountState, E>>,
    links: Arc<dyn Links>,
    passwords: Arc<dyn PasswordHasher>,
    handled: Arc<dyn HandledRequests>,
    transactions: Arc<dyn Transactions>,
    breached: Arc<dyn BreachedPasswords>,
}

impl<E: EventStore<Event = Event>> std::fmt::Debug for SetNewPasswordHandler<E> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("SetNewPasswordHandler")
            .finish_non_exhaustive()
    }
}

/// What setting a new password is done with.
pub struct SettingWith<E: EventStore<Event = Event>> {
    /// The accounts.
    pub accounts: Arc<AggregateRepository<AccountState, E>>,
    /// What reads links.
    pub links: Arc<dyn Links>,
    /// What hashes the password.
    pub passwords: Arc<dyn PasswordHasher>,
    /// The requests already carried out, which a spent link is among.
    pub handled: Arc<dyn HandledRequests>,
    /// Where the transactions setting runs are begun.
    pub transactions: Arc<dyn Transactions>,
    /// Where the password is asked about.
    pub breached: Arc<dyn BreachedPasswords>,
}

impl<E: EventStore<Event = Event>> std::fmt::Debug for SettingWith<E> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("SettingWith")
            .finish_non_exhaustive()
    }
}

fn no_longer_works(why: &str) -> Failure {
    Box::new(Refused::new(
        SetNewPasswordLinkRefusal::NoLongerWorks.code(),
        format!("The link {why}."),
    ))
}

impl<E: EventStore<Event = Event>> SetNewPasswordHandler<E> {
    /// Setting a new password, done with `with`.
    #[must_use]
    pub fn new(with: SettingWith<E>) -> Self {
        Self {
            accounts: with.accounts,
            links: with.links,
            passwords: with.passwords,
            handled: with.handled,
            transactions: with.transactions,
            breached: with.breached,
        }
    }

    // What the reading settles: the account to answer with where this very setting was already
    // kept, or nothing where the setting is to go on. A guard rather than a decision: it is over
    // before the writing begins, so what it saw may have changed, and everything it asks is asked
    // again inside the transaction where the answer has to hold. A link found no good here is
    // refused here, because a link no good now will not become good.
    async fn read(&self, command: &SetNewPassword) -> Result<Option<AccountId>, Failure> {
        if let Some(kept) = self.already_kept(command).await? {
            return Ok(Some(kept));
        }
        self.account_the_link_names(command).await?;
        Ok(None)
    }

    // The id a setting is remembered by: the link and the request id together, so that it is a
    // retry only of a setting sent with that same link. An id is whatever the form's address says,
    // and one claimed by anything else must not pass for a setting that was kept.
    fn asked(command: &SetNewPassword) -> String {
        format!("{}#{}", spent(&command.link), command.request_id())
    }

    // The account to answer with when this very setting was already kept. Asked before the link is
    // judged, because a setting that was kept spent the link, and judging it now would refuse a
    // retry that ought to be answered as the first sending was. Not where its account has been
    // forgotten since: the answer is the account whose sessions are to be ended, and a forgotten
    // one has none, so the retry is judged as any setting is, and the link no longer works.
    async fn already_kept(&self, command: &SetNewPassword) -> Result<Option<AccountId>, Failure> {
        if !self
            .handled
            .was_handled(&Self::asked(command), command.stamp().requested_at())
            .await?
        {
            return Ok(None);
        }
        let Some(carried) = self
            .links
            .read(&command.link)
            .filter(|carried| carried.purpose == LinkPurpose::SetNewPassword)
        else {
            return Ok(None);
        };
        Ok(self
            .accounts
            .load(&carried.account)
            .await?
            .filter(|account| !account.forgotten())
            .map(|_| carried.account))
    }

    // The account a working link names, or a refusal saying what is wrong with the link. Asked by
    // both halves, either side of the stretch where the password is asked about, so that the
    // question and the refusals it raises are written once and cannot drift apart.
    async fn account_the_link_names(&self, command: &SetNewPassword) -> Result<Account, Failure> {
        let judged = worth_of_set_new_password_link(
            self.links.as_ref(),
            &self.accounts,
            self.handled.as_ref(),
            &command.link,
            command.stamp().requested_at(),
        )
        .await?;
        match judged {
            SetNewPasswordLinkJudged::Works(account) => Ok(*account),
            SetNewPasswordLinkJudged::WorksNot(SetNewPasswordLinkRefusal::Expired) => {
                Err(Box::new(Refused::new(
                    SetNewPasswordLinkRefusal::Expired.code(),
                    "The link has stopped working, and a new one can be asked for.",
                )))
            }
            SetNewPasswordLinkJudged::WorksNot(SetNewPasswordLinkRefusal::NoLongerWorks) => {
                Err(no_longer_works("cannot set a password"))
            }
        }
    }

    async fn write(&self, command: &SetNewPassword, hash: &str) -> Result<NewPasswordSet, Failure> {
        // Both asked again inside the transaction that keeps the work, because the reading before
        // the password was asked about is over by now and may have gone stale.
        if let Some(kept) = self.already_kept(command).await? {
            return Ok(NewPasswordSet::kept(kept));
        }
        // Asked once more where the link is refused: the same setting sent at once may have been
        // kept between the asking above and the judging, and then spent the link, and this one is a
        // retry of it to be answered as it was, not a setting the link no longer works for. Each
        // statement reads what is kept as it begins, so the second asking sees what the first could
        // not.
        let mut account = match self.account_the_link_names(command).await {
            Ok(account) => account,
            Err(refused) => {
                return match self.already_kept(command).await? {
                    Some(kept) => Ok(NewPasswordSet::kept(kept)),
                    None => Err(refused),
                };
            }
        };
        let at = command.stamp().requested_at();

        // Claimed once the link is known to be good, so that a setting sent twice at once sets one
        // password: the second waits on the first's claim, and finds it made.
        if !self.handled.claim(&Self::asked(command), at).await? {
            return Ok(NewPasswordSet::kept(account.id().clone()));
        }
        // And the link itself, so that it works once: a second submission carries an id of its own
        // and would otherwise set a second password. Claimed rather than worked out from when the
        // password was last set, because an account confirmed and a link asked for can share a
        // moment, and a moment cannot tell those apart. A setting refused after this rolls the
        // claim back with everything else, so a link is only spent by a setting that was kept.
        if !self.handled.claim(&spent(&command.link), at).await? {
            return Err(no_longer_works("has already set a password"));
        }

        account.set_new_password(hash, at).map_err(as_refusal)?;
        // Counted from what the account recorded, before saving it, which is the one place that
        // knows: whether the account had a password to replace is the account's to decide.
        let keys_revoked = keys_revoked_in(account.recorded());
        self.accounts.save(&mut account).await?;
        Ok(NewPasswordSet {
            account: account.id().clone(),
            keys_revoked,
        })
    }
}

/// How many keys `recorded` revoked, which setting a password records after the password itself.
#[must_use]
pub fn keys_revoked_in(recorded: &[Event]) -> usize {
    recorded
        .iter()
        .filter(|event| matches!(event, Event::ApiKeyRevoked(_)))
        .count()
}

/// Setting a new password from the link it was emailed.
///
/// The password's own rules have been asked before this runs. What is left is what a validator
/// cannot ask, the account the link names and whether the link still works, and whether the
/// password has been breached.
///
/// Asking Have I Been Pwned takes as long as another site takes, and a transaction open across it
/// holds a database connection doing nothing. So the reading comes first, in a read-only
/// transaction that is finished with; then the asking, and the hashing, with nothing held; then the
/// writing, in a transaction of its own. A link that was never any good, and a setting already
/// kept, are both settled by the reading, and neither costs Have I Been Pwned a request.
///
/// A link works once, and what spends it is a setting that was kept: the link is written down
/// among the requests already carried out, so a second submission with the same link finds it
/// there.
#[async_trait]
impl<E: EventStore<Event = Event>> CommandHandler for SetNewPasswordHandler<E> {
    type Command = SetNewPassword;

    /// Carries out the command.
    ///
    /// # Panics
    ///
    /// Where `EventStore::append_events` or `Links::read` does, as each says an implementation may.
    /// Otherwise never in practice: only where `Account::set_new_password` does, and it says why it
    /// does not.
    async fn handle(&self, command: &SetNewPassword) -> Result<NewPasswordSet, Failure> {
        let mut settled = None;
        self.transactions
            .in_read_only_transaction(Box::pin(async {
                settled = self.read(command).await?;
                Ok(())
            }))
            .await?;
        if let Some(kept) = settled {
            return Ok(NewPasswordSet::kept(kept));
        }

        unless_breached(self.breached.as_ref(), &command.password).await?;

        // Hashed before the transaction is begun, for the reason the asking is: a hash takes as long
        // as it is made to, and a transaction open across it holds a connection doing nothing. Made
        // from what the validator has already found sound, so it does not refuse here.
        let password = Password::new(&command.password).map_err(as_refusal)?;
        let hash = self.passwords.hash(password.reveal()).await?;

        let mut answer = None;
        self.transactions
            .in_transaction(Box::pin(async {
                answer = Some(self.write(command, &hash).await?);
                Ok(())
            }))
            .await?;
        answer.ok_or_else(|| "Setting the password answered with no account.".into())
    }
}
