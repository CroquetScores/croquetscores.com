//! What a scenario made of one of a tournament's parts, what it was before a step changed it, and
//! what refused the making or the change. Included by the steps of a team, a team player, a
//! tournament player and a competition reference, whose worlds each kept these the same way.
use std::fmt::Debug;

/// What the steps call the part a scenario makes, in the panic that says none was made.
pub trait Called {
    /// The part's name, as in "no team player was made".
    const CALLED: &'static str;
}

/// The part a scenario made, as it was last changed, what it was before that change, and what
/// refused the last making or change.
///
/// Making or changing a part may be refused, and the scenario says whether it expects that, so a
/// refusal is kept rather than raised.
#[derive(Debug)]
pub struct MadeOrRefused<T, E> {
    made: Option<T>,
    before: Option<T>,
    refusal: Option<E>,
}

// Written out because the derive would ask the part and its refusal for defaults of their own,
// which neither has.
impl<T, E> Default for MadeOrRefused<T, E> {
    fn default() -> Self {
        Self {
            made: None,
            before: None,
            refusal: None,
        }
    }
}

impl<T, E> MadeOrRefused<T, E> {
    /// Keeps `part` as the part made, where making it cannot be refused or the step expects it not
    /// to be, and forgets what refused an attempt before it.
    pub fn keep(&mut self, part: T) {
        self.made = Some(part);
        self.refusal = None;
    }

    /// Keeps the part `made`, or what refused it, leaving the part made before as it was.
    ///
    /// What refused an earlier attempt is forgotten when this one succeeds, so that a step that
    /// asks whether the last attempt was refused is not answered by one before it.
    pub fn try_to_make(&mut self, made: Result<T, E>) {
        match made {
            Ok(part) => self.keep(part),
            Err(refusal) => self.refusal = Some(refusal),
        }
    }

    /// The part as it was before it was last changed, where it has been changed.
    pub fn before(&self) -> Option<&T> {
        self.before.as_ref()
    }

    /// What refused the last making or change, where it was refused.
    pub fn refusal(&self) -> Option<&E> {
        self.refusal.as_ref()
    }
}

impl<T: Called + Clone, E: Debug> MadeOrRefused<T, E> {
    /// The part the scenario made, as it was last changed.
    ///
    /// # Panics
    ///
    /// Where no part was made: nothing made one, or making it was refused.
    #[track_caller]
    pub fn made(&self) -> &T {
        self.made
            .as_ref()
            .unwrap_or_else(|| panic!("no {} was made: {:?}", T::CALLED, self.refusal))
    }

    /// Changes the part as `changing` does, keeping the part it was and what refuses the change.
    ///
    /// # Panics
    ///
    /// Where no part was made, as `made` says, or `changing` panics.
    #[track_caller]
    pub fn try_to_change(&mut self, changing: impl FnOnce(&T) -> Result<T, E>) {
        let part = self.made().clone();
        let changed = changing(&part);
        self.before = Some(part);
        self.try_to_make(changed);
    }
}
