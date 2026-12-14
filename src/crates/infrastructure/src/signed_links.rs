//! Links signed with a key of the site's: what a link carries is written into it in the open, in
//! base64url, and signed with HMAC-SHA-256, so that a link read back carries exactly what the site
//! put in it, or is no link of the site's. Made and read as the TypeScript site makes and reads them,
//! so that a link sent by either is followed on the other.

use std::str::FromStr;

use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use croquetscores_application::failure::Failure;
use croquetscores_application::links::{LinkCarried, LinkPurpose, Links};
use croquetscores_domain::accounts::account::AccountId;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::tournaments::value_objects::website::Website;
use hmac::{Hmac, KeyInit, Mac};
use sha2::Sha256;

// The page each purpose opens.
fn page_of(purpose: LinkPurpose) -> &'static str {
    match purpose {
        LinkPurpose::ConfirmEmailAddress => "/account/confirm-email-address",
        LinkPurpose::SetNewPassword => "/account/set-new-password",
        LinkPurpose::ConfirmForgetting => "/account/forget-account",
        LinkPurpose::ChangeEmailAddress => "/account/change-email-address",
    }
}

/// The links, signed with a key of the site's.
pub struct SignedLinks {
    signing_key: String,
}

impl std::fmt::Debug for SignedLinks {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("SignedLinks")
            .finish_non_exhaustive()
    }
}

impl SignedLinks {
    /// Links signed with `signing_key`.
    #[must_use]
    pub fn new(signing_key: &str) -> Self {
        Self {
            signing_key: signing_key.to_owned(),
        }
    }

    fn sign(&self, carried: &str) -> String {
        URL_SAFE_NO_PAD.encode(self.mac(carried).finalize().into_bytes())
    }

    fn mac(&self, carried: &str) -> Hmac<Sha256> {
        let mut mac = <Hmac<Sha256> as KeyInit>::new_from_slice(self.signing_key.as_bytes())
            .expect("an HMAC takes any key");
        mac.update(carried.as_bytes());
        mac
    }

    // Checked in the time it takes whatever it finds, so that how long it takes says nothing of how
    // much of a forged signature was right.
    fn holds(&self, carried: &str, signature: &str) -> bool {
        URL_SAFE_NO_PAD
            .decode(signature)
            .is_ok_and(|given| self.mac(carried).verify_slice(&given).is_ok())
    }
}

impl Links for SignedLinks {
    /// A link to the page for `purpose` on `website`, for `account`, working until `until`.
    ///
    /// # Panics
    ///
    /// Never in practice: an HMAC takes a key of any length.
    fn make(
        &self,
        website: Website,
        purpose: LinkPurpose,
        account: &AccountId,
        until: ReadOnlyDate,
        reference: Option<&str>,
    ) -> Result<String, Failure> {
        if let Some(reference) = reference
            && !reference
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
        {
            return Err("A link's reference is letters, digits and hyphens.".into());
        }
        let mut parts = vec![
            purpose.name().to_owned(),
            account.value().to_owned(),
            until.to_millis().to_string(),
        ];
        if let Some(reference) = reference {
            parts.push(reference.to_owned());
        }
        let carried = URL_SAFE_NO_PAD.encode(parts.join("."));
        Ok(format!(
            "{}{}?link={carried}.{}",
            website.address(),
            page_of(purpose),
            self.sign(&carried)
        ))
    }

    /// What `link` carries, or nothing where the site did not make it.
    ///
    /// # Panics
    ///
    /// Never in practice: an HMAC takes a key of any length.
    fn read(&self, link: &str) -> Option<LinkCarried> {
        let (_, query) = link.split_once('?')?;
        let carried = query
            .split('&')
            .find_map(|pair| pair.strip_prefix("link="))?;
        let (body, signature) = carried.split_once('.')?;
        if signature.contains('.') || !self.holds(body, signature) {
            return None;
        }
        let decoded = String::from_utf8(URL_SAFE_NO_PAD.decode(body).ok()?).ok()?;
        let parts: Vec<&str> = decoded.split('.').collect();
        if parts.len() != 3 && parts.len() != 4 {
            return None;
        }
        let purpose = LinkPurpose::ALL
            .into_iter()
            .find(|purpose| purpose.name() == parts[0])?;
        let until: i64 = parts[2].parse().ok()?;
        Some(LinkCarried {
            purpose,
            account: AccountId::from_str(parts[1]).ok()?,
            works_until: ReadOnlyDate::from_millis(until).ok()?,
            reference: parts.get(3).map(|reference| (*reference).to_owned()),
        })
    }
}
