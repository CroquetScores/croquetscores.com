//! The kinds of event, in `events.rs`: the macros that declare each kind's struct from the table
//! of kinds, with what it says, who caused it and how it is written out.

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
