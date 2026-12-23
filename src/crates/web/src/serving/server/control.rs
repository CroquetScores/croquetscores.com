//! The test control's part of the composition root: the accounts and tournaments it makes and
//! changes, by the commands the site's own pages send, and the build of the admin it serves
//! (docs/SETUP.md section 8.3). Laid only over a site given a token.

use croquetscores_application::operations::tournaments::its_notes::manager_note_operations::TournamentManagerNotes;
use croquetscores_application::ports::accounts::password_hasher::PasswordHasher;
use croquetscores_application::ports::accounts::sessions::Sessions;
use croquetscores_application::ports::email::email_address_hasher::EmailAddressHasher;
use croquetscores_application::ports::email::emails_written::EmailsWritten;
use std::str::FromStr;
use std::sync::Arc;

use async_trait::async_trait;

use croquetscores_application::aggregate_repository::AggregateRepository;
use croquetscores_application::mediator::failure::Failure;
use croquetscores_application::mediator::failure::as_refusal;
use croquetscores_application::ports::accounts::password_hasher::PasswordCheck;
use croquetscores_application::ports::email::email_sender::EmailSender;
use croquetscores_application::ports::email::email_writer::EmailWriter;
use croquetscores_application::ports::email::emails_written::WrittenTo;
use croquetscores_domain::accounts::account::{Account, AccountError, AccountId, AccountState};
use croquetscores_domain::accounts::value_objects::email_address::EmailAddress;
use croquetscores_domain::accounts::value_objects::person_name::PersonName;
use croquetscores_domain::accounts::value_objects::role::Role;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::refused::Refused;
use croquetscores_domain::tournaments::competition::{
    Competition, CompetitionId, CompetitionState,
};
use croquetscores_domain::tournaments::manager_note::{ManagerNoteId, ManagerNoteState};
use croquetscores_domain::tournaments::tournament::{TournamentId, TournamentState};
use croquetscores_infrastructure::database::unit_of_work::UnitOfWork;
use croquetscores_infrastructure::events::event_store_with_refusable_reads::EventStoreWithRefusableReads;
use croquetscores_infrastructure::events::site_events::SiteEvents;
use croquetscores_infrastructure::keys::keyed_email_address_hasher::KeyedEmailAddressHasher;
use croquetscores_infrastructure::passwords::imported_hasher::ImportedPasswordHasher;
use croquetscores_infrastructure::postgres::email_queue::PostgresEmailQueue;
use croquetscores_infrastructure::postgres::emails_written::PostgresEmailsWritten;
use croquetscores_infrastructure::postgres::sessions::{PostgresSessions, hash_of};
use croquetscores_infrastructure::read_models::accounts_by_email_address::AccountsByEmailAddress;
use croquetscores_infrastructure::read_models::manager_notes_by_tournament::ManagerNotesByTournament;
use sqlx::PgPool;

use super::operations::{
    Sha1Passwords, accounts_of, competitions_of, notes_of, passwords_of, tournaments_of,
};
use super::{Application, ApplicationEventStore};
use crate::serving::admin_page::AdminBuild;
use crate::test_control::event_store::{ReadsRefusable, Work};
use crate::test_control::kept::{plain_competition, plain_note, plain_tournament};
use crate::test_control::{
    accounts::AccountAsKept, accounts::AccountsToControl, accounts::EmailAsQueued,
    accounts::RoleChange, tournaments::TournamentsToControl,
};

