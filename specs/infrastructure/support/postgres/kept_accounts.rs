//! What keeps accounts in Postgres, on a database of the scenario's own: each account's key, the
//! event store sealing account events with it, the read models finding accounts by their address,
//! by their Google account, by the roles they hold and by the keys that work, tournaments by the
//! addresses they have been found at, and the part each account has in each tournament, which
//! appending through the projecting store tells, and the email queue, with a writer and a sender
//! that remember what they were given. Made over one site's key, and made again when a scenario
//! changes it. Shared by the world of what keeps accounts
//! (`infrastructure/support/postgres/keeping_accounts.rs`) and by what stands the application's
//! parts up over it for the application's features
//! (`infrastructure/support/postgres/postgres_accounts.rs`). Included by the steps of both.
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use croquetscores_application::mediator::failure::Failure;
use croquetscores_application::ports::email::email_address_hasher::EmailAddressHasher;
use croquetscores_application::ports::email::email_sender::{EmailSender, OutgoingEmail};
use croquetscores_application::ports::email::email_writer::{
    EmailToWrite, EmailWriter, WrittenEmail,
};
use croquetscores_application::ports::events::event_store::EventStore;
use croquetscores_application::ports::events::projection::Projection;
use croquetscores_application::projecting_event_store::ProjectingEventStore;
use croquetscores_domain::accounts::account::{Account, AccountId};
use croquetscores_domain::accounts::value_objects::email_address::EmailAddress;
use croquetscores_domain::events::Event;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_infrastructure::database::unit_of_work::UnitOfWork;
use croquetscores_infrastructure::events::player_event_anonymising::PlayerEventAnonymising;
use croquetscores_infrastructure::events::site_events::SiteEvents;
use croquetscores_infrastructure::keys::account_event_sealing::AccountEventSealing;
use croquetscores_infrastructure::keys::account_keys::AccountKeys;
use croquetscores_infrastructure::keys::keyed_email_address_hasher::KeyedEmailAddressHasher;
use croquetscores_infrastructure::postgres::email_queue::{PostgresEmailQueue, QueuedEmail};
use croquetscores_infrastructure::postgres::event_store::{InTurn, PostgresEventStore};
use croquetscores_infrastructure::read_models::account_names::AccountNames;
use croquetscores_infrastructure::read_models::accounts_by_api_key::AccountsByApiKey;
use croquetscores_infrastructure::read_models::accounts_by_email_address::AccountsByEmailAddress;
use croquetscores_infrastructure::read_models::accounts_by_google_account::AccountsByGoogleAccount;
use croquetscores_infrastructure::read_models::accounts_by_role::AccountsByRole;
use croquetscores_infrastructure::read_models::commentaries_by_tournament::CommentariesByTournament;
use croquetscores_infrastructure::read_models::competition_games::CompetitionGames;
use croquetscores_infrastructure::read_models::confirmed_accounts::ConfirmedAccounts;
use croquetscores_infrastructure::read_models::manager_notes_by_tournament::ManagerNotesByTournament;
use croquetscores_infrastructure::read_models::search_by_website::SearchByWebsite;
use croquetscores_infrastructure::read_models::tournament_contents::TournamentContents;
use croquetscores_infrastructure::read_models::tournaments::Tournaments;
use croquetscores_infrastructure::read_models::tournaments_by_account::TournamentsByAccount;
use croquetscores_infrastructure::read_models::tournaments_by_address::TournamentsByAddress;
use serde_json::Value;
use sqlx::Row;

use crate::database::ScenarioDatabase;

/// A key, for the site, for addresses, or for a request: what makes each is that nothing else
/// has it.
pub fn a_key() -> String {
    AccountId::mint().uuid().to_owned()
}

/// A writer that writes every email by its kind, or cannot write any, and remembers what it was
/// asked to write.
#[derive(Debug, Default)]
pub struct RecordingWriter {
    pub asked: Mutex<Vec<EmailToWrite>>,
    pub cannot: AtomicBool,
}

impl EmailWriter for RecordingWriter {
    /// Writes `email` by its kind, or refuses where the scenario says it cannot.
    ///
    /// # Panics
    ///
    /// Where a lock on what it was asked has been poisoned by a panic while it was held.
    fn write(&self, email: &EmailToWrite) -> Result<WrittenEmail, Failure> {
        if self.cannot.load(Ordering::Relaxed) {
            return Err("The writer cannot write it.".into());
        }
        self.asked
            .lock()
            .expect("what it was asked")
            .push(email.clone());
        Ok(WrittenEmail {
            subject: format!("The subject of {}", email.kind),
            body: format!("The body of {}, {:?}", email.kind, email.fill),
        })
    }
}

