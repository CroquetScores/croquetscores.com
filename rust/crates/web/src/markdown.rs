//! How the site reads Markdown as markdown-it reads it for the TypeScript site, and draws what
//! its writers write in it: a tournament's subtitle (layout.rs), a manager's note (note.rs) and a
//! commentary's comments (commentary.rs, markdown.feature).
//!
//! The help is read by the same reader (`help_pages.rs`), and both are made to read as markdown-it
//! does in the same ways, which is why that reading is here and shared rather than in either.

use std::ops::Range;

use pulldown_cmark::{CowStr, Event, LinkType, Options, Parser, Tag, TagEnd};
use pulldown_cmark_escape::{escape_href, escape_html};
use unicode_properties::{GeneralCategoryGroup, UnicodeGeneralCategory};

/// Tables and struck through words, which markdown-it reads as it is set for the TypeScript
/// site. Not the reader's own bookmarks for headings: it takes any words in braces for one, and
/// `help_pages.feature` shows those that are not a bookmark as written.
pub(crate) const OPTIONS: Options = Options::ENABLE_TABLES.union(Options::ENABLE_STRIKETHROUGH);

/// Whether an address would run something, or read a file of the reader's, when followed.
/// markdown-it refuses these for the TypeScript site and this reader refuses nothing, so they
/// are refused here, by markdown-it's own test: nothing a writer writes should be able to run on
/// the site. A picture held in its own address is the one thing of the kind let through, as it
/// is there.
pub(crate) fn is_dangerous(address: &str) -> bool {
    let address = address.trim().to_lowercase();
    let refused = ["vbscript:", "javascript:", "file:", "data:"];
    let pictures = ["gif", "png", "jpeg", "webp"];
    let is_picture = pictures
        .iter()
        .any(|kind| address.starts_with(&format!("data:image/{kind};")));
    refused.iter().any(|scheme| address.starts_with(scheme)) && !is_picture
}

/// `source` with a backslash written where this reader would read it otherwise than markdown-it
/// reads it for the TypeScript site: before each tag, and before each definition of a link
/// whose address is refused.
///
/// Markup written in Markdown is shown as the characters it is, since nothing a writer writes
/// should be able to run on the site. markdown-it can be told so, and then reads a tag as words
/// and what is in it as Markdown like any other. This reader cannot. It takes a tag among words
/// as one piece, with nothing in it read as Markdown, and a line that begins with one as the
/// beginning of a block of markup, which runs on to a blank line or to the end. A tag escaped is
/// not one, so it and what follows it are read as markdown-it reads them.
///
/// A link may be written with its address defined on a line of its own, `[a]: players.md`.
/// markdown-it does not take a line defining an address it refuses (`is_dangerous`) for a
/// definition, and shows it as words; this reader takes it, and refuses only the links that use
/// it. Escaped, the line is words here too.
///
/// One is escaped at a time and the whole read again, since what follows may be read differently
/// once what came before it is words: a backtick within a tag, once the tag is words, can begin
/// code that a later tag is then inside, and a backslash written there would be shown. Markdown
/// with many tags is read many times over, as many as it has tags, and so is bounded: after
/// [`READ_ONE_AT_A_TIME`] readings, every one a reading finds is escaped at once. A comment of a
/// commentary may be 100,000 characters long and anybody signed in may write one, and read one
/// at a time its tags would take seconds to draw at every refresh of the page. Escaped together,
/// a tag that only the escaping of one before it would have put in code is shown with its
/// backslash, which Markdown written to be read never asks for.
///
/// # Panics
///
/// Never in practice: only where pulldown-cmark reads markup that does not begin with its tag, or a
/// definition of a link that does not begin with its label, which it never does.
pub(crate) fn as_markdown_it_reads(source: &str) -> String {
    let mut source = source.to_owned();
    for reading in 0.. {
        let mut read = Parser::new_ext(&source, OPTIONS).into_offset_iter();
        let tags: Vec<usize> = read
            .by_ref()
            .filter_map(|(event, range)| {
                matches!(event, Event::Start(Tag::HtmlBlock) | Event::InlineHtml(_)).then(|| {
                    range.start + source[range].find('<').expect("Markup begins with a tag.")
                })
            })
            .collect();
        let mut at = if tags.is_empty() {
            let mut refused: Vec<usize> = read
                .reference_definitions()
                .iter()
                .filter(|(_, definition)| is_dangerous(&definition.dest))
                .map(|(_, definition)| {
                    definition.span.start
                        + source[definition.span.clone()]
                            .find('[')
                            .expect("A definition of a link begins with its label.")
                })
                .collect();
            refused.sort_unstable();
            refused
        } else {
            tags
        };
        if at.is_empty() {
            break;
        }
        if reading < READ_ONE_AT_A_TIME {
            at.truncate(1);
        }
        at.dedup();
        // From the last, so that each is still where it was found.
        for each in at.into_iter().rev() {
            source.insert(each, '\\');
        }
    }
    source
}

