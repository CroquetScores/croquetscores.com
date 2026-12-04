//! Every read model the Rust site has, made again from every event kept, in one transaction
//! (rebuild_read_models.feature); and what a rebuild says of how far it has got, which the script
//! that runs one turns into what it says to an administrator (rebuild_read_models_cli.feature).
//!
//! Each read model is emptied once, and then handed each stream, whole, one at a time. Which stream
//! comes first says nothing, so each has to work whichever it is, which each read model's own
//! feature holds.

use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_application::email_address_hasher::EmailAddressHasher;
use croquetscores_application::failure::Failure;
use croquetscores_domain::events::Event;
use sqlx::AssertSqlSafe;

use crate::account_names::AccountNames;
use crate::accounts_by_api_key::AccountsByApiKey;
use crate::accounts_by_email_address::AccountsByEmailAddress;
use crate::accounts_by_google_account::AccountsByGoogleAccount;
use crate::accounts_by_role::AccountsByRole;
use crate::commentaries_by_tournament::CommentariesByTournament;
use crate::competition_games::CompetitionGames;
use crate::manager_notes_by_tournament::ManagerNotesByTournament;
use crate::postgres_event_store::PostgresEventStore;
use crate::search_by_website::SearchByWebsite;
use crate::site_events::SiteEvents;
use crate::tournament_contents::TournamentContents;
use crate::tournaments::Tournaments;
use crate::tournaments_by_account::TournamentsByAccount;
use crate::tournaments_by_address::TournamentsByAddress;
use crate::unit_of_work::UnitOfWork;

/// What a rebuild of the read models says of how far it has got, as it goes.
#[async_trait]
pub trait RebuildProgress: Send {
    /// Told how many streams there are, before any read model is touched.
    async fn streams(&mut self, total: u64);

    /// Told, as each stream has been handed to every read model, how many are done. Waited for, so
    /// that what it does is done before the next stream is begun.
    async fn stream_done(&mut self, completed: u64);
}

/// What the read models are made again with, which answers how many events it read. A trait, so
/// that the script that runs it can be given one that takes as long as a scenario says.
#[async_trait]
pub trait Rebuilding: Send + Sync {
    /// Makes the read models again, telling `progress` how far it has got.
    ///
    /// # Errors
    ///
    /// Whatever stopped it, having changed nothing.
    async fn rebuild(&self, progress: &mut dyn RebuildProgress) -> Result<u64, Failure>;
}

// A read model that can be made again from every event kept. Each read model has the two as methods
// of its own, which this hands on to, so that the rebuild can hold them in one list.
#[async_trait]
trait RebuildableReadModel: Send + Sync {
    async fn clear(&self) -> Result<(), Failure>;

    async fn rebuild_from_stream(&self, stream: &str, events: &[Event]) -> Result<(), Failure>;
}

macro_rules! rebuildable {
    ($($read_model:ty),+ $(,)?) => {
        $(
            #[async_trait]
            impl RebuildableReadModel for $read_model {
                async fn clear(&self) -> Result<(), Failure> {
                    <$read_model>::clear(self).await
                }

                async fn rebuild_from_stream(
                    &self,
                    stream: &str,
                    events: &[Event],
                ) -> Result<(), Failure> {
                    <$read_model>::rebuild_from_stream(self, stream, events).await
                }
            }
        )+
    };
}

rebuildable!(
    AccountsByEmailAddress,
    AccountNames,
    AccountsByGoogleAccount,
    AccountsByApiKey,
    AccountsByRole,
    Tournaments,
    TournamentsByAddress,
    TournamentsByAccount,
    SearchByWebsite,
    TournamentContents,
    CompetitionGames,
    ManagerNotesByTournament,
    CommentariesByTournament,
);

// A few streams are read at a time and each handed to every read model in turn, so that how far it
// has got is a thing that can be said, and so that the whole of the event store is never held at
// once.
const STREAMS_TO_A_READ: usize = 100;

// The tables are emptied and filled in this one transaction, so Postgres has been told nothing of
// how big they are and plans every statement for tables that are almost empty: a few thousand
// streams in, it is scanning hundreds of thousands of rows to find a few, once for each event. Told
// of what has been written, it uses the indexes. A table's own statistics are read by the same
// transaction that gathers them.
const STREAMS_TO_AN_ANALYSIS: u64 = 5000;

// The tables a rebuild does not fill, which analysing would only cost time on. Every other table is
// analysed, so that a table added later is analysed until it is named here, which costs a little
// time and nothing else, where one left out would be planned for as if it were empty. The events
// are not a read model, and are analysed by the database as they are written. The tables the import
// keeps are never touched, and those of the help are not made from events.
const NOT_MADE_AGAIN: &[&str] = &[
    "events",
    "account_keys",
    "schema_migrations",
    "sessions",
    "email_queue",
    "emails_written",
    "handled_requests",
    "failed_sign_ins",
    "password_reset_askings",
    "server_log",
    "ac_world_ranking_players",
    "gc_world_ranking_players",
];

