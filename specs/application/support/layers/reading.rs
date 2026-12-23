//! The steps of `layers.feature`, in `application/layers.steps.rs`: reading.

/// A word of Rust, as far as the checks need: a name, a mark, or the words of a message, which are
/// kept whole and looked into only where a file is included by its path.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Token {
    Name(String),
    Mark(char),
    Words(String),
}

/// Reads `source` a word at a time, leaving out comments, of a line or of several, and numbers.
pub(super) fn tokens(source: &str) -> Vec<Token> {
    let characters: Vec<char> = source.chars().collect();
    let mut read = Vec::new();
    let mut at = 0;
    while at < characters.len() {
        let character = characters[at];
        let next = characters.get(at + 1).copied();
        if character.is_whitespace() {
            at += 1;
        } else if character == '/' && next == Some('/') {
            while at < characters.len() && characters[at] != '\n' {
                at += 1;
            }
        } else if character == '/' && next == Some('*') {
            at = past_a_block_comment(&characters, at);
        } else if character == '"' {
            let (words, after) = words_from(&characters, at + 1, 0);
            read.push(Token::Words(words));
            at = after;
        } else if let Some((hashes, opening)) = a_raw_string_at(&characters, at) {
            let (words, after) = words_from(&characters, opening + 1, hashes);
            read.push(Token::Words(words));
            at = after;
        } else if character == '\'' {
            at = past_a_character_or_lifetime(&characters, at, &mut read);
        } else if character.is_alphabetic() || character == '_' {
            let start = at;
            while at < characters.len()
                && (characters[at].is_alphanumeric() || characters[at] == '_')
            {
                at += 1;
            }
            read.push(Token::Name(characters[start..at].iter().collect()));
        } else if character.is_ascii_digit() {
            while at < characters.len() && characters[at].is_alphanumeric() {
                at += 1;
            }
        } else {
            read.push(Token::Mark(character));
            at += 1;
        }
    }
    read
}

/// Where a comment begun at `at` ends, one inside it ending first, as Rust nests them.
fn past_a_block_comment(characters: &[char], mut at: usize) -> usize {
    let mut depth = 0;
    while at < characters.len() {
        if characters[at] == '/' && characters.get(at + 1) == Some(&'*') {
            depth += 1;
            at += 2;
        } else if characters[at] == '*' && characters.get(at + 1) == Some(&'/') {
            depth -= 1;
            at += 2;
            if depth == 0 {
                break;
            }
        } else {
            at += 1;
        }
    }
    at
}

/// The number of hashes, and where the quote opening it is, of a raw string beginning at `at`:
/// `r"`, `r#"`, `br"` and the like.
///
/// # Panics
///
/// Where `at` is more than one past the last of `characters`, which the reading never asks of it.
fn a_raw_string_at(characters: &[char], at: usize) -> Option<(usize, usize)> {
    // Not the end of a longer name, such as `bar`.
    if at > 0 && (characters[at - 1].is_alphanumeric() || characters[at - 1] == '_') {
        return None;
    }
    let mut after = at;
    if characters.get(after) == Some(&'b') {
        after += 1;
    }
    if characters.get(after) != Some(&'r') {
        return None;
    }
    after += 1;
    let mut hashes = 0;
    while characters.get(after) == Some(&'#') {
        hashes += 1;
        after += 1;
    }
    (characters.get(after) == Some(&'"')).then_some((hashes, after))
}

/// The words of a message beginning at `from`, and where the message ends: at a quote followed by
/// `hashes` hashes, with an escaped quote not ending it unless the message is raw.
fn words_from(characters: &[char], from: usize, hashes: usize) -> (String, usize) {
    let mut at = from;
    let mut words = String::new();
    while at < characters.len() {
        let character = characters[at];
        if hashes == 0 && character == '\\' {
            words.extend(characters.get(at..at + 2).unwrap_or_default());
            at += 2;
            continue;
        }
        if character == '"' && (1..=hashes).all(|ahead| characters.get(at + ahead) == Some(&'#')) {
            return (words, at + 1 + hashes);
        }
        words.push(character);
        at += 1;
    }
    (words, at)
}

/// Past a character, `'x'` or `'\n'`, which says nothing; or past the mark of a lifetime, whose
/// name is read as any other.
fn past_a_character_or_lifetime(characters: &[char], at: usize, read: &mut Vec<Token>) -> usize {
    if characters.get(at + 1) == Some(&'\\') {
        let mut after = at + 2;
        while after < characters.len() && characters[after] != '\'' {
            after += 1;
        }
        return after + 1;
    }
    if characters.get(at + 2) == Some(&'\'') {
        return at + 3;
    }
    read.push(Token::Mark('\''));
    at + 1
}

pub(super) fn is_name(token: Option<&Token>, name: &str) -> bool {
    matches!(token, Some(Token::Name(said)) if said == name)
}

pub(super) fn is_mark(token: Option<&Token>, mark: char) -> bool {
    matches!(token, Some(Token::Mark(said)) if *said == mark)
}

/// Whether `::` follows the token at `at`.
pub(super) fn a_path_goes_on(read: &[Token], at: usize) -> bool {
    is_mark(read.get(at + 1), ':') && is_mark(read.get(at + 2), ':')
}
