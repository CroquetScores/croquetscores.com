//! The kinds of event the site keeps, the names they are kept under, and what
//! each says.
//!
//! A name is kept for good: it is what the events table holds in its `name`
//! column, so each is written here exactly, `-v2` and all, and nothing here
//! renames, merges or tidies one.
//!
//! What an event says is kept in the `data` column as JSON, and an event read
//! from it is written back as the same JSON, or is refused: what the kind has
//! no field for is not dropped quietly, since an event written back without it
//! would no longer say what it was kept saying. The fields of each kind are the
//! ones its events have always been kept with, and nothing here adds, renames
//! or drops one.

use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};
use serde_json::Value;

mod fields;

pub use fields::Maybe;
use fields::{account, direction, moment, present, present_account, role, tie_break};

/// A number as it was kept, with the digits it was kept with: `1` and `1.0` are
/// different numbers here as they are in the table.
pub use serde_json::Number;

/// Why an event could not be read. Named by a code, because the code is the
/// contract and a sentence is for whoever reads a log.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReadError {
    /// Nothing was kept under this name. Refused, and never passed through as
    /// though it were some other kind, since an event read as something it was
    /// not is worse than none.
    UnknownName(String),
    /// The name is known and what was kept under it is not that kind of event:
    /// not an object, or with a field it cannot do without missing or not what
    /// it should be, or with `null` where the field can only be left out.
    Unreadable {
        /// The kind it was kept as.
        kind: Kind,
        /// What was wrong with it, for whoever reads a log.
        reason: String,
    },
    /// What was kept says a key the kind has no field for. This refuses it, since
    /// a key nobody told the site about means the site is missing something, and
    /// writing the event back would lose it.
    ///
    /// Production does not refuse one: it reads with `Event::from_stored_leniently`,
    /// which gives the keys back to be logged, so that one such event does not make
    /// everything built from it unreadable (`events.feature`).
    UnknownKey {
        /// The kind it was kept as.
        kind: Kind,
        /// The first such key, by name.
        key: String,
    },
}

impl ReadError {
    /// The code of the refusal.
    #[must_use]
    pub fn code(&self) -> &'static str {
        match self {
            Self::UnknownName(_) => "EventRegistry.UnknownName",
            Self::Unreadable { .. } => "EventRegistry.Unreadable",
            Self::UnknownKey { .. } => "EventRegistry.UnknownKey",
        }
    }
}

impl fmt::Display for ReadError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.code())
    }
}

impl std::error::Error for ReadError {}

// What an event's `Debug` leaves out: what is a person's own in an account's events (as
// forgetting an account rewrites it), the hashes that stand for a password, a key or an
// address, the reference a link to move an address carries, and an anonymising's comment, which
// names the person who asked, so that nothing personal or secret reaches whatever an event is
// written out to.
fn withheld(kind: &str, field: &str) -> bool {
    (kind == "players-anonymised" && field == "comment")
        || kind.starts_with("account-")
            && matches!(
                field,
                "email_address"
                    | "email_address_hash"
                    | "name"
                    | "password_hash"
                    | "subject"
                    | "key_hash"
                    | "label"
                    | "reference"
            )
}

