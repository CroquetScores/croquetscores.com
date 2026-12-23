//! Confirming an account's email address: what the link carries, and the name and password whoever
//! reads mail at the address is giving it.
//!
//! Asked for by nobody signed in. Whoever has the link has shown they can read mail at the address,
//! and that is the whole of what they are asked to show.
//!
//! It carries a request id, as registering does, so that a confirmation sent twice because its
//! answer was lost confirms once and is answered as the first was. That is not the same as a second
//! submission with its own id, which finds the address confirmed and is refused.

use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::accounts::account::AccountState;
use croquetscores_domain::accounts::value_objects::password::Password;
use croquetscores_domain::accounts::value_objects::person_name::PersonName;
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
use crate::operations::accounts::passwords::unless_breached::unless_breached;
use crate::operations::accounts::registering::confirmation_links::{
    ConfirmationLinkJudged, ConfirmationLinkRefusal, worth_of_confirmation_link,
};
use crate::ports::accounts::breached_passwords::BreachedPasswords;
use crate::ports::accounts::password_hasher::PasswordHasher;
use crate::ports::database::handled_requests::HandledRequests;
use crate::ports::database::transactions::Transactions;
use crate::ports::events::event_store::EventStore;
use crate::ports::links::{LinkPurpose, Links};

/// Confirming an address: the link that was emailed to it, and the name and the password, twice,
/// that whoever followed it typed. Its `Debug` leaves the link and the passwords out, since each
/// is a way in, and the name, which is the person's own.
pub struct ConfirmEmailAddress {
    stamp: Stamp,
    request_id: String,
    /// What the link carries.
    pub link: String,
    /// The name, as it was typed.
    pub name: String,
    /// The password, as it was typed.
    pub password: String,
    /// The password typed again.
    pub password_confirmation: String,
}

impl std::fmt::Debug for ConfirmEmailAddress {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("ConfirmEmailAddress")
            .field("stamp", &self.stamp)
            .field("request_id", &self.request_id)
            .finish_non_exhaustive()
    }
}

impl ConfirmEmailAddress {
    /// A confirmation with the id `request_id` whoever asked gave it, asked for at `requested_at`.
    ///
    /// # Errors
    ///
    /// `ConfirmEmailAddress.RequestIdMissing` where there is no request id, for the reason a
    /// registration without one is refused.
    pub fn new(
        request_id: &str,
        link: impl Into<String>,
        name: impl Into<String>,
        password: impl Into<String>,
        password_confirmation: impl Into<String>,
        requested_at: ReadOnlyDate,
    ) -> Result<Self, Refused> {
        let stamp = Stamp::new(requested_at, None);
        if request_id.trim().is_empty() {
            return Err(Refused::new(
                "ConfirmEmailAddress.RequestIdMissing",
                "A confirmation has to carry the id of the request it was sent in.",
            ));
        }
        Ok(Self {
            stamp,
            request_id: request_id.to_owned(),
            link: link.into(),
            name: name.into(),
            password: password.into(),
            password_confirmation: password_confirmation.into(),
        })
    }

    /// The id whoever asked gave the request.
    #[must_use]
    pub fn request_id(&self) -> &str {
        &self.request_id
    }
}

impl Command for ConfirmEmailAddress {
    type Answer = ();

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

/// What a confirmation must carry, asked on the way in: the name's rules, the password's, and
/// confirming's own, that the password was typed the same twice.
///
/// Nothing about the link is asked here, and nothing about the account: whether a link works needs
/// the account it names, which a validator cannot read. Neither is whether the password has been
/// breached, which is a request over the network: the handler asks it, once the link is known to
/// be good and with no transaction held open across it.
#[derive(Debug, Default)]
pub struct ConfirmEmailAddressValidator;

impl CommandValidator for ConfirmEmailAddressValidator {
    type Command = ConfirmEmailAddress;