/// A sender that sends, or fails to, as the scenario says, and remembers what it sent.
#[derive(Debug, Default)]
pub struct RecordingSender {
    pub sent: Mutex<Vec<OutgoingEmail>>,
    pub failing: AtomicBool,
    /// Told each time a sending begins, for the scenario that starts a second sender part way
    /// through the first's.
    pub started: tokio::sync::Notify,
}

#[async_trait]
impl EmailSender for RecordingSender {
    /// Sends `email`, or fails where the scenario says it does.
    ///
    /// # Panics
    ///
    /// Where a lock on what it sent has been poisoned by a panic while it was held.
    async fn send(&self, email: OutgoingEmail, _at: ReadOnlyDate) -> Result<(), Failure> {
        // A moment spent sending, as any real sender spends one, during which a second sender may
        // look at the queue.
        self.started.notify_one();
        tokio::time::sleep(std::time::Duration::from_millis(20)).await;
        if self.failing.load(Ordering::Relaxed) {
            return Err("Sending failed.".into());
        }
        self.sent.lock().expect("what it sent").push(email);
        Ok(())
    }
}

/// The read model, shared by the projecting store and the steps that ask it.
struct Shared(Arc<AccountsByEmailAddress>);

#[async_trait]
impl Projection<Event> for Shared {
    /// Writes what `events` mean for the read model, the first of them being event `first_event` of
    /// `stream`.
    ///
    /// # Panics
    ///
    /// Never in practice, as `AccountsByEmailAddress::project` says.
    async fn project(
        &self,
        stream: &str,
        first_event: u64,
        events: &[Event],
    ) -> Result<(), Failure> {
        self.0.project(stream, first_event, events).await
    }
}

/// The Google accounts' read model, shared the same way.
struct SharedGoogle(Arc<AccountsByGoogleAccount>);

#[async_trait]
impl Projection<Event> for SharedGoogle {
    /// Writes what `events` mean for the read model, the first of them being event `first_event` of
    /// `stream`.
    ///
    /// # Panics
    ///
    /// Never in practice, as `AccountsByGoogleAccount::project` says.
    async fn project(
        &self,
        stream: &str,
        first_event: u64,
        events: &[Event],
    ) -> Result<(), Failure> {
        self.0.project(stream, first_event, events).await
    }
}

/// What the accounts are called, shared the same way.
struct SharedNames(Arc<AccountNames>);

#[async_trait]
impl Projection<Event> for SharedNames {
    /// Writes what `events` mean for the read model, the first of them being event `first_event` of
    /// `stream`.
    async fn project(
        &self,
        stream: &str,
        first_event: u64,
        events: &[Event],
    ) -> Result<(), Failure> {
        self.0.project(stream, first_event, events).await
    }
}

/// The accounts by role, shared the same way.
struct SharedRoles(Arc<AccountsByRole>);

#[async_trait]
impl Projection<Event> for SharedRoles {
    /// Writes what `events` mean for the read model, the first of them being event `first_event` of
    /// `stream`.
    async fn project(
        &self,
        stream: &str,
        first_event: u64,
        events: &[Event],
    ) -> Result<(), Failure> {
        self.0.project(stream, first_event, events).await
    }
}

/// The accounts somebody has shown are theirs, shared the same way.
struct SharedConfirmed(Arc<ConfirmedAccounts>);

#[async_trait]
impl Projection<Event> for SharedConfirmed {
    /// Writes what `events` mean for the read model, the first of them being event `first_event` of
    /// `stream`.
    async fn project(
        &self,
        stream: &str,
        first_event: u64,
        events: &[Event],
    ) -> Result<(), Failure> {
        self.0.project(stream, first_event, events).await
    }
}

/// The accounts by API key, shared the same way.
struct SharedKeys(Arc<AccountsByApiKey>);

#[async_trait]
impl Projection<Event> for SharedKeys {
    /// Writes what `events` mean for the read model, the first of them being event `first_event` of
    /// `stream`.
    async fn project(
        &self,
        stream: &str,
        first_event: u64,
        events: &[Event],
    ) -> Result<(), Failure> {
        self.0.project(stream, first_event, events).await
    }
}

/// The tournaments by their addresses, shared the same way.
struct SharedTournamentAddresses(Arc<TournamentsByAddress>);

