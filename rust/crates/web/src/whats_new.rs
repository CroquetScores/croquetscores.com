//! Telling a reader there is something new to read. There are two pages of what's new in the
//! help, one for everybody and one for the people who run tournaments, and each is announced by
//! an alert on the page its readers start from.
//!
//! Only which pages of the help are the pages of what's new is here so far, which is what the
//! search of the help needs to leave them out (`help_pages_to_search.rs`). The alerts themselves,
//! what a reader is shown and what they have said kept in cookies, come with what shows them.

/// Which of the two pages of what's new, and so which alert announces it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AlertKind {
    /// What is new for everybody.
    Public,
    /// What is new for the people who run tournaments.
    Admin,
}

impl AlertKind {
    /// Every kind of alert.
    pub const ALL: [Self; 2] = [Self::Public, Self::Admin];

    /// Where the page of what's new for this alert is among the help's, as the help's address for
    /// it names it.
    pub fn page(self) -> &'static str {
        match self {
            Self::Public => "whats-new",
            Self::Admin => "admin/whats-new",
        }
    }
}

/// Which alert a page of the help is the page of, if it is one.
pub fn alert_kind_of_page(name: &str) -> Option<AlertKind> {
    AlertKind::ALL.into_iter().find(|kind| kind.page() == name)
}
