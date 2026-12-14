//! Text as the site makes it, the same way wherever it is made: what was typed, trimmed, and
//! counted as a reader counts it, a slug made of a name, and Markdown without its HTML. Each
//! behaves by Unicode 17.0, the version the text already kept was made by.

mod characters_in;
mod slug;
mod trim;
pub(crate) mod unicode;
mod without_html;

pub use characters_in::{UNICODE_VERSION, characters_in};
pub(crate) use slug::can_make_a_slug;
pub use slug::{Slug, SlugError, folded_for_search};
pub use trim::{is_whitespace, trim};
pub use unicode::collation::{NotALanguage, by_name, by_name_in};
pub use without_html::without_html_or_scripts;