#[async_trait]
impl Projection<Event> for SharedTournamentAddresses {
    /// Writes what `events` mean for the read model, the first of them being event `first_event` of
    /// `stream`.
    async fn project(
        &self,
        stream: &str,
        first_event: u64,
        events: &[Event],
    ) -> Result<(), Failure> {
        self.0.project(stream, first_event, events).await
    }
}

/// The tournaments, shared the same way.
struct SharedTournaments(Arc<Tournaments>);

#[async_trait]
impl Projection<Event> for SharedTournaments {
    /// Writes what `events` mean for the read model, the first of them being event `first_event` of
    /// `stream`.
    ///
    /// # Panics
    ///
    /// Never in practice, as `Tournaments::project` says.
    async fn project(
        &self,
        stream: &str,
        first_event: u64,
        events: &[Event],
    ) -> Result<(), Failure> {
        self.0.project(stream, first_event, events).await
    }
}

/// What is in each tournament, shared the same way.
struct SharedContents(Arc<TournamentContents>);

#[async_trait]
impl Projection<Event> for SharedContents {
    /// Writes what `events` mean for the read model, the first of them being event `first_event` of
    /// `stream`.
    ///
    /// # Panics
    ///
    /// Never in practice, as `TournamentContents::project` says.
    async fn project(
        &self,
        stream: &str,
        first_event: u64,
        events: &[Event],
    ) -> Result<(), Failure> {
        self.0.project(stream, first_event, events).await
    }
}

/// The games of each competition, shared the same way.
struct SharedGames(Arc<CompetitionGames>);

#[async_trait]
impl Projection<Event> for SharedGames {
    /// Writes what `events` mean for the read model, the first of them being event `first_event` of
    /// `stream`.
    ///
    /// # Panics
    ///
    /// Never in practice, as `CompetitionGames::project` says.
    async fn project(
        &self,
        stream: &str,
        first_event: u64,
        events: &[Event],
    ) -> Result<(), Failure> {
        self.0.project(stream, first_event, events).await
    }
}

/// The names a search finds, shared the same way.
struct SharedSearch(Arc<SearchByWebsite>);

#[async_trait]
impl Projection<Event> for SharedSearch {
    /// Writes what `events` mean for the read model, the first of them being event `first_event` of
    /// `stream`.
    async fn project(
        &self,
        stream: &str,
        first_event: u64,
        events: &[Event],
    ) -> Result<(), Failure> {
        self.0.project(stream, first_event, events).await
    }
}

/// The part each account has in each tournament, shared the same way.
struct SharedParts(Arc<TournamentsByAccount>);

#[async_trait]
impl Projection<Event> for SharedParts {
    /// Writes what `events` mean for the read model, the first of them being event `first_event` of
    /// `stream`.
    async fn project(
        &self,
        stream: &str,
        first_event: u64,
        events: &[Event],
    ) -> Result<(), Failure> {
        self.0.project(stream, first_event, events).await
    }
}

/// The commentaries by their tournaments, shared the same way.
struct SharedCommentaries(Arc<CommentariesByTournament>);

#[async_trait]
impl Projection<Event> for SharedCommentaries {
    /// Writes what `events` mean for the read model, the first of them being event `first_event` of
    /// `stream`.
    async fn project(
        &self,
        stream: &str,
        first_event: u64,
        events: &[Event],
    ) -> Result<(), Failure> {
        self.0.project(stream, first_event, events).await
    }
}

/// The manager notes by their tournaments, shared the same way.
struct SharedManagerNotes(Arc<ManagerNotesByTournament>);

#[async_trait]
impl Projection<Event> for SharedManagerNotes {
    /// Writes what `events` mean for the read model, the first of them being event `first_event` of
    /// `stream`.
    async fn project(
        &self,
        stream: &str,
        first_event: u64,
        events: &[Event],
    ) -> Result<(), Failure> {
        self.0.project(stream, first_event, events).await
    }
}

/// The read models of tournaments, which every projection of them is made from together.
#[derive(Clone, Copy)]
struct TournamentModels<'a> {
    addresses: &'a Arc<TournamentsByAddress>,
    commentaries: &'a Arc<CommentariesByTournament>,
    manager_notes: &'a Arc<ManagerNotesByTournament>,
    tournaments: &'a Arc<Tournaments>,
    by_account: &'a Arc<TournamentsByAccount>,
    contents: &'a Arc<TournamentContents>,
    games: &'a Arc<CompetitionGames>,
    search: &'a Arc<SearchByWebsite>,
}