/// How many times what is written is read again, a backslash written each time, before every
/// place a reading finds is escaped at once (`as_markdown_it_reads`,
/// `with_turns_numbered_as_written`). Markdown written to be read has far fewer than this.
const READ_ONE_AT_A_TIME: usize = 100;

/// What is written in `source`, each with where it was written, and each run of words as one,
/// since the reader may hand a run over in pieces and what is looked for in words, a bookmark at
/// the end of a heading or an address among them, has to be found in the whole run.
fn written(source: &str) -> Vec<(Event<'_>, Range<usize>)> {
    let mut written: Vec<(Event<'_>, Range<usize>)> = Vec::new();
    for (event, range) in Parser::new_ext(source, OPTIONS).into_offset_iter() {
        if let (Event::Text(words), Some((Event::Text(before), before_range))) =
            (&event, written.last_mut())
        {
            *before = format!("{before}{words}").into();
            before_range.end = range.end;
            continue;
        }
        written.push((event, range));
    }
    written
}

/// What is written in `source`, which has been through [`as_markdown_it_reads`], as markdown-it
/// reads it: each run of words as one, markup as words, a link or a picture to an address that
/// is refused as it was written, and a tilde alone as itself. Each is with where it was written,
/// for whoever has more to make of it, as the help has of its links and its headings.
pub(crate) fn read_as_markdown_it(source: &str) -> Vec<(Event<'_>, Range<usize>)> {
    let mut events = Vec::new();
    // Each link and picture still open, and for one that was refused, how far into the source
    // what it is called has been read, so that what was written after that can be shown at its
    // end as it was written.
    let mut open: Vec<Option<usize>> = Vec::new();

    for (event, range) in written(source) {
        let as_written = &source[range.clone()];
        if !matches!(event, Event::End(TagEnd::Link | TagEnd::Image)) {
            for read_to in open.iter_mut().flatten() {
                *read_to = (*read_to).max(range.end);
            }
        }
        match event {
            // No markup is left to come here (as_markdown_it_reads). Were any to, it is shown
            // as words, which are escaped as they are written out.
            Event::Html(markup) | Event::InlineHtml(markup) => {
                events.push((Event::Text(markup), range));
            }

            // Shown as it was written, as markdown-it shows a link it refuses: neither a link
            // nor a picture, and no address to follow, but what it is called is still read as
            // Markdown, between the brackets as they were written.
            Event::Start(Tag::Link { dest_url, .. } | Tag::Image { dest_url, .. })
                if is_dangerous(&dest_url) =>
            {
                // A picture, a link, or an address written between angle brackets.
                let opening = ["![", "[", "<"]
                    .into_iter()
                    .find(|opening| as_written.starts_with(opening))
                    .unwrap_or_default();
                events.push((Event::Text(opening.into()), range.clone()));
                open.push(Some(range.start + opening.len()));
            }
            Event::Start(Tag::Link { .. } | Tag::Image { .. }) => {
                open.push(None);
                events.push((event, range));
            }
            Event::End(TagEnd::Link | TagEnd::Image) => match open.pop() {
                Some(Some(read_to)) => {
                    let rest = source[read_to.max(range.start)..range.end].into();
                    events.push((Event::Text(rest), range));
                }
                _ => events.push((event, range)),
            },

            // markdown-it strikes words through between two tildes and no fewer, and this
            // reader between one as well, so one alone is put back as it was written.
            Event::Start(Tag::Strikethrough) | Event::End(TagEnd::Strikethrough)
                if !as_written.starts_with("~~") =>
            {
                events.push((Event::Text("~".into()), range));
            }

            other => events.push((other, range)),
        }
    }
    events
}

/// What every link drawn by [`markdown_without_html`] is marked: one the site does not vouch
/// for, so that a search engine gives it nothing, which is what a link put there to sell
/// something is after; and the page it leads to is told nothing of the one it was followed from.
const NOT_VOUCHED_FOR: &str = "nofollow ugc noopener noreferrer";

/// `markdown` drawn from Markdown alone, as HTML.
///
/// Markup written in it is shown as the characters it is and kept from running, the one guard a
/// page needs, whatever was kept. A line break is a line break, since what is drawn is typed on
/// a phone by somebody who has never heard that Markdown wants two spaces before one. A web
/// address written out with its scheme, and an email address, are drawn as links without the
/// Markdown a link is otherwise written in, as the old site drew them; a name with no scheme, as
/// "example.com", is left as it is, as it was there, since a word with a full stop in it is not
/// always an address. Every link is one the site does not vouch for.
///
/// The TypeScript site hands back a Markdown to draw with, so that each place that draws one
/// can add to its own; here it is drawn at once, and a place that adds to it will be given what
/// it needs when it comes.
///
/// # Panics
///
/// As `as_markdown_it_reads` does, which is never in practice.
#[must_use]
pub fn markdown_without_html(markdown: &str) -> String {
    drawn_without_html(&as_markdown_it_reads(markdown))
}

/// What a commentary's comment says, drawn as [`markdown_without_html`] draws, but that a line
/// beginning with a number and a full stop or a bracket, as "5. Sam roquets Alex", begins no
/// numbered list, as the old site had it: a commentator numbers turns, and a list would number
/// "5." and "7." as 5 and 6 (commentary.feature). Where a numbered list would begin is told as
/// Markdown tells it, so that a line in a block of code, in a list's item or a quotation as
/// anywhere, is drawn exactly as it was written.
///
/// # Panics
///
/// As `as_markdown_it_reads` does, which is never in practice.
#[must_use]
pub fn comment_drawn(text: &str) -> String {
    drawn_without_html(&with_turns_numbered_as_written(&as_markdown_it_reads(text)))
}

/// `source` with a backslash written before the full stop or the bracket of each numbered list's
/// item, so that it is read as the words it is and begins no list, as the TypeScript site keeps
/// markdown-it's rule for lists from a line that begins with a turn's number. The reader is asked
/// where each item is, so a line in a block of code is never one, and the whole is read again
/// after each is escaped, since a line that no longer begins a list can be read otherwise, as the
/// lines that follow it can: a line indented beneath an item can begin a block of code once the
/// item is words.
///
/// Items of one line each, one after another with nothing but blank lines between them, are
/// escaped together, since each is then a line of words that begins with a number, and nothing
/// that comes after it can be read otherwise for it. That is how a commentator lists turns, so a
/// game's worth of them is read once. Anything else is escaped one at a time, bounded as
/// [`as_markdown_it_reads`] is.
fn with_turns_numbered_as_written(source: &str) -> String {
    let mut source = source.to_owned();
    for reading in 0.. {
        let mut items = numbered_items(&source);
        if items.is_empty() {
            break;
        }
        if reading < READ_ONE_AT_A_TIME {
            let together = items
                .windows(2)
                .take_while(|pair| {
                    let (before, after) = (&pair[0], &pair[1]);
                    !source[before.clone()].trim_end().contains('\n')
                        && !source[after.clone()].trim_end().contains('\n')
                        && source[before.end..after.start].trim().is_empty()
                })
                .count();
            items.truncate(together + 1);
        }
        let marks: Vec<usize> = items
            .iter()
            .filter_map(|item| mark_of(&source, item.start))
            .collect();
        if marks.is_empty() {
            break;
        }
        // From the last, so that each is still where it was found.
        for mark in marks.into_iter().rev() {
            source.insert(mark, '\\');
        }
    }
    source
}

// Where each item of a numbered list in `source` is written, at whatever depth, in the order the
// reader finds them, which is the order they are written in.
fn numbered_items(source: &str) -> Vec<Range<usize>> {
    let mut in_numbered: Vec<bool> = Vec::new();
    let mut items = Vec::new();
    for (event, range) in Parser::new_ext(source, OPTIONS).into_offset_iter() {
        match event {
            Event::Start(Tag::List(first)) => in_numbered.push(first.is_some()),
            Event::End(TagEnd::List(_)) => {
                in_numbered.pop();
            }
            Event::Start(Tag::Item) if in_numbered.last() == Some(&true) => items.push(range),
            _ => {}
        }
    }
    items
}

// Where the full stop or the bracket after the number an item at `start` begins with is, which is
// after whatever the line holds before it.
fn mark_of(source: &str, start: usize) -> Option<usize> {
    let line = &source[start..];
    let digits = line.find(|each: char| each.is_ascii_digit())?;
    let after = digits
        + line[digits..]
            .find(|each: char| !each.is_ascii_digit())
            .unwrap_or(line.len() - digits);
    matches!(line.as_bytes().get(after), Some(b'.' | b')')).then_some(start + after)
}

// What `source`, already read as markdown-it reads it, draws as HTML, as
// [`markdown_without_html`] says.
fn drawn_without_html(source: &str) -> String {
    let source = with_web_addresses_kept_whole(source);
    let mut events: Vec<Event<'_>> = Vec::new();
    // Words already in a link, or in a block of code, are not looked through for addresses,
    // as markdown-it does not look through them. Nor is what a picture is described as, which
    // is written as the picture's text and not as markup, so that a link in it would be shown
    // as the characters of its markup.
    let mut links_open = 0_usize;
    let mut pictures_open = 0_usize;
    let mut in_code = false;

    for event in in_runs(read_as_markdown_it(&source)) {
        match event {
            Event::Start(Tag::Image { .. }) => {
                pictures_open += 1;
                events.push(event);
            }
            Event::End(TagEnd::Image) => {
                pictures_open = pictures_open.saturating_sub(1);
                events.push(event);
            }
            other if pictures_open > 0 => events.push(other),
            Event::SoftBreak => events.push(Event::HardBreak),
            // pulldown-cmark's writer has no way to add to a link's attributes, so a link is
            // written out here, as markup the writer passes through as it is.
            Event::Start(Tag::Link {
                link_type,
                dest_url,
                title,
                ..
            }) => {
                links_open += 1;
                let address = if link_type == LinkType::Email {
                    format!("mailto:{dest_url}")
                } else {
                    dest_url.into_string()
                };
                events.push(Event::InlineHtml(link_opening(&address, &title).into()));
            }
            Event::End(TagEnd::Link) => {
                links_open = links_open.saturating_sub(1);
                events.push(Event::InlineHtml("</a>".into()));
            }
            Event::Start(Tag::CodeBlock(_)) => {
                in_code = true;
                events.push(event);
            }
            Event::End(TagEnd::CodeBlock) => {
                in_code = false;
                events.push(event);
            }
            Event::Text(words) if links_open == 0 && !in_code => {
                with_addresses_as_links(&words, &mut events);
            }
            other => events.push(other),
        }
    }

    let mut html = String::new();
    pulldown_cmark::html::push_html(&mut html, events.into_iter());
    html
}

/// `source` with a backslash written before each character of a web address written out in it
/// that this reader would otherwise take for Markdown: `https://example.com/_draw_` is one
/// address, and not `https://example.com/` and "draw" in italics.
///
/// markdown-it finds such an address as it reads the words, before it looks for emphasis, and
/// this reader cannot be asked to, so what an address is made of is escaped before it reads them.
/// An email address is found once the words are read, as markdown-it finds one, and is left.
/// Each is escaped from the words outside a link, a picture and code, where an address is drawn
/// as a link (`markdown_without_html`), and the whole read again until no more are found, as tags
/// are escaped (`as_markdown_it_reads`).
fn with_web_addresses_kept_whole(source: &str) -> String {
    let mut source = source.to_owned();
    loop {
        let mut escapes: Vec<usize> = Vec::new();
        // For each link and picture open, whether it is drawn as one: one whose address is
        // refused is drawn as the words it was written as (read_as_markdown_it), and an address
        // in those is found as in any other words.
        let mut open: Vec<bool> = Vec::new();
        let mut in_code = false;
        // A table's cells are told apart before markdown-it looks for addresses in them, so
        // an address ends with its cell.
        let mut cell_end: Option<usize> = None;
        for (event, range) in written(&source) {
            match event {
                Event::Start(Tag::Link { dest_url, .. } | Tag::Image { dest_url, .. }) => {
                    open.push(!is_dangerous(&dest_url));
                }
                Event::End(TagEnd::Link | TagEnd::Image) => {
                    open.pop();
                }
                Event::Start(Tag::CodeBlock(_)) => in_code = true,
                Event::End(TagEnd::CodeBlock) => in_code = false,
                Event::Start(Tag::TableCell) => cell_end = Some(range.end),
                Event::End(TagEnd::TableCell) => cell_end = None,
                Event::Text(_) if !in_code && !open.contains(&true) => {
                    let within = &source[..cell_end.unwrap_or(source.len())];
                    for (start, scheme) in schemes_in(&source[range.clone()], 0) {
                        if let Some((found, _)) =
                            web_address_at(within, range.start + start, scheme)
                        {
                            escapes.extend(unescaped_markdown(&source, found));
                        }
                    }
                }
                _ => {}
            }
        }
        if escapes.is_empty() {
            return source;
        }
        escapes.sort_unstable();
        escapes.dedup();
        for at in escapes.into_iter().rev() {
            source.insert(at, '\\');
        }
    }
}

/// Where in `range` of `source` a character is that this reader would take for Markdown and
/// that no backslash escapes: one after an even number of backslashes, since each pair is a
/// backslash written as itself.
fn unescaped_markdown(source: &str, range: Range<usize>) -> Vec<usize> {
    let mut found = Vec::new();
    let mut backslashes = 0_usize;
    for (at, character) in source[range.clone()].char_indices() {
        if "*_~[]`".contains(character) && backslashes.is_multiple_of(2) {
            found.push(range.start + at);
        }
        backslashes = if character == '\\' {
            backslashes + 1
        } else {
            0
        };
    }
    found
}

/// `events` with each run of words as one. A tilde alone, and what a refused link was written
/// as, are put back as words of their own (`read_as_markdown_it`), and an address may run across
/// them, as it does for markdown-it, which never took them out of the words around them.
fn in_runs<'a>(events: Vec<(Event<'a>, Range<usize>)>) -> Vec<Event<'a>> {
    let mut runs: Vec<Event<'a>> = Vec::new();
    for (event, _) in events {
        if let (Event::Text(words), Some(Event::Text(before))) = (&event, runs.last_mut()) {
            *before = format!("{before}{words}").into();
            continue;
        }
        runs.push(event);
    }
    runs
}