/// Gives the test control of a site given a token what it makes accounts with, over the
/// application's event store, with the email queue, which seals with the accounts' keys and would
/// write with `writer` and send with `sender`. Registering, confirming, asking for a way back in,
/// asking to forget and forgetting are the pages', and are on every site
/// ([`super::accounts::give_the_accounts_their_operations`]), so they are given first, and so is
/// signing in with Google, the one way an account with no password is made. The control makes an
/// account, asks one to forget itself, forgets one, and asks for a way back in to one, by sending
/// those, registering and confirming, as the site's own pages send them, and finds the link the
/// registering queued, what else is queued, whether an address has an account, and whether a
/// password is an account's, brings an account over as the import did, records emails as written to
/// an account, gives an account a role or takes one away, and starts a session for one in the
/// sessions the site keeps, through what it is handed here. Nothing is done to a site given no
/// token, whose mediator gets no handler that nothing would send.
///
/// The writer and the sender are those the site is served with, which what serves it chooses, as it
/// chooses them for the error report ([`super::report_failures`]). A site given a token never sends
/// the queue ([`super::the_email_queue_to_send`]), so a scenario finds what was queued in the
/// queue. Whether a password has been breached is asked of the control's stand-in, which the
/// application was built with ([`Application::breached_passwords`]), and which says none is unless
/// Have I Been Pwned has been taken down. The passwords are hashed and checked today's way, and as
/// imported for an account brought over by the import, with the imported passwords' salt from the
/// settings. Without the salt an account brought over matches no password, and none can be brought
/// over.
///
/// # Errors
///
/// When signing in with Google already has a handler, or the mediator has been shared and takes no
/// more.
pub fn give_the_control_accounts(
    application: &mut Application,
    writer: Arc<dyn EmailWriter>,
    sender: Arc<dyn EmailSender>,
) -> Result<(), Refused> {
    let Some(control) = application.test_control.as_mut() else {
        return Ok(());
    };
    let unit_of_work = &application.unit_of_work;
    let config = &application.config;
    let accounts = accounts_of(&application.event_store);
    let by_address = Arc::new(AccountsByEmailAddress::new(
        Arc::clone(unit_of_work),
        Arc::new(KeyedEmailAddressHasher::new(
            &config.account_email_address_hash_key,
        )),
    ));
    let queue = Arc::new(PostgresEmailQueue::new(
        Arc::clone(unit_of_work),
        Arc::clone(&application.account_keys),
        writer,
        sender,
        &config.administrator_email_address,
    ));
    let written = Arc::new(PostgresEmailsWritten::new(Arc::clone(unit_of_work)));
    let (passwords, sha1) = passwords_of(config);

    control.find_accounts_with(Arc::new(KeptAccounts {
        unit_of_work: Arc::clone(unit_of_work),
        accounts,
        by_address,
        addresses: KeyedEmailAddressHasher::new(&config.account_email_address_hash_key),
        queue,
        passwords,
        sha1,
        written,
        sessions: Arc::new(PostgresSessions::new(Arc::clone(unit_of_work))),
    }));
    Ok(())
}

/// Gives the test control of a site given a token what it makes tournaments, their players, blocks
/// and games, their commentaries and comments, their teams and their teams' players, and their
/// managers' notes. It registers no operation of its own: what it sends is registered where the
/// site's own pages and dialogs send it from. Creating and updating a tournament are the admin's,
/// on every site ([`super::admin::give_the_admin_its_tournaments`]), as adding, editing and
/// deleting a note are ([`super::admin::give_the_admin_its_notes`]), starting a commentary and
/// adding, editing and deleting a comment are a tournament's public pages'
/// ([`super::pages::give_the_notes_and_commentaries_their_operations`]), and archiving and
/// restoring a tournament, adding a block, a Swiss and a knockout to one, archiving, restoring and
/// moving a competition, adding a player, a team, a team's player and a test, archiving a team and
/// a player, entering a player in a competition and withdrawing one, and adding, correcting,
/// archiving and withdrawing a game are the API's ([`super::api::give_the_api_its_operations`]). It
/// is given what a competition holds and a tournament's notes too, to say them as plain data. The
/// control sends those as the site's own pages and dialogs send them, as the account a scenario
/// names, which it finds by what it was given to find accounts with, so it has the routes for them
/// only where it was given that too. Nothing is done to a site given no token.
///
/// # Errors
///
/// None, since it registers nothing with the mediator; it answers as the other `give_the_`
/// functions do, so that the site puts them together alike.
pub fn give_the_control_tournaments(application: &mut Application) -> Result<(), Refused> {
    let Some(control) = application.test_control.as_mut() else {
        return Ok(());
    };
    control.make_tournaments();
    control.say_what_tournaments_hold_with(Arc::new(KeptTournaments {
        unit_of_work: Arc::clone(&application.unit_of_work),
        tournaments: tournaments_of(&application.event_store),
        competitions: competitions_of(&application.event_store),
        notes: notes_of(&application.event_store),
        headings: ManagerNotesByTournament::new(Arc::clone(&application.unit_of_work)),
        pool: application.pool.clone(),
    }));
    Ok(())
}

