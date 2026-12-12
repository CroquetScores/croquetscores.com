//! The world and the steps that every kind of id an aggregate or an entity is known by shares:
//! minting one, reading one, writing it down, and checking what came of it. Included by the steps
//! of each kind's own `id.feature`, `api_key_id.feature` and `comment_id.feature` among them, which
//! write them for their kind with `id_steps!` and add the one step that names it.
//!
//! A macro rather than a world generic over the kind, since cucumber binds a step to one world and
//! takes no generic step. The steps of `id.feature` itself, and of the account's id, are not
//! written by it: theirs ask for two ids, or say the same things in other words.

/// Writes the world `Ids`, of the id `$id`, and the steps that mint, read, write down and check it.
///
/// Every path is written out whole, so that the steps it writes need nothing in scope beyond what
/// they are given.
macro_rules! id_steps {
    ($id:ident) => {
        /// The id the scenario minted or read, why reading it was refused, and what it was written
        /// down as.
        #[derive(Debug, Default, ::cucumber::World)]
        struct Ids {
            id: Option<$id>,
            refusal: Option<::croquetscores_domain::id::IdError>,
            written: Option<String>,
        }

        impl Ids {
            /// The id the scenario minted or read.
            ///
            /// # Panics
            ///
            /// Where the scenario minted no id and read none, or reading it was refused.
            fn id(&self) -> &$id {
                self.id.as_ref().expect("there is no id")
            }
        }

        #[::cucumber::when("a new id is minted")]
        fn a_new_id_is_minted(world: &mut Ids) {
            world.id = Some($id::mint());
        }

        #[allow(
            clippy::needless_pass_by_value,
            reason = "cucumber hands a step what it captured by value"
        )]
        #[::cucumber::when(expr = "an id is read from {string}")]
        fn an_id_is_read_from(world: &mut Ids, written: String) {
            match written.parse::<$id>() {
                Ok(id) => world.id = Some(id),
                Err(refusal) => world.refusal = Some(refusal),
            }
        }

        /// Writes the id down.
        ///
        /// # Panics
        ///
        /// As `Ids::id` does: where the scenario minted no id and read none, or reading it was
        /// refused.
        #[::cucumber::when("it is written down")]
        fn it_is_written_down(world: &mut Ids) {
            world.written = Some(world.id().to_string());
        }

        /// Checks that the id begins with `start`.
        ///
        /// # Panics
        ///
        /// Where the id does not begin with `start`, or, as `Ids::id` does, the scenario has no id.
        #[allow(
            clippy::needless_pass_by_value,
            reason = "cucumber hands a step what it captured by value"
        )]
        #[::cucumber::then(expr = "it begins with {string}")]
        fn it_begins_with(world: &mut Ids, start: String) {
            assert!(world.id().value().starts_with(&start), "{}", world.id());
        }

        /// Checks what the id was written down as.
        ///
        /// # Panics
        ///
        /// Where the id was not written down, or what it was written down as is not `written`.
        #[allow(
            clippy::needless_pass_by_value,
            reason = "cucumber hands a step what it captured by value"
        )]
        #[::cucumber::then(expr = "what was written is {string}")]
        fn what_was_written_is(world: &mut Ids, written: String) {
            assert_eq!(world.written.as_deref(), Some(written.as_str()));
        }

        /// Checks that reading the id was refused for breaking the rule `code`.
        ///
        /// # Panics
        ///
        /// Where reading the id was not refused, or was refused for breaking a rule other than
        /// `code`.
        #[allow(
            clippy::needless_pass_by_value,
            reason = "cucumber hands a step what it captured by value"
        )]
        #[::cucumber::then(expr = "it is refused for breaking {string}")]
        fn it_is_refused_for_breaking(world: &mut Ids, code: String) {
            let refusal = world.refusal.expect("it was not refused");
            assert_eq!(refusal.code(), code);
        }
    };
}

pub(crate) use id_steps;
