//! What the old site's runtime knows of Unicode, which is 17.0, as tables made from it:
//! what a name is made of and how it is cased, where the standard library's Unicode is a
//! newer one and would say otherwise.

pub(crate) mod case;
pub(crate) mod letter_or_number;
pub(crate) mod ranges;
