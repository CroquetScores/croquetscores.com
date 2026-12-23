//! The world of the application's features about accounts, and about tournaments, which are run by
//! accounts, and the steps they share. What keeps the accounts, and what stands each part of the
//! application up over it, is for the infrastructure's steps to say
//! (`specs/infrastructure/support/postgres/postgres_accounts.rs`), since the features are written
//! for any store and these steps may name none: they keep, read back and look for accounts through
//! `KeepsAccounts`, and send what they ask through the mediator the infrastructure's steps put
//! together. Included by the steps of every feature of the application about accounts, and about
//! tournaments.

// Each part of the world, and the steps every feature says, kept apart so that each can be read
// alone.
#[path = "accounts/world/every_feature.rs"]
mod every_feature;
#[path = "accounts/world/keeps.rs"]
mod keeps;
#[path = "accounts/world/stand_ins.rs"]
mod stand_ins;
#[path = "accounts/world/tournaments.rs"]
mod tournaments;
#[path = "accounts/world/world_rankings.rs"]
mod world_rankings;

pub use keeps::{
    Commentaries, KeepsAccounts, KeepsCommentaries, KeepsManagerNotes, KeepsTournaments,
    ManagerNotes,
};
pub use stand_ins::{
    Building, Changing, Confirmations, Google, GoogleFinding, KnownBreaches, Pairing, Setting,
    WhileChecking, done_meanwhile, wait_for_the_other,
};
pub use tournaments::{CompetitionUpdateSaid, GamesSaid, Said, TournamentSaid, Tournaments};
pub use world_rankings::{KeepsWorldRankings, ListAnswer, Rankings, WorldRankings};
// Asked only by the steps of some of the runners that include this, so unused in the others.
#[allow(unused_imports)]
pub use every_feature::{role_called, role_written};
#[allow(unused_imports)]
pub use tournaments::{
    CompetitionSaid, LosersKnockoutSaid, PlayerSaid, TeamPlayerSaid, TeamSaid, TestSaid,
};
#[allow(unused_imports)]
pub use world_rankings::ListedCountries;

use std::str::FromStr;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};

use croquetscores_application::mediator::Mediator;
use croquetscores_application::mediator::failure::Failure;
use croquetscores_application::mediator::validation_behaviour::ValidationBehaviour;
use croquetscores_application::ports::accounts::password_hasher::PasswordHasher;
use croquetscores_application::ports::links::Links;
use croquetscores_domain::accounts::account::{Account, AccountId};
use croquetscores_domain::accounts::value_objects::email_address::EmailAddress;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::refused::Refused;
use cucumber::World;
use serde_json::Value;

use crate::opaque::{Behind, Opaque};

#[path = "../../domain/support/lookup.rs"]
#[allow(
    dead_code,
    reason = "each world that includes it uses only some of its methods"
)]
mod lookup;

pub use lookup::Lookup;

/// The moment a scenario that names none is at.
const THE_MOMENT: &str = "2026-09-19T10:00:00.000Z";

// The features write a moment without the milliseconds.
/// The moment `written`, as a feature writes it.
///
/// # Panics
///
/// Where `written` is not a moment, with the milliseconds or without them.
pub fn moment(written: &str) -> ReadOnlyDate {
    let written = if written.contains('.') {
        written.to_owned()
    } else {
        written.replace('Z', ".000Z")
    };
    ReadOnlyDate::from_str(&written).expect("a moment")
}

/// A key nothing else has, such as a request's id: a fresh UUID.
pub fn a_key() -> String {
    AccountId::mint().uuid().to_owned()
}

/// The code `failure` is a refusal with, or its words where it is not a refusal.
pub fn code_of(failure: &Failure) -> String {
    failure
        .downcast_ref::<Refused>()
        .map_or_else(|| format!("{failure}"), |refused| refused.code().to_owned())
}

