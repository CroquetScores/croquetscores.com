//! What a world's field holds is shown as what it is, since what it holds cannot be: a trait
//! object, or what the infrastructure's steps stood up behind the world, which the application's
//! steps never look into. Included by the steps of every feature whose world holds one.
use std::any::Any;
use std::fmt;

/// What a world's field holds, shown as `..` where the world is shown.
pub struct Opaque<T>(pub T);

impl<T: Default> Default for Opaque<T> {
    fn default() -> Self {
        Self(T::default())
    }
}

impl<T> fmt::Debug for Opaque<T> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("..")
    }
}

/// What the infrastructure's steps stood up behind a world, kept where the application's steps can
/// carry it without knowing what it is. Only the infrastructure's steps, which put it there, take
/// it out again, as what they know it to be.
pub type Behind = Opaque<Option<Box<dyn Any + Send + Sync>>>;

impl Opaque<Option<Box<dyn Any + Send + Sync>>> {
    /// What was stood up, as the infrastructure's steps know it to be. Asked only by them, and a
    /// world whose infrastructure stood up something else, or nothing, is a fault in the scenario.
    ///
    /// # Panics
    ///
    /// Where nothing was stood up behind the world, or something other than a `T`.
    pub fn get<T: Any>(&self) -> &T {
        self.0
            .as_deref()
            .and_then(|stood_up| stood_up.downcast_ref::<T>())
            .expect("Nothing of that kind was stood up behind the world.")
    }

    /// What was stood up, as the infrastructure's steps know it to be, to be changed.
    ///
    /// # Panics
    ///
    /// Where nothing was stood up behind the world, or something other than a `T`.
    pub fn get_mut<T: Any>(&mut self) -> &mut T {
        self.0
            .as_deref_mut()
            .and_then(|stood_up| stood_up.downcast_mut::<T>())
            .expect("Nothing of that kind was stood up behind the world.")
    }

    /// Keeps `stood_up` behind the world, in place of anything kept there before.
    pub fn put<T: Any + Send + Sync>(&mut self, stood_up: T) {
        self.0 = Some(Box::new(stood_up));
    }
}
