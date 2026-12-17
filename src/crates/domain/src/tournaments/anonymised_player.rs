//! What an anonymised player is called and found at, from the uuid in their own id alone, so that
//! they read back the same every time. Said once, for the tournament that anonymises a player and
//! for the rewriting of the events that held their name, so that the two cannot drift apart. No two
//! players have the same id, so no two anonymised players have the same name or slug, which a
//! tournament and a team ask of their players.

/// The name an anonymised player is called, and known by in the world rankings, where `uuid` is
/// the part of their id after its kind.
#[must_use]
pub fn anonymised_name_of(uuid: &str) -> String {
    format!("Anonymised Player {uuid}")
}

/// The slug an anonymised player is found at, where `uuid` is the part of their id after its kind.
#[must_use]
pub fn anonymised_slug_of(uuid: &str) -> String {
    format!("anonymised-player-{uuid}")
}

/// A side of a doubles pair's name: the name before its delimiter, or the one after.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PairSide {
    /// The name before the delimiter.
    First,
    /// The name after it.
    Second,
}

impl PairSide {
    /// The side as it is written in a request: `first` or `second`.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::First => "first",
            Self::Second => "second",
        }
    }

    /// The side written as `as_str` writes it, or nothing where it is not one.
    #[must_use]
    pub fn from_written(written: &str) -> Option<Self> {
        match written {
            "first" => Some(Self::First),
            "second" => Some(Self::Second),
            _ => None,
        }
    }
}

/// What the pair called `name`, whose id has `uuid` after its kind, is called once its `side` is
/// anonymised: the pair's name made again, with the anonymous name in place of that side and the
/// other as it was, given its last name whole where the two shared one said once, so that the
/// partner keeps their name. Where the other side is anonymised already, nothing is left of either
/// person, and it is called by its id alone. Nothing where `name` is not a pair's.
#[must_use]
pub fn anonymised_on_side(name: &str, uuid: &str, side: PairSide) -> Option<String> {
    let (first, second) = super::value_objects::pair_name::pair_members(name)?;
    let anonymous = anonymised_name_of(uuid);
    let (taken, kept) = match side {
        PairSide::First => (&first, &second),
        PairSide::Second => (&second, &first),
    };
    if *taken == anonymous {
        return Some(name.to_owned());
    }
    if *kept == anonymous {
        return Some(anonymous);
    }
    Some(match side {
        PairSide::First => super::value_objects::pair_name::pair_name(&anonymous, kept),
        PairSide::Second => super::value_objects::pair_name::pair_name(kept, &anonymous),
    })
}

/// Every name `known`, the names a player's events held before they were anonymised, that is to
/// come out of what people wrote of them, each with what it becomes: what the player is called once
/// anonymised, `called` for a pair anonymised on one side and the anonymous name of `uuid` for one
/// anonymised whole. Where a name is a pair's, each of its two names comes out as well, to the
/// anonymous name, but for a partner the pair is still called by, who keeps their name. A name the
/// player is already called by is left out, so that anonymising twice finds nothing the second
/// time.
#[must_use]
pub fn names_written(known: &[String], uuid: &str, called: Option<&str>) -> Vec<(String, String)> {
    let anonymous = anonymised_name_of(uuid);
    let becomes = called.unwrap_or(&anonymous);
    let kept = called.and_then(super::value_objects::pair_name::pair_members);
    let keeps = |name: &str| {
        name == anonymous
            || name == becomes
            || kept
                .as_ref()
                .is_some_and(|(first, second)| name == first || name == second)
    };
    let mut names: Vec<(String, String)> = Vec::new();
    let mut add = |name: &str, to: &str| {
        let name = name.trim();
        if !name.is_empty() && !keeps(name) && names.iter().all(|(found, _)| found != name) {
            names.push((name.to_owned(), to.to_owned()));
        }
    };
    for name in known {
        add(name, becomes);
        if let Some((first, second)) = super::value_objects::pair_name::pair_members(name) {
            add(&first, &anonymous);
            add(&second, &anonymous);
        }
    }
    names
}

// A name as a pattern that finds it written: however it is capitalised, with any whitespace between
// its words, and only as whole words, where it begins and ends with a letter or a digit.
fn pattern_of(name: &str) -> String {
    let words: Vec<String> = name.split_whitespace().map(regex::escape).collect();
    let bound = |letter: Option<char>| {
        if letter.is_some_and(char::is_alphanumeric) {
            r"\b"
        } else {
            ""
        }
    };
    format!(
        "{}({}){}",
        bound(name.chars().next()),
        words.join(r"\s+"),
        bound(name.chars().last()),
    )
}