// What the test control finds of accounts, read from where the site keeps them, each in a
// read-only transaction of its own, since the control's call is no request of the application's,
// and an account changed in a transaction of its own that can write, for the same reason. What
// the test control says a tournament holds by: the tournament as its events make it, found by its
// id, or by its name in the read model of tournaments, and a competition and a note as theirs
// make them, the notes found by the read model of each tournament's.
struct KeptTournaments {
    unit_of_work: Arc<UnitOfWork>,
    tournaments: Arc<AggregateRepository<TournamentState, Arc<ApplicationEventStore<SiteEvents>>>>,
    competitions:
        Arc<AggregateRepository<CompetitionState, Arc<ApplicationEventStore<SiteEvents>>>>,
    notes: Arc<AggregateRepository<ManagerNoteState, Arc<ApplicationEventStore<SiteEvents>>>>,
    headings: ManagerNotesByTournament,
    pool: PgPool,
}

#[async_trait]
impl TournamentsToControl for KeptTournaments {
    /// What the tournament holds, as plain data.
    ///
    /// # Panics
    ///
    /// Never in practice, as the tournament's own accessors say: what it recorded is what it can
    /// apply. Nor where `plain_tournament` does, and it says why it does not.
    async fn kept_of(
        &self,
        id: &str,
        name: Option<&str>,
    ) -> Result<Option<serde_json::Value>, Failure> {
        let found = match name {
            Some(name) => {
                sqlx::query_scalar::<_, String>(
                    "select tournament_id from tournaments where name = $1",
                )
                .bind(name)
                .fetch_optional(&self.pool)
                .await?
            }
            None => Some(id.to_owned()),
        };
        // An id that is not one is no tournament's.
        let Some(id) = found.and_then(|found| TournamentId::from_str(&found).ok()) else {
            return Ok(None);
        };
        let tournament = self
            .unit_of_work
            .in_read_only_transaction(|| self.tournaments.load(&id))
            .await?;
        Ok(tournament.as_ref().map(plain_tournament))
    }

    async fn competition_of(&self, id: &str) -> Result<Option<serde_json::Value>, Failure> {
        // An id that is not one is no competition's.
        let Ok(id) = CompetitionId::from_str(id) else {
            return Ok(None);
        };
        let competition = self
            .unit_of_work
            .in_read_only_transaction(|| self.competitions.load(&id))
            .await?;
        Ok(competition.map(|kept| plain_competition(&Competition::from(kept))))
    }

    /// The tournament's notes, as plain data.
    ///
    /// # Panics
    ///
    /// Never in practice, as `ManagerNote::title` says: what it recorded is what it can apply.
    async fn notes_of(&self, id: &str) -> Result<Vec<serde_json::Value>, Failure> {
        // An id that is not one is no tournament's, and has no notes.
        let Ok(id) = TournamentId::from_str(id) else {
            return Ok(Vec::new());
        };
        self.unit_of_work
            .in_read_only_transaction(|| async {
                let mut notes = Vec::new();
                for heading in self.headings.of(&id).await? {
                    let Ok(note) = ManagerNoteId::from_str(&heading.id) else {
                        continue;
                    };
                    if let Some(note) = self.notes.load(&note).await? {
                        notes.push(plain_note(&note));
                    }
                }
                Ok(notes)
            })
            .await
    }
}