/// The opening of a link to `address`, with `title` where it has one, as pulldown-cmark's writer
/// would write it but for the marking the site adds.
///
/// The address is escaped as pulldown-cmark escapes one, which is not quite as markdown-it does:
/// a bracket, a caret or a percent sign that begins no escape is left as it is here and escaped
/// there, and an apostrophe is the other way round. A browser follows either to the same place,
/// and writing markdown-it's escaping out again would be a second thing to keep true.
fn link_opening(address: &str, title: &str) -> String {
    let mut opening = String::from("<a href=\"");
    // Writing to a string cannot fail, so there is nothing to answer for.
    let _ = escape_href(&mut opening, address);
    if !title.is_empty() {
        opening.push_str("\" title=\"");
        let _ = escape_html(&mut opening, title);
    }
    opening.push_str("\" rel=\"");
    opening.push_str(NOT_VOUCHED_FOR);
    opening.push_str("\">");
    opening
}

/// `words`, with each web address and email address written out in them as a link.
///
/// Each address after the first is looked for in the whole of `words`, from where the one before
/// it ended, so that what comes before it is judged by the character that is there.
fn with_addresses_as_links(words: &str, events: &mut Vec<Event<'_>>) {
    let mut from = 0;
    while let Some((found, address)) = first_address(words, from) {
        if found.start > from {
            events.push(Event::Text(CowStr::from(
                words[from..found.start].to_owned(),
            )));
        }
        events.push(Event::InlineHtml(link_opening(&address, "").into()));
        events.push(Event::Text(CowStr::from(words[found.clone()].to_owned())));
        events.push(Event::InlineHtml("</a>".into()));
        from = found.end;
    }
    if from < words.len() {
        events.push(Event::Text(CowStr::from(words[from..].to_owned())));
    }
}

