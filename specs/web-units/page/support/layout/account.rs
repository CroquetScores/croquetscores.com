//! The steps of `layout.feature` that check what the reader is offered of their account,
//! in the account menu and in the navigation's account group.

use cucumber::then;

use super::{Page, attribute, none, saying, says, the};

const ACCOUNT_MENU: &str = "header details.account-menu";
const ACCOUNT_GROUP: &str = "header nav.menu-account";

/// Checks that `menu` offers a link saying `words` that leads to `address`.
///
/// # Panics
///
/// Where nothing has been drawn, or no link in `menu` says `words`, or it does not lead to
/// `address`.
fn offers_leading_to(page: &Page, menu: &str, words: &str, address: &str) {
    let drawn = page.drawn();
    let link = saying(&drawn, &format!("{menu} a"), words);
    assert_eq!(attribute(link, "href"), Some(address));
}

/// Signing out is a button, and no link says it.
///
/// # Panics
///
/// Where nothing has been drawn, or no button in a form in `menu` says Sign Out, or a link in
/// `menu` says it.
fn offers_signing_out(page: &Page, menu: &str) {
    let drawn = page.drawn();
    saying(&drawn, &format!("{menu} form button"), "Sign Out");
    assert!(!says(&drawn, &format!("{menu} a"), "Sign Out"));
}

/// Where the form the button is in posts to.
///
/// # Panics
///
/// Where nothing has been drawn, or `menu` has not exactly one form, or the form does not post to
/// `path`.
fn signing_out_posts_to(page: &Page, menu: &str, path: &str) {
    let drawn = page.drawn();
    let form = the(&drawn, &format!("{menu} form"));
    assert_eq!(attribute(form, "method"), Some("post"));
    assert_eq!(attribute(form, "action"), Some(path));
}

/// Checks that the account menu offers a link saying `words` that leads to `address`.
///
/// # Panics
///
/// As `offers_leading_to` does: where nothing has been drawn, or no link in the account menu says
/// `words`, or it does not lead to `address`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the account menu offers {string} leading to {string}")]
fn the_account_menu_offers(page: &mut Page, words: String, address: String) {
    offers_leading_to(page, ACCOUNT_MENU, &words, &address);
}

/// Checks that no link or button in the account menu says `words`.
///
/// # Panics
///
/// Where nothing has been drawn, or a link or button in the account menu says `words`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the account menu does not offer {string}")]
fn the_account_menu_does_not_offer(page: &mut Page, words: String) {
    let drawn = page.drawn();
    assert!(!says(&drawn, &format!("{ACCOUNT_MENU} a"), &words));
    assert!(!says(&drawn, &format!("{ACCOUNT_MENU} button"), &words));
}

/// Checks that the account menu has no form to sign out with.
///
/// # Panics
///
/// Where nothing has been drawn, or the page has a form in the account menu.
#[then("the account menu does not offer signing out")]
fn the_account_menu_does_not_offer_signing_out(page: &mut Page) {
    none(&page.drawn(), &format!("{ACCOUNT_MENU} form"));
}

/// Checks that the account menu offers signing out by a button, and by no link.
///
/// # Panics
///
/// As `offers_signing_out` does: where nothing has been drawn, or no button in a form in the
/// account menu says Sign Out, or a link in it does.
#[then("the account menu offers signing out by a button")]
fn the_account_menu_offers_signing_out(page: &mut Page) {
    offers_signing_out(page, ACCOUNT_MENU);
}

/// Checks that signing out from the account menu posts to `path`.
///
/// # Panics
///
/// As `signing_out_posts_to` does: where nothing has been drawn, or the account menu has not
/// exactly one form, or it does not post to `path`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "signing out from the account menu posts to {string}")]
fn signing_out_from_the_account_menu_posts_to(page: &mut Page, path: String) {
    signing_out_posts_to(page, ACCOUNT_MENU, &path);
}

/// Checks that the account menu marks its link saying `words` as the page being read.
///
/// # Panics
///
/// Where nothing has been drawn, or no link in the account menu says `words`, or it is not marked
/// as the page being read.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the account menu marks {string} as the page being read")]
fn the_account_menu_marks_as_the_page_being_read(page: &mut Page, words: String) {
    let drawn = page.drawn();
    let link = saying(&drawn, &format!("{ACCOUNT_MENU} a"), &words);
    assert_eq!(attribute(link, "aria-current"), Some("page"));
}

/// Checks that the account menu does not mark its link saying `words` as the page being read.
///
/// # Panics
///
/// Where nothing has been drawn, or no link in the account menu says `words`, or it is marked as
/// the page being read.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the account menu does not mark {string} as the page being read")]
fn the_account_menu_does_not_mark_as_the_page_being_read(page: &mut Page, words: String) {
    let drawn = page.drawn();
    let link = saying(&drawn, &format!("{ACCOUNT_MENU} a"), &words);
    assert_eq!(attribute(link, "aria-current"), None);
}

/// Checks that the navigation's account group offers a link saying `words` that leads to `address`.
///
/// # Panics
///
/// As `offers_leading_to` does: where nothing has been drawn, or no link in the account group says
/// `words`, or it does not lead to `address`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the navigation's account group offers {string} leading to {string}")]
fn the_navigations_account_group_offers(page: &mut Page, words: String, address: String) {
    offers_leading_to(page, ACCOUNT_GROUP, &words, &address);
}

/// Checks that the navigation's account group offers signing out by a button, and by no link.
///
/// # Panics
///
/// As `offers_signing_out` does: where nothing has been drawn, or no button in a form in the
/// account group says Sign Out, or a link in it does.
#[then("the navigation's account group offers signing out by a button")]
fn the_navigations_account_group_offers_signing_out(page: &mut Page) {
    offers_signing_out(page, ACCOUNT_GROUP);
}

/// Checks that signing out from the navigation's account group posts to `path`.
///
/// # Panics
///
/// As `signing_out_posts_to` does: where nothing has been drawn, or the account group has not
/// exactly one form, or it does not post to `path`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "signing out from the navigation's account group posts to {string}")]
fn signing_out_from_the_navigations_account_group_posts_to(page: &mut Page, path: String) {
    signing_out_posts_to(page, ACCOUNT_GROUP, &path);
}

/// Checks that the page has no account menu.
///
/// # Panics
///
/// Where nothing has been drawn, or the page has an account menu.
#[then("there is no account menu")]
fn there_is_no_account_menu(page: &mut Page) {
    none(&page.drawn(), "details.account-menu");
}

/// Checks that the navigation has no account group.
///
/// # Panics
///
/// Where nothing has been drawn, or the page has an account group in its navigation.
#[then("the navigation has no account group")]
fn the_navigation_has_no_account_group(page: &mut Page) {
    none(&page.drawn(), "nav.menu-account");
}
