//! What a button or a tab says in a language, which is how the program finds it: by the words the
//! language gives it, English standing in where it has none, as the site itself says English's
//! then. The words are read from the admin's page, where the site writes them for the admin to say
//! (`admin-words`), so that nothing but the site's address is needed to know them.
use std::collections::HashMap;
use std::time::Duration;

use serde::Deserialize;

use crate::site::{TEST_CONTROL_HEADER, client};

/// Where the admin's page holds its words, as the site names it.
const ADMIN_WORDS_ID: &str = "admin-words";

/// The words of one language, with English's to stand in.
#[derive(Clone, Debug, Default)]
pub struct Words {
    own: HashMap<String, String>,
    english: HashMap<String, String>,
}

impl Words {
    /// The words `own`, with `english` standing in where they have none.
    #[must_use]
    pub fn new(own: HashMap<String, String>, english: HashMap<String, String>) -> Self {
        Self { own, english }
    }

    /// What the language says for `key`: its own words, English's where it has none, and the key
    /// itself where neither has any, which is what the admin shows then too.
    #[must_use]
    pub fn say(&self, key: &str) -> String {
        self.own
            .get(key)
            .or_else(|| self.english.get(key))
            .cloned()
            .unwrap_or_else(|| key.to_owned())
    }
}

/// The admin's words in `page`, the admin's page as the site sent it.
///
/// # Errors
///
/// Where the page holds no words, as it does not where the admin has not been built, or holds
/// them as something other than words by their keys.
pub fn admin_words_in(page: &str) -> Result<HashMap<String, String>, String> {
    let opening = format!(r#"id="{ADMIN_WORDS_ID}">"#);
    let said = page
        .split_once(&opening)
        .and_then(|(_, after)| after.split_once("</script>"))
        .map(|(said, _)| said)
        .ok_or(
            "The admin's page holds no words. Build the admin with npm run build:admin, which the \
             site serves from dist/admin.",
        )?;
    serde_json::from_str(said)
        .map_err(|failure| format!("The admin's words could not be read: {failure}"))
}

/// A session for the account with `email_address`, from the test control of the site at
/// `base_url`, which answers to `token`.
///
/// # Errors
///
/// Where the site cannot be reached, or has no session for the account.
pub async fn session_for(
    base_url: &str,
    token: &str,
    email_address: &str,
) -> Result<String, String> {
    #[derive(Deserialize)]
    struct Session {
        session: String,
    }
    let answer = client()
        .post(format!("{base_url}/__test/sessions"))
        .header(TEST_CONTROL_HEADER, token)
        .header("content-type", "application/json")
        .body(serde_json::json!({ "emailAddress": email_address }).to_string())
        .timeout(Duration::from_secs(30))
        .send()
        .await
        .map_err(|failure| format!("The site gave no session: {failure}"))?;
    let status = answer.status();
    let body = answer.text().await.unwrap_or_default();
    if status != 201 {
        return Err(format!(
            "The site gave no session for {email_address}: {status} {body}"
        ));
    }
    serde_json::from_str::<Session>(&body)
        .map(|said| said.session)
        .map_err(|failure| format!("The site's session could not be read: {failure}"))
}

/// The admin's words in the language with `tag`, as the site at `base_url` says them to a reader
/// signed in with `session` who has chosen it.
///
/// # Errors
///
/// Where the site cannot be reached, or its admin's page holds no words.
pub async fn admin_words(
    base_url: &str,
    session: &str,
    tag: &str,
) -> Result<HashMap<String, String>, String> {
    let answer = client()
        .get(format!("{base_url}/admin/"))
        .header("cookie", format!("session={session}; language={tag}"))
        .timeout(Duration::from_secs(30))
        .send()
        .await
        .map_err(|failure| format!("The admin's page was not answered: {failure}"))?;
    let status = answer.status();
    let page = answer
        .text()
        .await
        .map_err(|failure| format!("The admin's page could not be read: {failure}"))?;
    if status != 200 {
        return Err(format!("The admin's page was answered with {status}."));
    }
    admin_words_in(&page)
}