/// The schemes a web address is drawn as a link by, as markdown-it draws them with what it
/// guesses at turned off, which leaves an address with no scheme but the two slashes that mean
/// "the scheme of this page". "mailto:" is found with the email address after it.
const SCHEMES: [&str; 4] = ["https://", "http://", "ftp://", NO_SCHEME];

const NO_SCHEME: &str = "//";

// What may come before an address, which is what markdown-it lets come before one, so that one
// is not found in the middle of a word, nor in what is not one. markdown-it is not among this
// crate's dependencies; its rules were found by drawing with both, character by character.

/// Whether a web address with its scheme may begin at `at`: anywhere but after a letter or a
/// digit of the English alphabet, or a plus.
fn may_begin_a_web_address(words: &str, at: usize) -> bool {
    words[..at]
        .chars()
        .next_back()
        .is_none_or(|before| !before.is_ascii_alphanumeric() && before != '+')
}

/// Whether "mailto:", or the two slashes of an address with no scheme, may begin at `at`: at the
/// beginning, or after a space, a character that controls, an angle bracket, a bar as wide as a
/// letter, or a mark of punctuation other than an underscore.
fn may_begin_with_slashes_or_mailto(words: &str, at: usize) -> bool {
    words[..at].chars().next_back().is_none_or(|before| {
        "<>\u{ff5c}".contains(before)
            || before.is_whitespace()
            || before.is_control()
            || (before != '_'
                && before.general_category_group() == GeneralCategoryGroup::Punctuation)
    })
}