    fn validate(&self, command: &ConfirmEmailAddress) -> Vec<BrokenRule> {
        let mut broken = Vec::new();
        if let Err(failure) = PersonName::new(&command.name) {
            broken.push(BrokenRule {
                code: failure.code().as_str(),
                fields: vec!["name".into()],
            });
        }
        match Password::new(&command.password) {
            Err(failure) => broken.push(BrokenRule {
                code: failure.code().as_str(),
                fields: vec!["password".into()],
            }),
            // The confirmation is only asked about once the password itself is sound: told both
            // that their password is too short and that they typed it differently the second time,
            // a reader has two messages about one piece of typing, and the second is not the one to
            // act on. Compared as the password will be kept, which is trimmed, so that a
            // confirmation differing only by the spaces around it is the same password typed twice.
            // Spelled as the password's, though the rule is the command's, because that is the
            // field a reader is shown it under.
            Ok(password) => {
                if password.reveal() != trim(&command.password_confirmation) {
                    broken.push(BrokenRule {
                        code: "Password.ConfirmationDiffers",
                        fields: vec!["passwordConfirmation".into()],
                    });
                }
            }
        }
        broken
    }
}

/// What confirming is done by.
pub struct ConfirmEmailAddressHandler<E: EventStore<Event = Event>> {
    accounts: Arc<AggregateRepository<AccountState, E>>,
    links: Arc<dyn Links>,
    passwords: Arc<dyn PasswordHasher>,
    handled: Arc<dyn HandledRequests>,
    transactions: Arc<dyn Transactions>,
    breached: Arc<dyn BreachedPasswords>,
}

impl<E: EventStore<Event = Event>> std::fmt::Debug for ConfirmEmailAddressHandler<E> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("ConfirmEmailAddressHandler")
            .finish_non_exhaustive()
    }
}

/// What confirming is done with.
pub struct ConfirmingWith<E: EventStore<Event = Event>> {
    /// The accounts.
    pub accounts: Arc<AggregateRepository<AccountState, E>>,
    /// What reads links.
    pub links: Arc<dyn Links>,
    /// What hashes the password.
    pub passwords: Arc<dyn PasswordHasher>,
    /// The requests already carried out.
    pub handled: Arc<dyn HandledRequests>,
    /// Where the transactions confirming runs are begun.
    pub transactions: Arc<dyn Transactions>,
    /// Where the password is asked about.
    pub breached: Arc<dyn BreachedPasswords>,
}

impl<E: EventStore<Event = Event>> std::fmt::Debug for ConfirmingWith<E> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("ConfirmingWith")
            .finish_non_exhaustive()
    }
}

impl<E: EventStore<Event = Event>> ConfirmEmailAddressHandler<E> {
    /// Confirming, done with `with`.
    #[must_use]
    pub fn new(with: ConfirmingWith<E>) -> Self {
        Self {
            accounts: with.accounts,
            links: with.links,
            passwords: with.passwords,
            handled: with.handled,
            transactions: with.transactions,
            breached: with.breached,
        }
    }

    // Whether the confirmation has already been carried out, in which case whoever sent it is
    // answered as the first sending was. Refuses a link that is no good, because a link no good now
    // will not become good, and that is the answer whoever asked is owed without another site being
    // troubled about their password. A guard rather than a decision: it is over before the writing
    // begins, so what it saw may have changed, and the writing asks it all again where the answer
    // has to hold.
    async fn already_confirmed(&self, command: &ConfirmEmailAddress) -> Result<bool, Failure> {
        if let Some(asked) = self.asked(command)
            && self
                .handled
                .was_handled(&asked, command.stamp().requested_at())
                .await?
        {
            return Ok(true);
        }
        self.account_the_link_names(command).await?;
        Ok(false)
    }

    // What the confirmation is remembered as: the request id together with the account the link
    // names, so that it is a retry only of a confirmation of that same account. The id is whatever
    // the address the form was sent to says, and one claimed by a registration, or by a
    // confirmation of another account, must not pass for this one kept. Nothing where the link
    // names no account to confirm, since no confirmation with it can have been kept, and judging it
    // refuses it. Read from the link rather than from the account it loads, because a retry has to
    // be found before the link is judged: a confirmation kept has confirmed the account, and the
    // link judged now would be refused as one for an account already confirmed.
    fn asked(&self, command: &ConfirmEmailAddress) -> Option<String> {
        self.links
            .read(&command.link)
            .filter(|carried| carried.purpose == LinkPurpose::ConfirmEmailAddress)
            .map(|carried| {
                format!(
                    "confirm-email-address:{}#{}",
                    carried.account.value(),
                    command.request_id()
                )
            })
    }