struct KeptAccounts {
    unit_of_work: Arc<UnitOfWork>,
    accounts: Arc<AggregateRepository<AccountState, Arc<ApplicationEventStore<SiteEvents>>>>,
    by_address: Arc<AccountsByEmailAddress>,
    addresses: KeyedEmailAddressHasher,
    queue: Arc<PostgresEmailQueue>,
    passwords: Arc<ImportedPasswordHasher>,
    sha1: Option<Sha1Passwords>,
    written: Arc<PostgresEmailsWritten>,
    sessions: Arc<PostgresSessions>,
}

#[async_trait]
impl AccountsToControl for KeptAccounts {
    async fn account_at(&self, address: &EmailAddress) -> Result<Option<AccountId>, Failure> {
        self.unit_of_work
            .in_read_only_transaction(|| self.by_address.find(address))
            .await
    }

    // The newest email waiting for the address, and its link where it carries one: an email with
    // none, such as word that somebody tried to register with a confirmed account, is the newest
    // all the same, and an older link is not followed in its place. The address is compared as
    // addresses are, since an account registered again with its address written otherwise is sent
    // its link at the address as it was first written.
    async fn newest_link_to(
        &self,
        address: &EmailAddress,
        kind: Option<&str>,
    ) -> Result<Option<String>, Failure> {
        let emails = self
            .unit_of_work
            .in_read_only_transaction(|| self.queue.emails())
            .await?;
        Ok(emails
            .into_iter()
            .rfind(|email| {
                !email.given_up
                    && kind.is_none_or(|kind| email.kind == kind)
                    && email
                        .to
                        .as_deref()
                        .is_some_and(|to| EmailAddress::new(to).is_ok_and(|to| &to == address))
            })
            .and_then(|email| email.link))
    }

    // Found by its address and started in one transaction, so that an account forgotten between
    // the two is not given a session by an address it no longer has.
    async fn start_session(
        &self,
        address: &EmailAddress,
        at: ReadOnlyDate,
    ) -> Result<Option<String>, Failure> {
        self.unit_of_work
            .in_transaction(|| async {
                match self.by_address.find(address).await? {
                    Some(id) => Ok(Some(self.sessions.start(&id, at).await?)),
                    None => Ok(None),
                }
            })
            .await
    }

    // Read from the table itself, and not through the store, which answers only for a session
    // used within its 90 days: the control says whose a session is, used or not. The cookie is
    // hashed as the store hashes it, since the table keeps no cookie.
    async fn account_of_session(&self, cookie: &str) -> Result<Option<AccountId>, Failure> {
        let hash = hash_of(cookie);
        let found: Option<String> = self
            .unit_of_work
            .in_read_only_transaction(|| async {
                let mut connection = self.unit_of_work.connection()?;
                let found: Option<String> =
                    sqlx::query_scalar("select account_id from sessions where id_hash = $1")
                        .bind(&hash)
                        .fetch_optional(connection.get())
                        .await?;
                Ok(found)
            })
            .await?;
        found
            .map(|account| {
                AccountId::from_str(&account).map_err(|failure| as_refusal(failure).into())
            })
            .transpose()
    }

    // Counted in the table itself, and not through the store, which answers only for a
    // session used within its 90 days.
    async fn sessions_of(&self, account: &AccountId) -> Result<u64, Failure> {
        let counted: i64 = self
            .unit_of_work
            .in_read_only_transaction(|| async {
                let mut connection = self.unit_of_work.connection()?;
                let counted: i64 =
                    sqlx::query_scalar("select count(*) from sessions where account_id = $1")
                        .bind(account.value())
                        .fetch_one(connection.get())
                        .await?;
                Ok(counted)
            })
            .await?;
        Ok(u64::try_from(counted)?)
    }

