//! A password refused for having been breached, as a password too short is refused.

use crate::mediator::broken_rule::BrokenRule;
use crate::mediator::failure::Failure;
use crate::mediator::validation_behaviour::request_invalid;
use crate::ports::accounts::breached_passwords::BreachedPasswords;

/// Refuses as `Password.Breached` where `password` has been breached, the way a password too short
/// is refused, because it is the same thing to whoever typed it. Asked about as it will be kept,
/// which is trimmed: a breached password typed with a space after it would otherwise be asked about
/// as nobody will type it again, found clean, and kept as the breached password it is. Asked with no
/// transaction held, since the question goes to another site and takes as long as that site takes.
///
/// # Errors
///
/// `Request.Invalid`, carrying `Password.Breached`, where it has been breached. A password nobody
/// could check is neither allowed nor refused here: the check's own refusal is let out as it came.
pub async fn unless_breached(
    breached: &dyn BreachedPasswords,
    password: &str,
) -> Result<(), Failure> {
    if breached
        .is_breached(croquetscores_domain::text::trim(password))
        .await?
    {
        return Err(Box::new(request_invalid(vec![BrokenRule {
            code: "Password.Breached",
            fields: vec!["password".into()],
        }])));
    }
    Ok(())
}
