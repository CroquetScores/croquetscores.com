//! How a page of the help, written in Markdown among the files of docs/help, becomes a page of
//! the site (help_pages.feature).
//!
//! The pages name each other by the file they are written in and show their pictures by where
//! they sit among the files, because that is how they read where they are written, in an editor
//! or on GitHub. On the site neither means anything, so each is turned into where the page or
//! the picture is found.
//!
//! Only what the feature holds is here: the page, what it is called, and its headings and words
//! for the help to be searched. The pages a page links to, the pictures it shows and the date a
//! page of what's new says it was released, which `helpPages.ts` also gives, are for the build
//! of the help and for what's new, and wait for those.

use std::ops::Range;

use pulldown_cmark::{CowStr, Event, LinkType, Options, Parser, Tag, TagEnd};

/// Where the help is read from.
pub const HELP_PATH: &str = "/help";

/// Where the pictures of the help are read from, whatever language the page is in.
pub const HELP_IMAGES_PATH: &str = "/help/images";

/// A page of the help as the site shows it and as the help is searched by.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConvertedHelpPage {
    /// The first heading, which is what the page is called.
    pub title: String,
    pub html: String,
    /// Every heading, in the order written, as the words it says.
    pub headings: Vec<String>,
    /// What is written under the headings, as the words it says and no markup.
    pub text: String,
}

/// Pictures are kept once, among the English pages, and the other languages reach them from
/// there, so a path that has climbed out of the language's own folder into english/ is the same
/// picture as the one written beside the English page.
const ENGLISH: &str = "../english/";

fn without_english(resolved: &str) -> &str {
    resolved.strip_prefix(ENGLISH).unwrap_or(resolved)
}

/// The folder a file is in, where "." is the folder everything is read from.
fn folder_of(path: &str) -> &str {
    path.rsplit_once('/').map_or(".", |(folder, _)| folder)
}

fn file_of(path: &str) -> &str {
    path.rsplit_once('/').map_or(path, |(_, file)| file)
}

/// Where `target` is, written as a page in `folder` writes it, from the folder everything is
/// read from. A path that climbs above that folder keeps its climbing, since that is how a
/// picture among the English pages is told.
fn resolved(folder: &str, target: &str) -> String {
    let mut parts: Vec<&str> = Vec::new();
    for part in folder.split('/').chain(target.split('/')) {
        match part {
            "" | "." => {}
            ".." if parts.last().is_some_and(|last| *last != "..") => {
                parts.pop();
            }
            _ => parts.push(part),
        }
    }
    // A path that ends in a slash keeps it, as Node's path.posix.normalize keeps it for the
    // TypeScript site, so that a link to a folder leads where it leads there.
    let ending = if target.ends_with('/') { "/" } else { "" };
    if parts.is_empty() {
        format!(".{ending}")
    } else {
        format!("{}{ending}", parts.join("/"))
    }
}

/// What a picture is called wherever the help is read from: where it is among the English
/// pages, less the folder of pictures it sits in, since the site has no use for a folder that
/// holds only pictures.
fn help_image_name(resolved: &str) -> String {
    let name = without_english(resolved);
    let folder = folder_of(name);
    let parent = if file_of(folder) == "images" {
        folder_of(folder)
    } else {
        folder
    };
    if parent == "." {
        file_of(name).to_owned()
    } else {
        format!("{parent}/{}", file_of(name))
    }
}

/// What a page is called wherever the help is read from: "" is the first.
fn help_page_name(resolved: &str) -> &str {
    let name = without_english(resolved);
    let name = name.strip_suffix(".md").unwrap_or(name);
    if name == "index" {
        return "";
    }
    name.strip_suffix("/index").unwrap_or(name)
}

/// The scheme an address begins with, as "https" or "mailto", where it begins with one.
fn scheme_of(address: &str) -> Option<&str> {
    let (scheme, _) = address.split_once(':')?;
    let mut characters = scheme.chars();
    let begins = characters.next()?.is_ascii_alphabetic();
    let goes_on =
        characters.all(|character| character.is_ascii_alphanumeric() || "+.-".contains(character));
    (begins && goes_on).then_some(scheme)
}