    // Every row as a whole, read as text, so that the cookie is looked for in whatever the table
    // keeps, its columns as they are now and any added later, and not in the one column it is meant
    // to be hashed into.
    async fn sessions_hold(&self, cookie: &str) -> Result<bool, Failure> {
        self.unit_of_work
            .in_read_only_transaction(|| async {
                let mut connection = self.unit_of_work.connection()?;
                let holds: bool = sqlx::query_scalar(
                    "select exists (select 1 from sessions t where strpos(t::text, $1) > 0)",
                )
                .bind(cookie)
                .fetch_one(connection.get())
                .await?;
                Ok(holds)
            })
            .await
    }

    // Found by its address and read from its events in one transaction, so that an account
    // forgotten between the two is not told of by an address it no longer has.
    async fn kept_at(&self, address: &EmailAddress) -> Result<Option<AccountAsKept>, Failure> {
        self.unit_of_work
            .in_read_only_transaction(|| async {
                let Some(id) = self.by_address.find(address).await? else {
                    return Ok(None);
                };
                Ok(self.accounts.load(&id).await?.map(|account| AccountAsKept {
                    id,
                    name: account.name().map(|name| name.as_str().to_owned()),
                    confirmed: account.confirmed(),
                }))
            })
            .await
    }

    /// Recorded as given or taken away by an account minted for it, which no account is, since
    /// the control is not an administrator of the site's.
    ///
    /// # Panics
    ///
    /// Where `AggregateRepository::save` does, as `EventStore::append_events` says an
    /// implementation may. Otherwise never in practice: only where `Account::add_role` or
    /// `Account::remove_role` does, and each says why it does not.
    async fn change_role(
        &self,
        address: &EmailAddress,
        role: Role,
        change: RoleChange,
        at: ReadOnlyDate,
    ) -> Result<(), Failure> {
        let by = AccountId::mint();
        self.change(address, "the change of its role", |account| match change {
            RoleChange::Given => account.add_role(role, &by, at),
            RoleChange::TakenAway => account.remove_role(role, &by, at),
        })
        .await
    }

    /// Links the account to the Google account.
    ///
    /// # Panics
    ///
    /// Where `AggregateRepository::save` does, as `EventStore::append_events` says an
    /// implementation may. Otherwise never in practice: only where `Account::link_google_account`
    /// does, and it says why it does not.
    async fn link_google_account(
        &self,
        address: &EmailAddress,
        subject: &str,
        at: ReadOnlyDate,
    ) -> Result<(), Failure> {
        self.change(address, "the link to a Google account", |account| {
            account.link_google_account(subject, at)
        })
        .await
    }

    /// The password hashed as the import would have kept it, with a salt of the account's own
    /// that is sixteen bytes, made from the imported passwords' salt
    /// ([`super::account_salt_from`]); then imported as the import imports one, before the
    /// transaction, since hashing it again takes as long as a hash is made to take. Saved through
    /// the store as every account is, so that the read models are told of it. An address that has
    /// an account already is not looked for: a scenario brings over an account at an address
    /// nothing else has.
    ///
    /// # Panics
    ///
    /// Where `EmailAddressHasher::hash` does, as it says an implementation may, or where
    /// `AggregateRepository::save` does, as `EventStore::append_events` says an implementation may.
    /// Otherwise never in practice: only where `Account::bring_over` does, and it says why it does
    /// not.
    async fn bring_over(
        &self,
        address: &EmailAddress,
        name: &str,
        password: &str,
        at: ReadOnlyDate,
    ) -> Result<(), Failure> {
        let sha1 = self
            .sha1
            .as_ref()
            .ok_or_else(|| Refused::new("Sha1Password.SaltMissing", "Sha1Password.SaltMissing"))?;
        let salt = &sha1.account_salt;
        let kept = format!(
            "{}{}{}",
            &salt[..4],
            sha1.hasher.hash_of(password, salt),
            &salt[4..]
        );
        let mut account = Account::bring_over(
            AccountId::mint(),
            &PersonName::new(name)?,
            address,
            &self.addresses.hash(address),
            &self.passwords.import(&kept).await?,
            at,
        );
        self.unit_of_work
            .in_transaction(|| self.accounts.save(&mut account))
            .await
    }