/// The struct for one kind of event, built a field at a time so that each can
/// say how it is read and written by its kind of field, which a derive cannot
/// be told from a name alone. Every event says who caused it and when.
// The kinds of field a kind of event can name, each of which decides what is
// accepted:
//
//   text            text()                       a text
//   number          number(), whole()            a number, whole or not
//   yes_no          yesOrNo()                    true or false
//   texts           texts()                      a list of texts
//   numbers         numbers()                    a list of numbers
//   optional_text   optionalText()               a text, or left out, never null
//   optional_number optionalNumber()             a number, or left out, never null
//   optional_yes_no advantage(), levelTestsDrawn a yes or no, or left out, never null
//   maybe_number    maximumHoops()               a number, null, or left out
//   role            role()                       one of the roles
//   tie_break       tieBreakCode()               one of the tie breaks
//   direction       the check in competition-game-moved: up or down
//
// A field given the wrong one changes what is accepted, which the scenarios of
// events.feature catch for every field that can be left out and for each kind
// of field that cannot.
macro_rules! event_struct {
    ($kind:ident $name:literal { $($creator:tt)* } [$($done:tt)*]) => {
        #[doc = concat!("What is kept as `", $name, "`.")]
        #[derive(Clone, PartialEq, Serialize, Deserialize)]
        #[serde(rename_all = "camelCase")]
        pub struct $kind {
            $($creator)*
            /// When it happened, as it was kept.
            #[serde(deserialize_with = "moment")]
            pub occurred_at: String,
            $($done)*
        }
    };
    ($kind:ident $name:literal $creator:tt [$($done:tt)*] $field:ident: text, $($rest:tt)*) => {
        event_struct!($kind $name $creator [$($done)*
            #[doc = concat!("Its `", stringify!($field), "`, as it was kept.")]
            pub $field: String,] $($rest)*);
    };
    ($kind:ident $name:literal $creator:tt [$($done:tt)*] $field:ident: role, $($rest:tt)*) => {
        event_struct!($kind $name $creator [$($done)*
            #[serde(deserialize_with = "role")]
            #[doc = concat!("Its `", stringify!($field), "`, as it was kept.")]
            pub $field: String,] $($rest)*);
    };
    ($kind:ident $name:literal $creator:tt [$($done:tt)*] $field:ident: tie_break, $($rest:tt)*) => {
        event_struct!($kind $name $creator [$($done)*
            #[serde(deserialize_with = "tie_break")]
            #[doc = concat!("Its `", stringify!($field), "`, as it was kept.")]
            pub $field: String,] $($rest)*);
    };
    ($kind:ident $name:literal $creator:tt [$($done:tt)*] $field:ident: direction, $($rest:tt)*) => {
        event_struct!($kind $name $creator [$($done)*
            #[serde(deserialize_with = "direction")]
            #[doc = concat!("Its `", stringify!($field), "`, as it was kept.")]
            pub $field: String,] $($rest)*);
    };
    ($kind:ident $name:literal $creator:tt [$($done:tt)*] $field:ident: number, $($rest:tt)*) => {
        event_struct!($kind $name $creator [$($done)*
            #[doc = concat!("Its `", stringify!($field), "`, as it was kept.")]
            pub $field: Number,] $($rest)*);
    };
    ($kind:ident $name:literal $creator:tt [$($done:tt)*] $field:ident: yes_no, $($rest:tt)*) => {
        event_struct!($kind $name $creator [$($done)*
            #[doc = concat!("Its `", stringify!($field), "`, as it was kept.")]
            pub $field: bool,] $($rest)*);
    };
    ($kind:ident $name:literal $creator:tt [$($done:tt)*] $field:ident: texts, $($rest:tt)*) => {
        event_struct!($kind $name $creator [$($done)*
            #[doc = concat!("Its `", stringify!($field), "`, as it was kept.")]
            pub $field: Vec<String>,] $($rest)*);
    };
    ($kind:ident $name:literal $creator:tt [$($done:tt)*] $field:ident: numbers, $($rest:tt)*) => {
        event_struct!($kind $name $creator [$($done)*
            #[doc = concat!("Its `", stringify!($field), "`, as it was kept.")]
            pub $field: Vec<Number>,] $($rest)*);
    };
    ($kind:ident $name:literal $creator:tt [$($done:tt)*] $field:ident: optional_text, $($rest:tt)*) => {
        event_struct!($kind $name $creator [$($done)*
            #[serde(default, deserialize_with = "present", skip_serializing_if = "Option::is_none")]
            #[doc = concat!("Its `", stringify!($field), "`, as it was kept.")]
            pub $field: Option<String>,] $($rest)*);
    };
    ($kind:ident $name:literal $creator:tt [$($done:tt)*] $field:ident: optional_number, $($rest:tt)*) => {
        event_struct!($kind $name $creator [$($done)*
            #[serde(default, deserialize_with = "present", skip_serializing_if = "Option::is_none")]
            #[doc = concat!("Its `", stringify!($field), "`, as it was kept.")]
            pub $field: Option<Number>,] $($rest)*);
    };
    ($kind:ident $name:literal $creator:tt [$($done:tt)*] $field:ident: optional_yes_no, $($rest:tt)*) => {
        event_struct!($kind $name $creator [$($done)*
            #[serde(default, deserialize_with = "present", skip_serializing_if = "Option::is_none")]
            #[doc = concat!("Its `", stringify!($field), "`, as it was kept.")]
            pub $field: Option<bool>,] $($rest)*);
    };
    ($kind:ident $name:literal $creator:tt [$($done:tt)*] $field:ident: maybe_number, $($rest:tt)*) => {
        event_struct!($kind $name $creator [$($done)*
            #[serde(default, skip_serializing_if = "Maybe::is_absent")]
            #[doc = concat!("Its `", stringify!($field), "`, as it was kept.")]
            pub $field: Maybe<Number>,] $($rest)*);
    };
}