/// Whether an email address written without "mailto:" may begin at `at`: at the beginning, or
/// after a space, a character that controls, an angle bracket, a quotation mark, an opening
/// bracket or a bar.
fn may_begin_an_email_address(words: &str, at: usize) -> bool {
    words[..at].chars().next_back().is_none_or(|before| {
        "<>|\u{ff5c}\"(".contains(before) || before.is_whitespace() || before.is_control()
    })
}

/// Where the first address in `words` from `from` on is, and where it leads.
fn first_address(words: &str, from: usize) -> Option<(Range<usize>, String)> {
    let web = web_address(words, from);
    let written_to = email_address(words, from);
    match (web, written_to) {
        (Some(web), Some(written_to)) if written_to.0.start < web.0.start => Some(written_to),
        (Some(web), _) => Some(web),
        (None, written_to) => written_to,
    }
}

/// Where in `words`, from `from` on, a scheme begins that an address may begin with, and which.
fn schemes_in(words: &str, from: usize) -> Vec<(usize, &'static str)> {
    // Lower case letters are the same length as upper case ones in ASCII, so a place found in
    // one is the same place in the other.
    let lower = words.to_ascii_lowercase();
    SCHEMES
        .iter()
        .flat_map(|scheme| {
            lower
                .match_indices(scheme)
                .map(|(at, _)| (at, *scheme))
                .collect::<Vec<_>>()
        })
        .filter(|(at, scheme)| {
            if *at < from {
                false
            } else if *scheme == NO_SCHEME {
                // Two slashes after a scheme, or after more slashes, are part of another
                // address or of none.
                may_begin_with_slashes_or_mailto(words, *at) && !words[..*at].ends_with([':', '/'])
            } else {
                may_begin_a_web_address(words, *at)
            }
        })
        .collect()
}