    async fn write(
        &self,
        command: &ConfirmEmailAddress,
        name: &PersonName,
        hash: &str,
    ) -> Result<(), Failure> {
        // Claimed inside the transaction that keeps the work, so that the id is remembered if and
        // only if the confirmation was. A confirmation already kept is answered as the first was,
        // which is by answering nothing. A link that names no account to confirm has nothing to
        // claim, and is refused by the judging below.
        if let Some(asked) = self.asked(command)
            && !self
                .handled
                .claim(&asked, command.stamp().requested_at())
                .await?
        {
            return Ok(());
        }

        let mut account = self.account_the_link_names(command).await?;
        account
            .confirm(name, Some(hash), command.stamp().requested_at())
            .map_err(as_refusal)?;
        let saved = self.accounts.save(&mut account).await;
        // Another confirmation of the same link, with a request id of its own, got its write in
        // between this one's reading the account and keeping it. Judged again, the link is found
        // to be for an account confirmed already, which is what this one is owed, as it would be
        // had it come a moment later; the store's refusal says only that something moved.
        if let Err(failure) = &saved
            && failure
                .downcast_ref::<Refused>()
                .is_some_and(|refused| refused.code() == "EventStore.Concurrency")
        {
            self.account_the_link_names(command).await?;
        }
        saved
    }

    // The account a working link names, or a refusal saying what is wrong with the link. Asked by
    // both halves, either side of the stretch where the password is asked about, so that the
    // question and the refusal it raises are written once and cannot drift apart.
    async fn account_the_link_names(
        &self,
        command: &ConfirmEmailAddress,
    ) -> Result<croquetscores_domain::accounts::account::Account, Failure> {
        let judged = worth_of_confirmation_link(
            self.links.as_ref(),
            &self.accounts,
            &command.link,
            command.stamp().requested_at(),
        )
        .await?;
        let refusal = match judged {
            ConfirmationLinkJudged::Works(account) => return Ok(*account),
            ConfirmationLinkJudged::WorksNot(refusal) => refusal,
        };
        // Why it is refused, in the words a log reads. The codes are the contract, and the page
        // shows a reader a page for each.
        let said = match refusal {
            ConfirmationLinkRefusal::NoLongerWorks => {
                "The link was not made here, was made for something else, or is for an account that cannot be confirmed."
            }
            ConfirmationLinkRefusal::Expired => {
                "The link has stopped working, and a new one can be asked for."
            }
            ConfirmationLinkRefusal::AlreadyConfirmed => {
                "The account's email address is already confirmed."
            }
        };
        Err(Box::new(Refused::new(refusal.code(), said)))
    }
}

/// Confirming an account's email address from the link it was emailed, and the name and password
/// submitted with it.
///
/// What is asked, and in what order, is the substance of this. The name and the password have had
/// their own rules asked before this runs. What is left is everything a validator cannot ask: the
/// account the link names, whether it has been forgotten or confirmed, whether the link has
/// expired; and whether the password has been breached.
///
/// Asking Have I Been Pwned takes as long as another site takes, and a transaction open across it
/// holds a database connection doing nothing; enough of those at once and the site has no
/// connections left. So the reading comes first, in a read-only transaction that is finished with;
/// then the asking, and the hashing, with nothing held; then the writing, in a transaction of its
/// own. A link that
/// was never any good, and a confirmation already carried out, are both settled by the reading, and
/// neither costs Have I Been Pwned a request.
#[async_trait]
impl<E: EventStore<Event = Event>> CommandHandler for ConfirmEmailAddressHandler<E> {
    type Command = ConfirmEmailAddress;

    /// Carries out the command.
    ///
    /// # Panics
    ///
    /// Where `EventStore::append_events` or `Links::read` does, as each says an implementation may.
    /// Otherwise never in practice: only where `Account::confirm` does, and it says why it does
    /// not.
    async fn handle(&self, command: &ConfirmEmailAddress) -> Result<(), Failure> {
        let mut already = false;
        self.transactions
            .in_read_only_transaction(Box::pin(async {
                already = self.already_confirmed(command).await?;
                Ok(())
            }))
            .await?;
        if already {
            return Ok(());
        }

        unless_breached(self.breached.as_ref(), &command.password).await?;

        // Hashed before the transaction is begun, and not inside it, for the reason the asking is:
        // a hash takes as long as it is made to, and a transaction open across it holds a
        // connection doing nothing. Made from what the validator has already found sound, so
        // neither refuses here.
        let name = PersonName::new(&command.name).map_err(as_refusal)?;
        let password = Password::new(&command.password).map_err(as_refusal)?;
        let hash = self.passwords.hash(password.reveal()).await?;

        self.transactions
            .in_transaction(Box::pin(self.write(command, &name, &hash)))
            .await
    }
}