// Who caused an event of a kind: an account, which every kind says but those written `caused by
// an account where_one_did`, which leave it out where no account did (`events.feature`).
macro_rules! caused_by {
    ($kind:ident $name:literal () $($fields:tt)*) => {
        event_struct!($kind $name {
            /// The account whose request caused this, as it was kept.
            #[serde(deserialize_with = "account")]
            pub created_by: String,
        } [] $($fields)*);
    };
    ($kind:ident $name:literal (where_one_did) $($fields:tt)*) => {
        event_struct!($kind $name {
            /// The account whose request caused this, as it was kept, or none where nobody asked
            /// for it.
            #[serde(
                default,
                deserialize_with = "present_account",
                skip_serializing_if = "Option::is_none"
            )]
            pub created_by: Option<String>,
        } [] $($fields)*);
    };
}

macro_rules! kinds {
    ($($kind:ident => $name:literal $(caused by an account $caused:ident)? { $($field:ident : $type:ident,)* },)+) => {
        $(caused_by!($kind $name ($($caused)?) $($field: $type,)*);)+

        $(
            impl fmt::Debug for $kind {
                fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                    let mut written = formatter.debug_struct(stringify!($kind));
                    written
                        .field("created_by", &self.created_by)
                        .field("occurred_at", &self.occurred_at);
                    $(
                        if !withheld($name, stringify!($field)) {
                            written.field(stringify!($field), &self.$field);
                        }
                    )*
                    if false $(|| withheld($name, stringify!($field)))* {
                        written.finish_non_exhaustive()
                    } else {
                        written.finish()
                    }
                }
            }
        )+

        /// A kind of event: one for each name events are kept by.
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub enum Kind {
            $(
                #[doc = concat!("Kept as `", $name, "`.")]
                $kind,
            )+
        }

        impl Kind {
            /// Every kind there is, in the order they were first named.
            pub const ALL: &'static [Kind] = &[$(Kind::$kind,)+];

            /// The name events of this kind are kept under.
            #[must_use]
            pub fn name(self) -> &'static str {
                match self {
                    $(Kind::$kind => $name,)+
                }
            }
        }

        impl FromStr for Kind {
            type Err = ReadError;

            /// The kind kept under `name`, which has to be the name whole and
            /// exactly: a name is compared as it was written, with no change of
            /// case and no allowance for a version the site never wrote.
            ///
            /// # Errors
            ///
            /// `EventRegistry.UnknownName` when nothing was kept under it.
            fn from_str(name: &str) -> Result<Kind, ReadError> {
                match name {
                    $($name => Ok(Kind::$kind),)+
                    _ => Err(ReadError::UnknownName(name.to_owned())),
                }
            }
        }

        /// An event of any kind, with what it said.
        #[derive(Debug, Clone, PartialEq)]
        pub enum Event {
            $(
                #[doc = concat!("Kept as `", $name, "`.")]
                $kind($kind),
            )+
        }

        impl Event {
            /// The kind this is.
            #[must_use]
            pub fn kind(&self) -> Kind {
                match self {
                    $(Self::$kind(_) => Kind::$kind,)+
                }
            }

            /// The name this is kept under.
            #[must_use]
            pub fn name(&self) -> &'static str {
                self.kind().name()
            }

            /// The account whose request caused it, as it was kept, or none where nobody asked
            /// for it, which only the kinds that can say so say.
            #[must_use]
            pub fn created_by(&self) -> Option<&str> {
                match self {
                    $(Self::$kind(event) => CausedBy::account(&event.created_by),)+
                }
            }

            /// The event that was kept under `name` as `data`, refused where it
            /// says a key the kind has no field for: the way to read for the
            /// tests, and to check the port against what is kept, since such a
            /// key means the port is missing something. Production reads with
            /// [`Event::from_stored_leniently`].
            ///
            /// # Errors
            ///
            /// `EventRegistry.UnknownName` where nothing was kept under the
            /// name, `EventRegistry.Unreadable` where what was kept is not that
            /// kind of event, and `EventRegistry.UnknownKey` where it says a key
            /// the kind has no field for.
            ///
            /// # Panics
            ///
            /// Never in practice: an event is made of what JSON can say.
            pub fn from_stored(name: &str, data: &Value) -> Result<Event, ReadError> {
                let (event, unknown) = Self::from_stored_leniently(name, data)?;
                match unknown.into_iter().next() {
                    Some(key) => Err(ReadError::UnknownKey {
                        kind: event.kind(),
                        key,
                    }),
                    None => Ok(event),
                }
            }

            /// The event that was kept under `name` as `data`, with the keys it
            /// says that the kind has no field for, in alphabetical order, to be
            /// said in a log. Refusing that event would make everything built from
            /// it unreadable.
            ///
            /// Reading is not writing: a key left out of what [`Event::data`]
            /// gives back loses nothing that was kept, since an event that was
            /// kept is not written again from this. The one place that changes
            /// a kept event is forgetting an account, which rewrites the personal
            /// fields of its events in place; that has to edit the JSON that was
            /// kept and must not go through this type, which would leave out
            /// every key it has no field for.
            ///
            /// # Errors
            ///
            /// `EventRegistry.UnknownName` where nothing was kept under the
            /// name, and `EventRegistry.Unreadable` where what was kept is not
            /// that kind of event.
            ///
            /// # Panics
            ///
            /// Never in practice: an event is made of what JSON can say.
            pub fn from_stored_leniently(
                name: &str,
                data: &Value,
            ) -> Result<(Event, Vec<String>), ReadError> {
                let kind = Kind::from_str(name)?;
                // Asked first: a struct is also read from a list, field by
                // field in the order they are declared, which is not an event.
                if !data.is_object() {
                    return Err(ReadError::Unreadable {
                        kind,
                        reason: "it is not an object".to_owned(),
                    });
                }
                let event = match kind {
                    $(Kind::$kind => $kind::deserialize(data)
                        .map(Event::$kind)
                        .map_err(|failure| ReadError::Unreadable {
                            kind: Kind::$kind,
                            reason: failure.to_string(),
                        })?,)+
                };
                let unknown = event.unknown_keys(data);
                Ok((event, unknown))
            }

            // A key that was kept and is not written back is a key the kind has
            // no field for, since a field that is there is written and one that
            // is left out was not kept. Found by what comes back, and not by
            // serde's own refusal of an unknown field, so that it has a code of
            // its own and does not depend on the wording of serde's message.
            fn unknown_keys(&self, data: &Value) -> Vec<String> {
                let (Some(kept), Value::Object(written)) = (data.as_object(), self.data())
                else {
                    return Vec::new();
                };
                // Put in order here and not left to the map, whose order is the
                // order the JSON was written in when any crate in the workspace
                // asks serde_json to keep it so.
                let mut unknown: Vec<String> = kept
                    .keys()
                    .filter(|key| !written.contains_key(key.as_str()))
                    .cloned()
                    .collect();
                unknown.sort_unstable();
                unknown
            }

            /// What this says, as it is kept in the `data` column.
            ///
            /// # Panics
            ///
            /// Never in practice: an event is text, numbers, yes-or-no and lists
            /// of them under keys that are text, all of which JSON can say.
            #[must_use]
            pub fn data(&self) -> Value {
                match self {
                    $(Self::$kind(said) => serde_json::to_value(said),)+
                }
                .expect("an event is made of what JSON can say")
            }
        }
    };
}

