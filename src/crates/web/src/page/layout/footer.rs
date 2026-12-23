//! The shape of every page, in `page/layout.rs`: the site's footer.

use crate::discovery::web_app_manifest::install_offer;
use crate::languages::page_words::Speaking;
use crate::page::theme::Theme;
use crate::writing::escape::escape;
use std::collections::HashMap;
use std::fmt::Write as _;

use super::choices::{language_choice, theme_choice};
use super::said;

// Not read from a clock. A year shown that moves on its own is a year nobody decided, and this
// one is a claim about when the work was done. The years and whose claim it is are filled into
// the catalogue's words, so that a reader sees one phrase from the catalogue rather than a phrase
// with a name bolted on the end of it.
const COPYRIGHT_YEARS: &str = "2012 – 2026";

const COPYRIGHT_OWNER: &str = "Tim Murphy";

// The button donations have always been made by, so that they arrive where they always have.
const PAYPAL_BUTTON: &str = "AQ432ABTXDPYU";

/// What the footer needs of the page it is drawn on.
#[derive(Debug, Clone, Copy)]
pub struct SiteFooter<'a> {
    /// The language the page is in, and the others it could be in.
    pub speaking: Speaking<'a>,
    /// What the site is called.
    pub site_name: &'a str,
    /// Which theme the reader has asked for.
    pub theme: Theme,
    /// The path the theme and language forms return to.
    pub path: &'a str,
    /// Whether the site is served as a try website, which offers none of putting itself on a
    /// home screen.
    pub try_website: bool,
    /// Who administers the site, which a bug is reported to.
    pub administrator_email_address: &'a str,
    /// Which version of the website this is, where it is known.
    pub version: Option<u64>,
}

/// `text` as JavaScript's encodeURIComponent writes it, which the subject of a report is
/// written with, and the path a page sends a reader back to: every byte of it
/// percent-encoded but the letters, the digits and the few marks that are never anything but
/// themselves in an address.
pub(crate) fn encoded_component(text: &str) -> String {
    let mut encoded = String::with_capacity(text.len());
    for byte in text.bytes() {
        if byte.is_ascii_alphanumeric() || b"-_.!~*'()".contains(&byte) {
            encoded.push(char::from(byte));
        } else {
            let _ = write!(encoded, "%{byte:02X}");
        }
    }
    encoded
}

// A new email to the administrator about a bug, already headed with which site and which build
// it is about, so that whoever reads it need not ask. The subject is not in the reader's
// language, since it is the administrator who reads it, and has no number where the site has no
// version.
fn bug_report(footer: &SiteFooter<'_>) -> String {
    let version = footer.version.map(|version| version.to_string());
    let subject = [Some(footer.site_name), version.as_deref(), Some("Bug")]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(" ");
    format!(
        "mailto:{}?subject={}",
        footer.administrator_email_address,
        encoded_component(&subject)
    )
}

// A new email to the administrator from a reader with a question, headed with which site it is
// about. The subject is the administrator's to read, as a bug report's is, and so not in the
// reader's language.
fn enquiry(footer: &SiteFooter<'_>) -> String {
    format!(
        "mailto:{}?subject={}",
        footer.administrator_email_address,
        encoded_component(&format!("{} Enquiry", footer.site_name))
    )
}

// Where the owner's name goes in the copyright line, as said in the reader's language, before the
// name is made a link: a mark no phrase holds and escaping leaves as it is, so that the link is
// put in after the words around it are escaped, and is not escaped itself.
const OWNER_MARK: &str = "\0owner\0";

// The copyright line, with its owner, who administers the site, a link that writes to them. The
// link is named by what it does as well as by whom, since the name alone does not say that it
// opens an email, and the name is in the words it is named by, so that a reader who says what they
// see can follow it. Every mark is replaced, should a language name the owner twice, so that none
// is left in the page.
fn copyright(footer: &SiteFooter<'_>) -> String {
    let write_to = escape(&footer.speaking.say(
        "footer.writeToOwner",
        &HashMap::from([("owner", COPYRIGHT_OWNER)]),
    ));
    let said = footer.speaking.say(
        "footer.copyright",
        &HashMap::from([("years", COPYRIGHT_YEARS), ("owner", OWNER_MARK)]),
    );
    escape(&said).replace(
        OWNER_MARK,
        &format!(
            r#"<a href="{}" aria-label="{write_to}" title="{write_to}">{}</a>"#,
            escape(&enquiry(footer)),
            escape(COPYRIGHT_OWNER)
        ),
    )
}

/// The footer. The admin's page draws it too, for the reason it draws the header.
///
/// # Panics
///
/// Where the reader's language, and the one it falls back to, have no words for a key it says, as
/// `Speaking::say` does.
#[must_use]
pub fn site_footer(footer: &SiteFooter<'_>) -> String {
    let speaking = &footer.speaking;
    let plea = speaking.say(
        "footer.plea",
        &HashMap::from([("siteName", footer.site_name)]),
    );
    let version = footer.version.map_or_else(String::new, |version| {
        format!(
            r#"
          <p class="site-version">v{version}</p>"#
        )
    });
    // A try website offers none of putting itself on a home screen.
    let install = if footer.try_website {
        String::new()
    } else {
        install_offer(speaking)
    };
    format!(
        r#"
    <footer class="site-footer">
      <div class="page">
        <div class="site-footer-bar">
        <form
          class="donate"
          action="https://www.paypal.com/cgi-bin/webscr"
          method="post"
          target="_top"
        >
          <input type="hidden" name="cmd" value="_s-xclick" />
          <input type="hidden" name="hosted_button_id" value="{PAYPAL_BUTTON}" />
          <button type="submit">{}</button>
        </form>
        <p>{}</p>
          <p class="copyright">{}</p>{version}
        </div>
        <div class="site-footer-links">
          <a href="/privacy">{}</a>
          <a href="/terms-of-use">{}</a>
          <a class="report-bug" href="{}">{}</a>{install}
        </div>
        <div class="site-footer-theme">
{}{}
        </div>
      </div>
    </footer>"#,
        said(speaking, "footer.donate"),
        escape(&plea),
        copyright(footer),
        said(speaking, "footer.privacy"),
        said(speaking, "footer.termsOfUse"),
        escape(&bug_report(footer)),
        said(speaking, "footer.reportBug"),
        theme_choice(speaking, footer.theme, footer.path),
        language_choice(speaking, footer.path),
    )
}