/// An email waiting in the queue, as a scenario reads it back.
#[derive(Debug, Clone)]
pub struct SeenEmail {
    /// What kind of email it is.
    pub kind: String,
    /// The language it is to be written in.
    pub language: String,
    /// Its address, or nothing where it cannot be opened.
    pub to: Option<String>,
    /// The website it is sent for, or nothing where it cannot be opened.
    pub website: Option<String>,
    /// The link it carries, where it carries one and can be opened.
    pub link: Option<String>,
    /// Until when the link it carries works, where it carries one and can be opened.
    pub link_works_until: Option<ReadOnlyDate>,
    /// Where a reply to it goes, where it can be opened and says.
    pub reply_to: Option<String>,
    /// Whether sending it has been given up, which leaves it kept a while but not waiting to be
    /// sent.
    pub given_up: bool,
    /// What fills it, where it can be opened.
    pub fill: std::collections::BTreeMap<String, String>,
}

/// The world of the application's features about accounts, and about tournaments.
#[derive(Debug, Default, World)]
pub struct Accounts {
    // What keeps the accounts, and what the infrastructure's steps stood up behind it.
    pub keeping: Option<Opaque<Arc<dyn KeepsAccounts>>>,
    pub behind: Behind,
    /// What the steps of a script an administrator runs keep of its run, which only they look into.
    pub script: Behind,
    /// What the scenario said the moment is, if it said.
    pub now: Option<ReadOnlyDate>,
    // Every account kept, in the order it was first kept, and by the address it was registered at.
    pub kept: Vec<AccountId>,
    pub registered_at: Vec<(String, Vec<AccountId>)>,
    /// The account the scenario is doing things to.
    pub account: Option<Account>,
    /// The code of the last refusal, or the words of the last failure.
    pub failure: Option<String>,
    // The application's mediator, which the infrastructure's steps put together; the registrations
    // a scenario has written and how each sending of one was answered, the rules the last refusal
    // named, and whether recording an account will fail.
    pub mediator: Option<Mediator>,
    pub registrations: Vec<(String, String)>,
    pub outcomes: Vec<Option<String>>,
    pub broken: Vec<croquetscores_application::mediator::broken_rule::BrokenRule>,
    pub rules_checked: usize,
    pub refusing: Arc<AtomicBool>,
    // What the parts of the application stood up share: the site's links, which one makes and
    // another reads, the validation they are asked through, and the password hasher.
    pub links: Option<Opaque<Arc<dyn Links>>>,
    pub validation: Option<ValidationBehaviour>,
    pub passwords: Option<Opaque<Arc<dyn PasswordHasher>>>,
    pub breaches: Arc<KnownBreaches>,
    pub confirmations: Confirmations,
    // Signing in's, in support/accounts/signing_in/signing_in.rs: what is done while the next
    // password is checked; the signings in waiting to be sent at once; and the account each signing
    // in was answered with, or nothing where it was refused.
    pub while_checking: Opaque<Arc<Mutex<Option<WhileChecking>>>>,
    pub waiting: Vec<(String, String)>,
    pub answers: Vec<Option<AccountId>>,
    pub passwords_imported: Vec<(String, String)>,
    /// Setting a new password's, in `support/accounts/passwords/setting_new_password.rs`: the last
    /// setting sent, for the same setting sent again.
    pub setting: Option<Setting>,
    // What the next setting carries besides its password, where the scenario said.
    pub next_confirmation: Option<String>,
    pub next_request_id: Option<String>,
    /// Changing a password's, in `support/accounts/passwords/changing_password.rs`: the passwords
    /// the scenario gave.
    pub changing: Changing,
    // Changing a name's, in support/accounts/profile/changing_name.rs: the name the scenario gave,
    // and how many events the account had before it was changed.
    pub new_name: Option<String>,
    pub events_before: usize,
    // Moving an account's, in support/accounts/email_address/changing_email_address.rs: the address
    // the scenario gave, and what asking what a link is worth answered.
    pub new_address: Option<String>,
    pub moving_worth: Option<croquetscores_application::operations::accounts::email_address::what_a_moving_link_is_worth::MovingLinkWorth>,
    // Giving and taking roles', in support/accounts/roles/giving_roles.rs: the address to give a
    // role to, the role, and the account to take one from, as the scenario gave them; the takings
    // waiting to be sent at once; and the accounts the last listing answered with.
    pub role_to: Option<String>,
    pub role: Option<String>,
    pub role_from: Option<String>,
    pub takings: Opaque<Vec<croquetscores_application::operations::accounts::roles::remove_role::RemoveRole>>,
    pub listed: Option<Vec<croquetscores_application::operations::accounts::roles::accounts_with_role::AccountWithRole>>,
    // Making API keys', in support/accounts/api_keys/making_api_keys.rs: what the next key is
    // given, the keys made, by their ids, and the keys the last listing of an account's, or of
    // every account's, answered with.
    pub key_label: Option<String>,
    pub key_scope: Option<String>,
    pub key_tournament: Option<String>,
    // Not shown when the world is, since a key is a way in.
    pub keys_made: Opaque<Vec<(String, String)>>,
    pub every_key: Option<
        Vec<croquetscores_application::operations::accounts::api_keys::api_keys_of_every_account::ApiKeyOfAnAccount>,
    >,
    pub keys_listed: Option<Vec<croquetscores_application::operations::accounts::api_keys::api_keys_of_account::ApiKeyShown>>,
    /// Reading the log's, in `support/logs/reading_the_log.rs`: the page the last reading answered,
    /// who read it, and the id of each entry kept, by what it says, from
    /// `support/logs/kept_log.rs`.
    pub log_read: Option<croquetscores_application::operations::logs::log_entries::LogPage>,
    pub log_reader: Option<String>,
    /// The range the log is to be read in, as an administrator enters it.
    pub log_from: Option<String>,
    pub log_to: Option<String>,
    pub log_kept: std::collections::HashMap<String, String>,
    // Knowing who a key belongs to's, in support/accounts/api_keys/identifying_api_keys.rs: what
    // presenting the last key answered, and the limits that key is to be changed to.
    pub identified:
        Lookup<croquetscores_application::operations::accounts::api_keys::identify_api_key::ApiKeyIdentified>,
    pub new_per_minute: Option<f64>,
    pub new_per_day: Option<f64>,
    /// Forgetting's, in `support/accounts/forgetting/forgetting.rs`: the forgettings waiting to be
    /// sent at once.
    pub forgettings: Opaque<Vec<croquetscores_application::operations::accounts::forgetting::forget_account::ForgetAccount>>,
    /// Finding a profile's, in `support/accounts/profile/finding_profiles.rs`: what the last asking
    /// answered.
    pub profile: Lookup<croquetscores_application::operations::accounts::profile::account_profile::Profile>,
    /// Finding a signed in account's, in
    /// `support/accounts/signing_in/finding_signed_in_accounts.rs`: what the last asking answered.
    pub signed_in_account:
        Lookup<croquetscores_application::operations::accounts::signing_in::signed_in_account::AccountSignedInTo>,
    // Signing in with Google's, in support/accounts/signing_in/signing_in_with_google.rs: what
    // Google says about the reader, how many signings in with Google wait to be sent at once, and
    // what the next finding of a Google account does besides.
    pub google: Google,
    pub google_waiting: usize,
    pub google_finding: Arc<Mutex<Option<GoogleFinding>>>,
    // Asking for emergency access's, in support/emergency/asking_for_emergency_access.rs: the
    // address each person the scenario named is reached at, what the next asking says, and what
    // asking when the person may ask again answered.
    pub people: Vec<(String, String)>,
    pub emergency_message: String,
    /// Nothing until it was asked; then the moment the account may ask again, or nothing again
    /// where it may ask now.
    pub may_ask_again: Lookup<ReadOnlyDate>,
    /// Tournaments', in `support/tournaments.rs` and beside it.
    pub tournaments: Tournaments,
    /// Commentaries', in `support/commentaries/commentaries.rs` and beside it.
    pub commentaries: Commentaries,
    /// Manager notes', in `support/tournaments/its_notes/manager_notes.rs` and beside it.
    pub manager_notes: ManagerNotes,
    /// World rankings', in `support/world_rankings/world_rankings.rs` and beside it.
    pub world_rankings: WorldRankings,
}

