//! An account, in `accounts/account.rs`: what an account is, read.

use super::super::asker::Asker;
use super::super::value_objects::email_address::EmailAddress;
use super::super::value_objects::person_name::PersonName;
use super::super::value_objects::role::Role;
use crate::accounts::account::ApiKeyOfAccount;
use crate::read_only_date::ReadOnlyDate;

use super::Account;

impl Account {
    /// Where the account is reached.
    ///
    /// # Panics
    ///
    /// Only where the account was made by none of `register`, `bring_over` and `from_stream`,
    /// which is not a way to make one: it is registered or brought over, or rebuilt from a stream
    /// that began so.
    #[must_use]
    pub fn email_address(&self) -> &EmailAddress {
        self.state().email_address.as_ref().expect(Self::REGISTERED)
    }

    /// What the account is called, or nothing until it is confirmed.
    #[must_use]
    pub fn name(&self) -> Option<&PersonName> {
        self.state().name.as_ref()
    }

    /// The hash of the password the account is signed in with, or nothing until it has one.
    /// Nothing rather than an empty string, so that whatever checks a password has to decide what
    /// an account without one means.
    #[must_use]
    pub fn password_hash(&self) -> Option<&str> {
        self.state().password_hash.as_deref()
    }

    /// When the account was registered here, or nothing for one brought over by the import,
    /// whose own beginning that site's export does not give: the moment it was brought over would
    /// make a long-standing member look new.
    #[must_use]
    pub fn registered_at(&self) -> Option<ReadOnlyDate> {
        self.state().registered_at
    }

    /// When somebody last chose the account's password, or nothing if nobody has. A link that
    /// sets a password is judged against it: one made before the password was last chosen has
    /// been spent.
    #[must_use]
    pub fn password_set_at(&self) -> Option<ReadOnlyDate> {
        self.state().password_set_at
    }

    /// When the account last moved to another address, or nothing if it never has: so that a link
    /// sent to the address it moved from, made before then, can be known to have been sent
    /// somewhere the account no longer is.
    #[must_use]
    pub fn moved_at(&self) -> Option<ReadOnlyDate> {
        self.state().moved_at
    }

    /// The keys the account has made, in the order it made them, revoked ones among them. None
    /// once it is forgotten.
    #[must_use]
    pub fn api_keys(&self) -> &[ApiKeyOfAccount] {
        &self.state().api_keys
    }

    /// Whether its email address has been shown to be somebody's.
    #[must_use]
    pub fn confirmed(&self) -> bool {
        self.state().confirmed
    }

    /// The subject of the Google account linked to it, where one is.
    #[must_use]
    pub fn google_subject(&self) -> Option<&str> {
        self.state().google_subject.as_deref()
    }

    /// Whether it has been forgotten, for good.
    #[must_use]
    pub fn forgotten(&self) -> bool {
        self.state().forgotten
    }

    /// The address moving the account to was asked for as `reference`, or nothing where no such
    /// move is waiting: never asked for, or spent by a move made since.
    #[must_use]
    pub fn move_asked_for(&self, reference: &str) -> Option<&EmailAddress> {
        self.state()
            .moves_asked
            .iter()
            .find(|(known, _)| known == reference)
            .map(|(_, address)| address)
    }

    /// Whether it holds the Administrator role.
    #[must_use]
    pub fn is_administrator(&self) -> bool {
        self.state().roles.contains(&Role::Administrator)
    }

    /// The codes of the sports whose rankings it looks after, one for each World Ranking Officer
    /// role it holds: none where it holds no such role.
    #[must_use]
    pub fn world_ranking_sports(&self) -> Vec<&'static str> {
        self.state()
            .roles
            .iter()
            .filter_map(|role| role.sport_of_world_ranking_officer())
            .collect()
    }

    /// The account as it asks for something: known to be an administrator while it holds the
    /// Administrator role, a world ranking officer, of the sports it holds the role for, while it
    /// holds one alone, since an administrator may do all a world ranking officer may, and
    /// otherwise by its id alone. A forgotten account holds no role, so asks as its id.
    #[must_use]
    pub fn asker(&self) -> Asker {
        let account = self.id().clone();
        if self.is_administrator() {
            return Asker::Administrator(account);
        }
        let sports = self.world_ranking_sports();
        if sports.is_empty() {
            Asker::Account(account)
        } else {
            Asker::WorldRankingOfficer {
                account,
                sports: sports.into_iter().map(str::to_owned).collect(),
            }
        }
    }
}