kinds! {
    AccountRegistered => "account-registered" {
        email_address: text,
        email_address_hash: text,
    },
    AccountBroughtOver => "account-brought-over" {
        name: text,
        email_address: text,
        email_address_hash: text,
        password_hash: text,
    },
    EmailAddressConfirmed => "account-email-address-confirmed" {
        name: text,
        password_hash: optional_text,
    },
    EmailAddressChangeAsked => "account-email-address-change-asked" {
        email_address: text,
        reference: text,
    },
    EmailAddressChanged => "account-email-address-changed" {
        email_address: text,
        email_address_hash: text,
    },
    NameChanged => "account-name-changed" {
        name: text,
    },
    SignedIn => "account-signed-in" {
    },
    PasswordHashedAgain => "account-password-hashed-again" {
        password_hash: text,
    },
    PasswordSet => "account-password-set" {
        password_hash: text,
    },
    GoogleAccountLinked => "account-google-account-linked" {
        subject: text,
    },
    AccountForgotten => "account-forgotten" {
    },
    RoleAdded => "account-role-added" {
        role: role,
    },
    ApiKeyCreated => "account-api-key-created" {
        key_id: text,
        key_hash: text,
        label: text,
        scope: text,
        tournament: optional_text,
        per_minute: number,
        per_day: number,
    },
    ApiKeyRevoked => "account-api-key-revoked" {
        key_id: text,
    },
    ApiKeyLimitsChanged => "account-api-key-limits-changed" {
        key_id: text,
        per_minute: number,
        per_day: number,
    },
    RoleRemoved => "account-role-removed" {
        role: role,
    },
    TournamentCreated => "tournament-created" {
        website: text,
        name: text,
        starts: text,
        finishes: text,
        format: text,
        sport: text,
        country: text,
        region: optional_text,
        subtitle: optional_text,
        level_tests_drawn: optional_yes_no,
        national: yes_no,
        international: yes_no,
        address: text,
    },
    TournamentUpdated => "tournament-updated" {
        name: text,
        starts: text,
        finishes: text,
        format: text,
        sport: text,
        country: text,
        region: optional_text,
        subtitle: optional_text,
        level_tests_drawn: optional_yes_no,
        national: yes_no,
        international: yes_no,
        address: text,
    },
    TournamentArchived => "tournament-archived" {
    },
    TournamentRestored => "tournament-restored" {
    },
    TournamentPlayerAdded => "tournament-player-added" {
        player_id: text,
        name: text,
        slug: text,
        representing: optional_text,
        handicap: optional_text,
        flag: optional_text,
        world_ranking_name: optional_text,
        world_ranking_player_id: optional_text,
        order: number,
    },
    TournamentPlayerUpdated => "tournament-player-updated" {
        player_id: text,
        name: text,
        representing: optional_text,
        handicap: optional_text,
        flag: optional_text,
        world_ranking_name: optional_text,
        world_ranking_player_id: optional_text,
    },
    TournamentPlayerArchived => "tournament-player-archived" {
        player_id: text,
        order: number,
    },
    TournamentPlayerMoved => "tournament-player-moved" {
        player_id: text,
        order: number,
    },
    TournamentPlayersSpacedOut => "tournament-players-spaced-out" {
        player_ids: texts,
    },
    TournamentPlayerRestored => "tournament-player-restored" {
        player_id: text,
    },
    BlockAdded => "tournament-block-added" {
        competition_id: text,
        name: text,
        slug: text,
        order: number,
        best_of: number,
        rounds: number,
        handicap: yes_no,
        draws_allowed: yes_no,
        world_rankings: yes_no,
        tie_break: tie_break,
        maximum_hoops: maybe_number,
        advantage: optional_yes_no,
    },
    BlockUpdated => "tournament-block-updated" {
        competition_id: text,
        name: text,
        best_of: number,
        rounds: number,
        handicap: yes_no,
        draws_allowed: yes_no,
        world_rankings: yes_no,
        tie_break: tie_break,
        maximum_hoops: maybe_number,
        advantage: optional_yes_no,
    },
    KnockoutAdded => "tournament-knockout-added" {
        competition_id: text,
        name: text,
        slug: text,
        losers_of_competition_id: optional_text,
        order: number,
        places: number,
        losers_of_round: optional_number,
        handicap: yes_no,
        draws_allowed: yes_no,
        world_rankings: yes_no,
        rounds: numbers,
        maximum_hoops: maybe_number,
        advantage: optional_yes_no,
    },
    KnockoutUpdated => "tournament-knockout-updated" {
        competition_id: text,
        name: text,
        places: number,
        handicap: yes_no,
        draws_allowed: yes_no,
        world_rankings: yes_no,
        rounds: numbers,
        maximum_hoops: maybe_number,
        advantage: optional_yes_no,
    },
    SwissAdded => "tournament-swiss-added" {
        competition_id: text,
        name: text,
        slug: text,
        order: number,
        best_of: number,
        handicap: yes_no,
        draws_allowed: yes_no,
        world_rankings: yes_no,
        maximum_hoops: maybe_number,
        advantage: optional_yes_no,
    },
    SwissUpdated => "tournament-swiss-updated" {
        competition_id: text,
        name: text,
        best_of: number,
        handicap: yes_no,
        draws_allowed: yes_no,
        world_rankings: yes_no,
        maximum_hoops: maybe_number,
        advantage: optional_yes_no,
    },
    CompetitionMadeBlock => "tournament-competition-made-block" {
        competition_id: text,
        name: text,
        best_of: number,
        rounds: number,
        handicap: yes_no,
        draws_allowed: yes_no,
        world_rankings: yes_no,
        tie_break: tie_break,
        maximum_hoops: maybe_number,
        advantage: yes_no,
    },
    CompetitionMadeKnockout => "tournament-competition-made-knockout" {
        competition_id: text,
        name: text,
        places: number,
        handicap: yes_no,
        draws_allowed: yes_no,
        world_rankings: yes_no,
        rounds: numbers,
        maximum_hoops: maybe_number,
        advantage: yes_no,
    },
    CompetitionMadeSwiss => "tournament-competition-made-swiss" {
        competition_id: text,
        name: text,
        best_of: number,
        handicap: yes_no,
        draws_allowed: yes_no,
        world_rankings: yes_no,
        maximum_hoops: maybe_number,
        advantage: yes_no,
    },
    ManagerAdded => "tournament-manager-added" {
        account: text,
    },
    ManagerRemoved => "tournament-manager-removed" {
        account: text,
    },
    ScorerAdded => "tournament-scorer-added" {
        account: text,
    },
    ScorerRemoved => "tournament-scorer-removed" {
        account: text,
    },
    CompetitionArchived => "tournament-competition-archived" {
        competition_id: text,
        name: optional_text,
        order: number,
    },
    CompetitionRestored => "tournament-competition-restored" {
        competition_id: text,
    },
    CompetitionMoved => "tournament-competition-moved" {
        competition_id: text,
        order: number,
    },
    CompetitionsSpacedOut => "tournament-competitions-spaced-out" {
        competition_ids: texts,
    },
    TeamAdded => "tournament-team-added" {
        team_id: text,
        name: text,
        short_name: text,
        slug: text,
        flag: optional_text,
        order: number,
    },
    TeamUpdated => "tournament-team-updated" {
        team_id: text,
        name: text,
        short_name: text,
        flag: optional_text,
    },
    TeamArchived => "tournament-team-archived" {
        team_id: text,
        order: number,
    },
    TeamRestored => "tournament-team-restored" {
        team_id: text,
    },
    TeamMoved => "tournament-team-moved" {
        team_id: text,
        order: number,
    },
    TeamsSpacedOut => "tournament-teams-spaced-out" {
        team_ids: texts,
    },
    TeamPlayerAdded => "tournament-team-player-added" {
        team_id: text,
        player_id: text,
        name: text,
        slug: text,
        world_ranking_name: optional_text,
        world_ranking_player_id: optional_text,
        order: number,
    },
    TeamPlayerUpdated => "tournament-team-player-updated" {
        team_id: text,
        player_id: text,
        name: text,
        world_ranking_name: optional_text,
        world_ranking_player_id: optional_text,
    },
    TeamPlayerArchived => "tournament-team-player-archived" {
        team_id: text,
        player_id: text,
        order: number,
    },
    TeamPlayerRestored => "tournament-team-player-restored" {
        team_id: text,
        player_id: text,
    },
    TeamPlayerMoved => "tournament-team-player-moved" {
        team_id: text,
        player_id: text,
        order: number,
    },
    TeamPlayersSpacedOut => "tournament-team-players-spaced-out" {
        team_id: text,
        player_ids: texts,
    },
    TestAdded => "tournament-test-added" {
        competition_id: text,
        first_team_id: text,
        second_team_id: text,
        slug: text,
        starts: text,
        finishes: text,
        group: optional_text,
        order: number,
        expected_matches: number,
        best_of: number,
        handicap: yes_no,
        draws_allowed: yes_no,
        world_rankings: yes_no,
        maximum_hoops: maybe_number,
        advantage: optional_yes_no,
    },
    TestUpdated => "tournament-test-updated" {
        competition_id: text,
        first_team_id: text,
        second_team_id: text,
        starts: text,
        finishes: text,
        group: optional_text,
        expected_matches: number,
        best_of: number,
        handicap: yes_no,
        draws_allowed: yes_no,
        world_rankings: yes_no,
        maximum_hoops: maybe_number,
        advantage: optional_yes_no,
    },
    CompetitionPlayerEntered => "competition-player-entered" {
        player_id: text,
        tournament_player_id: text,
        order: number,
    },
    CompetitionPlayerMoved => "competition-player-moved" {
        player_id: text,
        order: number,
    },
    CompetitionPlayersSpacedOut => "competition-players-spaced-out" {
        player_ids: texts,
    },
    CompetitionPlayerWithdrawn => "competition-player-withdrawn" {
        player_id: text,
        order: number,
    },
    CompetitionPlayerWithdrawalReversed => "competition-player-withdrawal-reversed" {
        player_id: text,
    },
    CompetitionPlayerCarryForwardChanged => "competition-player-carry-forward-changed" {
        player_id: text,
        match_wins: optional_number,
        match_losses: optional_number,
        game_wins: optional_number,
        game_losses: optional_number,
        hoops_for: optional_number,
        hoops_against: optional_number,
        // Added after carry forwards were kept, so left out of those kept before it.
        net_sf: optional_number,
    },
    CompetitionPlayerRemoved => "competition-player-removed" {
        player_id: text,
    },
    CompetitionByeMoved => "competition-bye-moved" {
        from_order: number,
        order: number,
    },
    CompetitionByeRemoved => "competition-bye-removed" {
        order: number,
    },
    CompetitionGameAdded => "competition-game-added" {
        game_id: text,
        winner_id: text,
        winner_score: text,
        loser_id: text,
        loser_score: text,
        winner_marked: yes_no,
    },
    CompetitionGameArchived => "competition-game-archived" {
        game_id: text,
    },
    CompetitionGameMoved => "competition-game-moved" {
        direction: direction,
        game_id: text,
    },
    CompetitionGameRestored => "competition-game-restored" {
        game_id: text,
    },
    CompetitionGameWithdrawn => "competition-game-withdrawn" {
        game_id: text,
    },
    CompetitionGameWithdrawalReversed => "competition-game-withdrawal-reversed" {
        game_id: text,
    },
    CompetitionGameCorrected => "competition-game-corrected" {
        game_id: text,
        winner_score: text,
        loser_score: text,
        winner_id: optional_text,
        loser_id: optional_text,
        winner_marked: yes_no,
    },
    CommentaryStarted => "commentary-started" {
        tournament_id: text,
        title: text,
        slug: text,
        writer: text,
    },
    CommentaryTitleChanged => "commentary-title-changed" {
        title: text,
    },
    CommentaryCommentAdded => "commentary-comment-added" {
        comment_id: text,
        text: text,
    },
    CommentaryCommentEdited => "commentary-comment-edited" {
        comment_id: text,
        text: text,
    },
    CommentaryCommentDeleted => "commentary-comment-deleted" {
        comment_id: text,
    },
    ManagerNoteAdded => "manager-note-added" {
        tournament_id: text,
        title: text,
        description: text,
        slug: text,
    },
    ManagerNoteEdited => "manager-note-edited" {
        title: text,
        description: text,
    },
    ManagerNoteDeleted => "manager-note-deleted" {
    },
    TournamentPlayerAnonymised => "tournament-player-anonymised" {
        player_id: text,
        name: optional_text,
    },
    TeamPlayerAnonymised => "tournament-team-player-anonymised" {
        team_id: text,
        player_id: text,
    },
    TournamentPlayerUpdatedV2 => "tournament-player-updated-v2" caused by an account where_one_did {
        player_id: text,
        name: text,
        representing: optional_text,
        handicap: optional_text,
        flag: optional_text,
        world_ranking_name: optional_text,
        world_ranking_player_id: optional_text,
    },
    TeamPlayerUpdatedV2 => "tournament-team-player-updated-v2" caused by an account where_one_did {
        team_id: text,
        player_id: text,
        name: text,
        world_ranking_name: optional_text,
        world_ranking_player_id: optional_text,
    },
    // The players are three lists read together, a player to each place, since a field here is
    // text or a list of it; a tournament's own player has an empty team.
    PlayersAnonymised => "players-anonymised" {
        comment: text,
        tournament_ids: texts,
        team_ids: texts,
        player_ids: texts,
    },
    WritingAnonymised => "writing-anonymised" {
        commentary_ids: texts,
        note_ids: texts,
    },
}

// Who caused an event, read the same way whether its kind says it always or only where an account
// did.
trait CausedBy {
    fn account(&self) -> Option<&str>;
}

impl CausedBy for String {
    fn account(&self) -> Option<&str> {
        Some(self)
    }
}

impl CausedBy for Option<String> {
    fn account(&self) -> Option<&str> {
        self.as_deref()
    }
}