impl Accounts {
    /// The account the scenario took hold of.
    ///
    /// # Panics
    ///
    /// Where no account has been taken hold of.
    pub fn account_held(&self) -> String {
        self.confirmations
            .held
            .clone()
            .expect("No account has been taken hold of.")
    }

    /// The moment the scenario said it is, or the moment a scenario that names none is at.
    pub fn moment(&self) -> ReadOnlyDate {
        self.now.unwrap_or_else(|| moment(THE_MOMENT))
    }

    /// What keeps the accounts.
    ///
    /// # Panics
    ///
    /// Where no part of the application has been stood up.
    pub fn keeping(&self) -> Arc<dyn KeepsAccounts> {
        Arc::clone(
            &self
                .keeping
                .as_ref()
                .expect("Nothing keeps accounts: no part of the application has been stood up.")
                .0,
        )
    }

    /// The application's mediator, which the infrastructure's steps put together.
    ///
    /// # Panics
    ///
    /// Where no part of the application has been stood up.
    pub fn mediator(&self) -> &Mediator {
        self.mediator
            .as_ref()
            .expect("No part of the application has been stood up.")
    }

    /// The site's links, which one part of the application makes and another reads.
    ///
    /// # Panics
    ///
    /// Where no part of the application that makes links has been stood up.
    pub fn links(&self) -> Arc<dyn Links> {
        Arc::clone(
            &self
                .links
                .as_ref()
                .expect("No part of the application that makes links has been stood up.")
                .0,
        )
    }

