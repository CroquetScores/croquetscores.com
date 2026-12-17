//! The emails the site writes in English alone, and in no other catalogue.
//!
//! They go to the site's administrator, or are written in the administrator's own voice to a
//! tournament's managers, and the administrator's language is English whichever language the
//! reader who set one off was using. Every language falls back to English for a kind it has no
//! words for, so each is still written; what they are exempt from is the rule that every other
//! catalogue holds all that English does (`german.feature` and the rest).
//!
//! A kind is named here and not just left out of the other catalogues, so that an email
//! somebody forgot to translate is still a failure.

/// The kinds of email written in English alone.
pub const WRITTEN_IN_ENGLISH_ONLY: [&str; 8] = [
    "Email.NotableTournament",
    "Email.WorldRankingDuplicateNames",
    "Email.WorldRankingNameTaken",
    "Email.PossibleTestTournament",
    "Email.NationalStatusRemoved",
    "Email.InternationalStatusRemoved",
    "Email.TournamentDeleted",
    // Written in Tim's voice to the two people he named, who read English.
    "Email.EmergencyAccessAsked",
];

// The words of the page where an administrator judges a national or an international
// tournament, which only an administrator reads. Written in English alone for the same reason,
// and a language without them says them in English.
const ADMINISTRATORS_PAGES: [&str; 21] = [
    "admin.notableTournament.",
    "admin.deleteTournament.",
    "admin.hover.deleteTournament.",
    "DeleteTournament.",
    "admin.hover.notableTournament.",
    // The page for taking the site over, and what it refuses with. Whoever comes to it comes
    // once, in a hurry, and the people they write to read English, so a language without them
    // says them in English.
    "admin.emergency.",
    "admin.hover.emergency.",
    "EmergencyAccess.",
    // The page where the limits of a key are changed, which only an administrator reads.
    "admin.apiKeys.",
    "admin.administrator.sections.apiKeys",
    // The page where a player is anonymised, which only an administrator reads.
    "admin.anonymisePlayer.",
    "admin.hover.anonymisePlayer.",
    "admin.administrator.sections.anonymise",
    "ApiKeyLimits.",
    "ChangeApiKeyLimits.",
    // The page where the events kept of a tournament are read, which only an administrator
    // reads.
    "admin.events.",
    "admin.hover.events.",
    "EventsOfTournament.",
    // What the import of the world ranking players is refused with for names and numbers the
    // lists give twice, which only the administrator who ran it reads.
    "WorldRankingLists.DuplicateNames",
    "WorldRankingLists.DuplicateNumbers",
    "WorldRankingLists.NameTaken",
];

/// Whether the catalogue entry `key` is one written in English only.
#[must_use]
pub fn is_written_in_english_only(key: &str) -> bool {
    WRITTEN_IN_ENGLISH_ONLY.iter().any(|kind| {
        key.strip_prefix(kind)
            .is_some_and(|rest| rest.starts_with('.'))
    }) || ADMINISTRATORS_PAGES
        .iter()
        .any(|prefix| key.starts_with(prefix))
}