pub type Store = PostgresEventStore<SiteEvents>;

/// Everything that keeps accounts, made over one site's key. Made again when a scenario changes it.
pub struct Keeping {
    pub site_key: String,
    pub keys: Arc<AccountKeys>,
    pub store: Arc<Store>,
    pub projecting: Arc<ProjectingEventStore<Store>>,
    pub queue: Arc<PostgresEmailQueue>,
}

/// What keeps accounts in Postgres, on a database of the scenario's own, with the email queue and
/// what writes and sends its emails.
pub struct KeptAccounts {
    pub database: ScenarioDatabase,
    pub unit_of_work: Arc<UnitOfWork>,
    pub hasher: Arc<KeyedEmailAddressHasher>,
    pub by_address: Arc<AccountsByEmailAddress>,
    pub by_google: Arc<AccountsByGoogleAccount>,
    pub by_role: Arc<AccountsByRole>,
    pub names: Arc<AccountNames>,
    pub confirmed: Arc<ConfirmedAccounts>,
    pub by_api_key: Arc<AccountsByApiKey>,
    pub tournament_addresses: Arc<TournamentsByAddress>,
    pub commentaries: Arc<CommentariesByTournament>,
    pub manager_notes: Arc<ManagerNotesByTournament>,
    pub tournaments: Arc<Tournaments>,
    pub tournaments_by_account: Arc<TournamentsByAccount>,
    pub tournament_contents: Arc<TournamentContents>,
    pub competition_games: Arc<CompetitionGames>,
    pub search_by_website: Arc<SearchByWebsite>,
    pub keeping: Keeping,
    pub writer: Arc<RecordingWriter>,
    pub sender: Arc<RecordingSender>,
}

impl KeptAccounts {
    /// Everything that keeps accounts, on a database of the scenario's own, writing and sending its
    /// emails with `writer` and `sender`.
    ///
    /// # Panics
    ///
    /// Where the database cannot be made, as `ScenarioDatabase::create` says.
    pub async fn stand_up(writer: Arc<RecordingWriter>, sender: Arc<RecordingSender>) -> Self {
        let database = ScenarioDatabase::create().await;
        let unit_of_work = Arc::new(UnitOfWork::new(database.pool()));
        // One key for addresses and Google accounts, as the site has, each hashing what it hashes
        // with a prefix of its own.
        let address_key = a_key();
        let hasher = Arc::new(KeyedEmailAddressHasher::new(&address_key));
        let by_google = Arc::new(AccountsByGoogleAccount::new(
            Arc::clone(&unit_of_work),
            &address_key,
        ));
        let by_address = Arc::new(AccountsByEmailAddress::new(
            Arc::clone(&unit_of_work),
            Arc::clone(&hasher) as Arc<dyn EmailAddressHasher>,
        ));
        let by_role = Arc::new(AccountsByRole::new(Arc::clone(&unit_of_work)));
        let names = Arc::new(AccountNames::new(Arc::clone(&unit_of_work)));
        let confirmed = Arc::new(ConfirmedAccounts::new(Arc::clone(&unit_of_work)));
        let by_api_key = Arc::new(AccountsByApiKey::new(Arc::clone(&unit_of_work)));
        let tournament_addresses = Arc::new(TournamentsByAddress::new(Arc::clone(&unit_of_work)));
        let commentaries = Arc::new(CommentariesByTournament::new(Arc::clone(&unit_of_work)));
        let manager_notes = Arc::new(ManagerNotesByTournament::new(Arc::clone(&unit_of_work)));
        let tournaments = Arc::new(Tournaments::new(Arc::clone(&unit_of_work)));
        let tournaments_by_account = Arc::new(TournamentsByAccount::new(Arc::clone(&unit_of_work)));
        let tournament_contents = Arc::new(TournamentContents::new(Arc::clone(&unit_of_work)));
        let competition_games = Arc::new(CompetitionGames::new(Arc::clone(&unit_of_work)));
        let search_by_website = Arc::new(SearchByWebsite::new(Arc::clone(&unit_of_work)));
        let keeping = Self::keeping(
            &a_key(),
            &unit_of_work,
            Self::projections(
                &by_address,
                &by_google,
                &by_role,
                &names,
                &confirmed,
                &by_api_key,
                TournamentModels {
                    addresses: &tournament_addresses,
                    commentaries: &commentaries,
                    manager_notes: &manager_notes,
                    tournaments: &tournaments,
                    by_account: &tournaments_by_account,
                    contents: &tournament_contents,
                    games: &competition_games,
                    search: &search_by_website,
                },
            ),
            &writer,
            &sender,
        );
        Self {
            database,
            unit_of_work,
            hasher,
            by_address,
            by_google,
            by_role,
            names,
            confirmed,
            by_api_key,
            tournament_addresses,
            commentaries,
            manager_notes,
            tournaments,
            tournaments_by_account,
            tournament_contents,
            competition_games,
            search_by_website,
            keeping,
            writer,
            sender,
        }
    }

