//! What Unicode 17.0 knows, as tables made from it: what a name is made of and how it is
//! cased, where the standard library's Unicode is a newer one and would say otherwise,
//! and the order its names are listed in.

pub(crate) mod case;
pub(crate) mod collation;
pub(crate) mod letter_or_decimal_digit;
pub(crate) mod letter_or_number;
pub(crate) mod ranges;