/// Every read model the Rust site has, made again from the events `events` keeps. One read model
/// ported later is added to the list here as it is ported: one left out would be left as it was by
/// every rebuild, and nothing would say so.
pub struct ReadModelsRebuild {
    unit_of_work: Arc<UnitOfWork>,
    events: PostgresEventStore<SiteEvents>,
    read_models: Vec<Box<dyn RebuildableReadModel>>,
}

impl std::fmt::Debug for ReadModelsRebuild {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("ReadModelsRebuild")
            .finish_non_exhaustive()
    }
}

impl ReadModelsRebuild {
    /// Every read model over `unit_of_work`, made again from what `events` reads back, which is
    /// the site's store with its sealing, so that what is personal in an account's events is read
    /// as it was written. Email addresses are hashed with `hasher`, and Google accounts with `key`,
    /// the key email addresses are hashed with, as the site's own read models hash them.
    #[must_use]
    pub fn new(
        unit_of_work: Arc<UnitOfWork>,
        events: PostgresEventStore<SiteEvents>,
        hasher: Arc<dyn EmailAddressHasher>,
        key: &str,
    ) -> Self {
        let on = || Arc::clone(&unit_of_work);
        let read_models: Vec<Box<dyn RebuildableReadModel>> = vec![
            Box::new(AccountsByEmailAddress::new(on(), hasher)),
            Box::new(AccountNames::new(on())),
            Box::new(AccountsByGoogleAccount::new(on(), key)),
            Box::new(AccountsByApiKey::new(on())),
            Box::new(AccountsByRole::new(on())),
            Box::new(Tournaments::new(on())),
            Box::new(TournamentsByAddress::new(on())),
            Box::new(TournamentsByAccount::new(on())),
            Box::new(SearchByWebsite::new(on())),
            Box::new(TournamentContents::new(on())),
            Box::new(CompetitionGames::new(on())),
            Box::new(ManagerNotesByTournament::new(on())),
            Box::new(CommentariesByTournament::new(on())),
        ];
        Self {
            unit_of_work,
            events,
            read_models,
        }
    }

    async fn rebuild_inside(&self, progress: &mut dyn RebuildProgress) -> Result<u64, Failure> {
        let streams = self.events.stream_ids().await?;
        progress.streams(u64::try_from(streams.len())?).await;
        for read_model in &self.read_models {
            read_model.clear().await?;
        }
        let mut events = 0_u64;
        let mut completed = 0_u64;
        for these in streams.chunks(STREAMS_TO_A_READ) {
            let before = completed;
            for (stream, kept) in self.events.read_streams(these).await? {
                for read_model in &self.read_models {
                    read_model.rebuild_from_stream(&stream, &kept).await?;
                }
                events += u64::try_from(kept.len())?;
                completed += 1;
                progress.stream_done(completed).await;
            }
            if completed / STREAMS_TO_AN_ANALYSIS > before / STREAMS_TO_AN_ANALYSIS {
                self.analyse_what_is_filled().await?;
            }
        }
        Ok(events)
    }

    async fn analyse_what_is_filled(&self) -> Result<(), Failure> {
        let not_made_again: Vec<String> =
            NOT_MADE_AGAIN.iter().map(|&each| each.to_owned()).collect();
        let tables: Vec<String> = sqlx::query_scalar(
            "select tablename::text from pg_tables
              where schemaname = 'public'
                and tablename <> all($1)
                and tablename not like 'import%'
                and tablename not like 'help%'",
        )
        .bind(&not_made_again)
        .fetch_all(self.unit_of_work.connection_after_sending().await?.get())
        .await?;
        if tables.is_empty() {
            return Ok(());
        }
        // The names are the database's own, read just now, and each is quoted.
        let names: Vec<String> = tables
            .iter()
            .map(|table| format!("\"{}\"", table.replace('"', "\"\"")))
            .collect();
        sqlx::raw_sql(AssertSqlSafe(format!("analyze {}", names.join(", "))))
            .execute(self.unit_of_work.connection_after_sending().await?.get())
            .await?;
        Ok(())
    }
}

#[async_trait]
impl Rebuilding for ReadModelsRebuild {
    // One transaction, so that a rebuild that fails leaves every read model as it was, and one that
    // is running is not seen half done. Its writes are kept back and sent together where a read
    // model writes through the unit of work, since what a rebuild costs is the asking and not the
    // writing (batching_connection.feature).
    async fn rebuild(&self, progress: &mut dyn RebuildProgress) -> Result<u64, Failure> {
        self.unit_of_work
            .in_transaction(|| {
                self.unit_of_work
                    .batching_writes(|| self.rebuild_inside(progress))
            })
            .await
    }
}