    /// Keeps accounts with `site_key` from now on: its key store, and the store and queue sealing
    /// with it.
    ///
    /// # Panics
    ///
    /// Where `site_key` is empty or only spaces, which `AccountKeys::new` refuses.
    pub fn keep_with(&mut self, site_key: &str) {
        self.keeping = Self::keeping(
            site_key,
            &self.unit_of_work,
            Self::projections(
                &self.by_address,
                &self.by_google,
                &self.by_role,
                &self.names,
                &self.confirmed,
                &self.by_api_key,
                TournamentModels {
                    addresses: &self.tournament_addresses,
                    commentaries: &self.commentaries,
                    manager_notes: &self.manager_notes,
                    tournaments: &self.tournaments,
                    by_account: &self.tournaments_by_account,
                    contents: &self.tournament_contents,
                    games: &self.competition_games,
                    search: &self.search_by_website,
                },
            ),
            &self.writer,
            &self.sender,
        );
    }

    /// Every read model, as the projecting store tells them of what is appended.
    fn projections(
        by_address: &Arc<AccountsByEmailAddress>,
        by_google: &Arc<AccountsByGoogleAccount>,
        by_role: &Arc<AccountsByRole>,
        names: &Arc<AccountNames>,
        confirmed: &Arc<ConfirmedAccounts>,
        by_api_key: &Arc<AccountsByApiKey>,
        tournament_models: TournamentModels<'_>,
    ) -> Vec<Box<dyn Projection<Event>>> {
        vec![
            Box::new(Shared(Arc::clone(by_address))),
            Box::new(SharedGoogle(Arc::clone(by_google))),
            Box::new(SharedRoles(Arc::clone(by_role))),
            Box::new(SharedNames(Arc::clone(names))),
            Box::new(SharedConfirmed(Arc::clone(confirmed))),
            Box::new(SharedKeys(Arc::clone(by_api_key))),
            Box::new(SharedTournamentAddresses(Arc::clone(
                tournament_models.addresses,
            ))),
            Box::new(SharedCommentaries(Arc::clone(
                tournament_models.commentaries,
            ))),
            Box::new(SharedManagerNotes(Arc::clone(
                tournament_models.manager_notes,
            ))),
            Box::new(SharedTournaments(Arc::clone(tournament_models.tournaments))),
            Box::new(SharedParts(Arc::clone(tournament_models.by_account))),
            Box::new(SharedContents(Arc::clone(tournament_models.contents))),
            Box::new(SharedGames(Arc::clone(tournament_models.games))),
            Box::new(SharedSearch(Arc::clone(tournament_models.search))),
        ]
    }

    /// The key store with `site_key`, and the stores and the queue sealing with it.
    ///
    /// # Panics
    ///
    /// Where `site_key` is empty or only spaces, which `AccountKeys::new` refuses.
    fn keeping(
        site_key: &str,
        unit_of_work: &Arc<UnitOfWork>,
        projections: Vec<Box<dyn Projection<Event>>>,
        writer: &Arc<RecordingWriter>,
        sender: &Arc<RecordingSender>,
    ) -> Keeping {
        let keys = Arc::new(
            AccountKeys::new(Arc::clone(unit_of_work), Some(site_key)).expect("a key store"),
        );
        // As the site seals: an account's events sealed with its key, then a player's anonymised.
        let sealing = Arc::new(InTurn(vec![
            Arc::new(AccountEventSealing::new(
                Arc::clone(&keys),
                Arc::clone(unit_of_work),
            )),
            Arc::new(PlayerEventAnonymising::new(Arc::clone(unit_of_work))),
        ]));
        let store = Arc::new(PostgresEventStore::sealed(
            Arc::clone(unit_of_work),
            SiteEvents,
            Arc::clone(&sealing) as _,
        ));
        let projecting = Arc::new(ProjectingEventStore::new(
            PostgresEventStore::sealed(Arc::clone(unit_of_work), SiteEvents, sealing),
            projections,
        ));
        let queue = Arc::new(PostgresEmailQueue::new(
            Arc::clone(unit_of_work),
            Arc::clone(&keys),
            Arc::clone(writer) as _,
            Arc::clone(sender) as _,
            "site@example.com",
        ));
        Keeping {
            site_key: site_key.to_owned(),
            keys,
            store,
            projecting,
            queue,
        }
    }

