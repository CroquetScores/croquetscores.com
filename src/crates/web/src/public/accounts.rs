//! A reader's own account: registering, signing in, the profile and what is changed from it,
//! the links an email sends, and the API keys an app acts for them with.

pub mod api_keys;
pub mod change_email_address;
pub mod change_name;
pub mod change_password;
pub mod confirm_email_address;
pub mod forget_account;
pub mod forgot_password;
pub mod google_offer;
pub mod new_confirmation_link;
pub mod profile;
pub(crate) mod recaptcha;
pub mod register;
pub mod registrations_suspended;
pub mod set_new_password;
pub mod set_password;
pub mod sign_in;