/// Whether an address is of something other than the help's own files: another part of the
/// site, a place on the same page, or somewhere else altogether.
fn is_elsewhere(address: &str) -> bool {
    address.starts_with('/') || address.starts_with('#') || scheme_of(address).is_some()
}

/// Whether an address would run something, or read a file of the reader's, when followed.
/// markdown-it refuses these for the TypeScript site and this reader refuses nothing, so they
/// are refused here, by markdown-it's own test: nothing a translator writes should be able to
/// run on the site. A picture held in its own address is the one thing of the kind let
/// through, as it is there.
fn is_dangerous(address: &str) -> bool {
    let address = address.trim().to_lowercase();
    let refused = ["vbscript:", "javascript:", "file:", "data:"];
    let pictures = ["gif", "png", "jpeg", "webp"];
    let is_picture = pictures
        .iter()
        .any(|kind| address.starts_with(&format!("data:image/{kind};")));
    refused.iter().any(|scheme| address.starts_with(scheme)) && !is_picture
}

/// Where a link written in a page in `folder` leads on the site.
fn page_address(folder: &str, written: &str) -> String {
    let mut pieces = written.split('#');
    let target = pieces.next().unwrap_or_default();
    let name = resolved(folder, target);
    let name = help_page_name(&name);
    let mut address = HELP_PATH.to_owned();
    if !name.is_empty() {
        address.push('/');
        address.push_str(name);
    }
    if let Some(fragment) = pieces.next() {
        address.push('#');
        address.push_str(fragment);
    }
    address
}

/// The heading without the bookmark written at its end, and the bookmark, where `words` ends
/// with one: an id in braces, as "Adding many {#adding-many}", of small letters and digits in
/// runs joined by single hyphens. Anything else in braces is words of the heading.
fn bookmarked(words: &str) -> Option<(&str, &str)> {
    let (heading, bookmark) = words.strip_suffix('}')?.rsplit_once("{#")?;
    let is_bookmark = bookmark.split('-').all(|run| {
        !run.is_empty()
            && run
                .chars()
                .all(|character| character.is_ascii_lowercase() || character.is_ascii_digit())
    });
    is_bookmark.then(|| (heading.trim_end(), bookmark))
}

/// Tables and struck through words, which markdown-it reads as it is set for the TypeScript
/// site. Not the reader's own bookmarks for headings: it takes any words in braces for one, and
/// the feature shows those that are not a bookmark as written.
const OPTIONS: Options = Options::ENABLE_TABLES.union(Options::ENABLE_STRIKETHROUGH);

/// The page with a backslash written where this reader would read it otherwise than markdown-it
/// reads it for the TypeScript site: before each tag, and before each definition of a link
/// whose address is refused.
///
/// Markup written in a page is shown as the characters it is, since nothing a translator writes
/// should be able to run on the site. markdown-it can be told so, and then reads a tag as words
/// and what is in it as Markdown like any other. This reader cannot. It takes a tag among words
/// as one piece, with nothing in it read as Markdown, and a line that begins with one as the
/// beginning of a block of markup, which runs on to a blank line or to the end of the page. A
/// tag escaped is not one, so it and what follows it are read as markdown-it reads them.
///
/// A link may be written with its address defined on a line of its own, `[a]: players.md`.
/// markdown-it does not take a line defining an address it refuses (is_dangerous) for a
/// definition, and shows it as words; this reader takes it, and refuses only the links that use
/// it. Escaped, the line is words here too.
///
/// One is escaped at a time and the page read again, since what follows may be read differently
/// once what came before it is words: a backtick within a tag, once the tag is words, can begin
/// code that a later tag is then inside, and a backslash written there would be shown. A page
/// with many tags is read many times over, which the help, with none, never asks for.
fn as_markdown_it_reads(source: &str) -> String {
    let mut source = source.to_owned();
    loop {
        let mut read = Parser::new_ext(&source, OPTIONS).into_offset_iter();
        let tag = read.by_ref().find_map(|(event, range)| {
            matches!(event, Event::Start(Tag::HtmlBlock) | Event::InlineHtml(_)).then_some(range)
        });
        let at = match tag {
            Some(tag) => tag.start + source[tag].find('<').expect("Markup begins with a tag."),
            None => {
                let refused = read
                    .reference_definitions()
                    .iter()
                    .filter(|(_, definition)| is_dangerous(&definition.dest))
                    .map(|(_, definition)| definition.span.clone())
                    .min_by_key(|span| span.start);
                let Some(definition) = refused else {
                    return source;
                };
                definition.start
                    + source[definition]
                        .find('[')
                        .expect("A definition of a link begins with its label.")
            }
        };
        source.insert(at, '\\');
    }
}

