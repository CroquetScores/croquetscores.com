//! Who manages a tournament and who scores for it, and what each may do.

use super::Tournament;
use super::error::TournamentError;
use crate::accounts::account::AccountId;
use crate::accounts::asker::Asker;
use crate::events::{Event, ManagerAdded, ManagerRemoved, ScorerAdded, ScorerRemoved};
use crate::read_only_date::ReadOnlyDate;

impl Tournament {
    /// Its managers, in the order they were made, the one who created it first.
    #[must_use]
    pub fn managers(&self) -> &[AccountId] {
        &self.state().managers
    }

    /// Its scorers, in the order they were made.
    #[must_use]
    pub fn scorers(&self) -> &[AccountId] {
        &self.state().scorers
    }

    /// Whether `account` is one of its managers.
    #[must_use]
    pub fn manages(&self, account: &AccountId) -> bool {
        self.state().managers.contains(account)
    }

    /// Whether `account` is one of its scorers.
    #[must_use]
    pub fn scores(&self, account: &AccountId) -> bool {
        self.state().scorers.contains(account)
    }

    /// Whether `by` may do what a manager may: one of its managers, or an account asking as an
    /// administrator, which may do it to every tournament. Kept apart from `manages`, which
    /// says who the managers are: an administrator let through is not one, so is never counted
    /// among them, nor as the manager a tournament must keep.
    #[must_use]
    pub fn may_manage(&self, by: &Asker) -> bool {
        self.manages(by.account()) || by.is_administrator()
    }

    /// Whether `by` may write to its managers, and so read who they are: an account asking as an
    /// administrator, or as a world ranking officer of a sport ranked across the world that it
    /// holds the role for, as for its players' world ranking names. Whether it may also be one of
    /// the managers is `may_manage`'s; this lets an officer see them, and change none.
    ///
    /// # Panics
    ///
    /// Never in practice: a tournament is made by creating it or rebuilt from a stream that did.
    #[must_use]
    pub fn may_write_to_managers(&self, by: &Asker) -> bool {
        by.is_administrator()
            || (self.sport().has_world_rankings() && by.looks_after(self.sport().code()))
    }

    /// That `account` is a manager of the tournament. A scorer made one is no longer a scorer,
    /// since a manager can do everything a scorer can. Making a manager of a manager records
    /// nothing.
    ///
    /// # Errors
    ///
    /// `Tournament.NotAManager` unless `by` may manage it, and `Tournament.Archived` once it is
    /// archived.
    ///
    /// # Panics
    ///
    /// Never in practice: what is recorded is what a tournament can apply.
    pub fn add_manager(
        &mut self,
        account: &AccountId,
        by: &Asker,
        at: ReadOnlyDate,
    ) -> Result<(), TournamentError> {
        self.refuse_unless_manager(by)?;
        self.refuse_once_archived()?;
        if self.manages(account) {
            return Ok(());
        }
        self.record(Event::ManagerAdded(ManagerAdded {
            created_by: by.account().to_string(),
            occurred_at: at.to_iso_string(),
            account: account.to_string(),
        }));
        Ok(())
    }

    /// That `account` no longer manages the tournament. A tournament always has a manager,
    /// since nobody else can change it, so the last is refused. Taking off an account that does
    /// not manage records nothing.
    ///
    /// # Errors
    ///
    /// As `add_manager`, and `Tournament.LastManager` for the last.
    ///
    /// # Panics
    ///
    /// Never in practice: what is recorded is what a tournament can apply.
    pub fn remove_manager(
        &mut self,
        account: &AccountId,
        by: &Asker,
        at: ReadOnlyDate,
    ) -> Result<(), TournamentError> {
        self.refuse_unless_manager(by)?;
        self.refuse_once_archived()?;
        if !self.manages(account) {
            return Ok(());
        }
        if self.managers().len() == 1 {
            return Err(TournamentError::LastManager);
        }
        self.record(Event::ManagerRemoved(ManagerRemoved {
            created_by: by.account().to_string(),
            occurred_at: at.to_iso_string(),
            account: account.to_string(),
        }));
        Ok(())
    }

    /// That `account` is a scorer of the tournament. A manager is refused: they can already do
    /// everything a scorer can, and one who wants to do less is taken off the managers first.
    /// Making a scorer of a scorer records nothing.
    ///
    /// # Errors
    ///
    /// As `add_manager`, and `Tournament.AlreadyAManager` for a manager.
    ///
    /// # Panics
    ///
    /// Never in practice: what is recorded is what a tournament can apply.
    pub fn add_scorer(
        &mut self,
        account: &AccountId,
        by: &Asker,
        at: ReadOnlyDate,
    ) -> Result<(), TournamentError> {
        self.refuse_unless_manager(by)?;
        self.refuse_once_archived()?;
        if self.manages(account) {
            return Err(TournamentError::AlreadyAManager);
        }
        if self.scores(account) {
            return Ok(());
        }
        self.record(Event::ScorerAdded(ScorerAdded {
            created_by: by.account().to_string(),
            occurred_at: at.to_iso_string(),
            account: account.to_string(),
        }));
        Ok(())
    }

    /// That `account` no longer scores the tournament. Taking off an account that does not
    /// score records nothing.
    ///
    /// # Errors
    ///
    /// As `add_manager`.
    ///
    /// # Panics
    ///
    /// Never in practice: what is recorded is what a tournament can apply.
    pub fn remove_scorer(
        &mut self,
        account: &AccountId,
        by: &Asker,
        at: ReadOnlyDate,
    ) -> Result<(), TournamentError> {
        self.refuse_unless_manager(by)?;
        self.refuse_once_archived()?;
        if !self.scores(account) {
            return Ok(());
        }
        self.record(Event::ScorerRemoved(ScorerRemoved {
            created_by: by.account().to_string(),
            occurred_at: at.to_iso_string(),
            account: account.to_string(),
        }));
        Ok(())
    }

    /// Refused unless `by` may write its notes: add one, edit one or delete one. Only its
    /// managers may, and not once it is archived. It records nothing, since a note is kept in a
    /// stream of its own, so that a long one is not read on every page of the tournament;
    /// whatever writes a note asks this first.
    ///
    /// # Errors
    ///
    /// `Tournament.NotAManager` unless `by` may manage it, and `Tournament.Archived` once it is
    /// archived.
    pub fn allow_writing_manager_notes(&self, by: &Asker) -> Result<(), TournamentError> {
        self.refuse_unless_manager(by)?;
        self.refuse_once_archived()
    }

    /// Refused unless commentary may be written on it: a commentary started, its title changed,
    /// or a comment added, edited or deleted. Any account may, since commentary is anybody's to
    /// write and not a change only a manager may make, but not once it is archived. It records
    /// nothing, since a commentary is kept in a stream of its own; whatever writes commentary
    /// asks this first.
    ///
    /// # Errors
    ///
    /// `Tournament.Archived` once it is archived.
    pub fn allow_writing_commentary(&self) -> Result<(), TournamentError> {
        self.refuse_once_archived()
    }
}
