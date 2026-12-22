//! Links that carry what a page needs to act on, signed so that nobody can make one the site did not.

use croquetscores_domain::accounts::account::AccountId;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::tournaments::value_objects::website::Website;

use crate::mediator::failure::Failure;

/// What a link is for, which says which page it opens.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LinkPurpose {
    /// Confirming an account's email address.
    ConfirmEmailAddress,
    /// Setting a new password.
    SetNewPassword,
    /// Confirming that an account is to be forgotten.
    ConfirmForgetting,
    /// Changing an account's email address.
    ChangeEmailAddress,
}

impl LinkPurpose {
    /// Every purpose there is.
    pub const ALL: [Self; 4] = [
        Self::ConfirmEmailAddress,
        Self::SetNewPassword,
        Self::ConfirmForgetting,
        Self::ChangeEmailAddress,
    ];

    /// The purpose as it is written into a link.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::ConfirmEmailAddress => "confirm-email-address",
            Self::SetNewPassword => "set-new-password",
            Self::ConfirmForgetting => "confirm-forgetting",
            Self::ChangeEmailAddress => "change-email-address",
        }
    }
}

/// What a link carries.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LinkCarried {
    /// What it is for.
    pub purpose: LinkPurpose,
    /// The account it is for.
    pub account: AccountId,
    /// When it stops working.
    pub works_until: ReadOnlyDate,
    /// What it refers to, where its purpose needs that.
    pub reference: Option<String>,
}

/// What makes and reads links.
pub trait Links: Send + Sync + 'static {
    /// A link to the page for `purpose` on `website`, for `account`, working until `until`.
    ///
    /// # Errors
    ///
    /// A reference that is not letters, digits and hyphens, which is a mistake in whatever asked.
    ///
    /// # Panics
    ///
    /// An implementation may, and says when.
    fn make(
        &self,
        website: Website,
        purpose: LinkPurpose,
        account: &AccountId,
        until: ReadOnlyDate,
        reference: Option<&str>,
    ) -> Result<String, Failure>;

    /// What `link` carries, or nothing where the site did not make it.
    ///
    /// # Panics
    ///
    /// An implementation may, and says when.
    fn read(&self, link: &str) -> Option<LinkCarried>;
}
