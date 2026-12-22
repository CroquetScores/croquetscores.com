//! The services outside the site that it asks, Google's sign-in and reCAPTCHA, and how what one
//! answers is read, since it is not trusted. Have I Been Pwned is asked by `passwords`, and the
//! world rankings' site by `world_rankings`.

pub mod google_open_id_connect;
pub(crate) mod outside_answer;
pub mod recaptcha_reader_check;
