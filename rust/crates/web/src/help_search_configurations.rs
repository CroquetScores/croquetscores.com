//! Which of Postgres's rules for a language the help in that language is searched by
//! (`help_search_configurations.feature`): what counts as a word, what is only its ending, and
//! which words are too common to be worth finding by.
//!
//! Each language of the site is named, including those that have none of their own, rather than
//! the ones without being left to a default. A language added to the site that nobody remembered
//! to put here then has no rules at all, which a scenario names, instead of being searched by
//! rules that were never chosen for it and found a little worse for no reason anyone can see.

/// What Postgres calls the rules a language is searched by. [`HelpSearchRules::Simple`] is the
/// one that has none: words are cut at what is not a letter and matched as written.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HelpSearchRules {
    /// No rules: words are cut at what is not a letter and matched as written.
    Simple,
    /// English's: words are matched by their stems, so that "played" finds "playing".
    English,
    /// German's, which matches words by their stems as English's does.
    German,
    /// Spanish's, which matches words by their stems as English's does.
    Spanish,
    /// Swedish's, which matches words by their stems as English's does.
    Swedish,
    /// Norwegian's, which matches words by their stems as English's does.
    Norwegian,
    /// Portuguese's, which matches words by their stems as English's does.
    Portuguese,
    /// Greek's, which matches words by their stems as English's does.
    Greek,
    /// Arabic's, which matches words by their stems as English's does.
    Arabic,
}

impl HelpSearchRules {
    /// The rules by the name Postgres knows them by, which is what the index of the help is
    /// handed (`HelpPageToSearch::rules` in the application).
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Simple => "simple",
            Self::English => "english",
            Self::German => "german",
            Self::Spanish => "spanish",
            Self::Swedish => "swedish",
            Self::Norwegian => "norwegian",
            Self::Portuguese => "portuguese",
            Self::Greek => "greek",
            Self::Arabic => "arabic",
        }
    }
}

/// The rules the help in the language with `tag` is searched by, if it has any. By the tag and not
/// by the language's name, since the tag is what a page asked in a language knows it by.
///
/// Postgres has no rules for Afrikaans, Czech, Latvian or Welsh, so they are searched as written:
/// a reader finds a page by typing its word as the page spells it. The rules of some other
/// language were not borrowed for them, since an ending stripped by the wrong language's idea of
/// one would hide pages as readily as it found them.
///
/// Egyptian is searched by the rules of Arabic, the nearest Postgres has; the help is written in
/// Arabic script and the endings it strips are Arabic's.
#[must_use]
pub fn help_search_rules_of(tag: &str) -> Option<HelpSearchRules> {
    match tag {
        "en" => Some(HelpSearchRules::English),
        "de" => Some(HelpSearchRules::German),
        "es" => Some(HelpSearchRules::Spanish),
        "sv" => Some(HelpSearchRules::Swedish),
        "nb" => Some(HelpSearchRules::Norwegian),
        "pt" => Some(HelpSearchRules::Portuguese),
        "el" => Some(HelpSearchRules::Greek),
        "ar-EG" => Some(HelpSearchRules::Arabic),
        "af" | "cs" | "lv" | "cy" => Some(HelpSearchRules::Simple),
        _ => None,
    }
}