    /// The application's password hasher, which checks today's hashes and imported ones.
    ///
    /// # Panics
    ///
    /// Where no part of the application that hashes passwords has been stood up.
    pub fn passwords(&self) -> Arc<dyn PasswordHasher> {
        Arc::clone(
            &self
                .passwords
                .as_ref()
                .expect("No part of the application that hashes passwords has been stood up.")
                .0,
        )
    }

    /// The keyed hash of `address` an account is found by.
    ///
    /// # Panics
    ///
    /// Where `address` is not an email address, or no part of the application has been stood up.
    pub fn hash(&self, address: &str) -> String {
        self.keeping()
            .hash(&EmailAddress::new(address).expect("an email address"))
    }

    /// Keeps what `account` recorded, as a command would, and notes it among the accounts kept. A
    /// refusal is kept for the scenario rather than failing the step.
    ///
    /// # Panics
    ///
    /// Where no part of the application has been stood up, or `registered_at` is not an email
    /// address.
    pub async fn keep(&mut self, mut account: Account, registered_at: Option<&str>) {
        let id = account.id().clone();
        let outcome = self
            .keeping()
            .append(&id, account.expected_version(), account.recorded())
            .await;
        match outcome {
            Ok(()) => {
                let _kept = account.hand_over();
                self.failure = None;
                if !self.kept.contains(&id) {
                    self.kept.push(id.clone());
                    if let Some(address) = registered_at {
                        let comparable = EmailAddress::new(address)
                            .expect("an email address")
                            .comparable();
                        match self
                            .registered_at
                            .iter_mut()
                            .find(|(at, _)| *at == comparable)
                        {
                            Some((_, ids)) => ids.push(id.clone()),
                            None => self.registered_at.push((comparable, vec![id.clone()])),
                        }
                    }
                }
            }
            Err(failure) => self.failure = Some(code_of(&failure)),
        }
        self.account = Some(account);
    }

    /// Keeps what `account` recorded, leaving the account the scenario is doing things to as it
    /// was.
    ///
    /// # Panics
    ///
    /// Where no part of the application has been stood up.
    pub async fn keep_aside(&mut self, account: Account) {
        let in_hand = self.account.take();
        self.keep(account, None).await;
        self.account = in_hand;
    }

    /// Registers the account `id` at `address`, at the scenario's moment, and keeps it.
    ///
    /// # Panics
    ///
    /// Where `address` is not an email address, or no part of the application has been stood up.
    /// Otherwise never in practice: only where `Account::register` does, and it says why it does
    /// not.
    pub async fn register(&mut self, address: &str, id: AccountId) {
        let at = self.moment();
        let account = Account::register(
            id,
            &EmailAddress::new(address).expect("an email address"),
            &self.hash(address),
            at,
        );
        self.keep(account, Some(address)).await;
    }

