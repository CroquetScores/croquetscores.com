//! Taking the HTML, and the links that run scripts, out of what was written in Markdown.
//!
//! Markdown is shown on a page, and a page shows HTML as HTML, so what is kept is kept with
//! every piece of HTML taken out. Doing it when the text is made rather than when it is shown
//! means no page can forget to, and nothing kept is ever something a page must not show: a tag
//! is taken out and what it held is kept, a script or a style with what it holds, a comment or a
//! declaration whole, and "javascript:" and "vbscript:" wherever they are written.
//!
//! What is taken out is what the old site's patterns find, and they are set down here as they
//! are there. Where the old site's language ignores case it does so for ASCII letters alone, so
//! each letter is written in both cases here rather than the crate being asked to ignore case,
//! which it does for all of Unicode: a letter that is no ASCII one, such as the Kelvin sign, is
//! not a `k`. Where the old site's `\s` is meant, so is the whitespace it trims (`trim.rs`).

use std::sync::LazyLock;

use regex::Regex;

// The old site's `\s`: the white space and line terminators its language has, which are those it
// takes off the ends of what is typed (`trim::is_whitespace`), written out once for a class of
// them and a class of everything but them. A scenario holds it to the characters it is: each one
// between the letters of a scheme.
macro_rules! space_class {
    () => {
        r"\x{9}-\x{D}\x{20}\x{A0}\x{1680}\x{2000}-\x{200A}\x{2028}\x{2029}\x{202F}\x{205F}\x{3000}\x{FEFF}"
    };
}

const SPACE_CLASS: &str = space_class!();
const SPACE: &str = concat!("[", space_class!(), "]");

// `word` with each ASCII letter in both its cases, and nothing else changed.
fn both_cases(word: &str) -> String {
    word.chars()
        .map(|character| {
            if character.is_ascii_alphabetic() {
                format!(
                    "[{}{}]",
                    character.to_ascii_lowercase(),
                    character.to_ascii_uppercase()
                )
            } else {
                regex::escape(&character.to_string())
            }
        })
        .collect()
}

fn compiled(pattern: &str) -> Regex {
    Regex::new(pattern).unwrap_or_else(|error| panic!("{pattern} is not a pattern: {error}"))
}

// A comment, or a declaration such as <!DOCTYPE html>, taken out whole. One left open takes
// everything after it, since a browser would hide all of that. A browser also ends a comment at
// "--!>", and ends "<!-->" and "<!--->" where they stand, so those end one here too rather than
// hiding the text after them.
static COMMENTS: LazyLock<Regex> = LazyLock::new(|| compiled(r"<!--(?:-?>|(?s:.)*?(?:--!?>|\z))"));
static DECLARATIONS: LazyLock<Regex> = LazyLock::new(|| compiled(r"<[!?][^>]*(?:>|\z)"));

// A script or a style taken out with what it holds, and one left open with everything after it,
// for the same reason. Taken out before the tags, so that its opening tag is still there to find.
// The name that closes it is the name that opened it.
static SCRIPTS_AND_STYLES: LazyLock<Regex> = LazyLock::new(|| {
    let one = |name: &str| {
        format!(
            r"<{name}(?-u:\b)[^>]*>(?s:.)*?(?:</{name}{SPACE}*>|\z)",
            name = both_cases(name)
        )
    };
    compiled(&format!("{}|{}", one("script"), one("style")))
});

// Markdown's own ways of writing a link between angle brackets, as CommonMark defines them: a
// scheme and a colon with no whitespace or angle bracket after it, or an email address. Either
// one with anything else before its ">" is not one of these, and is a tag like any other.
static LINK_OR_EMAIL_ADDRESS: LazyLock<Regex> = LazyLock::new(|| {
    let link = format!("[a-zA-Z][a-zA-Z0-9+.-]{{1,31}}:[^{SPACE_CLASS}<>]*");
    let email_address = "[a-zA-Z0-9.!#$%&'*+/=?^_`{|}~-]+@[a-zA-Z0-9](?:[a-zA-Z0-9-]{0,61}[a-zA-Z0-9])?\
         (?:\\.[a-zA-Z0-9](?:[a-zA-Z0-9-]{0,61}[a-zA-Z0-9])?)*";
    compiled(&format!(r"\A(?:{link}|{email_address})>"))
});