/// The first web address written out with its scheme in `words`, from `from` on.
fn web_address(words: &str, from: usize) -> Option<(Range<usize>, String)> {
    schemes_in(words, from)
        .into_iter()
        .filter_map(|(start, scheme)| web_address_at(words, start, scheme))
        .min_by_key(|(found, _)| found.start)
}

/// What may be in the name of a host, and in an email address's domain.
fn in_host(character: char) -> bool {
    character.is_alphanumeric() || ".-".contains(character)
}

/// Whether `host` is the name of one: names of letters, digits and hyphens between full stops,
/// none of them empty nor beginning or ending with a hyphen.
fn is_host(host: &str) -> bool {
    !host.is_empty()
        && host.split('.').all(|label| {
            !label.is_empty()
                && !label.starts_with('-')
                && !label.ends_with('-')
                && label.chars().all(in_host)
        })
}

/// The web address whose `scheme` begins at `start`, where there is one.
///
/// After the scheme comes a host, a port where there is a colon and digits, and a path. The path
/// runs to the first space, to a character that cannot be in an address unescaped, to a closing
/// bracket that closes nothing in it, or to an opening one that nothing closes, and what a
/// sentence puts after an address, a full stop or the like, is not part of it.
fn web_address_at(words: &str, start: usize, scheme: &str) -> Option<(Range<usize>, String)> {
    let after = start + scheme.len();
    let rest = &words[after..];
    let host_length = if rest.starts_with('[') {
        // A host written as numbers in brackets, as an address of the internet's sixth version,
        // and nothing else in brackets.
        let end = rest.find(']')?;
        let numbers = &rest[1..end];
        if numbers.is_empty()
            || !numbers
                .chars()
                .all(|character| character.is_ascii_hexdigit() || ".:".contains(character))
        {
            return None;
        }
        end + 1
    } else {
        rest.find(|character: char| !in_host(character))
            .unwrap_or(rest.len())
    };
    let host = rest[..host_length].trim_end_matches('.');
    let plainly_a_host = if scheme == NO_SCHEME {
        // Two slashes alone are followed by a host that is plainly one: one with a full stop in
        // it, or this machine.
        host.eq_ignore_ascii_case("localhost") || (host.contains('.') && is_host(host))
    } else {
        host.starts_with('[') || is_host(host)
    };
    if !plainly_a_host {
        return None;
    }
    let mut end = after + host.len();
    // A host followed by an underscore is not one, as "example.com_draw" is not.
    if words[end..].starts_with('_') {
        return None;
    }
    // A colon after the host begins a port, and ends the address where no digits follow it.
    if let Some(port) = words[end..].strip_prefix(':') {
        let digits = port.find(|character: char| !character.is_ascii_digit());
        let digits = digits.unwrap_or(port.len());
        if digits == 0 {
            return Some((start..end, words[start..end].to_owned()));
        }
        end += 1 + digits;
    }

    let mut open: Vec<(char, usize)> = Vec::new();
    let mut path_end = words.len();
    for (at, character) in words[end..].char_indices() {
        let at = end + at;
        let opening = match character {
            ')' => Some('('),
            ']' => Some('['),
            '}' => Some('{'),
            _ => None,
        };
        let closes_nothing = opening.is_some_and(|opening| {
            open.last()
                .is_none_or(|(still_open, _)| *still_open != opening)
        });
        if character.is_whitespace()
            || character.is_control()
            || "<>\"".contains(character)
            || closes_nothing
        {
            path_end = at;
            break;
        }
        if opening.is_some() {
            open.pop();
        } else if "([{".contains(character) {
            open.push((character, at));
        }
    }
    let mut end = open.first().map_or(path_end, |(_, at)| *at);
    while let Some(last) = words[start..end].chars().next_back() {
        if !".,:;!?'*\"".contains(last) {
            break;
        }
        end -= last.len_utf8();
    }
    Some((start..end, words[start..end].to_owned()))
}