    /// `address`, hashed as the read model of addresses hashes it.
    ///
    /// # Panics
    ///
    /// Never in practice: an HMAC takes a key of any length, as
    /// `KeyedEmailAddressHasher::hash` says.
    pub fn hash(&self, address: &EmailAddress) -> String {
        self.hasher.hash(address)
    }

    /// `work` in a request of its own, as a command's would be.
    ///
    /// # Errors
    ///
    /// As `UnitOfWork::in_transaction` fails: whatever `work` fails with, or the database's
    /// failure.
    ///
    /// # Panics
    ///
    /// Where `work` panics.
    pub async fn request<T, Work, Working>(&self, work: Work) -> Result<T, Failure>
    where
        Work: FnOnce() -> Working,
        Working: std::future::Future<Output = Result<T, Failure>>,
    {
        self.unit_of_work.in_transaction(work).await
    }

    /// `work` in a request of its own with its writes kept back and sent together, as a rebuild of
    /// the read models does its work (`read_models/rebuild.feature`).
    ///
    /// # Errors
    ///
    /// As `request` fails, and as `UnitOfWork::batching_writes` does: whatever sending what was
    /// kept back fails with.
    ///
    /// # Panics
    ///
    /// Where `work` panics.
    pub async fn rebuilding<T, Work, Working>(&self, work: Work) -> Result<T, Failure>
    where
        Work: FnOnce() -> Working,
        Working: std::future::Future<Output = Result<T, Failure>>,
    {
        self.unit_of_work
            .in_transaction(|| self.unit_of_work.batching_writes(work))
            .await
    }

    /// Appends through the projecting store, so that the read models are told, as a command would.
    ///
    /// # Errors
    ///
    /// Where the store refuses the events, or a read model cannot be told of them.
    pub async fn append(
        &self,
        id: &AccountId,
        expected: u64,
        events: &[Event],
    ) -> Result<(), Failure> {
        let projecting = Arc::clone(&self.keeping.projecting);
        self.request(|| async { projecting.append_events(id.value(), expected, events).await })
            .await
    }

    /// The account `id`, read back from its stream.
    ///
    /// # Errors
    ///
    /// Where its events cannot be read, or are not ones an account can be made of, which is refused
    /// with the account's own code.
    pub async fn read_back(&self, id: &AccountId) -> Result<Account, Failure> {
        let store = Arc::clone(&self.keeping.store);
        let events = self
            .request(|| async { store.events(id.value()).await })
            .await?;
        Account::from_stream(id.clone(), &events).map_err(|failure| failure.code().into())
    }

    /// The rows `sql` finds, each one text.
    ///
    /// # Panics
    ///
    /// Where the database cannot be reached or does not take `sql`, as `ScenarioDatabase::connect`
    /// says.
    pub async fn rows(&self, sql: &'static str) -> Vec<String> {
        sqlx::query_scalar(sql)
            .fetch_all(&mut self.database.connect().await)
            .await
            .expect("the rows")
    }

    /// The version, name and data of each event kept for `id`, in order, as the table holds them.
    ///
    /// # Panics
    ///
    /// Where the database cannot be reached or does not take the query, as
    /// `ScenarioDatabase::connect` says.
    pub async fn events_of(&self, id: &AccountId) -> Vec<(i32, String, Value)> {
        sqlx::query("select version, name, data from events where stream_id = $1 order by version")
            .bind(id.value())
            .fetch_all(&mut self.database.connect().await)
            .await
            .expect("the events")
            .into_iter()
            .map(|row| (row.get("version"), row.get("name"), row.get("data")))
            .collect()
    }

    /// Every email in the queue.
    ///
    /// # Panics
    ///
    /// Where the queue cannot be read.
    pub async fn emails(&self) -> Vec<QueuedEmail> {
        let queue = Arc::clone(&self.keeping.queue);
        self.request(|| async { queue.emails().await })
            .await
            .expect("the queue")
    }

    /// Sends every email due by `at`.
    ///
    /// # Errors
    ///
    /// As `PostgresEmailQueue::send_due` fails.
    pub async fn send_at(&self, at: ReadOnlyDate) -> Result<(), Failure> {
        self.keeping.queue.send_due(at).await
    }
}