/// What is written in a page, each with where in the page it was written, and each run of words
/// as one, since the reader may hand a run over in pieces and a bookmark has to be found at the
/// end of the last.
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

/// The page as the run of things written in it, with each tag shown as written, each link and
/// picture turned into where it is found, and each bookmark taken out of its heading's words.
fn read<'page>(source: &'page str, folder: &str) -> Vec<Event<'page>> {
    let mut events: Vec<Event<'page>> = Vec::new();
    // Each link and picture still open, and for one that was refused, how far into the page
    // what it is called has been read, so that what was written after that can be shown at its
    // end as it was written.
    let mut open: Vec<Option<usize>> = Vec::new();
    let mut heading: Option<usize> = None;
    // The last run of words, as it was written.
    let mut last_words = "";

    for (event, range) in written(source) {
        let as_written = &source[range.clone()];
        if matches!(event, Event::Text(_)) {
            last_words = as_written;
        }
        if !matches!(event, Event::End(TagEnd::Link | TagEnd::Image)) {
            for read_to in open.iter_mut().flatten() {
                *read_to = (*read_to).max(range.end);
            }
        }
        match event {
            // No markup is left to come here (as_markdown_it_reads). Were any to, it is shown
            // as words, which are escaped as they are written out.
            Event::Html(markup) | Event::InlineHtml(markup) => events.push(Event::Text(markup)),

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
                events.push(Event::Text(opening.into()));
                open.push(Some(range.start + opening.len()));
            }
            Event::End(TagEnd::Link | TagEnd::Image) => match open.pop() {
                Some(Some(read_to)) => {
                    events.push(Event::Text(
                        source[read_to.max(range.start)..range.end].into(),
                    ));
                }
                _ => events.push(event),
            },
            Event::Start(Tag::Link {
                link_type,
                dest_url,
                title,
                id,
            }) => {
                open.push(None);
                // An email address written as a link is told by its kind and has no scheme
                // of its own to be told by.
                let stays = link_type == LinkType::Email || is_elsewhere(&dest_url);
                events.push(Event::Start(Tag::Link {
                    link_type,
                    dest_url: if stays {
                        dest_url
                    } else {
                        page_address(folder, &dest_url).into()
                    },
                    title,
                    id,
                }));
            }
            Event::Start(Tag::Image {
                link_type,
                dest_url,
                title,
                id,
            }) => {
                open.push(None);
                events.push(Event::Start(Tag::Image {
                    link_type,
                    dest_url: if is_elsewhere(&dest_url) {
                        dest_url
                    } else {
                        let name = help_image_name(&resolved(folder, &dest_url));
                        format!("{HELP_IMAGES_PATH}/{name}").into()
                    },
                    title,
                    id,
                }));
            }

            // markdown-it strikes words through between two tildes and no fewer, and this
            // reader between one as well, so one alone is put back as it was written.
            Event::Start(Tag::Strikethrough) | Event::End(TagEnd::Strikethrough)
                if !as_written.starts_with("~~") =>
            {
                events.push(Event::Text("~".into()));
            }

            Event::Start(Tag::Heading { .. }) => {
                heading = Some(events.len());
                events.push(event);
            }
            Event::End(TagEnd::Heading(_)) => {
                // A heading may be given a bookmark by an id in braces at its end, so that an
                // address can lead straight to it. It is written once and kept as it is in
                // every language, since a heading's own words are translated and a link from
                // the site must not depend on them. The braces are not shown. They are looked
                // for at the end of the heading as it was written, as markdown-it looks for
                // them, so an escape within them, as `{\#adding-many}`, makes them words of the
                // heading, and one before them does not.
                let found = match events.last() {
                    Some(Event::Text(words)) => bookmarked(words)
                        .filter(|(_, bookmark)| {
                            last_words.trim_end().ends_with(&format!("{{#{bookmark}}}"))
                        })
                        .map(|(words, bookmark)| (words.to_owned(), bookmark.to_owned())),
                    _ => None,
                };
                if let Some((words, bookmark)) = found {
                    events.pop();
                    if !words.is_empty() {
                        events.push(Event::Text(words.into()));
                    }
                    if let Some(Event::Start(Tag::Heading { id, .. })) =
                        heading.and_then(|at| events.get_mut(at))
                    {
                        *id = Some(CowStr::from(bookmark));
                    }
                }
                heading = None;
                events.push(event);
            }

            other => events.push(other),
        }
    }
    events
}

