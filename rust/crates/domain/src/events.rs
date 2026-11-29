//! The kinds of event the site keeps, and the names they are kept under.
//!
//! A name is kept for good: it is what the events table holds in its `name`
//! column, so each is written here exactly as the TypeScript site's registry
//! names it, `-v2` and all, and nothing here renames, merges or tidies one.

/// Why an event could not be read. Named by a code, as the TypeScript site's
/// registry names its refusals, because the code is the contract and a
/// sentence is for whoever reads a log.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReadError {
    /// Nothing was kept under this name. Refused, and never passed through as
    /// though it were some other kind, since an event read as something it was
    /// not is worse than none.
    UnknownName(String),
}

impl ReadError {
    /// The code of the refusal, which is the same text the TypeScript site uses.
    #[must_use]
    pub fn code(&self) -> &'static str {
        match self {
            Self::UnknownName(_) => "EventRegistry.UnknownName",
        }
    }
}

macro_rules! kinds {
    ($($kind:ident => $name:literal,)+) => {
        /// A kind of event: one for each name the TypeScript site's registry knows.
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub enum Kind {
            $($kind,)+
        }

        impl Kind {
            /// Every kind there is, in the order the TypeScript registry names them.
            pub const ALL: &'static [Kind] = &[$(Kind::$kind,)+];

            /// The name events of this kind are kept under.
            #[must_use]
            pub fn name(self) -> &'static str {
                match self {
                    $(Kind::$kind => $name,)+
                }
            }

            /// The kind kept under `name`, which has to be the name whole and
            /// exactly: a name is compared as it was written, with no change of
            /// case and no allowance for a version the site never wrote.
            ///
            /// # Errors
            ///
            /// `EventRegistry.UnknownName` when nothing was kept under it.
            pub fn from_name(name: &str) -> Result<Kind, ReadError> {
                match name {
                    $($name => Ok(Kind::$kind),)+
                    _ => Err(ReadError::UnknownName(name.to_owned())),
                }
            }
        }
    };
}

kinds! {
    AccountRegistered => "account-registered",
    AccountBroughtOver => "account-brought-over",
    EmailAddressConfirmed => "account-email-address-confirmed",
    EmailAddressChangeAsked => "account-email-address-change-asked",
    EmailAddressChanged => "account-email-address-changed",
    NameChanged => "account-name-changed",
    SignedIn => "account-signed-in",
    PasswordHashedAgain => "account-password-hashed-again",
    PasswordSet => "account-password-set",
    GoogleAccountLinked => "account-google-account-linked",
    AccountForgotten => "account-forgotten",
    RoleAdded => "account-role-added",
    ApiKeyCreated => "account-api-key-created",
    ApiKeyRevoked => "account-api-key-revoked",
    ApiKeyLimitsChanged => "account-api-key-limits-changed",
    RoleRemoved => "account-role-removed",
    TournamentCreated => "tournament-created",
    TournamentUpdated => "tournament-updated",
    TournamentArchived => "tournament-archived",
    TournamentRestored => "tournament-restored",
    TournamentPlayerAdded => "tournament-player-added",
    TournamentPlayerUpdated => "tournament-player-updated",
    TournamentPlayerArchived => "tournament-player-archived",
    TournamentPlayerMoved => "tournament-player-moved",
    TournamentPlayersSpacedOut => "tournament-players-spaced-out",
    TournamentPlayerRestored => "tournament-player-restored",
    BlockAdded => "tournament-block-added",
    BlockUpdated => "tournament-block-updated",
    KnockoutAdded => "tournament-knockout-added",
    KnockoutUpdated => "tournament-knockout-updated",
    SwissAdded => "tournament-swiss-added",
    SwissUpdated => "tournament-swiss-updated",
    ManagerAdded => "tournament-manager-added",
    ManagerRemoved => "tournament-manager-removed",
    ScorerAdded => "tournament-scorer-added",
    ScorerRemoved => "tournament-scorer-removed",
    CompetitionArchived => "tournament-competition-archived",
    CompetitionRestored => "tournament-competition-restored",
    CompetitionMoved => "tournament-competition-moved",
    CompetitionsSpacedOut => "tournament-competitions-spaced-out",
    TeamAdded => "tournament-team-added",
    TeamUpdated => "tournament-team-updated",
    TeamArchived => "tournament-team-archived",
    TeamRestored => "tournament-team-restored",
    TeamMoved => "tournament-team-moved",
    TeamsSpacedOut => "tournament-teams-spaced-out",
    TeamPlayerAdded => "tournament-team-player-added",
    TeamPlayerUpdated => "tournament-team-player-updated",
    TeamPlayerArchived => "tournament-team-player-archived",
    TeamPlayerRestored => "tournament-team-player-restored",
    TeamPlayerMoved => "tournament-team-player-moved",
    TeamPlayersSpacedOut => "tournament-team-players-spaced-out",
    TestAdded => "tournament-test-added",
    TestUpdated => "tournament-test-updated",
    CompetitionPlayerEntered => "competition-player-entered",
    CompetitionPlayerMoved => "competition-player-moved",
    CompetitionPlayersSpacedOut => "competition-players-spaced-out",
    CompetitionPlayerWithdrawn => "competition-player-withdrawn",
    CompetitionPlayerWithdrawalReversed => "competition-player-withdrawal-reversed",
    CompetitionPlayerCarryForwardChanged => "competition-player-carry-forward-changed",
    CompetitionPlayerRemoved => "competition-player-removed",
    CompetitionByeMoved => "competition-bye-moved",
    CompetitionByeRemoved => "competition-bye-removed",
    CompetitionGameAdded => "competition-game-added",
    CompetitionGameArchived => "competition-game-archived",
    CompetitionGameMoved => "competition-game-moved",
    CompetitionGameRestored => "competition-game-restored",
    CompetitionGameWithdrawn => "competition-game-withdrawn",
    CompetitionGameWithdrawalReversed => "competition-game-withdrawal-reversed",
    CompetitionGameCorrected => "competition-game-corrected",
    CommentaryStarted => "commentary-started",
    CommentaryTitleChanged => "commentary-title-changed",
    CommentaryCommentAdded => "commentary-comment-added",
    CommentaryCommentEdited => "commentary-comment-edited",
    CommentaryCommentDeleted => "commentary-comment-deleted",
    ManagerNoteAdded => "manager-note-added",
    ManagerNoteEdited => "manager-note-edited",
    ManagerNoteDeleted => "manager-note-deleted",
}