/// Whether `text`, something a person wrote of a tournament, says `name` written out whole, as
/// `anonymised_in_writing` finds a name to take it out: its words in order, each a whole word, in any
/// case, with any whitespace between them. A name of nothing but whitespace is said by nothing.
///
/// # Panics
///
/// Never: a pattern of an escaped name is always one.
#[must_use]
pub fn writes_out(text: &str, name: &str) -> bool {
    if name.trim().is_empty() {
        return false;
    }
    regex::RegexBuilder::new(&pattern_of(name))
        .case_insensitive(true)
        .build()
        .expect("an escaped name makes a pattern")
        .is_match(text)
}

/// What `text`, something a person wrote of a tournament, says with every name of `names`, as
/// `names_written` gives them, written as what it becomes, cut to `most` characters, the longest
/// what it is may be, where that makes it longer. The longest name is found first, so that a pair's
/// name is found whole rather than as its two names. Whatever else it says is left as it was.
///
/// # Panics
///
/// Never: a pattern of escaped names is always one.
#[must_use]
pub fn anonymised_in_writing(text: &str, names: &[(String, String)], most: usize) -> String {
    let mut longest_first: Vec<&(String, String)> = names
        .iter()
        .filter(|(name, _)| !name.trim().is_empty())
        .collect();
    if longest_first.is_empty() {
        return text.to_owned();
    }
    longest_first.sort_by_key(|(name, _)| std::cmp::Reverse(name.len()));
    let pattern = longest_first
        .iter()
        .map(|(name, _)| pattern_of(name))
        .collect::<Vec<_>>()
        .join("|");
    let found = regex::RegexBuilder::new(&pattern)
        .case_insensitive(true)
        .size_limit(1 << 24)
        .build()
        .expect("escaped names make a pattern");
    let written = found.replace_all(text, |captures: &regex::Captures<'_>| {
        let which = (1..captures.len())
            .find(|group| captures.get(*group).is_some())
            .expect("a name was found");
        // The bounds around a name take up no characters, so what was found is the name alone.
        longest_first[which - 1].1.clone()
    });
    if written == text {
        return text.to_owned();
    }
    cut_to(&written, most)
}

// `text` cut to `most` characters, counted as a reader counts them, with whatever whitespace the cut
// leaves at its end taken off, as the ends of what a person wrote are.
fn cut_to(text: &str, most: usize) -> String {
    use unicode_segmentation::UnicodeSegmentation;
    if text.len() <= most {
        return text.to_owned();
    }
    let end = text
        .grapheme_indices(true)
        .nth(most)
        .map_or(text.len(), |(at, _)| at);
    text[..end].trim_end().to_owned()
}

/// What `slug`, made from a title a person wrote, becomes with every name of `names`, as
/// `names_written` gives them, that it holds as whole words between its hyphens written as the slug
/// of what the name becomes. The longest name is found first. A name no slug can be made of is not
/// looked for.
#[must_use]
pub fn anonymised_in_slug(slug: &str, names: &[(String, String)]) -> String {
    let as_words = |name: &str| -> Option<Vec<String>> {
        let made = crate::text::Slug::from_name(name).ok()?;
        Some(made.as_str().split('-').map(str::to_owned).collect())
    };
    let mut longest_first: Vec<(Vec<String>, String)> = names
        .iter()
        .filter_map(|(name, to)| {
            let to = crate::text::Slug::from_name(to).ok()?;
            Some((as_words(name)?, to.as_str().to_owned()))
        })
        .filter(|(words, _)| !words.is_empty())
        .collect();
    longest_first.sort_by_key(|(words, _)| std::cmp::Reverse(words.len()));
    let words: Vec<&str> = slug.split('-').collect();
    let mut written: Vec<String> = Vec::new();
    let mut at = 0;
    while at < words.len() {
        let found = longest_first.iter().find(|(name, _)| {
            words.len() - at >= name.len()
                && name
                    .iter()
                    .zip(&words[at..])
                    .all(|(one, other)| one == other)
        });
        if let Some((name, to)) = found {
            written.push(to.clone());
            at += name.len();
        } else {
            written.push(words[at].to_owned());
            at += 1;
        }
    }
    written.join("-")
}
