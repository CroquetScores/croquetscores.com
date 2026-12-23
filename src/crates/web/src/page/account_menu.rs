//! The last thing in the header: a person, which opens on what a reader can do with their
//! account. A reader who is not signed in is offered the ways in; one who is signed in is offered
//! their own pages and the way out: the ones that ask for the password the account has now only
//! when it has one, and setting a password only when it has none.
//!
//! It is a summary and the details under it, as the primary navigation's menu is, so that it
//! opens with no scripting: every public page works without it, and a menu that needed it would
//! be the one part that did not.

use std::collections::HashMap;

use crate::languages::page_words::Speaking;
use crate::writing::escape::escape;

/// Which accounts an item is offered to, where it is not offered to all.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OfferedTo {
    /// Every account.
    Every,
    /// An account with a password, which can change it.
    WithAPassword,
    /// An account without one, which can set one.
    WithoutAPassword,
}

/// An item in the menu: where it goes, and the name the catalogue keeps its words under.
/// `words` rather than `label`, which a page's sections use for the words themselves: the two
/// look alike and are not, and an item moved from one to the other would show the name of its
/// words.
#[derive(Debug, Clone, Copy)]
struct MenuItem {
    href: &'static str,
    words: &'static str,
    offered_to: OfferedTo,
}

const fn to_all(href: &'static str, words: &'static str) -> MenuItem {
    MenuItem {
        href,
        words,
        offered_to: OfferedTo::Every,
    }
}

const WAYS_IN: [MenuItem; 3] = [
    to_all("/account/register", "account.register"),
    to_all("/account/sign-in", "account.signIn"),
    to_all("/account/forgot-password", "account.forgotPassword"),
];

const THE_ACCOUNTS: [MenuItem; 6] = [
    to_all("/account/profile", "account.profile"),
    MenuItem {
        href: "/account/change-password",
        words: "account.changePassword",
        offered_to: OfferedTo::WithAPassword,
    },
    MenuItem {
        href: "/account/set-password",
        words: "account.setPassword",
        offered_to: OfferedTo::WithoutAPassword,
    },
    MenuItem {
        href: "/account/change-email-address",
        words: "account.changeEmailAddress",
        offered_to: OfferedTo::WithAPassword,
    },
    to_all("/account/change-name", "account.changeName"),
    to_all("/account/api-keys", "account.apiKeys"),
];

/// Whether what is offered to `offered_to` is offered to an account that has a password or not.
#[must_use]
pub fn offered_to(offered_to: OfferedTo, has_password: bool) -> bool {
    match offered_to {
        OfferedTo::Every => true,
        OfferedTo::WithAPassword => has_password,
        OfferedTo::WithoutAPassword => !has_password,
    }
}

/// Where signing out is asked for.
pub const SIGN_OUT_PATH: &str = "/account/sign-out";

/// What the menu needs of the page it is drawn on.
#[derive(Debug, Clone, Copy)]
pub struct AccountMenu<'a> {
    /// The reader's language, which the menu is in.
    pub speaking: Speaking<'a>,
    /// Whether the reader is signed in, which decides what it opens on.
    pub signed_in: bool,
    /// Whether the account signed in to has a password.
    pub has_password: bool,
    /// False where the site could not find out who the reader is, which is not the same as
    /// nobody: the menu then offers neither the ways in nor an account's pages, since either
    /// would be a claim about the reader that the site cannot make.
    pub reader_known: bool,
    /// Where in the menu the reader is, if anywhere.
    pub current_path: Option<&'a str>,
}

// One shape, drawn here rather than fetched or set in a font: it costs no request, and it takes
// the colour of the words beside it. Hidden from anyone reading the page aloud, since the menu
// says in words what it is for.
const PERSON: &str = r#"<svg class="person" viewBox="0 0 24 24" aria-hidden="true" focusable="false">
              <path d="M12 12a5 5 0 1 0 0-10 5 5 0 0 0 0 10Zm0 2c-4.4 0-8 2.7-8 6v2h16v-2c0-3.3-3.6-6-8-6Z" />
            </svg>"#;

fn said(speaking: &Speaking<'_>, key: &str) -> String {
    escape(&speaking.say(key, &HashMap::new()))
}

// Signing out is a button in a form that posts, never a link: a link can be put in an image on
// another site and followed by a reader's browser without their asking, and a post from another
// site is refused by the cross-site guard. Nothing marks it as the page being read, because it
// is not a page to be on.
fn sign_out(speaking: &Speaking<'_>) -> String {
    format!(
        r#"              <li>
                <form method="post" action="{SIGN_OUT_PATH}">
                  <button type="submit">{}</button>
                </form>
              </li>"#,
        said(speaking, "account.signOut")
    )
}

// The pages an account has are in here rather than in the navigation beside it, so this is what
// has to say which of them the reader is on. Said the way the section bar says it.
fn item(each: &MenuItem, speaking: &Speaking<'_>, current_path: Option<&str>) -> String {
    let here = if current_path == Some(each.href) {
        r#" aria-current="page""#
    } else {
        ""
    };
    format!(
        r#"              <li><a href="{}"{here}>{}</a></li>"#,
        each.href,
        said(speaking, each.words)
    )
}

/// The list items the menu offers, as markup. Drawn once here for both places the account is
/// offered, the person beside the navigation and the group at the foot of the navigation's
/// button, so that a page added to one is in the other.
///
/// # Panics
///
/// Where the reader's language, and the one it falls back to, have no words for a key it says, as
/// `Speaking::say` does.
#[must_use]
pub fn account_items(menu: &AccountMenu<'_>) -> Vec<String> {
    let shown = |each: &MenuItem| item(each, &menu.speaking, menu.current_path);
    if menu.signed_in {
        std::iter::once(sign_out(&menu.speaking))
            .chain(
                THE_ACCOUNTS
                    .iter()
                    .filter(|each| offered_to(each.offered_to, menu.has_password))
                    .map(shown),
            )
            .collect()
    } else {
        WAYS_IN.iter().map(shown).collect()
    }
}

// What puts the menu away when the page outside it is pressed. Written as the other scripts on
// the page are, for the older tablets the site is still read on.
pub(crate) const CLOSING_SCRIPT: &str = r#"          <script>
            (function () {
              var menu = document.currentScript.parentElement;
              // Pressing the page puts an open menu away, as it does on most
              // sites. Without scripting its own button is still the way.
              document.addEventListener("click", function (event) {
                if (menu.open && !menu.contains(event.target)) menu.open = false;
              });
            })();
          </script>"#;

/// The menu, as the reader of the page it is drawn on sees it.
///
/// # Panics
///
/// Where the reader's language, and the one it falls back to, have no words for a key it says, as
/// `Speaking::say` does.
#[must_use]
pub fn account_menu(menu: &AccountMenu<'_>) -> String {
    if !menu.reader_known {
        return String::new();
    }
    let named = said(&menu.speaking, "account.menu");
    format!(
        r#"        <details class="account-menu">
          <summary>
            <span class="visually-hidden">{named}</span>
            {PERSON}
          </summary>
          <nav class="account-menu-links" aria-label="{named}">
            <ul>
{}
            </ul>
          </nav>
{CLOSING_SCRIPT}
        </details>"#,
        account_items(menu).join("\n")
    )
}