// What a tag is, from its "<" to the ">" that ends it, or to the end where it is left open. A tag
// begins where a browser takes one to begin, at a "<" or "</" followed by a letter, whatever the
// rest of its name holds: "<x!y onmouseover=...>" is a tag to a browser, and its attributes count.
static TAG: LazyLock<Regex> = LazyLock::new(|| compiled(r"\A<(?:/)?[a-zA-Z][^>]*(?:>|\z)"));

// Every tag taken out, from the left, as a global replace takes them. Only the links above are
// not tags. A "<" followed by anything else begins no tag, and is text. A tag left open takes
// everything after it: Markdown passes "<div onmouseover=..." at the start of a line through as it
// stands, and a browser would then read the page after the subtitle as the rest of the tag, so
// its attributes would count.
fn without_tags(text: &str) -> String {
    let mut kept = String::with_capacity(text.len());
    let mut at = 0;
    while at < text.len() {
        let rest = &text[at..];
        let tag = if rest.starts_with('<') && !LINK_OR_EMAIL_ADDRESS.is_match(&rest[1..]) {
            TAG.find(rest)
        } else {
            None
        };
        if let Some(found) = tag {
            at += found.end();
        } else {
            let length = rest.chars().next().map_or(1, char::len_utf8);
            kept.push_str(&rest[..length]);
            at += length;
        }
    }
    kept
}

// A browser reads a letter of a scheme however it is written: in either case, or as a character
// reference, decimal or hexadecimal, with or without its semicolon. So each letter is looked for
// in every one of those spellings.
fn spellings_of(letter: char) -> String {
    let (lower, upper) = (letter.to_ascii_lowercase(), letter.to_ascii_uppercase());
    let decimal = format!("{}|{}", u32::from(lower), u32::from(upper));
    let hexadecimal = format!(
        "{}|{}",
        both_cases(&format!("{:x}", u32::from(lower))),
        both_cases(&format!("{:x}", u32::from(upper)))
    );
    format!(
        "(?:{}|&#0*(?:{decimal});?|&#[xX]0*(?:{hexadecimal});?)",
        both_cases(&letter.to_string())
    )
}

// A browser skips tabs and line breaks between the letters of a scheme, and the subtitle promises
// to take out one with any whitespace between its letters, so whitespace is allowed there however
// it is written.
fn between() -> String {
    format!(
        "(?:{SPACE}|&{tab};|&{new_line};|&#0*(?:9|10|13);?|&#[xX]0*(?:9|[aA]|[dD]);?)*",
        tab = both_cases("Tab"),
        new_line = both_cases("NewLine"),
    )
}

// Markdown lets any punctuation be escaped with a backslash, and drops the backslash from a link, so
// "javascript\:" is still a link to a script.
fn colon() -> String {
    format!(
        r"(?:\\?:|&{};|&#0*58;?|&#[xX]0*3[aA];?)",
        both_cases("colon")
    )
}

fn scheme_named(name: &str) -> String {
    let between = between();
    let letters: Vec<String> = name.chars().map(spellings_of).collect();
    format!("{}{between}{}", letters.join(&between), colon())
}

// "javascript:" and "vbscript:", wherever they are written, since a link to either runs a script
// when it is followed.
static SCRIPTS: LazyLock<Regex> = LazyLock::new(|| {
    compiled(&format!(
        "{}|{}",
        scheme_named("javascript"),
        scheme_named("vbscript")
    ))
});

/// `text` with every piece of HTML and every "javascript:" and "vbscript:" taken out, and nothing
/// else changed: its whitespace is left as it was, for whoever keeps it to take off the ends of.
///
/// # Panics
///
/// Never in practice: the patterns text is cleaned of are patterns.
#[must_use]
pub fn without_html_or_scripts(text: &str) -> String {
    // Taking out one piece can bring two halves of another together, as "<<b></b>script>" and
    // "java<b></b>script:" do, so this goes on until a pass takes out nothing.
    let mut after = text.to_owned();
    loop {
        let before = after;
        let cleaned = COMMENTS.replace_all(&before, "");
        let cleaned = DECLARATIONS.replace_all(&cleaned, "");
        let cleaned = SCRIPTS_AND_STYLES.replace_all(&cleaned, "");
        let cleaned = without_tags(&cleaned);
        after = SCRIPTS.replace_all(&cleaned, "").into_owned();
        if after == before {
            return after;
        }
    }
}