/// What a page is called, and its headings and words, gathered as the page is gone through.
#[derive(Default)]
struct Words {
    title: Option<String>,
    headings: Vec<String>,
    paragraphs: Vec<String>,
    /// The words of the heading, the paragraph or the block of code being gone through.
    run: String,
    headings_begun: usize,
    in_heading: bool,
    in_code: bool,
    pictures: usize,
}

impl Words {
    fn say(&mut self, words: &str) {
        self.run.push_str(words);
        // A page is called by the words of its first heading, and not by what a picture in
        // that heading is described as.
        if self.in_heading && self.headings_begun == 1 && self.pictures == 0 {
            self.title.get_or_insert_default().push_str(words);
        }
    }

    /// The run is over: a heading, a paragraph, a cell or a block of code has ended.
    fn end_run(&mut self) {
        let run = std::mem::take(&mut self.run);
        let words = if self.in_code {
            // Code is words too: a reader may ask for the setting a block shows.
            run.split_whitespace().collect::<Vec<_>>().join(" ")
        } else {
            run.trim().to_owned()
        };
        if words.is_empty() {
            return;
        }
        // Headings and the text under them are kept apart because a search weighs a word in
        // a heading above the same word in a paragraph.
        if self.in_heading {
            self.headings.push(words);
        } else {
            self.paragraphs.push(words);
        }
    }

    fn read(&mut self, event: &Event<'_>) {
        match event {
            // A picture contributes what it is described as, since a reader may ask for it
            // by that, but not the address it is found at; a link contributes what it is
            // called and not where it leads.
            Event::Text(words) | Event::Code(words) => self.say(words),
            Event::SoftBreak | Event::HardBreak => self.run.push(' '),
            Event::Start(Tag::Image { .. }) => self.pictures += 1,
            Event::End(TagEnd::Image) => self.pictures = self.pictures.saturating_sub(1),
            Event::Start(Tag::Emphasis | Tag::Strong | Tag::Strikethrough | Tag::Link { .. })
            | Event::End(
                TagEnd::Emphasis | TagEnd::Strong | TagEnd::Strikethrough | TagEnd::Link,
            ) => {}
            // Everything else begins or ends a block, and a run of words is within one.
            Event::Start(Tag::Heading { .. }) => {
                self.end_run();
                self.headings_begun += 1;
                self.in_heading = true;
            }
            Event::End(TagEnd::Heading(_)) => {
                self.end_run();
                self.in_heading = false;
            }
            Event::Start(Tag::CodeBlock(_)) => {
                self.end_run();
                self.in_code = true;
            }
            Event::End(TagEnd::CodeBlock) => {
                self.end_run();
                self.in_code = false;
            }
            _ => self.end_run(),
        }
    }
}

/// The Markdown `source` of the page at `page_path`, which is where it is among its language's
/// files, as "tournament-managers/index.md".
#[must_use]
pub fn convert_help_page(source: &str, page_path: &str) -> ConvertedHelpPage {
    let source = as_markdown_it_reads(source);
    let events = read(&source, folder_of(page_path));

    // What is searched is taken from the page as it was written and not from the HTML made
    // of it, in which a picture's address and a link's would be words too.
    let mut words = Words::default();
    for event in &events {
        words.read(event);
    }
    words.end_run();

    let mut html = String::new();
    pulldown_cmark::html::push_html(&mut html, events.into_iter());

    ConvertedHelpPage {
        // The first heading of any level, since a page that begins with a second level
        // heading is still called by it, and the build refuses one with none.
        title: words.title.unwrap_or_default(),
        html,
        headings: words.headings,
        text: words.paragraphs.join(" "),
    }
}