/// What may be in the part of an email address before its "@": what an address may hold that no
/// sentence puts before one.
fn in_local_part(character: char) -> bool {
    character.is_ascii_alphanumeric() || "!#$%&'*+-/=?^_`{|}~.".contains(character)
}

/// The first email address in `words` from `from` on, with "mailto:" before it where that was
/// written, and where it leads.
fn email_address(words: &str, from: usize) -> Option<(Range<usize>, String)> {
    words.match_indices('@').find_map(|(at, _)| {
        let start = words[from.min(at)..at]
            .char_indices()
            .rev()
            .take_while(|(_, character)| in_local_part(*character))
            .last()
            .map(|(start, _)| from.min(at) + start)?;
        // An address does not begin with a full stop, and one that seems to is none.
        if words[start..at].starts_with('.') {
            return None;
        }
        let domain = &words[at + 1..];
        let length = domain
            .find(|character: char| !in_host(character))
            .unwrap_or(domain.len());
        let domain = domain[..length].trim_end_matches('.');
        let end = at + 1 + domain.len();
        if !is_host(domain) || words[end..].starts_with('_') {
            return None;
        }
        // By what is there and not by counting back, since what is before the address need not
        // be letters a byte long.
        let mailto = "mailto:";
        let with_scheme = start
            .checked_sub(mailto.len())
            .and_then(|from| words.get(from..start).map(|before| (from, before)))
            .filter(|(from, before)| {
                before.eq_ignore_ascii_case(mailto)
                    && may_begin_with_slashes_or_mailto(words, *from)
            });
        if let Some((from, _)) = with_scheme {
            Some((from..end, words[from..end].to_owned()))
        } else if domain.contains('.') && may_begin_an_email_address(words, start) {
            Some((start..end, format!("mailto:{}", &words[start..end])))
        } else {
            None
        }
    })
}
