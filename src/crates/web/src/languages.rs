//! The languages the site is written in, a file to each, named for the language in English.
//! `specs/web-units/languages/languages.feature` says which there are, and each language's own
//! feature, in `specs/web-units/languages/`, holds its catalogue to English's. The words
//! readers use that the help does not are kept beside them, in `help_synonyms`; how a page finds
//! the words of its reader's language, in `page_words`; and the language the specs find words by
//! that did not come from a catalogue, in `test_locale`.

pub mod afrikaans;
pub mod czech;
pub mod egyptian;
pub mod english;
pub mod german;
pub mod greek;
pub mod help_synonyms;
pub mod latvian;
pub mod norwegian;
pub mod page_words;
pub mod portuguese;
pub mod spanish;
pub mod swedish;
pub mod test_locale;
pub mod welsh;
pub mod written_in_english_only;