    // The hash read in a read-only transaction, and checked once it is let go, since a check takes
    // as long as a hash is made to take and the connection is not held for it. An account the
    // address is found for and whose events say nothing has no hash, and is checked against none.
    async fn check_password(
        &self,
        address: &EmailAddress,
        password: &str,
    ) -> Result<Option<PasswordCheck>, Failure> {
        let hash = self
            .unit_of_work
            .in_read_only_transaction(|| async {
                let Some(id) = self.by_address.find(address).await? else {
                    return Ok(None);
                };
                Ok(Some(self.accounts.load(&id).await?.and_then(|account| {
                    account.password_hash().map(str::to_owned)
                })))
            })
            .await?;
        let Some(hash) = hash else {
            return Ok(None);
        };
        Ok(Some(self.passwords.check(password, hash.as_deref()).await?))
    }

    // Recorded one at a time, by what the site records an email it writes with, so that the record
    // is the one the limit counts, in one transaction, so that a scenario finds them all or none.
    async fn write_emails(
        &self,
        account: &AccountId,
        kind: &str,
        times: u64,
        at: ReadOnlyDate,
    ) -> Result<(), Failure> {
        let whom = WrittenTo::Account(account.clone());
        self.unit_of_work
            .in_transaction(|| async {
                for _ in 0..times {
                    self.written.record(&whom, kind, at).await?;
                }
                Ok(())
            })
            .await
    }

    async fn emails_queued(&self) -> Result<Vec<EmailAsQueued>, Failure> {
        let emails = self
            .unit_of_work
            .in_read_only_transaction(|| self.queue.emails())
            .await?;
        Ok(emails
            .into_iter()
            .map(|email| EmailAsQueued {
                to: email.to,
                kind: email.kind,
                link: email.link,
                given_up: email.given_up,
                fill: email.fill,
            })
            .collect())
    }
}

impl KeptAccounts {
    // Found, changed as `change` changes it, and saved, in one transaction, so that the account
    // changed is the one the address belongs to as it is saved. Saved through the store as every
    // change to an account is, so that the read models are told of it. A refusal of the account's
    // is said to be one of `what`.
    async fn change(
        &self,
        address: &EmailAddress,
        what: &str,
        change: impl FnOnce(&mut Account) -> Result<(), AccountError>,
    ) -> Result<(), Failure> {
        self.unit_of_work
            .in_transaction(|| async {
                let no_account = || -> Failure {
                    Box::new(Refused::new(
                        "TestControl.NoAccount",
                        format!("No account for {address}."),
                    ))
                };
                let id = self
                    .by_address
                    .find(address)
                    .await?
                    .ok_or_else(no_account)?;
                let mut account = self.accounts.load(&id).await?.ok_or_else(no_account)?;
                // The account's own code is said in the message too, since the control answers a
                // refusal with its message alone, and the code is what says why.
                change(&mut account).map_err(|refusal| -> Failure {
                    let code = refusal.code();
                    Box::new(Refused::new(
                        code,
                        format!("The account for {address} refused {what}: {code}."),
                    ))
                })?;
                self.accounts.save(&mut account).await
            })
            .await
    }
}

/// The test control, where the site has one, able from now on to say the site has been deployed
/// again, by `build`, the one the site names: the admin's (`newer_build.feature`).
pub fn give_the_control_the_build(application: &mut Application, build: Arc<AdminBuild>) {
    if let Some(control) = application.test_control.as_mut() {
        control.name_the_build_with(build);
    }
}

// The store whose reads the test control can refuse, as the web tier asks it of one
// (test_control/event_store.rs). Here, since this is the one place outside the infrastructure that
// names the store.
impl<S: Send + Sync + 'static> ReadsRefusable for EventStoreWithRefusableReads<S> {
    fn refuse(&self, refused: bool) {
        Self::refuse(self, refused);
    }

    fn marked(&self, work: Work) -> Work {
        Box::pin(Self::marked(self, work))
    }
}