    /// The account the scenario is doing things to, read back afresh, as a command would load it.
    ///
    /// # Panics
    ///
    /// Where no account has been registered, no part of the application has been stood up, or the
    /// account cannot be read back.
    pub async fn the_account(&mut self) -> Account {
        let id = self
            .account
            .as_ref()
            .expect("No account has been registered.")
            .id()
            .clone();
        self.read_back(&id).await.expect("read back")
    }

    /// The account `id`, as a command would load it.
    ///
    /// # Panics
    ///
    /// Where no part of the application has been stood up.
    pub async fn read_back(&self, id: &AccountId) -> Result<Account, Failure> {
        self.keeping().read_back(id).await
    }

    /// The account the scenario is doing things to, changed by `change`, and kept.
    ///
    /// # Panics
    ///
    /// As `the_account` does: where no account has been registered, no part of the application has
    /// been stood up, or the account cannot be read back.
    pub async fn change(&mut self, change: impl FnOnce(&mut Account, ReadOnlyDate)) {
        let mut account = self.the_account().await;
        change(&mut account, self.moment());
        self.keep(account, None).await;
    }

    /// Every account registered at `address`, in the order they were kept.
    ///
    /// # Panics
    ///
    /// Where `address` is not an email address.
    pub fn registered_for(&self, address: &str) -> Vec<AccountId> {
        let comparable = EmailAddress::new(address)
            .expect("an email address")
            .comparable();
        self.registered_at
            .iter()
            .find(|(at, _)| *at == comparable)
            .map_or_else(Vec::new, |(_, ids)| ids.clone())
    }

    /// Makes the account last registered at `address`, read back afresh, the one the scenario is
    /// doing things to.
    ///
    /// # Panics
    ///
    /// Where `address` is not an email address, no account was registered at it, no part of the
    /// application has been stood up, or the account cannot be read back.
    pub async fn the_account_for(&mut self, address: &str) {
        let id = self
            .registered_for(address)
            .last()
            .cloned()
            .unwrap_or_else(|| panic!("No account was registered for {address}."));
        let account = self.read_back(&id).await.expect("read back");
        self.account = Some(account);
    }

    /// The account found at `address`, in any case, read back.
    ///
    /// # Panics
    ///
    /// Where `address` is not an email address, no part of the application has been stood up,
    /// looking for the account fails, or the account found cannot be read back.
    pub async fn account_at(&self, address: &str) -> Option<Account> {
        let address = EmailAddress::new(address).expect("an email address");
        let id = self.keeping().find(&address).await?;
        Some(self.read_back(&id).await.expect("read back"))
    }

    /// The account found at `address`, in any case, read back.
    ///
    /// # Panics
    ///
    /// Where there is no account at `address`, or as `account_at` does: where `address` is not an
    /// email address, no part of the application has been stood up, looking fails, or the account
    /// cannot be read back.
    pub async fn the_account_at(&self, address: &str) -> Account {
        self.account_at(address)
            .await
            .unwrap_or_else(|| panic!("There is no account for {address}."))
    }

    /// Kept for the scenario to look at: the answer, or the code it was refused with and the rules
    /// it broke.
    pub fn answered_or_refused<T>(&mut self, outcome: Result<T, Failure>) -> Option<T> {
        self.broken = Vec::new();
        self.rules_checked = 0;
        match outcome {
            Ok(answer) => {
                self.failure = None;
                Some(answer)
            }
            Err(failure) => {
                if let Some(broken) =
                    croquetscores_application::mediator::validation_behaviour::broken_by(&failure)
                {
                    self.broken = broken.to_vec();
                }
                self.failure = Some(code_of(&failure));
                None
            }
        }
    }

    /// Every email queued, given up or not, in the order it was queued.
    ///
    /// # Panics
    ///
    /// Where no part of the application has been stood up, or reading the queue fails.
    pub async fn emails(&self) -> Vec<SeenEmail> {
        self.keeping().emails().await
    }

    /// The name and what was kept of each of the account's events, as they are kept.
    ///
    /// # Panics
    ///
    /// Where no part of the application has been stood up, or reading the events fails.
    pub async fn events_of(&self, id: &AccountId) -> Vec<(String, Value)> {
        self.keeping().kept_events(id).await
    }
}
