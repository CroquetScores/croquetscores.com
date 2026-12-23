//! An account, in `accounts/account.rs`: its state, as its events make it.

use super::super::value_objects::api_key_scope::ApiKeyScope;
use crate::accounts::account::AccountKind;
use crate::accounts::account::ApiKeyOfAccount;
use crate::aggregate_root::State;
use crate::events::Event;
use std::str::FromStr;

use super::{AccountError, AccountState, address, limits_of, moment, name, role, unreadable};

// The events an account applies, a part to who it is and how it is reached and a part to what it
// may do. Each passes over every event but its own, so an event is applied by one part only.
impl AccountState {
    fn apply_to_who_it_is(&mut self, event: &Event) -> Result<(), AccountError> {
        match event {
            Event::AccountRegistered(registered) => {
                let email_address = address(&registered.email_address)?;
                let at = moment(&registered.occurred_at)?;
                self.email_address = Some(email_address);
                self.registered_at = Some(at);
            }
            Event::AccountBroughtOver(brought) => {
                let email_address = address(&brought.email_address)?;
                let called = name(&brought.name)?;
                let at = moment(&brought.occurred_at)?;
                self.email_address = Some(email_address);
                self.name = Some(called);
                self.password_hash = Some(brought.password_hash.clone());
                self.password_set_at = Some(at);
                self.confirmed = true;
            }
            Event::EmailAddressConfirmed(confirmed) => {
                let called = name(&confirmed.name)?;
                let at = moment(&confirmed.occurred_at)?;
                self.name = Some(called);
                self.confirmed = true;
                // Nobody chose a password when there is none, so none was set then.
                if let Some(hash) = &confirmed.password_hash {
                    self.password_hash = Some(hash.clone());
                    self.password_set_at = Some(at);
                }
            }
            Event::EmailAddressChangeAsked(asked) => {
                let wanted = address(&asked.email_address)?;
                match self
                    .moves_asked
                    .iter_mut()
                    .find(|(reference, _)| *reference == asked.reference)
                {
                    Some(place) => place.1 = wanted,
                    None => self.moves_asked.push((asked.reference.clone(), wanted)),
                }
            }
            Event::EmailAddressChanged(changed) => {
                let email_address = address(&changed.email_address)?;
                let at = moment(&changed.occurred_at)?;
                self.email_address = Some(email_address);
                self.moved_at = Some(at);
                self.moves_asked.clear();
            }
            Event::NameChanged(changed) => self.name = Some(name(&changed.name)?),
            Event::PasswordSet(set) => {
                let at = moment(&set.occurred_at)?;
                self.password_hash = Some(set.password_hash.clone());
                self.password_set_at = Some(at);
            }
            // Nobody chose anything: it is the same password, so when it was set stays when
            // somebody last chose it.
            Event::PasswordHashedAgain(hashed) => {
                self.password_hash = Some(hashed.password_hash.clone());
            }
            Event::GoogleAccountLinked(linked) => {
                self.google_subject = Some(linked.subject.clone());
            }
            _ => {}
        }
        Ok(())
    }

    fn apply_to_what_it_may_do(&mut self, event: &Event) -> Result<(), AccountError> {
        match event {
            Event::RoleAdded(added) => {
                let role = role(&added.role)?;
                if !self.roles.contains(&role) {
                    self.roles.push(role);
                }
            }
            Event::RoleRemoved(removed) => {
                let role = role(&removed.role)?;
                self.roles.retain(|held| *held != role);
            }
            // A key id is made new each time, so one made twice is not a case the account decides:
            // the later says what the key is, and it is as unrevoked as a key is when it is made.
            Event::ApiKeyCreated(created) => {
                let scope = ApiKeyScope::from_str(&created.scope)
                    .map_err(|why| unreadable("the scope", why))?;
                let limits = limits_of(&created.per_minute, &created.per_day)?;
                let made_at = moment(&created.occurred_at)?;
                let key = ApiKeyOfAccount {
                    id: created.key_id.clone(),
                    key_hash: created.key_hash.clone(),
                    label: created.label.clone(),
                    scope,
                    tournament: created.tournament.clone(),
                    limits,
                    made_at,
                    revoked: false,
                };
                match self.api_keys.iter_mut().find(|known| known.id == key.id) {
                    Some(place) => *place = key,
                    None => self.api_keys.push(key),
                }
            }
            Event::ApiKeyRevoked(revoked) => {
                if let Some(key) = self
                    .api_keys
                    .iter_mut()
                    .find(|known| known.id == revoked.key_id)
                {
                    key.revoked = true;
                }
            }
            Event::ApiKeyLimitsChanged(changed) => {
                let limits = limits_of(&changed.per_minute, &changed.per_day)?;
                if let Some(key) = self
                    .api_keys
                    .iter_mut()
                    .find(|known| known.id == changed.key_id)
                {
                    key.limits = limits;
                }
            }
            // What follows being forgotten in a stream is not asked about here: nothing is
            // appended to a forgotten account's stream, which the version it is appended at sees
            // to, so a stream is not read that does.
            Event::AccountForgotten(_) => {
                self.forgotten = true;
                // A key is a way in, and none of a forgotten account's may be left one.
                self.api_keys.clear();
                // So that whatever asks what an account may do gets the right answer without
                // also having to ask whether it is forgotten.
                self.roles.clear();
                // An address asked for is kept of the person, and a link carrying its reference
                // must find nothing once they are forgotten.
                self.moves_asked.clear();
            }
            _ => {}
        }
        Ok(())
    }
}

impl State for AccountState {
    type Event = Event;
    type Kind = AccountKind;
    type Error = AccountError;

    fn apply(&mut self, event: &Event) -> Result<(), AccountError> {
        // Read all of what an event says before any of it changes the account, so that an event
        // that cannot be applied leaves it as it was. Signing in is kept as a record that it
        // happened, and changes nothing the account decides by. Any other kind of event is another
        // thing's, and passed over.
        self.apply_to_who_it_is(event)?;
        self.apply_to_what_it_may_do(event)
    }
}
